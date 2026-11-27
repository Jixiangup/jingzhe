use std::{collections::HashSet, future::Future, sync::Arc, time::Duration};

use serde::de::DeserializeOwned;
use tokio::{io::AsyncWrite, sync::OnceCell};

use crate::{
    ApiClient, BotCommand, Callback, CallbackData, CallbackHandler, CommandDefinition, Context,
    DownloadFile, Error, HandlerError, HandlerFailure, PollingConfig, Request, Result,
    SetMyCommands, Update, router::Router,
};

/// 统一的机器人入口，可直接请求 API，也可显式注册和运行事件处理器。
///
/// 构造、设置状态和注册处理器均不联网。Context 只共享客户端与状态，
/// 不复制路由。克隆 Bot 不要求 State 实现 Clone。
pub struct Bot<State = ()> {
    pub(crate) client: Arc<ApiClient>,
    pub(crate) state: Arc<State>,
    pub(crate) router: Arc<Router<State>>,
    pub(crate) username: Arc<OnceCell<Option<String>>>,
    pub(crate) polling: PollingConfig,
}

impl<State> Clone for Bot<State> {
    fn clone(&self) -> Self {
        Self {
            client: self.client.clone(),
            state: self.state.clone(),
            router: self.router.clone(),
            username: self.username.clone(),
            polling: self.polling.clone(),
        }
    }
}

impl<State> std::fmt::Debug for Bot<State> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Bot")
            .field("client", &self.client)
            .finish_non_exhaustive()
    }
}

impl Bot {
    /// 使用官方 Telegram 服务和默认环境代理创建 Bot，不联网验证 Token。
    /// 官方文档：<https://core.telegram.org/bots/api#authorizing-your-bot>。
    ///
    /// # 错误
    /// Token 结构或 HTTP 客户端配置无效时返回明确错误。
    pub fn new(token: impl Into<String>) -> Result<Self> {
        Self::with_api_url(token, "https://api.telegram.org")
    }

    /// 使用自定义 Bot API 根地址，支持本地服务器和模拟服务。
    /// 官方文档：<https://core.telegram.org/bots/api#using-a-local-bot-api-server>。
    ///
    /// # 错误
    /// Token、地址或 HTTP 客户端配置无效时返回错误。
    pub fn with_api_url(token: impl Into<String>, api_url: &str) -> Result<Self> {
        Ok(Self {
            client: Arc::new(ApiClient::with_api_url(token, api_url)?),
            state: Arc::new(()),
            router: Arc::new(Router::default()),
            username: Arc::new(OnceCell::new()),
            polling: PollingConfig::default(),
        })
    }

    /// 安装使用者定义的共享状态，不要求 Clone，也不自动加全局 Mutex。
    ///
    /// 必须在注册处理器之前调用；顺序错误会在 validate 或启动时报告。
    pub fn state<NewState: Send + Sync + 'static>(self, state: NewState) -> Bot<NewState> {
        let mut router = Router::default();
        router.registration_errors = self.router.registration_errors.clone();

        if !self.router.events.is_empty()
            || !self.router.commands.is_empty()
            || self.router.message.is_some()
            || self.router.unhandled.is_some()
            || !self.router.callbacks.is_empty()
            || self.router.callback_fallback.is_some()
            || self.router.on_error.is_some()
        {
            router
                .registration_errors
                .push("state 必须在注册任何处理器之前调用");
        }

        Bot {
            client: self.client,
            state: Arc::new(state),
            router: Arc::new(router),
            username: self.username,
            polling: self.polling,
        }
    }
}

impl<State: Send + Sync + 'static> Bot<State> {
    /// 取得可单独克隆的轻量 API 客户端，不包含路由或应用状态。
    pub fn client(&self) -> &ApiClient {
        &self.client
    }

    /// 设置总请求超时，默认 30 秒；长轮询还会保留等待时间加 10 秒的余量。
    ///
    /// # 错误
    /// 超时为零或超出系统时钟范围时返回参数错误。
    pub fn request_timeout(mut self, timeout: Duration) -> Result<Self> {
        self.client = Arc::new(self.client.as_ref().clone().request_timeout(timeout)?);
        Ok(self)
    }

    /// 显式设置 HTTP/HTTPS 代理；默认自动读取标准代理环境变量。
    ///
    /// # 错误
    /// 地址、协议或 HTTP 客户端配置无效时返回不含代理原文的错误。
    pub fn proxy_url(mut self, url: impl Into<String>) -> Result<Self> {
        self.client = Arc::new(self.client.as_ref().clone().proxy_url(url)?);
        Ok(self)
    }

    /// 显式禁用代理，包括自动读取的环境代理。
    ///
    /// # 错误
    /// HTTP 客户端创建失败时返回网络错误。
    pub fn no_proxy(mut self) -> Result<Self> {
        self.client = Arc::new(self.client.as_ref().clone().no_proxy()?);
        Ok(self)
    }

    /// 显式设置代理及 NO_PROXY 风格的绕过列表，空列表表示全部走代理。
    ///
    /// # 错误
    /// 代理或客户端配置无效时返回不含原始地址的错误。
    pub fn proxy_url_with_bypass(
        mut self,
        url: impl Into<String>,
        bypass: impl Into<String>,
    ) -> Result<Self> {
        self.client = Arc::new(
            self.client
                .as_ref()
                .clone()
                .proxy_url_with_bypass(url, bypass)?,
        );
        Ok(self)
    }

    /// 执行类型化 API 请求，错误完整传播，不自动重试发送等操作。
    /// 官方协议：<https://core.telegram.org/bots/api#making-requests>。
    ///
    /// # 错误
    /// 返回参数、编码、网络、超时、Telegram、HTTP 或协议解析错误。
    pub async fn request<RequestType: Request>(
        &self,
        request: RequestType,
    ) -> Result<RequestType::Response> {
        self.client.request(request).await
    }

    /// 下载 GetFile 返回的文件，默认最多读取 20 MiB，可通过 file_limits 调整。
    /// 官方文档：<https://core.telegram.org/bots/api#getfile>。
    ///
    /// # 错误
    /// 路径、大小、HTTP、网络或超时失败时返回错误。
    pub async fn download(&self, file: &(impl DownloadFile + ?Sized)) -> Result<Vec<u8>> {
        self.client.download(file).await
    }

    /// Configure per-file upload and download limits in bytes; does not perform I/O.
    ///
    /// # Errors
    /// Returns an error if the limits are zero or cannot be represented safely.
    pub fn file_limits(mut self, upload: usize, download: usize) -> Result<Self> {
        self.client = Arc::new(self.client.as_ref().clone().file_limits(upload, download)?);
        Ok(self)
    }

    /// Stream a getFile result into a caller-owned asynchronous destination.
    /// Official documentation: <https://core.telegram.org/bots/api#getfile>.
    ///
    /// # Errors
    /// Propagates metadata, size, transfer and destination errors; output may be partial.
    pub async fn download_to<Writer: AsyncWrite + Unpin>(
        &self,
        file: &(impl DownloadFile + ?Sized),
        writer: &mut Writer,
    ) -> Result<u64> {
        self.client.download_to(file, writer).await
    }

    /// 显式提供本机器人用户名，避免第一次处理定向命令时调用 getMe。
    ///
    /// 支持带或不带 @ 的名称。格式错误在 validate 或启动时报告。
    pub fn bot_username(mut self, username: impl Into<String>) -> Self {
        let username = username.into();
        let username = username.strip_prefix('@').unwrap_or(&username).to_owned();

        if username.is_empty()
            || username.len() > 32
            || !username
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        {
            Arc::make_mut(&mut self.router)
                .registration_errors
                .push("机器人用户名须为 1–32 个字母、数字或下划线");
        }

        self.username = Arc::new(OnceCell::new_with(Some(Some(username))));
        self
    }

    /// 逐个注册属性宏生成的命令，不请求 Telegram 或发布菜单。
    pub fn command(mut self, command: CommandDefinition<State>) -> Self {
        Arc::make_mut(&mut self.router).commands.push(command);
        self
    }

    /// 注册未被命令消费的新消息兜底处理器；默认不处理编辑消息和频道消息。
    pub fn on_message<Function, HandlerTask, Failure>(mut self, handler: Function) -> Self
    where
        Function: Fn(Context<State>) -> HandlerTask + Send + Sync + 'static,
        HandlerTask: Future<Output = std::result::Result<(), Failure>> + Send + 'static,
        Failure: Into<HandlerError>,
    {
        let router = Arc::make_mut(&mut self.router);
        if router.message.is_some() {
            router
                .registration_errors
                .push("只能注册一个普通消息兜底处理器");
        }

        router.message = Some(Arc::new(move |context| {
            let task = handler(context);
            Box::pin(async move { task.await.map_err(Into::into) })
        }));
        self
    }

    /// 注册类型化回调处理器；未匹配、过期或损坏数据可进入 on_callback 兜底。
    ///
    /// 同一命名空间和版本不可重复注册，错误在 validate 或启动时报告。
    pub fn callback<Data: CallbackData>(
        mut self,
        handler: impl CallbackHandler<State, Data>,
    ) -> Self {
        let handler = Arc::new(handler);
        let router = Arc::make_mut(&mut self.router);
        if !router
            .callback_keys
            .insert((Data::namespace(), Data::version()))
        {
            router.registration_errors.push("同一回调命名空间和版本被重复注册，请移除重复处理器或使用 callback_data(namespace = ...) 区分协议");
        }

        router.callbacks.push(Arc::new(move |context| {
            let Some(query) = context.event().callback_query.as_ref() else {
                return Ok(None);
            };
            let Some(data) = query.data.as_deref() else {
                return Ok(None);
            };
            let Some(data) = Data::decode(data)? else {
                return Ok(None);
            };
            let callback = Callback {
                data,
                query: Arc::new(query.clone()),
                client: context.client.clone(),
            };

            Ok(Some(handler.invoke(context, callback)))
        }));
        self
    }

    /// 注册未匹配回调的兜底处理器，Callback 中保留可缺失的原始字符串。
    pub fn on_callback(mut self, handler: impl CallbackHandler<State, Option<String>>) -> Self {
        let router = Arc::make_mut(&mut self.router);
        if router.callback_fallback.is_some() {
            router
                .registration_errors
                .push("只能注册一个回调兜底处理器");
        }

        router.callback_fallback = Some(Arc::new(move |context| {
            let query = context.event().callback_query.as_ref().cloned();
            let client = context.client.clone();

            match query {
                Some(query) => {
                    let callback = Callback {
                        data: query.data.clone(),
                        query: Arc::new(query),
                        client,
                    };
                    handler.invoke(context, callback)
                }
                None => Box::pin(async { Ok(()) }),
            }
        }));
        self
    }

    /// 注册异步错误观察器；观察后失败仍返回给调用方或运行器，避免伪装成功。
    pub fn on_error<Function, HandlerTask>(mut self, handler: Function) -> Self
    where
        Function: Fn(Context<State>, HandlerFailure) -> HandlerTask + Send + Sync + 'static,
        HandlerTask: Future<Output = ()> + Send + 'static,
    {
        Arc::make_mut(&mut self.router).on_error = Some(Arc::new(move |context, failure| {
            Box::pin(handler(context, failure))
        }));
        self
    }

    /// 注册未被专用处理器消费的更新兜底，可检查未知事件、编辑消息和频道消息的原始数据。
    ///
    /// 默认不注册时忽略这些事件；已消费的命令、消息和回调不会再次进入此处理器。
    pub fn on_update<Function, HandlerTask, Failure>(mut self, handler: Function) -> Self
    where
        Function: Fn(Context<State>) -> HandlerTask + Send + Sync + 'static,
        HandlerTask: Future<Output = std::result::Result<(), Failure>> + Send + 'static,
        Failure: Into<HandlerError>,
    {
        let router = Arc::make_mut(&mut self.router);
        if router.unhandled.is_some() {
            router
                .registration_errors
                .push("只能注册一个更新兜底处理器");
        }

        router.unhandled = Some(Arc::new(move |context| {
            let task = handler(context);
            Box::pin(async move { task.await.map_err(Into::into) })
        }));
        self
    }

    /// Register a typed handler for a named Update field, such as `inline_query`.
    ///
    /// Explicit event routes run before command, message and callback routes.
    /// Use the corresponding [`crate::api`] type as Event. Duplicate field routes
    /// are rejected by validate; constructors and registration perform no I/O.
    /// Official documentation: <https://core.telegram.org/bots/api#update>.
    pub fn on_event<Event, Function, HandlerTask, Failure>(
        mut self,
        field: &'static str,
        handler: Function,
    ) -> Self
    where
        Event: DeserializeOwned + Send + 'static,
        Function: Fn(Context<State>, Event) -> HandlerTask + Send + Sync + 'static,
        HandlerTask: Future<Output = std::result::Result<(), Failure>> + Send + 'static,
        Failure: Into<HandlerError>,
    {
        let router = Arc::make_mut(&mut self.router);
        if field == "update_id" || field.is_empty() {
            router
                .registration_errors
                .push("事件处理器需要 Update 中的事件字段名，不能使用 update_id 或空名称");
        }
        if router.events.contains_key(field) {
            router
                .registration_errors
                .push("同一 Update 事件字段只能注册一个处理器");
        }
        router.events.insert(
            field,
            Arc::new(move |context| {
                let event = serde_json::to_value(context.event())
                    .map_err(|error| Error::Encode {
                        message: context
                            .client
                            .redact(format!("编码类型化事件失败：{error}")),
                    })
                    .and_then(|mut value| {
                        let event = value
                            .get_mut(field)
                            .ok_or(Error::InvalidParameter {
                                message: "当前 Update 缺少所注册的事件字段",
                            })?
                            .take();
                        serde_json::from_value(event).map_err(|error| Error::Decode {
                            message: context.client.redact(format!(
                                "解析 {field} 事件失败，请使用对应的 jingzhe::api 类型：{error}"
                            )),
                        })
                    });
                match event {
                    Ok(event) => {
                        let task = handler(context, event);
                        Box::pin(async move { task.await.map_err(Into::into) })
                    }
                    Err(error) => Box::pin(async move { Err(error.into()) }),
                }
            }),
        );
        self
    }

    /// Process a fully typed Bot API 10.5 update using the existing routing runtime.
    /// Official documentation: <https://core.telegram.org/bots/api#update>.
    ///
    /// # Errors
    /// Conversion and handler failures retain the original update ID and propagate.
    pub async fn process_api_update(
        &self,
        update: crate::api::Update,
    ) -> std::result::Result<(), HandlerFailure> {
        let update_id = update.update_id;
        let event = serde_json::to_value(update)
            .map_err(|error| Error::Encode {
                message: self.client.redact(format!("编码完整协议更新失败：{error}")),
            })
            .and_then(|value| {
                serde_json::from_value(value).map_err(|error| Error::Decode {
                    message: self
                        .client
                        .redact(format!("转换完整协议更新到处理器失败：{error}")),
                })
            });
        match event {
            Ok(update) => self.process_update(update).await,
            Err(error) => Err(HandlerFailure {
                update_id,
                source: Arc::new(error),
            }),
        }
    }

    /// 本地校验处理器注册及重复命令，不联网。
    ///
    /// # 错误
    /// 注册顺序、重复命令名或元数据不合法时返回明确错误。
    pub fn validate(&self) -> Result<()> {
        if let Some(message) = self.router.registration_errors.first() {
            return Err(Error::InvalidParameter { message });
        }

        let mut names = HashSet::new();
        for command in &self.router.commands {
            if !crate::requests::updates::valid_command_name(command.name) {
                return Err(Error::InvalidParameter {
                    message: "命令名须为 1–32 个小写字母、数字或下划线",
                });
            }
            if !names.insert(command.name) {
                return Err(Error::Operation {
                    operation: "校验命令注册",
                    message: format!("命令 {} 重复注册，请删除重复的 .command()", command.name),
                });
            }
        }
        Ok(())
    }

    /// 显式发布已注册的命令菜单，此操作会联网。
    /// 官方文档：<https://core.telegram.org/bots/api#setmycommands>。
    ///
    /// # 错误
    /// 本地校验、网络或 Telegram API 失败时返回错误。
    pub async fn publish_commands(&self) -> Result<bool> {
        self.validate()?;
        self.request(SetMyCommands::new(self.router.commands.iter().map(
            |command| BotCommand {
                command: command.name.into(),
                description: command.description.into(),
            },
        )))
        .await
    }

    /// 将现有 HTTP 服务接收到的更新交给路由器，不启动另一个服务。
    ///
    /// 定向命令首次需要用户名时，未显式设置用户名会调用 getMe 并缓存结果。
    /// 不自动去重；重复 update_id 仍会再次交给处理器，应用可自行持久化去重。
    /// 官方文档：<https://core.telegram.org/bots/api#update>、
    /// <https://core.telegram.org/bots/api#getme>。
    ///
    /// # 错误
    /// 注册校验和处理器错误将进入 on_error，并作为 HandlerFailure 返回。
    pub async fn process_update(&self, update: Update) -> std::result::Result<(), HandlerFailure> {
        let context = Context {
            client: self.client.clone(),
            state: self.state.clone(),
            update: Arc::new(update),
        };

        let result = match self.validate() {
            Ok(()) => self.dispatch(context.clone()).await,
            Err(error) => Err(error.into()),
        };

        match result {
            Ok(()) => Ok(()),
            Err(error) => Err(self.report_failure(context, error).await),
        }
    }
}

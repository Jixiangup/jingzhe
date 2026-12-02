use std::{
    collections::{BTreeMap, HashSet},
    error::Error as StandardError,
    fmt,
    future::Future,
    pin::Pin,
    sync::Arc,
};

use tracing::{debug, error, warn};

use crate::{Bot, Callback, Context, Error, GetMe, Message, Result, UpdateEvent};

/// 应用处理器返回的错误，不与 Telegram API 错误混淆。
pub type HandlerError = Box<dyn StandardError + Send + Sync>;

/// 擦除具体 Future 类型后的处理器结果。
#[doc(hidden)]
pub type HandlerFuture =
    Pin<Box<dyn Future<Output = std::result::Result<(), HandlerError>> + Send>>;

/// 命令宏生成的显式注册定义。
pub struct CommandDefinition<State> {
    pub(crate) name: &'static str,
    pub(crate) description: &'static str,
    pub(crate) handler: fn(Context<State>) -> HandlerFuture,
}

impl<State> Copy for CommandDefinition<State> {}
impl<State> Clone for CommandDefinition<State> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<State> CommandDefinition<State> {
    /// 过程宏使用的常量构造器；普通用户优先使用 `#[command]`。
    #[doc(hidden)]
    pub const fn new(
        name: &'static str,
        description: &'static str,
        handler: fn(Context<State>) -> HandlerFuture,
    ) -> Self {
        Self {
            name,
            description,
            handler,
        }
    }

    /// 返回不含斜线的命令名。
    pub fn name(&self) -> &str {
        self.name
    }

    /// 返回命令菜单说明。
    pub fn description(&self) -> &str {
        self.description
    }
}

/// `#[event]` 宏生成的显式事件注册定义。
pub struct EventDefinition<State> {
    pub(crate) event: UpdateEvent,
    pub(crate) handler: fn(Context<State>) -> HandlerFuture,
}

impl<State> Copy for EventDefinition<State> {}

impl<State> Clone for EventDefinition<State> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<State> EventDefinition<State> {
    /// 过程宏使用的常量构造器；普通用户优先使用 `#[event]`。
    #[doc(hidden)]
    pub const fn new(event: UpdateEvent, handler: fn(Context<State>) -> HandlerFuture) -> Self {
        Self { event, handler }
    }

    /// 返回该处理器订阅的更新事件。
    pub fn event(&self) -> UpdateEvent {
        self.event
    }
}

/// 回调函数适配约定；无需用户手工实现。
pub trait CallbackHandler<State, Data>: Send + Sync + 'static {
    /// 调用处理器并将业务错误转换为可传播的 HandlerError。
    fn invoke(&self, context: Context<State>, callback: Callback<Data>) -> HandlerFuture;
}

impl<State, Data, Function, HandlerTask, Failure> CallbackHandler<State, Data> for Function
where
    Function: Fn(Context<State>, Callback<Data>) -> HandlerTask + Send + Sync + 'static,
    HandlerTask: Future<Output = std::result::Result<(), Failure>> + Send + 'static,
    Failure: Into<HandlerError>,
{
    fn invoke(&self, context: Context<State>, callback: Callback<Data>) -> HandlerFuture {
        let task = self(context, callback);
        Box::pin(async move { task.await.map_err(Into::into) })
    }
}

/// 已关联更新 ID 的处理器失败，保留用户原始错误作为 source。
#[derive(Clone, Debug)]
pub struct HandlerFailure {
    pub(crate) update_id: i64,
    pub(crate) source: Arc<dyn StandardError + Send + Sync>,
}

impl HandlerFailure {
    /// 失败事件的 update_id。
    pub fn update_id(&self) -> i64 {
        self.update_id
    }

    /// 用户原始错误，可以继续检查具体错误类型。
    pub fn error(&self) -> &(dyn StandardError + Send + Sync + 'static) {
        self.source.as_ref()
    }
}

impl fmt::Display for HandlerFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "处理 update_id={} 失败：{}",
            self.update_id, self.source
        )
    }
}

impl StandardError for HandlerFailure {
    fn source(&self) -> Option<&(dyn StandardError + 'static)> {
        Some(self.source.as_ref())
    }
}

pub(crate) type MessageRoute<State> = Arc<dyn Fn(Context<State>) -> HandlerFuture + Send + Sync>;
pub(crate) type CallbackRoute<State> =
    Arc<dyn Fn(Context<State>) -> Result<Option<HandlerFuture>> + Send + Sync>;
pub(crate) type ErrorRoute<State> = Arc<
    dyn Fn(Context<State>, HandlerFailure) -> Pin<Box<dyn Future<Output = ()> + Send>>
        + Send
        + Sync,
>;

pub(crate) struct Router<State> {
    pub(crate) events: BTreeMap<&'static str, MessageRoute<State>>,
    pub(crate) commands: Vec<CommandDefinition<State>>,
    pub(crate) message: Option<MessageRoute<State>>,
    pub(crate) unhandled: Option<MessageRoute<State>>,
    pub(crate) callbacks: Vec<CallbackRoute<State>>,
    pub(crate) callback_keys: HashSet<(&'static str, u16)>,
    pub(crate) callback_fallback: Option<MessageRoute<State>>,
    pub(crate) on_error: Option<ErrorRoute<State>>,
    pub(crate) registration_errors: Vec<&'static str>,
}

impl<State> Default for Router<State> {
    fn default() -> Self {
        Self {
            events: BTreeMap::new(),
            commands: Vec::new(),
            message: None,
            unhandled: None,
            callbacks: Vec::new(),
            callback_keys: HashSet::new(),
            callback_fallback: None,
            on_error: None,
            registration_errors: Vec::new(),
        }
    }
}

impl<State> Clone for Router<State> {
    fn clone(&self) -> Self {
        Self {
            events: self.events.clone(),
            commands: self.commands.clone(),
            message: self.message.clone(),
            unhandled: self.unhandled.clone(),
            callbacks: self.callbacks.clone(),
            callback_keys: self.callback_keys.clone(),
            callback_fallback: self.callback_fallback.clone(),
            on_error: self.on_error.clone(),
            registration_errors: self.registration_errors.clone(),
        }
    }
}

impl<State: Send + Sync + 'static> Bot<State> {
    pub(crate) async fn dispatch(
        &self,
        context: Context<State>,
    ) -> std::result::Result<(), HandlerError> {
        for (field, handler) in &self.router.events {
            if context.event().event_ref(field).is_some() {
                debug!(
                    update_id = context.event().update_id,
                    event_type = field,
                    "匹配到类型化事件处理器"
                );
                return handler(context).await;
            }
        }

        if let Some(query) = &context.event().callback_query {
            debug!(update_id = context.event().update_id, "开始匹配按钮回调");

            for route in &self.router.callbacks {
                match route(context.clone()) {
                    Ok(Some(task)) => return task.await,
                    Ok(None) => {}
                    Err(error) => {
                        warn!(update_id = context.event().update_id, error = %error, "类型化回调数据无效，继续交给回调兜底处理器")
                    }
                }
            }

            if let Some(fallback) = &self.router.callback_fallback {
                return fallback(context).await;
            }

            debug!(has_data = query.data.is_some(), "没有匹配的回调处理器");
            return self.dispatch_unhandled(context).await;
        }

        // 编辑消息不会重放原命令，也不会误入普通消息兜底。
        let Some(message) = context.event().message.as_ref() else {
            return self.dispatch_unhandled(context).await;
        };

        if let Some((name, target)) = command_parts(message) {
            let addressed_to_us = match target {
                None => true,
                Some(target) => self
                    .username
                    .get_or_try_init(|| async {
                        Ok::<_, Error>(self.client.request(GetMe::new()).await?.username)
                    })
                    .await?
                    .as_deref()
                    .is_some_and(|username| username.eq_ignore_ascii_case(target)),
            };

            if addressed_to_us
                && let Some(command) = self
                    .router
                    .commands
                    .iter()
                    .find(|command| command.name == name)
            {
                debug!(
                    command = command.name,
                    update_id = context.event().update_id,
                    "命令已匹配，跳过普通消息兜底"
                );
                return (command.handler)(context).await;
            }
        }

        if let Some(handler) = &self.router.message {
            return handler(context).await;
        }

        self.dispatch_unhandled(context).await
    }

    async fn dispatch_unhandled(
        &self,
        context: Context<State>,
    ) -> std::result::Result<(), HandlerError> {
        match &self.router.unhandled {
            Some(handler) => handler(context).await,
            None => Ok(()),
        }
    }

    pub(crate) async fn report_failure(
        &self,
        context: Context<State>,
        error: HandlerError,
    ) -> HandlerFailure {
        let failure = HandlerFailure {
            update_id: context.event().update_id,
            source: Arc::from(error),
        };
        error!(update_id = failure.update_id, error = %self.client.redact(failure.to_string()), "异步处理器失败，错误将返回调用方");

        if let Some(handler) = &self.router.on_error {
            handler(context, failure.clone()).await;
        }

        failure
    }
}

fn command_parts(message: &Message) -> Option<(&str, Option<&str>)> {
    let text = message.text.as_deref()?;
    let entity = message
        .entities
        .iter()
        .find(|entity| entity.kind == "bot_command" && entity.offset == 0)?;
    let mut byte_length = 0;
    let mut utf16_length = 0;

    for character in text.chars() {
        if utf16_length >= entity.length {
            break;
        }
        utf16_length += character.len_utf16();
        byte_length += character.len_utf8();
    }

    if utf16_length != entity.length {
        return None;
    }
    if text
        .get(byte_length..)?
        .chars()
        .next()
        .is_some_and(|character| !character.is_whitespace())
    {
        return None;
    }
    let command = text.get(..byte_length)?.strip_prefix('/')?;
    let (name, target) = match command.split_once('@') {
        Some((name, target)) => (name, Some(target)),
        None => (command, None),
    };
    if !crate::requests::updates::valid_command_name(name) || target.is_some_and(str::is_empty) {
        return None;
    }

    Some((name, target))
}

use std::{future::Future, io, net::SocketAddr, sync::Arc};

use axum::{
    Router,
    body::Bytes,
    extract::{DefaultBodyLimit, Request, State},
    http::StatusCode,
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::post,
};
use subtle::ConstantTimeEq;
use tokio::sync::Semaphore;
use tracing::{info, warn};
use url::Url;

use super::{ModeLease, RunError};
use crate::{Bot, Error, SetWebhook, Update};

/// Axum Webhook 配置，构造和设置参数时不请求 Telegram。
/// 官方文档：<https://core.telegram.org/bots/api#setwebhook>。
#[derive(Clone)]
pub struct WebhookConfig {
    url: String,
    listen: String,
    secret: Option<String>,
    max_body_bytes: usize,
    concurrency: usize,
    allow_http: bool,
}

impl WebhookConfig {
    /// 指定公开 URL，默认要求 HTTPS；必须另设 secret_token。
    pub fn new(public_url: impl Into<String>) -> Self {
        Self {
            url: public_url.into(),
            listen: "127.0.0.1:3000".into(),
            secret: None,
            max_body_bytes: 1024 * 1024,
            concurrency: 1,
            allow_http: false,
        }
    }

    /// 设置本地监听地址，默认 127.0.0.1:3000。
    pub fn listen(mut self, address: impl Into<String>) -> Self {
        self.listen = address.into();
        self
    }

    /// 设置 Telegram 认证 Header 中的令牌，启动时校验字符和长度。
    /// 官方文档：<https://core.telegram.org/bots/api#setwebhook>。
    pub fn secret_token(mut self, secret: impl Into<String>) -> Self {
        self.secret = Some(secret.into());
        self
    }

    /// 允许 HTTP Webhook 地址。
    ///
    /// 仅适用于本地或兼容的自建 Bot API 服务器。Telegram 云端 API 不接受
    /// HTTP Webhook；普通部署应保持 HTTPS。
    /// 官方文档：<https://core.telegram.org/bots/api#using-a-local-bot-api-server>。
    pub fn allow_http(mut self) -> Self {
        self.allow_http = true;
        self
    }

    /// 设置请求体上限，默认 1 MiB，最大允许 16 MiB。
    pub fn max_body_bytes(mut self, limit: usize) -> Self {
        self.max_body_bytes = limit;
        self
    }

    /// 设置处理并发上限，默认 1，范围 1–1024；满载返回 503 供 Telegram 重试。
    pub fn concurrency(mut self, count: usize) -> Self {
        self.concurrency = count;
        self
    }

    fn validate(&self) -> Result<(Url, String), RunError> {
        let url = Url::parse(&self.url).map_err(|_| Error::InvalidParameter {
            message: "Webhook 公开地址不是有效 URL",
        })?;
        let allowed_scheme = url.scheme() == "https" || (self.allow_http && url.scheme() == "http");
        if !allowed_scheme
            || url.host_str().is_none()
            || !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
        {
            return Err(Error::InvalidParameter {
                message: "Webhook 公开 URL 默认必须为 HTTPS；本地 Bot API 服务器使用 HTTP 时请显式调用 allow_http()",
            }
            .into());
        }

        let secret = self.secret.clone().ok_or(Error::InvalidParameter {
            message: "Webhook 缺少 secret_token，请显式设置认证令牌",
        })?;
        if url.path().contains(['{', '}', '*', ':']) {
            return Err(Error::InvalidParameter {
                message: "Webhook 路径必须是静态路径，不能包含路由参数或通配符",
            }
            .into());
        }
        crate::requests::updates::validate_secret(&secret)?;

        if self.max_body_bytes == 0
            || self.max_body_bytes > 16 * 1024 * 1024
            || !(1..=1024).contains(&self.concurrency)
        {
            return Err(Error::InvalidParameter {
                message: "Webhook 请求体上限须为 1 字节到 16 MiB，处理并发须为 1–1024",
            }
            .into());
        }

        Ok((url, secret))
    }
}

struct WebhookState<ApplicationState> {
    bot: Bot<ApplicationState>,
    secret: String,
    permits: Arc<Semaphore>,
    _lease: ModeLease,
}

impl<ApplicationState: Send + Sync + 'static> Bot<ApplicationState> {
    /// 构造可挂载到已有 Axum 服务的路由，不创建服务，也不调用 setWebhook。
    ///
    /// 完成处理器后才返回 200；失败返回 500，超载返回 503，均可能被重复投递。
    /// Token 的模式占用持续到 Router 及其克隆全部释放。
    /// 官方文档：<https://core.telegram.org/bots/api#setwebhook>。
    ///
    /// # 错误
    /// 注册、URL、认证、大小、并发或模式冲突时返回错误。
    pub fn webhook_router(&self, config: &WebhookConfig) -> Result<Router, RunError> {
        self.validate()?;
        let (url, secret) = config.validate()?;
        let lease = ModeLease::acquire(self.client.token_key())?;
        let state = Arc::new(WebhookState {
            bot: self.clone(),
            secret,
            permits: Arc::new(Semaphore::new(config.concurrency)),
            _lease: lease,
        });

        Ok(Router::new()
            .route(url.path(), post(receive::<ApplicationState>))
            .route_layer(middleware::from_fn_with_state(
                state.clone(),
                authorize::<ApplicationState>,
            ))
            .layer(DefaultBodyLimit::max(config.max_body_bytes))
            .with_state(state))
    }

    /// 绑定 HTTP 服务并设置 Telegram Webhook，Ctrl-C 后等待在途请求完成。
    ///
    /// 不删除待处理更新，退出后不自动删除 Telegram Webhook。HTTPS 通常由反向代理提供。
    /// 官方文档：<https://core.telegram.org/bots/api#setwebhook>。
    ///
    /// # 错误
    /// 配置、监听、setWebhook、服务或退出信号失败时返回错误。
    pub async fn run_webhook(self, config: WebhookConfig) -> Result<(), RunError> {
        self.webhook_inner(config, tokio::signal::ctrl_c()).await
    }

    /// 用应用提供的退出 Future 运行 Webhook，并等待在途处理器完成。
    /// 官方文档：<https://core.telegram.org/bots/api#setwebhook>。
    ///
    /// # 错误
    /// 配置、监听、setWebhook 或服务失败时返回错误。
    pub async fn run_webhook_until(
        self,
        config: WebhookConfig,
        shutdown: impl Future<Output = ()> + Send + 'static,
    ) -> Result<(), RunError> {
        self.webhook_inner(config, async {
            shutdown.await;
            Ok(())
        })
        .await
    }

    async fn webhook_inner(
        self,
        config: WebhookConfig,
        shutdown: impl Future<Output = io::Result<()>> + Send + 'static,
    ) -> Result<(), RunError> {
        self.prepare_to_run().await?;
        let router = self.webhook_router(&config)?;
        let address = config
            .listen
            .parse::<SocketAddr>()
            .map_err(|_| Error::InvalidParameter {
                message: "Webhook listen 必须为有效的 IP:端口",
            })?;
        let listener = tokio::net::TcpListener::bind(address)
            .await
            .map_err(RunError::Server)?;
        let (_, secret) = config.validate()?;

        let mut shutdown = Box::pin(shutdown);
        let mut request = SetWebhook::new(config.url.clone())
            .secret_token(secret)
            .max_connections(config.concurrency.min(100) as u16);
        if config.allow_http {
            request = request.allow_http();
        }

        tokio::select! {
            biased;
            signal = &mut shutdown => { signal.map_err(RunError::Signal)?; return Ok(()); }
            result = self.request(request) => { result?; }
        }
        info!(listen = %address, concurrency = config.concurrency, "Webhook 已启动，成功响应表示处理器已完成");

        let signal_error = Arc::new(tokio::sync::Mutex::new(None));
        let observed_error = signal_error.clone();

        axum::serve(listener, router)
            .with_graceful_shutdown(async move {
                if let Err(error) = shutdown.await {
                    *observed_error.lock().await = Some(error);
                }
            })
            .await
            .map_err(RunError::Server)?;

        if let Some(error) = signal_error.lock().await.take() {
            return Err(RunError::Signal(error));
        }

        info!("Webhook 已停止，在途处理器已完成");
        Ok(())
    }
}

async fn authorize<ApplicationState: Send + Sync + 'static>(
    State(state): State<Arc<WebhookState<ApplicationState>>>,
    request: Request,
    next: Next,
) -> Response {
    let authenticated = request
        .headers()
        .get("x-telegram-bot-api-secret-token")
        .is_some_and(|secret| bool::from(secret.as_bytes().ct_eq(state.secret.as_bytes())));

    if !authenticated {
        return StatusCode::UNAUTHORIZED.into_response();
    }

    // 先取得处理容量，再允许下游提取 Bytes，避免超载时提前分配完整请求体。
    let Ok(_permit) = state.permits.clone().try_acquire_owned() else {
        return StatusCode::SERVICE_UNAVAILABLE.into_response();
    };

    next.run(request).await
}

async fn receive<ApplicationState: Send + Sync + 'static>(
    State(state): State<Arc<WebhookState<ApplicationState>>>,
    body: Bytes,
) -> StatusCode {
    let update: Update = match serde_json::from_slice(&body) {
        Ok(update) => update,
        Err(_) => {
            warn!("Webhook 请求体不是有效的 Telegram Update");
            return StatusCode::BAD_REQUEST;
        }
    };

    match state.bot.process_update(update).await {
        Ok(()) => StatusCode::OK,
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

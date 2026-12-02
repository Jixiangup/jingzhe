use std::{
    collections::HashSet,
    future::Future,
    io,
    sync::{Mutex, OnceLock},
    time::Duration,
};

use thiserror::Error;
use tracing::{debug, error, info, warn};

use crate::{
    Bot, CommandMenuPolicy, Error as LibraryError, GetUpdates, GetWebhookInfo, HandlerFailure,
    Request,
};

#[cfg(feature = "webhook")]
mod webhook;
#[cfg(feature = "webhook")]
pub use webhook::WebhookConfig;

/// 更新运行器错误，业务错误独立保留为 HandlerFailure。
#[derive(Debug, Error)]
pub enum RunError {
    /// API、参数或传输错误。
    #[error(transparent)]
    Library(#[from] LibraryError),
    /// 用户处理器失败，运行器停止，不确认失败事件。
    #[error(transparent)]
    Handler(#[from] HandlerFailure),
    /// 运行器配置或模式冲突。
    #[error("运行器错误：{message}")]
    Runner {
        /// 不含 Token 的原因和处理建议。
        message: String,
    },
    /// 退出信号监听失败。
    #[error("监听退出信号失败：{0}")]
    Signal(io::Error),
    /// HTTP 服务启动或运行失败。
    #[error("运行 Webhook HTTP 服务失败：{0}")]
    Server(io::Error),
}

/// 长轮询配置，默认每批最多 100 条、等待 30 秒、处理并发为 1。
#[derive(Clone, Debug)]
pub struct PollingConfig {
    timeout: u32,
    limit: u8,
    offset: Option<i64>,
    allowed_updates: Option<Vec<String>>,
}

impl Default for PollingConfig {
    fn default() -> Self {
        Self {
            timeout: 30,
            limit: 100,
            offset: None,
            allowed_updates: None,
        }
    }
}

impl PollingConfig {
    /// 创建默认长轮询配置，不联网。
    pub fn new() -> Self {
        Self::default()
    }

    /// 设置等待秒数，启动时校验 0–50 范围。
    /// 官方文档：<https://core.telegram.org/bots/api#getupdates>。
    pub fn timeout(mut self, seconds: u32) -> Self {
        self.timeout = seconds;
        self
    }

    /// 设置每批数量，启动时校验 1–100 范围。
    /// 官方文档：<https://core.telegram.org/bots/api#getupdates>。
    pub fn limit(mut self, limit: u8) -> Self {
        self.limit = limit;
        self
    }

    /// 显式恢复持久化 offset，拒绝会丢弃历史的负值。
    /// 官方文档：<https://core.telegram.org/bots/api#getupdates>。
    pub fn offset(mut self, offset: i64) -> Self {
        self.offset = Some(offset);
        self
    }

    /// 显式选择更新种类。
    /// 官方文档：<https://core.telegram.org/bots/api#getupdates>。
    pub fn allowed_updates(mut self, values: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.allowed_updates = Some(values.into_iter().map(Into::into).collect());
        self
    }
}

impl<State: Send + Sync + 'static> Bot<State> {
    /// 设置长轮询配置，不联网。
    pub fn polling_config(mut self, config: PollingConfig) -> Self {
        self.polling = config;
        self
    }

    /// 运行长轮询，Ctrl-C 后停止拉取并完成已收到的批次。
    ///
    /// 处理器按响应顺序执行，有界并发为 1；失败立即停止，不推进失败事件 offset。
    /// 成功后先在内存推进 offset，下次 getUpdates 才向 Telegram 确认。
    /// 退出、重启或失败可能重复投递，应用应按 update_id 持久化去重。
    /// 已设置 Webhook 时拒绝启动，不会自动删除 Webhook 或待处理更新。
    /// 官方文档：<https://core.telegram.org/bots/api#getupdates>。
    ///
    /// # 错误
    /// 配置、模式、API、退出信号或处理器失败时返回 RunError。
    pub async fn run_polling(self) -> Result<(), RunError> {
        self.polling_inner(tokio::signal::ctrl_c()).await
    }

    /// 使用应用提供的退出 Future 长轮询，退出时完成当前批次处理。
    /// 官方文档：<https://core.telegram.org/bots/api#getupdates>。
    ///
    /// # 错误
    /// 配置、模式、API 或处理器失败时返回 RunError。
    pub async fn run_polling_until(
        self,
        shutdown: impl Future<Output = ()>,
    ) -> Result<(), RunError> {
        self.polling_inner(async {
            shutdown.await;
            Ok(())
        })
        .await
    }

    async fn polling_inner(
        self,
        shutdown: impl Future<Output = io::Result<()>>,
    ) -> Result<(), RunError> {
        self.prepare_to_run().await?;
        let config = self.polling.clone();
        let mut offset = config.offset;
        let mut validation = GetUpdates::new()
            .timeout(config.timeout)
            .limit(config.limit);
        if let Some(offset) = offset {
            validation = validation.offset(offset);
        }
        validation.validate()?;

        let _lease = ModeLease::acquire(self.client.token_key())?;
        tokio::pin!(shutdown);

        let webhook = tokio::select! {
            biased;
            signal = &mut shutdown => { signal.map_err(RunError::Signal)?; return Ok(()); }
            result = self.request(GetWebhookInfo::new()) => result?,
        };
        if !webhook.url.is_empty() {
            return Err(RunError::Runner { message: "该 Token 已设置 Webhook，请显式调用 DeleteWebhook 并保留待处理更新后再启动长轮询".into() });
        }

        info!(
            timeout_seconds = config.timeout,
            batch_limit = config.limit,
            "长轮询已启动，按更新顺序处理，有界并发为 1"
        );

        loop {
            let mut request = GetUpdates::new()
                .timeout(config.timeout)
                .limit(config.limit);
            if let Some(offset) = offset {
                request = request.offset(offset);
            }
            if let Some(allowed) = &config.allowed_updates {
                request = request.allowed_updates(allowed.clone());
            }

            let updates = tokio::select! {
                biased;
                signal = &mut shutdown => { signal.map_err(RunError::Signal)?; info!("长轮询已停止"); return Ok(()); }
                result = self.request(request) => match result {
                    Ok(updates) => updates,
                    Err(LibraryError::Telegram(api_error)) => {
                        let Some(seconds) = api_error.parameters.as_ref().and_then(|parameters| parameters.retry_after) else { return Err(LibraryError::Telegram(api_error).into()); };
                        let delay = Duration::from_secs(seconds);
                        if std::time::Instant::now().checked_add(delay).is_none() { return Err(RunError::Runner { message: "Telegram 返回的 retry_after 超出系统时钟范围".into() }); }
                        warn!(retry_after = seconds, "长轮询受到限流，等待可被退出信号取消");
                        tokio::select! {
                            biased;
                            signal = &mut shutdown => { signal.map_err(RunError::Signal)?; return Ok(()); }
                            _ = tokio::time::sleep(delay) => continue,
                        }
                    }
                    Err(error) => return Err(error.into()),
                },
            };

            debug!(update_count = updates.len(), "收到一批更新，开始顺序处理");

            for update in updates {
                if offset.is_some_and(|offset| update.update_id < offset) {
                    continue;
                }
                let next = update
                    .update_id
                    .checked_add(1)
                    .ok_or_else(|| RunError::Runner {
                        message: "update_id 超出 offset 可表示范围".into(),
                    })?;

                self.process_update(update).await?;
                offset = Some(next);
            }
        }
    }

    pub(crate) async fn prepare_to_run(&self) -> Result<(), RunError> {
        self.validate()?;

        if self.router.commands.is_empty()
            || self.command_menu_policy == CommandMenuPolicy::Disabled
        {
            return Ok(());
        }

        match self.command_menu_policy {
            CommandMenuPolicy::Disabled => Ok(()),
            CommandMenuPolicy::BestEffort => match self.publish_commands().await {
                Ok(_) => Ok(()),
                Err(error) => {
                    warn!(
                        error = %self.client.redact(error.to_string()),
                        "命令菜单发布失败，继续启动运行器"
                    );
                    Ok(())
                }
            },
            CommandMenuPolicy::Required => {
                self.publish_commands().await?;
                Ok(())
            }
        }
    }
}

static RUNNING_TOKENS: OnceLock<Mutex<HashSet<String>>> = OnceLock::new();

pub(crate) struct ModeLease {
    token: String,
}

impl ModeLease {
    pub(crate) fn acquire(token: &str) -> Result<Self, RunError> {
        let mut tokens = RUNNING_TOKENS
            .get_or_init(|| Mutex::new(HashSet::new()))
            .lock()
            .map_err(|_| RunError::Runner {
                message: "更新模式注册表锁已中毒，无法保证 Token 运行模式互斥".into(),
            })?;

        if !tokens.insert(token.to_owned()) {
            return Err(RunError::Runner {
                message: "同一个 Token 已在当前进程接收更新，不能同时运行长轮询或 Webhook".into(),
            });
        }

        Ok(Self {
            token: token.into(),
        })
    }
}

impl Drop for ModeLease {
    fn drop(&mut self) {
        let registry = RUNNING_TOKENS.get_or_init(|| Mutex::new(HashSet::new()));
        let mut tokens = match registry.lock() {
            Ok(tokens) => tokens,
            Err(poisoned) => {
                error!("更新模式注册表锁已中毒，恢复锁以释放 Token 占用");
                poisoned.into_inner()
            }
        };

        if !tokens.remove(&self.token) {
            error!("释放更新模式占用时未找到对应注册项");
        }
    }
}

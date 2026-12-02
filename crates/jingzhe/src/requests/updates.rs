use crate::files::CollectAttachments;
use crate::{Attachment, Error, InputFile, Method, Request, Result, Update, WebhookInfo};
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// 长轮询请求，默认不确认或删除任何待处理更新。
/// 官方文档：<https://core.telegram.org/bots/api#getupdates>。
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct GetUpdates {
    #[serde(skip_serializing_if = "Option::is_none")]
    offset: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    limit: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    timeout: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    allowed_updates: Option<Vec<String>>,
}

impl GetUpdates {
    /// 创建请求；负 offset 会触发官方的丢弃历史语义，本库因此拒绝负值。
    /// 官方文档：<https://core.telegram.org/bots/api#getupdates>。
    pub fn new() -> Self {
        Self::default()
    }

    setters! { "https://core.telegram.org/bots/api#getupdates";
        offset: i64 => "设置已成功处理的更新之后的 offset。",
        limit: u8 => "设置每批数量，范围 1–100。",
        timeout: u32 => "设置长轮询等待秒数，范围 0–50。"
    }

    /// 显式选择更新类型；空列表遵循 Telegram 的默认规则。
    /// 官方文档：<https://core.telegram.org/bots/api#getupdates>。
    pub fn allowed_updates(mut self, values: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.allowed_updates = Some(values.into_iter().map(Into::into).collect());
        self
    }
}

impl Request for GetUpdates {
    type Response = Vec<Update>;
    const METHOD: Method = Method::GetUpdates;

    fn validate(&self) -> Result<()> {
        if self.offset.is_some_and(|value| value < 0)
            || self.limit.is_some_and(|value| value == 0 || value > 100)
            || self.timeout.is_some_and(|value| value > 50)
        {
            return Err(Error::InvalidParameter {
                message: "getUpdates 需要非负 offset、1–100 的 limit 和 0–50 秒的 timeout",
            });
        }
        Ok(())
    }

    fn timeout_hint(&self) -> Option<Duration> {
        self.timeout
            .filter(|value| *value > 0)
            .map(|value| Duration::from_secs(u64::from(value) + 10))
    }
}

/// 设置 Webhook；默认保留待处理更新。
/// 官方文档：<https://core.telegram.org/bots/api#setwebhook>。
#[derive(Clone, Deserialize, Serialize)]
pub struct SetWebhook {
    url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    secret_token: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    drop_pending_updates: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_connections: Option<u16>,
    #[serde(skip_serializing_if = "Option::is_none")]
    allowed_updates: Option<Vec<String>>,
    /// Webhook 使用的公钥证书文件。
    #[serde(skip_serializing_if = "Option::is_none")]
    certificate: Option<InputFile>,
    /// IP地址。
    #[serde(skip_serializing_if = "Option::is_none")]
    ip_address: Option<String>,
    #[serde(skip)]
    allow_http: bool,
}

impl std::fmt::Debug for SetWebhook {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetWebhook")
            .field("has_secret_token", &self.secret_token.is_some())
            .field("drop_pending_updates", &self.drop_pending_updates)
            .finish_non_exhaustive()
    }
}

impl SetWebhook {
    /// 指定公开 HTTPS URL；公钥证书可通过 certificate 设置。
    /// 官方文档：<https://core.telegram.org/bots/api#setwebhook>。
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            certificate: None,
            ip_address: None,
            allow_http: false,

            url: url.into(),
            secret_token: None,
            drop_pending_updates: None,
            max_connections: None,
            allowed_updates: None,
        }
    }

    string_setters! { "https://core.telegram.org/bots/api#setwebhook";
        secret_token => "设置 Telegram 投递时的认证令牌。"
    }
    setters! { "https://core.telegram.org/bots/api#setwebhook";
        drop_pending_updates: bool => "显式决定是否删除待处理更新，默认保留。",
        max_connections: u16 => "设置 Telegram 到 Webhook 的连接数。"
    }

    /// 设置接收的更新种类。
    /// 官方文档：<https://core.telegram.org/bots/api#setwebhook>。
    pub fn allowed_updates(mut self, values: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.allowed_updates = Some(values.into_iter().map(Into::into).collect());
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

    fn validate_parameters(&self) -> Result<()> {
        if !self.url.is_empty()
            && !self.url.starts_with("https://")
            && !(self.allow_http && self.url.starts_with("http://"))
        {
            return Err(Error::InvalidParameter {
                message: "Webhook 公开 URL 必须使用 HTTPS；本地 Bot API 服务器使用 HTTP 时请显式调用 allow_http()",
            });
        }
        if let Some(secret) = &self.secret_token {
            validate_secret(secret)?;
        }
        if self
            .max_connections
            .is_some_and(|value| !(1..=100).contains(&value))
        {
            return Err(Error::InvalidParameter {
                message: "Webhook max_connections 必须为 1–100",
            });
        }
        Ok(())
    }
}

impl Request for SetWebhook {
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.certificate.collect("/certificate", &mut attachments);
        attachments
    }

    type Response = bool;
    const METHOD: Method = Method::SetWebhook;
    fn validate(&self) -> Result<()> {
        self.validate_parameters()
    }
}

/// 删除 Webhook，默认保留待处理更新。
/// 官方文档：<https://core.telegram.org/bots/api#deletewebhook>。
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct DeleteWebhook {
    #[serde(skip_serializing_if = "Option::is_none")]
    drop_pending_updates: Option<bool>,
}

impl DeleteWebhook {
    /// 创建删除请求，不联网且默认不删除更新。
    /// 官方文档：<https://core.telegram.org/bots/api#deletewebhook>。
    pub fn new() -> Self {
        Self::default()
    }

    setters! { "https://core.telegram.org/bots/api#deletewebhook";
        drop_pending_updates: bool => "显式设置是否丢弃待处理更新。"
    }
}

impl Request for DeleteWebhook {
    type Response = bool;
    const METHOD: Method = Method::DeleteWebhook;
}

pub(crate) fn valid_command_name(name: &str) -> bool {
    (1..=32).contains(&name.len())
        && name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_')
}

pub(crate) fn validate_secret(secret: &str) -> Result<()> {
    if !(1..=256).contains(&secret.len())
        || !secret
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
    {
        return Err(Error::InvalidParameter {
            message: "Webhook secret_token 必须为 1–256 个字母、数字、下划线或连字符",
        });
    }
    Ok(())
}

impl SetWebhook {
    /// 设置Webhook 使用的公钥证书文件。
    /// 官方文档：<https://core.telegram.org/bots/api#setwebhook>。
    pub fn certificate(mut self, value: impl Into<InputFile>) -> Self {
        self.certificate = Some(value.into());
        self
    }

    /// 设置IP地址。
    /// 官方文档：<https://core.telegram.org/bots/api#setwebhook>。
    pub fn ip_address(mut self, value: impl Into<String>) -> Self {
        self.ip_address = Some(value.into());
        self
    }
}

/// 获取Webhook信息请求。
/// 官方文档：<https://core.telegram.org/bots/api#getwebhookinfo>。
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct GetWebhookInfo {}

impl std::fmt::Debug for GetWebhookInfo {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GetWebhookInfo")
            .finish_non_exhaustive()
    }
}

impl GetWebhookInfo {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getwebhookinfo>。
    pub fn new() -> Self {
        Self {}
    }
}

impl Request for GetWebhookInfo {
    type Response = WebhookInfo;
    const METHOD: Method = Method::GetWebhookInfo;
}

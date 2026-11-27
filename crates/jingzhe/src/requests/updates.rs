use std::time::Duration;

use serde::Serialize;

use super::{Method, Request};
use crate::{BotCommand, Error, Result, Update, WebAppInfo, WebhookInfo};

/// 长轮询请求，默认不确认或删除任何待处理更新。
/// 官方文档：<https://core.telegram.org/bots/api#getupdates>。
#[derive(Clone, Debug, Default, Serialize)]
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
#[derive(Serialize)]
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
    /// 指定公开 HTTPS URL；自签名证书上传暂未内置。
    /// 官方文档：<https://core.telegram.org/bots/api#setwebhook>。
    pub fn new(url: impl Into<String>) -> Self {
        Self {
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

    fn validate_parameters(&self) -> Result<()> {
        if !self.url.is_empty() && !self.url.starts_with("https://") {
            return Err(Error::InvalidParameter {
                message: "Webhook 公开 URL 必须使用 HTTPS；删除 Webhook 请使用 DeleteWebhook",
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
    type Response = bool;
    const METHOD: Method = Method::SetWebhook;
    fn validate(&self) -> Result<()> {
        self.validate_parameters()
    }
}

/// 删除 Webhook，默认保留待处理更新。
/// 官方文档：<https://core.telegram.org/bots/api#deletewebhook>。
#[derive(Clone, Debug, Default, Serialize)]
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

macro_rules! empty_request {
    ($name:ident, $response:ty, $link:literal) => {
        #[doc = concat!("无参数的 `", stringify!($name), "` 请求。\n\n官方文档：<", $link, ">。")]
        #[derive(Clone, Copy, Debug, Default, Serialize)]
        pub struct $name {}

        impl $name {
            #[doc = concat!("创建无参数请求，不产生网络操作。\n\n官方文档：<", $link, ">。")]
            pub const fn new() -> Self {
                Self {}
            }
        }

        impl Request for $name {
            type Response = $response;
            const METHOD: Method = Method::$name;
        }
    };
}

empty_request!(
    GetWebhookInfo,
    WebhookInfo,
    "https://core.telegram.org/bots/api#getwebhookinfo"
);
empty_request!(
    GetMyCommands,
    Vec<BotCommand>,
    "https://core.telegram.org/bots/api#getmycommands"
);
empty_request!(
    DeleteMyCommands,
    bool,
    "https://core.telegram.org/bots/api#deletemycommands"
);

/// 显式发布默认作用域的命令菜单。
/// 官方文档：<https://core.telegram.org/bots/api#setmycommands>。
#[derive(Clone, Debug, Serialize)]
pub struct SetMyCommands {
    commands: Vec<BotCommand>,
}

impl SetMyCommands {
    /// 指定命令列表，最多 100 项。
    /// 官方文档：<https://core.telegram.org/bots/api#setmycommands>。
    pub fn new(commands: impl IntoIterator<Item = BotCommand>) -> Self {
        Self {
            commands: commands.into_iter().collect(),
        }
    }
}

impl Request for SetMyCommands {
    type Response = bool;
    const METHOD: Method = Method::SetMyCommands;

    fn validate(&self) -> Result<()> {
        if self.commands.len() > 100 {
            return Err(Error::InvalidParameter {
                message: "命令菜单最多 100 项",
            });
        }
        let mut names = std::collections::HashSet::new();

        for command in &self.commands {
            if !valid_command_name(&command.command)
                || !(1..=256).contains(&command.description.chars().count())
                || !names.insert(&command.command)
            {
                return Err(Error::InvalidParameter {
                    message: "命令名须为 1–32 个小写字母、数字或下划线且不能重复，说明须为 1–256 个字符",
                });
            }
        }
        Ok(())
    }
}

/// 聊天菜单按钮。
/// 官方文档：<https://core.telegram.org/bots/api#menubutton>。
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MenuButton {
    /// 展示命令列表。
    Commands,
    /// 启动 Mini App。
    WebApp {
        /// 菜单文字。
        text: String,
        /// Mini App 地址。
        web_app: WebAppInfo,
    },
    /// 使用默认菜单。
    Default,
}

/// 设置私聊或默认菜单按钮。
/// 官方文档：<https://core.telegram.org/bots/api#setchatmenubutton>。
#[derive(Clone, Debug, Serialize)]
pub struct SetChatMenuButton {
    #[serde(skip_serializing_if = "Option::is_none")]
    chat_id: Option<i64>,
    menu_button: MenuButton,
}

impl SetChatMenuButton {
    /// 指定菜单按钮，默认修改全局默认菜单。
    /// 官方文档：<https://core.telegram.org/bots/api#setchatmenubutton>。
    pub fn new(menu_button: MenuButton) -> Self {
        Self {
            chat_id: None,
            menu_button,
        }
    }

    setters! { "https://core.telegram.org/bots/api#setchatmenubutton";
        chat_id: i64 => "指定私聊 ID。"
    }
}

impl Request for SetChatMenuButton {
    type Response = bool;
    const METHOD: Method = Method::SetChatMenuButton;

    fn validate(&self) -> Result<()> {
        if let MenuButton::WebApp { web_app, .. } = &self.menu_button
            && !web_app.url.starts_with("https://")
        {
            return Err(Error::InvalidParameter {
                message: "Mini App 菜单 URL 必须使用 HTTPS",
            });
        }
        Ok(())
    }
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

use std::time::Duration;

use serde::{Serialize, de::DeserializeOwned};

use crate::{BotFullInfo, InputFile, Result};

macro_rules! setters {
    ($link:literal; $($field:ident: $kind:ty => $description:literal),* $(,)?) => {
        $(
            #[doc = concat!($description, "\n\n官方文档：<", $link, ">。")]
            pub fn $field(mut self, value: $kind) -> Self {
                self.$field = Some(value);
                self
            }
        )*
    };
}

macro_rules! string_setters {
    ($link:literal; $($field:ident => $description:literal),* $(,)?) => {
        $(
            #[doc = concat!($description, "\n\n官方文档：<", $link, ">。")]
            pub fn $field(mut self, value: impl Into<String>) -> Self {
                self.$field = Some(value.into());
                self
            }
        )*
    };
}

mod media;
mod messages;
pub(crate) mod updates;

pub use media::*;
pub use messages::*;
pub use updates::*;

/// Telegram Bot API 方法标识，集中管理内置方法及其官方名称。
///
/// 尚未内置的方法可通过 [`Self::Custom`] 扩展，不影响请求的参数与返回类型。
/// 官方协议：<https://core.telegram.org/bots/api#available-methods>。
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum Method {
    /// 获取机器人完整信息，对应 `getMe`。
    ///
    /// 官方文档：<https://core.telegram.org/bots/api#getme>。
    GetMe,

    /// 发送文字消息。<https://core.telegram.org/bots/api#sendmessage>。
    SendMessage,
    /// 编辑文字消息。<https://core.telegram.org/bots/api#editmessagetext>。
    EditMessageText,
    /// 删除消息。<https://core.telegram.org/bots/api#deletemessage>。
    DeleteMessage,
    /// 回答按钮回调。<https://core.telegram.org/bots/api#answercallbackquery>。
    AnswerCallbackQuery,
    /// 发送图片。<https://core.telegram.org/bots/api#sendphoto>。
    SendPhoto,
    /// 发送文件。<https://core.telegram.org/bots/api#senddocument>。
    SendDocument,
    /// 发送动画。<https://core.telegram.org/bots/api#sendanimation>。
    SendAnimation,
    /// 获取文件下载信息。<https://core.telegram.org/bots/api#getfile>。
    GetFile,
    /// 获取更新。<https://core.telegram.org/bots/api#getupdates>。
    GetUpdates,
    /// 设置 Webhook。<https://core.telegram.org/bots/api#setwebhook>。
    SetWebhook,
    /// 删除 Webhook。<https://core.telegram.org/bots/api#deletewebhook>。
    DeleteWebhook,
    /// 查询 Webhook。<https://core.telegram.org/bots/api#getwebhookinfo>。
    GetWebhookInfo,
    /// 发布命令菜单。<https://core.telegram.org/bots/api#setmycommands>。
    SetMyCommands,
    /// 获取命令菜单。<https://core.telegram.org/bots/api#getmycommands>。
    GetMyCommands,
    /// 删除命令菜单。<https://core.telegram.org/bots/api#deletemycommands>。
    DeleteMyCommands,
    /// 设置聊天菜单按钮。<https://core.telegram.org/bots/api#setchatmenubutton>。
    SetChatMenuButton,
    /// 回答 Mini App 查询。<https://core.telegram.org/bots/api#answerwebappquery>。
    AnswerWebAppQuery,

    /// 自定义方法名称，用于调用库尚未内置的 API。
    ///
    /// 名称必须非空且仅包含 ASCII 字母和数字；[`crate::Bot::request`]
    /// 会在发送请求前校验，不合法时返回 [`crate::Error::InvalidParameter`]。
    /// 官方协议：<https://core.telegram.org/bots/api#available-methods>。
    Custom(&'static str),
}

impl Method {
    /// 返回用于请求路径的官方方法名称；自定义名称原样返回，不在此处校验。
    ///
    /// 官方协议：<https://core.telegram.org/bots/api#making-requests>。
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::GetMe => "getMe",
            Self::SendMessage => "sendMessage",
            Self::EditMessageText => "editMessageText",
            Self::DeleteMessage => "deleteMessage",
            Self::AnswerCallbackQuery => "answerCallbackQuery",
            Self::SendPhoto => "sendPhoto",
            Self::SendDocument => "sendDocument",
            Self::SendAnimation => "sendAnimation",
            Self::GetFile => "getFile",
            Self::GetUpdates => "getUpdates",
            Self::SetWebhook => "setWebhook",
            Self::DeleteWebhook => "deleteWebhook",
            Self::GetWebhookInfo => "getWebhookInfo",
            Self::SetMyCommands => "setMyCommands",
            Self::GetMyCommands => "getMyCommands",
            Self::DeleteMyCommands => "deleteMyCommands",
            Self::SetChatMenuButton => "setChatMenuButton",
            Self::AnswerWebAppQuery => "answerWebAppQuery",
            Self::Custom(name) => name,
        }
    }
}

/// 可由 [`crate::Bot::request`] 执行的 JSON Bot API 请求。
///
/// 构造和序列化请求不应发起网络操作。自定义请求可以实现此 trait，
/// 复用超时、响应大小限制、错误传播和日志处理；单文件上传可通过 `upload` 扩展。
/// 官方协议：<https://core.telegram.org/bots/api#making-requests>。
pub trait Request: Serialize + Send + Sync {
    /// 成功响应的 `result` 字段所对应的 Rust 类型。
    type Response: DeserializeOwned;

    /// 请求对应的方法标识；内置请求使用明确的枚举变体。
    const METHOD: Method;

    /// 请求前的本地参数校验，不允许产生网络请求。
    ///
    /// # 错误
    /// 参数不符合协议时返回包含原因的错误。
    fn validate(&self) -> Result<()> {
        Ok(())
    }

    /// 返回需要上传的单个文件；JSON 中应使用 `attach://file` 引用它。
    fn upload(&self) -> Option<&InputFile> {
        None
    }

    /// 长轮询等请求所需的最短总超时，包含等待时间及网络余量。
    fn timeout_hint(&self) -> Option<Duration> {
        None
    }
}

/// 无参数的 `getMe` 请求，用于验证 Token 并读取机器人完整信息。
///
/// Bot API 10.5 返回 [`BotFullInfo`]。构造请求不会联网。
/// 官方文档：<https://core.telegram.org/bots/api#getme>。
#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct GetMe {}

impl GetMe {
    /// 创建无参数请求；调用 [`crate::Bot::request`] 后才会联网。
    ///
    /// 官方文档：<https://core.telegram.org/bots/api#getme>。
    pub const fn new() -> Self {
        Self {}
    }
}

impl Request for GetMe {
    type Response = BotFullInfo;
    const METHOD: Method = Method::GetMe;
}

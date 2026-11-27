use serde::{Serialize, Serializer, ser::Error as SerializeError};

use crate::{IntoCallbackData, WebAppInfo};

mod reply;

pub use reply::{
    ForceReply, KeyboardButton, KeyboardButtonPollType, KeyboardButtonRequestChat,
    KeyboardButtonRequestManagedBot, KeyboardButtonRequestUsers, KeyboardButtonStyle,
    ReplyKeyboardMarkup, ReplyKeyboardRemove,
};

/// 发送消息时的键盘或回复界面，按官方对象格式直接序列化，无额外枚举标签。
///
/// `EditMessageText` 仅接受 [`InlineKeyboard`]，不接受本枚举中的其他类型。
/// 官方文档：<https://core.telegram.org/bots/api#sendmessage>。
#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum ReplyMarkup {
    /// 消息下方的内联键盘。
    InlineKeyboard(InlineKeyboard),

    /// 输入区域的自定义回复键盘。
    ReplyKeyboard(ReplyKeyboardMarkup),

    /// 移除自定义回复键盘。
    RemoveKeyboard(ReplyKeyboardRemove),

    /// 请求客户端展示回复界面。
    ForceReply(ForceReply),
}

impl From<InlineKeyboard> for ReplyMarkup {
    fn from(value: InlineKeyboard) -> Self {
        Self::InlineKeyboard(value)
    }
}

impl From<ReplyKeyboardMarkup> for ReplyMarkup {
    fn from(value: ReplyKeyboardMarkup) -> Self {
        Self::ReplyKeyboard(value)
    }
}

impl From<ReplyKeyboardRemove> for ReplyMarkup {
    fn from(value: ReplyKeyboardRemove) -> Self {
        Self::RemoveKeyboard(value)
    }
}

impl From<ForceReply> for ReplyMarkup {
    fn from(value: ForceReply) -> Self {
        Self::ForceReply(value)
    }
}

/// 内联按钮，支持回调、链接与 Mini App。
/// 官方文档：<https://core.telegram.org/bots/api#inlinekeyboardbutton>。
#[derive(Debug)]
pub struct InlineButton {
    text: String,
    action: ButtonAction,
}

#[derive(Debug)]
enum ButtonAction {
    Callback(Result<String, String>),
    Url(String),
    WebApp(WebAppInfo),
}

impl InlineButton {
    /// 创建原始字符串或类型化回调按钮；编码错误在请求序列化时返回。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinekeyboardbutton>。
    pub fn callback(text: impl Into<String>, data: impl IntoCallbackData) -> Self {
        Self {
            text: text.into(),
            action: ButtonAction::Callback(
                data.into_callback_data().map_err(|error| error.to_string()),
            ),
        }
    }

    /// 创建链接按钮。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinekeyboardbutton>。
    pub fn url(text: impl Into<String>, url: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            action: ButtonAction::Url(url.into()),
        }
    }

    /// 创建 Mini App 按钮；仅适用于与机器人的私聊等官方允许的场景。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinekeyboardbutton>。
    pub fn web_app(text: impl Into<String>, url: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            action: ButtonAction::WebApp(WebAppInfo { url: url.into() }),
        }
    }
}

impl Serialize for InlineButton {
    fn serialize<SerializerType: Serializer>(
        &self,
        serializer: SerializerType,
    ) -> Result<SerializerType::Ok, SerializerType::Error> {
        if self.text.is_empty() {
            return Err(SerializerType::Error::custom("内联按钮文字不能为空"));
        }

        let mut value = serde_json::json!({ "text": self.text });
        let object = value
            .as_object_mut()
            .ok_or_else(|| SerializerType::Error::custom("无法编码内联按钮"))?;

        match &self.action {
            ButtonAction::Callback(data) => {
                object.insert(
                    "callback_data".into(),
                    data.as_ref()
                        .map_err(SerializerType::Error::custom)?
                        .clone()
                        .into(),
                );
            }
            ButtonAction::Url(url) => {
                object.insert("url".into(), url.clone().into());
            }
            ButtonAction::WebApp(app) => {
                if !app.url.starts_with("https://") {
                    return Err(SerializerType::Error::custom("Mini App URL 必须使用 HTTPS"));
                }
                object.insert("web_app".into(), serde_json::json!(app));
            }
        }

        value.serialize(serializer)
    }
}

/// 按行构建的内联键盘。
/// 官方文档：<https://core.telegram.org/bots/api#inlinekeyboardmarkup>。
#[derive(Debug, Default, Serialize)]
pub struct InlineKeyboard {
    inline_keyboard: Vec<Vec<InlineButton>>,
}

impl InlineKeyboard {
    /// 创建空键盘。
    pub fn new() -> Self {
        Self::default()
    }

    /// 追加一行按钮，不产生网络请求。
    pub fn row(mut self, buttons: impl IntoIterator<Item = InlineButton>) -> Self {
        self.inline_keyboard.push(buttons.into_iter().collect());
        self
    }
}

/// 转义作为 HTML 纯文本插入的内容。
/// 官方文档：<https://core.telegram.org/bots/api#html-style>。
pub fn escape_html(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// 转义 MarkdownV2 普通文本；不适用于代码块内部或链接目标。
/// 官方文档：<https://core.telegram.org/bots/api#markdownv2-style>。
pub fn escape_markdown_v2(text: &str) -> String {
    let mut escaped = String::with_capacity(text.len());

    for character in text.chars() {
        if "\\_*[]()~`>#+-=|{}.!".contains(character) {
            escaped.push('\\');
        }
        escaped.push(character);
    }

    escaped
}

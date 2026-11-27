use serde::{
    Deserialize, Deserializer, Serialize, Serializer,
    de::{DeserializeOwned, Error as DeserializeError},
    ser::Error as SerializeError,
};
use serde_json::{Map, Value};

use crate::{
    CopyTextButton, DisabledButton, IntoCallbackData, LoginUrl, SwitchInlineQueryChosenChat,
    WebAppInfo,
};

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
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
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
#[derive(Clone, Debug, PartialEq)]
pub struct InlineButton {
    text: String,
    action: ButtonAction,
    icon_custom_emoji_id: Option<String>,
    style: Option<KeyboardButtonStyle>,
}

#[derive(Clone, Debug, PartialEq)]
enum ButtonAction {
    Callback(Result<String, String>),
    Url(String),
    WebApp(WebAppInfo),
    Login(LoginUrl),
    SwitchInlineQuery(String),
    SwitchInlineQueryCurrentChat(String),
    SwitchInlineQueryChosenChat(SwitchInlineQueryChosenChat),
    CopyText(CopyTextButton),
    Game,
    Pay,
    Disabled(DisabledButton),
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
            icon_custom_emoji_id: None,
            style: None,
        }
    }

    /// 创建链接按钮。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinekeyboardbutton>。
    pub fn url(text: impl Into<String>, url: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            action: ButtonAction::Url(url.into()),
            icon_custom_emoji_id: None,
            style: None,
        }
    }

    /// 创建 Mini App 按钮；仅适用于与机器人的私聊等官方允许的场景。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinekeyboardbutton>。
    pub fn web_app(text: impl Into<String>, url: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            action: ButtonAction::WebApp(WebAppInfo { url: url.into() }),
            icon_custom_emoji_id: None,
            style: None,
        }
    }

    fn with_action(text: impl Into<String>, action: ButtonAction) -> Self {
        Self {
            text: text.into(),
            action,
            icon_custom_emoji_id: None,
            style: None,
        }
    }

    /// 创建 Telegram 登录按钮。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinekeyboardbutton>。
    pub fn login_url(text: impl Into<String>, login: LoginUrl) -> Self {
        Self::with_action(text, ButtonAction::Login(login))
    }

    /// 在用户选择的聊天中打开内联查询。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinekeyboardbutton>。
    pub fn switch_inline_query(text: impl Into<String>, query: impl Into<String>) -> Self {
        Self::with_action(text, ButtonAction::SwitchInlineQuery(query.into()))
    }

    /// 在当前聊天中打开内联查询。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinekeyboardbutton>。
    pub fn switch_inline_query_current_chat(
        text: impl Into<String>,
        query: impl Into<String>,
    ) -> Self {
        Self::with_action(
            text,
            ButtonAction::SwitchInlineQueryCurrentChat(query.into()),
        )
    }

    /// 限制可用于内联查询的目标聊天类型。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinekeyboardbutton>。
    pub fn switch_inline_query_chosen_chat(
        text: impl Into<String>,
        query: SwitchInlineQueryChosenChat,
    ) -> Self {
        Self::with_action(text, ButtonAction::SwitchInlineQueryChosenChat(query))
    }

    /// 将指定文本复制到剪贴板。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinekeyboardbutton>。
    pub fn copy_text(text: impl Into<String>, content: CopyTextButton) -> Self {
        Self::with_action(text, ButtonAction::CopyText(content))
    }

    /// 创建游戏按钮；位置及游戏资格由 Telegram 校验。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinekeyboardbutton>。
    pub fn game(text: impl Into<String>) -> Self {
        Self::with_action(text, ButtonAction::Game)
    }

    /// 创建支付按钮；只用于发票消息。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinekeyboardbutton>。
    pub fn pay(text: impl Into<String>) -> Self {
        Self::with_action(text, ButtonAction::Pay)
    }

    /// 创建不可点击的按钮。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinekeyboardbutton>。
    pub fn disabled(text: impl Into<String>, disabled: DisabledButton) -> Self {
        Self::with_action(text, ButtonAction::Disabled(disabled))
    }

    /// 设置自定义表情图标。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinekeyboardbutton>。
    pub fn icon_custom_emoji_id(mut self, value: impl Into<String>) -> Self {
        self.icon_custom_emoji_id = Some(value.into());
        self
    }

    /// 设置按钮颜色。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinekeyboardbutton>。
    pub fn style(mut self, style: KeyboardButtonStyle) -> Self {
        self.style = Some(style);
        self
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
            ButtonAction::Login(value) => {
                object.insert("login_url".into(), serde_json::json!(value));
            }
            ButtonAction::SwitchInlineQuery(value) => {
                object.insert("switch_inline_query".into(), value.clone().into());
            }
            ButtonAction::SwitchInlineQueryCurrentChat(value) => {
                object.insert(
                    "switch_inline_query_current_chat".into(),
                    value.clone().into(),
                );
            }
            ButtonAction::SwitchInlineQueryChosenChat(value) => {
                object.insert(
                    "switch_inline_query_chosen_chat".into(),
                    serde_json::json!(value),
                );
            }
            ButtonAction::CopyText(value) => {
                object.insert("copy_text".into(), serde_json::json!(value));
            }
            ButtonAction::Game => {
                object.insert("callback_game".into(), serde_json::json!({}));
            }
            ButtonAction::Pay => {
                object.insert("pay".into(), true.into());
            }
            ButtonAction::Disabled(value) => {
                object.insert("disabled".into(), serde_json::json!(value));
            }
        }

        if let Some(icon) = &self.icon_custom_emoji_id {
            object.insert("icon_custom_emoji_id".into(), icon.clone().into());
        }
        if let Some(style) = self.style {
            object.insert("style".into(), serde_json::json!(style));
        }

        value.serialize(serializer)
    }
}

/// 按行构建的内联键盘。
/// 官方文档：<https://core.telegram.org/bots/api#inlinekeyboardmarkup>。
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct InlineKeyboard {
    inline_keyboard: Vec<Vec<InlineButton>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    force_reply: Option<bool>,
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

    /// 在展示内联键盘时同时要求回复此消息。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinekeyboardmarkup>。
    pub fn force_reply(mut self, value: bool) -> Self {
        self.force_reply = Some(value);
        self
    }
}

pub(super) fn take_field<ValueType: DeserializeOwned, ErrorType: DeserializeError>(
    object: &mut Map<String, Value>,
    name: &str,
) -> Result<Option<ValueType>, ErrorType> {
    object
        .remove(name)
        .filter(|value| !value.is_null())
        .map(serde_json::from_value)
        .transpose()
        .map_err(ErrorType::custom)
}

impl<'de> Deserialize<'de> for InlineButton {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut object = Map::<String, Value>::deserialize(deserializer)?;
        let text = take_field::<String, D::Error>(&mut object, "text")?
            .ok_or_else(|| D::Error::custom("内联按钮缺少文字"))?;
        let mut actions = Vec::new();
        if let Some(value) = take_field(&mut object, "callback_data")? {
            actions.push(ButtonAction::Callback(Ok(value)));
        }
        if let Some(value) = take_field(&mut object, "url")? {
            actions.push(ButtonAction::Url(value));
        }
        if let Some(value) = take_field(&mut object, "web_app")? {
            actions.push(ButtonAction::WebApp(value));
        }
        if let Some(value) = take_field(&mut object, "login_url")? {
            actions.push(ButtonAction::Login(value));
        }
        if let Some(value) = take_field(&mut object, "switch_inline_query")? {
            actions.push(ButtonAction::SwitchInlineQuery(value));
        }
        if let Some(value) = take_field(&mut object, "switch_inline_query_current_chat")? {
            actions.push(ButtonAction::SwitchInlineQueryCurrentChat(value));
        }
        if let Some(value) = take_field(&mut object, "switch_inline_query_chosen_chat")? {
            actions.push(ButtonAction::SwitchInlineQueryChosenChat(value));
        }
        if let Some(value) = take_field(&mut object, "copy_text")? {
            actions.push(ButtonAction::CopyText(value));
        }
        if take_field::<crate::CallbackGame, D::Error>(&mut object, "callback_game")?.is_some() {
            actions.push(ButtonAction::Game);
        }
        if take_field::<bool, D::Error>(&mut object, "pay")? == Some(true) {
            actions.push(ButtonAction::Pay);
        }
        if let Some(value) = take_field(&mut object, "disabled")? {
            actions.push(ButtonAction::Disabled(value));
        }
        if actions.len() != 1 {
            return Err(D::Error::custom("内联按钮必须且只能有一个操作"));
        }
        let action = actions
            .pop()
            .ok_or_else(|| D::Error::custom("内联按钮缺少操作"))?;
        Ok(Self {
            text,
            action,
            icon_custom_emoji_id: take_field(&mut object, "icon_custom_emoji_id")?,
            style: take_field(&mut object, "style")?,
        })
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

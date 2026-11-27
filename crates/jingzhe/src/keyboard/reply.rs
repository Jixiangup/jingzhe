use std::collections::HashSet;

use super::take_field;
use serde::{
    Deserialize, Deserializer, Serialize, Serializer, de::Error as DeserializeError,
    ser::Error as SerializeError,
};
use serde_json::Value;

use crate::{ChatAdministratorRights, WebAppInfo};

macro_rules! options {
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

/// 输入区域的自定义键盘，普通文本按钮会发送消息，不产生按钮回调。
///
/// 不支持频道或以商业账户名义发送的消息。空键盘、空行和无效按钮
/// 在显式请求的编码阶段报错；移除键盘应使用 [`ReplyKeyboardRemove`]。
/// 官方文档：<https://core.telegram.org/bots/api#replykeyboardmarkup>。
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct ReplyKeyboardMarkup {
    #[serde(serialize_with = "serialize_keyboard")]
    keyboard: Vec<Vec<KeyboardButton>>,

    #[serde(skip_serializing_if = "Option::is_none")]
    is_persistent: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    resize_keyboard: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    one_time_keyboard: Option<bool>,

    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "serialize_placeholder"
    )]
    input_field_placeholder: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    selective: Option<bool>,

    #[serde(skip_serializing_if = "Option::is_none")]
    force_reply: Option<bool>,
}

impl ReplyKeyboardMarkup {
    /// 创建待添加按钮行的键盘，构造时不联网。
    /// 官方文档：<https://core.telegram.org/bots/api#replykeyboardmarkup>。
    pub fn new() -> Self {
        Self::default()
    }

    /// 添加一行文字或类型化按钮；字符串自动转换为普通文字按钮。
    /// 官方文档：<https://core.telegram.org/bots/api#replykeyboardmarkup>。
    pub fn row(mut self, buttons: impl IntoIterator<Item = impl Into<KeyboardButton>>) -> Self {
        self.keyboard
            .push(buttons.into_iter().map(Into::into).collect());
        self
    }

    options! { "https://core.telegram.org/bots/api#replykeyboardmarkup";
        is_persistent: bool => "请求客户端持续展示键盘。",
        resize_keyboard: bool => "请求客户端按按钮行数调整键盘高度。",
        one_time_keyboard: bool => "使用后隐藏键盘，但用户仍可再次打开；不等于移除键盘。",
        selective: bool => "只向消息中提及的用户或同聊天话题内被回复消息的发送者展示。",
        force_reply: bool => "同时展示回复界面，要求客户端引用此消息。"
    }

    /// 设置输入框占位文字，显式请求时校验 1–64 个 Unicode 字符。
    /// 官方文档：<https://core.telegram.org/bots/api#replykeyboardmarkup>。
    pub fn input_field_placeholder(mut self, text: impl Into<String>) -> Self {
        self.input_field_placeholder = Some(text.into());
        self
    }
}

/// 回复键盘按钮，操作类型互斥，构造时不会联网。
///
/// 普通按钮发送文字消息；联系方式、位置、投票、Mini App、用户和聊天选择
/// 等特殊按钮仅在私聊中可用，客户端与服务端决定是否允许。
/// 官方文档：<https://core.telegram.org/bots/api#keyboardbutton>。
#[derive(Clone, Debug, PartialEq)]
pub struct KeyboardButton {
    text: String,
    action: KeyboardAction,
    icon_custom_emoji_id: Option<String>,
    style: Option<KeyboardButtonStyle>,
}

#[derive(Clone, Debug, PartialEq)]
enum KeyboardAction {
    Text,
    Contact,
    Location,
    Poll(KeyboardButtonPollType),
    WebApp(WebAppInfo),
    Users(KeyboardButtonRequestUsers),
    Chat(KeyboardButtonRequestChat),
    ManagedBot(KeyboardButtonRequestManagedBot),
}

impl KeyboardButton {
    /// 创建普通文字按钮，点击后将按钮文字发送为消息。
    /// 官方文档：<https://core.telegram.org/bots/api#keyboardbutton>。
    pub fn new(text: impl Into<String>) -> Self {
        Self::with_action(text, KeyboardAction::Text)
    }

    /// 请求分享用户自己的联系方式，仅私聊可用。
    /// 官方文档：<https://core.telegram.org/bots/api#keyboardbutton>。
    pub fn request_contact(text: impl Into<String>) -> Self {
        Self::with_action(text, KeyboardAction::Contact)
    }

    /// 请求分享当前位置，仅私聊可用。
    /// 官方文档：<https://core.telegram.org/bots/api#keyboardbutton>。
    pub fn request_location(text: impl Into<String>) -> Self {
        Self::with_action(text, KeyboardAction::Location)
    }

    /// 请求用户创建指定类型的投票，仅私聊可用。
    /// 官方文档：<https://core.telegram.org/bots/api#keyboardbutton>。
    pub fn request_poll(text: impl Into<String>, poll: KeyboardButtonPollType) -> Self {
        Self::with_action(text, KeyboardAction::Poll(poll))
    }

    /// 创建 Mini App 按钮，仅私聊可用；URL 在编码时检查 HTTPS。
    /// 官方文档：<https://core.telegram.org/bots/api#keyboardbutton>。
    pub fn web_app(text: impl Into<String>, url: impl Into<String>) -> Self {
        Self::with_action(text, KeyboardAction::WebApp(WebAppInfo { url: url.into() }))
    }

    /// 请求分享用户信息，仅私聊可用；选择结果仍需业务方验证。
    /// 官方文档：<https://core.telegram.org/bots/api#keyboardbutton>。
    pub fn request_users(text: impl Into<String>, request: KeyboardButtonRequestUsers) -> Self {
        Self::with_action(text, KeyboardAction::Users(request))
    }

    /// 请求分享聊天信息，仅私聊可用。
    /// 官方文档：<https://core.telegram.org/bots/api#keyboardbutton>。
    pub fn request_chat(text: impl Into<String>, request: KeyboardButtonRequestChat) -> Self {
        Self::with_action(text, KeyboardAction::Chat(request))
    }

    /// 请求创建受当前机器人管理的机器人，需要事先开启机器人管理能力。
    /// 官方文档：<https://core.telegram.org/bots/api#keyboardbutton>。
    pub fn request_managed_bot(
        text: impl Into<String>,
        request: KeyboardButtonRequestManagedBot,
    ) -> Self {
        Self::with_action(text, KeyboardAction::ManagedBot(request))
    }

    /// 设置自定义 emoji 图标；使用权限仍由 Telegram 校验。
    /// 官方文档：<https://core.telegram.org/bots/api#keyboardbutton>。
    pub fn icon_custom_emoji_id(mut self, identifier: impl Into<String>) -> Self {
        self.icon_custom_emoji_id = Some(identifier.into());
        self
    }

    /// 设置官方按钮样式。
    /// 官方文档：<https://core.telegram.org/bots/api#keyboardbutton>。
    pub fn style(mut self, style: KeyboardButtonStyle) -> Self {
        self.style = Some(style);
        self
    }

    fn with_action(text: impl Into<String>, action: KeyboardAction) -> Self {
        Self {
            text: text.into(),
            action,
            icon_custom_emoji_id: None,
            style: None,
        }
    }

    fn request_id(&self) -> Option<i32> {
        match &self.action {
            KeyboardAction::Users(request) => Some(request.request_id),
            KeyboardAction::Chat(request) => Some(request.request_id),
            KeyboardAction::ManagedBot(request) => Some(request.request_id),
            _ => None,
        }
    }
}

impl From<&str> for KeyboardButton {
    fn from(text: &str) -> Self {
        Self::new(text)
    }
}

impl From<String> for KeyboardButton {
    fn from(text: String) -> Self {
        Self::new(text)
    }
}

impl Serialize for KeyboardButton {
    fn serialize<SerializerType: Serializer>(
        &self,
        serializer: SerializerType,
    ) -> Result<SerializerType::Ok, SerializerType::Error> {
        if self.text.is_empty() {
            return Err(SerializerType::Error::custom("回复键盘按钮文字不能为空"));
        }

        let mut fields = serde_json::Map::new();
        fields.insert("text".into(), self.text.clone().into());

        if let Some(identifier) = &self.icon_custom_emoji_id {
            fields.insert("icon_custom_emoji_id".into(), identifier.clone().into());
        }
        if let Some(style) = &self.style {
            fields.insert(
                "style".into(),
                serde_json::to_value(style).map_err(SerializerType::Error::custom)?,
            );
        }

        let action = match &self.action {
            KeyboardAction::Text => None,
            KeyboardAction::Contact => Some(("request_contact", Value::Bool(true))),
            KeyboardAction::Location => Some(("request_location", Value::Bool(true))),
            KeyboardAction::Poll(poll) => Some((
                "request_poll",
                serde_json::to_value(poll).map_err(SerializerType::Error::custom)?,
            )),
            KeyboardAction::WebApp(app) => {
                let url = reqwest::Url::parse(&app.url).map_err(|_| {
                    SerializerType::Error::custom("Mini App URL 不是有效地址，请使用完整 HTTPS URL")
                })?;
                if url.scheme() != "https" || url.host_str().is_none() {
                    return Err(SerializerType::Error::custom("Mini App URL 必须使用 HTTPS"));
                }
                Some((
                    "web_app",
                    serde_json::to_value(app).map_err(SerializerType::Error::custom)?,
                ))
            }
            KeyboardAction::Users(request) => {
                if request
                    .max_quantity
                    .is_some_and(|quantity| !(1..=10).contains(&quantity))
                {
                    return Err(SerializerType::Error::custom(
                        "请求分享用户的 max_quantity 必须为 1–10",
                    ));
                }
                Some((
                    "request_users",
                    serde_json::to_value(request).map_err(SerializerType::Error::custom)?,
                ))
            }
            KeyboardAction::Chat(request) => Some((
                "request_chat",
                serde_json::to_value(request).map_err(SerializerType::Error::custom)?,
            )),
            KeyboardAction::ManagedBot(request) => Some((
                "request_managed_bot",
                serde_json::to_value(request).map_err(SerializerType::Error::custom)?,
            )),
        };

        if let Some((name, value)) = action {
            fields.insert(name.into(), value);
        }

        fields.serialize(serializer)
    }
}

/// 回复键盘的官方按钮样式。
/// 官方文档：<https://core.telegram.org/bots/api#keyboardbutton>。
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum KeyboardButtonStyle {
    /// 红色。
    Danger,
    /// 绿色。
    Success,
    /// 蓝色。
    Primary,
}

/// 限制用户通过回复键盘创建的投票类型。
/// 官方文档：<https://core.telegram.org/bots/api#keyboardbuttonpolltype>。
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Serialize)]
pub struct KeyboardButtonPollType {
    #[serde(rename = "type", skip_serializing_if = "Option::is_none")]
    kind: Option<String>,
}

impl KeyboardButtonPollType {
    /// 允许任意投票类型，不发送 type 字段。
    /// 官方文档：<https://core.telegram.org/bots/api#keyboardbuttonpolltype>。
    pub fn any() -> Self {
        Self::default()
    }

    /// 只允许普通投票。
    /// 官方文档：<https://core.telegram.org/bots/api#keyboardbuttonpolltype>。
    pub fn regular() -> Self {
        Self {
            kind: Some("regular".into()),
        }
    }

    /// 只允许测验投票。
    /// 官方文档：<https://core.telegram.org/bots/api#keyboardbuttonpolltype>。
    pub fn quiz() -> Self {
        Self {
            kind: Some("quiz".into()),
        }
    }
}

/// 请求分享用户的筛选与返回字段。
/// 官方文档：<https://core.telegram.org/bots/api#keyboardbuttonrequestusers>。
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct KeyboardButtonRequestUsers {
    request_id: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    user_is_bot: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    user_is_premium: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    max_quantity: Option<u8>,
    #[serde(skip_serializing_if = "Option::is_none")]
    request_name: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    request_username: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    request_photo: Option<bool>,
}

impl KeyboardButtonRequestUsers {
    /// 指定消息内唯一的请求标识，结果在 users_shared 服务消息中返回。
    /// 官方文档：<https://core.telegram.org/bots/api#keyboardbuttonrequestusers>。
    pub fn new(request_id: i32) -> Self {
        Self {
            request_id,
            user_is_bot: None,
            user_is_premium: None,
            max_quantity: None,
            request_name: None,
            request_username: None,
            request_photo: None,
        }
    }

    options! { "https://core.telegram.org/bots/api#keyboardbuttonrequestusers";
        user_is_bot: bool => "筛选机器人或普通用户；不设置则不限制。",
        user_is_premium: bool => "筛选 Premium 状态；不设置则不限制。",
        max_quantity: u8 => "最多选择 1–10 名用户。",
        request_name: bool => "是否请求返回姓名。",
        request_username: bool => "是否请求返回用户名。",
        request_photo: bool => "是否请求返回头像。"
    }
}

/// 请求分享聊天的条件；管理员权限使用统一的 ChatAdministratorRights 模型。
/// 官方文档：<https://core.telegram.org/bots/api#keyboardbuttonrequestchat>。
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct KeyboardButtonRequestChat {
    request_id: i32,
    chat_is_channel: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    chat_is_forum: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    chat_has_username: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    chat_is_created: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    user_administrator_rights: Option<ChatAdministratorRights>,
    #[serde(skip_serializing_if = "Option::is_none")]
    bot_administrator_rights: Option<ChatAdministratorRights>,
    #[serde(skip_serializing_if = "Option::is_none")]
    bot_is_member: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    request_title: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    request_username: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    request_photo: Option<bool>,
}

impl KeyboardButtonRequestChat {
    /// 指定消息内唯一的请求 ID，以及选择频道还是群组；结果为 chat_shared 服务消息。
    /// 官方文档：<https://core.telegram.org/bots/api#keyboardbuttonrequestchat>。
    pub fn new(request_id: i32, chat_is_channel: bool) -> Self {
        Self {
            request_id,
            chat_is_channel,
            chat_is_forum: None,
            chat_has_username: None,
            chat_is_created: None,
            user_administrator_rights: None,
            bot_administrator_rights: None,
            bot_is_member: None,
            request_title: None,
            request_username: None,
            request_photo: None,
        }
    }

    options! { "https://core.telegram.org/bots/api#keyboardbuttonrequestchat";
        chat_is_forum: bool => "是否要求论坛群组。",
        chat_has_username: bool => "是否要求公开用户名。",
        chat_is_created: bool => "是否要求用户拥有该聊天。",
        user_administrator_rights: ChatAdministratorRights => "设置管理员权限，须包含机器人要求权限的超集；权限关系由 Telegram 校验。",
        bot_administrator_rights: ChatAdministratorRights => "设置管理员权限，须为用户权限要求的子集；权限关系由 Telegram 校验。",
        bot_is_member: bool => "是否要求机器人已是成员。",
        request_title: bool => "是否请求返回聊天标题。",
        request_username: bool => "是否请求返回聊天用户名。",
        request_photo: bool => "是否请求返回聊天头像。"
    }
}

/// 请求创建受当前机器人管理的机器人。
/// 官方文档：<https://core.telegram.org/bots/api#keyboardbuttonrequestmanagedbot>。
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct KeyboardButtonRequestManagedBot {
    request_id: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    suggested_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    suggested_username: Option<String>,
}

impl KeyboardButtonRequestManagedBot {
    /// 指定消息内唯一的请求 ID；需要预先启用管理其他机器人的能力。
    /// 官方文档：<https://core.telegram.org/bots/api#keyboardbuttonrequestmanagedbot>。
    pub fn new(request_id: i32) -> Self {
        Self {
            request_id,
            suggested_name: None,
            suggested_username: None,
        }
    }

    /// 设置建议机器人名称。
    /// 官方文档：<https://core.telegram.org/bots/api#keyboardbuttonrequestmanagedbot>。
    pub fn suggested_name(mut self, name: impl Into<String>) -> Self {
        self.suggested_name = Some(name.into());
        self
    }

    /// 设置建议用户名；后缀、Premium 资格等规则由 Telegram 校验。
    /// 官方文档：<https://core.telegram.org/bots/api#keyboardbuttonrequestmanagedbot>。
    pub fn suggested_username(mut self, username: impl Into<String>) -> Self {
        self.suggested_username = Some(username.into());
        self
    }
}

/// 移除自定义回复键盘；不同于 one_time_keyboard 的临时隐藏。
/// 官方文档：<https://core.telegram.org/bots/api#replykeyboardremove>。
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct ReplyKeyboardRemove {
    #[serde(deserialize_with = "deserialize_true")]
    remove_keyboard: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    selective: Option<bool>,
}

impl Default for ReplyKeyboardRemove {
    fn default() -> Self {
        Self::new()
    }
}

impl ReplyKeyboardRemove {
    /// 创建移除请求，remove_keyboard 恒为 true。
    /// 官方文档：<https://core.telegram.org/bots/api#replykeyboardremove>。
    pub fn new() -> Self {
        Self {
            remove_keyboard: true,
            selective: None,
        }
    }

    options! { "https://core.telegram.org/bots/api#replykeyboardremove";
        selective: bool => "仅移除被提及用户或同聊天话题内被回复消息发送者的键盘。"
    }
}

/// 请求客户端打开回复界面，不保存跨消息会话状态。
/// 官方文档：<https://core.telegram.org/bots/api#forcereply>。
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct ForceReply {
    #[serde(deserialize_with = "deserialize_true")]
    force_reply: bool,
    #[serde(
        skip_serializing_if = "Option::is_none",
        serialize_with = "serialize_placeholder"
    )]
    input_field_placeholder: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    selective: Option<bool>,
}

impl Default for ForceReply {
    fn default() -> Self {
        Self::new()
    }
}

impl ForceReply {
    /// 创建回复提示，force_reply 恒为 true。
    /// 官方文档：<https://core.telegram.org/bots/api#forcereply>。
    pub fn new() -> Self {
        Self {
            force_reply: true,
            input_field_placeholder: None,
            selective: None,
        }
    }

    /// 设置 1–64 个 Unicode 字符的输入框占位文字，编码时校验。
    /// 官方文档：<https://core.telegram.org/bots/api#forcereply>。
    pub fn input_field_placeholder(mut self, text: impl Into<String>) -> Self {
        self.input_field_placeholder = Some(text.into());
        self
    }

    options! { "https://core.telegram.org/bots/api#forcereply";
        selective: bool => "只向被提及用户或同聊天话题内被回复消息的发送者展示回复界面。"
    }
}

fn serialize_placeholder<SerializerType: Serializer>(
    text: &Option<String>,
    serializer: SerializerType,
) -> Result<SerializerType::Ok, SerializerType::Error> {
    if text
        .as_ref()
        .is_some_and(|text| !(1..=64).contains(&text.chars().count()))
    {
        return Err(SerializerType::Error::custom(
            "输入框占位文字必须为 1–64 个字符",
        ));
    }

    text.serialize(serializer)
}

fn deserialize_true<'de, D: Deserializer<'de>>(deserializer: D) -> Result<bool, D::Error> {
    if bool::deserialize(deserializer)? {
        Ok(true)
    } else {
        Err(D::Error::custom("该协议标志必须为 true"))
    }
}

impl<'de> Deserialize<'de> for KeyboardButton {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let mut object = serde_json::Map::<String, Value>::deserialize(deserializer)?;
        let text = take_field::<String, D::Error>(&mut object, "text")?
            .ok_or_else(|| D::Error::custom("回复键盘按钮缺少文字"))?;
        let mut actions = Vec::new();

        if take_field::<bool, D::Error>(&mut object, "request_contact")? == Some(true) {
            actions.push(KeyboardAction::Contact);
        }
        if take_field::<bool, D::Error>(&mut object, "request_location")? == Some(true) {
            actions.push(KeyboardAction::Location);
        }
        if let Some(value) = take_field(&mut object, "request_poll")? {
            actions.push(KeyboardAction::Poll(value));
        }
        if let Some(value) = take_field(&mut object, "web_app")? {
            actions.push(KeyboardAction::WebApp(value));
        }
        if let Some(value) = take_field(&mut object, "request_users")? {
            actions.push(KeyboardAction::Users(value));
        }
        if let Some(value) = take_field(&mut object, "request_chat")? {
            actions.push(KeyboardAction::Chat(value));
        }
        if let Some(value) = take_field(&mut object, "request_managed_bot")? {
            actions.push(KeyboardAction::ManagedBot(value));
        }

        if actions.len() > 1 {
            return Err(D::Error::custom("回复键盘按钮不能包含多个操作"));
        }
        Ok(Self {
            text,
            action: actions.pop().unwrap_or(KeyboardAction::Text),
            icon_custom_emoji_id: take_field(&mut object, "icon_custom_emoji_id")?,
            style: take_field(&mut object, "style")?,
        })
    }
}

fn serialize_keyboard<SerializerType: Serializer>(
    rows: &[Vec<KeyboardButton>],
    serializer: SerializerType,
) -> Result<SerializerType::Ok, SerializerType::Error> {
    if rows.is_empty() || rows.iter().any(Vec::is_empty) {
        return Err(SerializerType::Error::custom(
            "回复键盘至少需要一行非空按钮，移除键盘请使用 ReplyKeyboardRemove",
        ));
    }

    let mut request_ids = HashSet::new();
    for button in rows.iter().flatten() {
        if button
            .request_id()
            .is_some_and(|identifier| !request_ids.insert(identifier))
        {
            return Err(SerializerType::Error::custom(
                "回复键盘中的 request_id 必须在同一条消息中唯一",
            ));
        }
    }

    rows.serialize(serializer)
}

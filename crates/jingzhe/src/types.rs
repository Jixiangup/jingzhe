use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

mod media;
pub use media::{Animation, Document, PhotoSize};

/// Bot API 10.5 中 `getMe` 返回的机器人完整信息。
///
/// 必填字段保持必填，可选字段使用 `Option`，新增未知字段保存在 `extra` 中。
/// 官方文档：<https://core.telegram.org/bots/api#botfullinfo>。
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct BotFullInfo {
    /// 机器人的唯一标识符，使用 64 位整数保存官方最多 52 位的 ID。
    pub id: i64,

    /// 是否为机器人；官方规定此对象中始终为 `true`。
    pub is_bot: bool,

    /// 机器人的名字。
    pub first_name: String,

    /// 机器人的用户名；官方未返回时为 `None`。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,

    /// 所有活跃用户名；字段未返回时为 `None`。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active_usernames: Option<Vec<String>>,

    /// 是否允许将机器人加入群组。
    pub can_join_groups: bool,

    /// 是否因关闭隐私模式而能读取群组中的全部消息。
    pub can_read_all_group_messages: bool,

    /// 是否支持来自机器人尚未加入的聊天的访客查询。
    pub supports_guest_queries: bool,

    /// 是否支持内联查询。
    pub supports_inline_queries: bool,

    /// 自定义内联查询占位提示；使用默认提示时可能不返回。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inline_query_placeholder: Option<String>,

    /// 是否在每次内联查询时请求用户位置。
    pub needs_inline_query_location: bool,

    /// 是否能连接用户账户以管理其商业功能。
    pub can_connect_to_business: bool,

    /// 是否配置了主 Mini App。
    pub has_main_web_app: bool,

    /// 是否在与机器人的私聊中启用了论坛话题模式。
    pub has_topics_enabled: bool,

    /// 是否允许用户创建和删除私聊中的话题。
    pub allows_users_to_create_topics: bool,

    /// 是否在私聊侧边栏中展示话题。
    pub has_topic_sidebar: bool,

    /// 是否能创建和管理其他机器人。
    pub can_manage_bots: bool,

    /// 是否支持并可被指派处理加入请求查询。
    pub supports_join_request_queries: bool,

    /// 官方新增但当前库尚未定义的字段，按原始 JSON 值保留。
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// Telegram API 失败响应中的恢复参数。
///
/// 库仅返回这些参数，不自动等待或重试。
/// 官方文档：<https://core.telegram.org/bots/api#responseparameters>。
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct ResponseParameters {
    /// 群组迁移后的超级群组 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub migrate_to_chat_id: Option<i64>,

    /// 官方要求距离下一次重试至少等待的秒数。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_after: Option<u64>,

    /// 尚未建模的官方恢复参数。
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// 聊天目标，可以是数字 ID 或 `@username`。
/// 官方文档：<https://core.telegram.org/bots/api#sendmessage>。
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(untagged)]
pub enum ChatId {
    /// 数字聊天 ID。
    Id(i64),
    /// 公开聊天的用户名，包含 `@` 前缀。
    Username(String),
}

impl From<i64> for ChatId {
    fn from(value: i64) -> Self {
        Self::Id(value)
    }
}

impl From<String> for ChatId {
    fn from(value: String) -> Self {
        Self::Username(value)
    }
}

impl From<&str> for ChatId {
    fn from(value: &str) -> Self {
        Self::Username(value.into())
    }
}

/// 显式指定的文本解析模式；默认不使用任何格式化模式。
/// 官方文档：<https://core.telegram.org/bots/api#formatting-options>。
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub enum ParseMode {
    /// HTML 格式，外部输入应先使用 [`crate::escape_html`] 转义。
    #[serde(rename = "HTML")]
    Html,
    /// MarkdownV2 格式，外部输入应先使用 [`crate::escape_markdown_v2`] 转义。
    MarkdownV2,
}

/// Telegram 用户或机器人；未建模的新字段保存在 `extra`。
/// 官方文档：<https://core.telegram.org/bots/api#user>。
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct User {
    /// 唯一用户 ID。
    pub id: i64,
    /// 是否为机器人。
    pub is_bot: bool,
    /// 名字。
    pub first_name: String,
    /// 姓氏。
    pub last_name: Option<String>,
    /// 用户名。
    pub username: Option<String>,
    /// 用户语言标记。
    pub language_code: Option<String>,
    /// 其他官方字段。
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// 聊天信息，`kind` 保留未知聊天类型字符串。
/// 官方文档：<https://core.telegram.org/bots/api#chat>。
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Chat {
    /// 聊天 ID。
    pub id: i64,
    /// 官方 `type` 字段，如 `private`、`group`、`supergroup` 或 `channel`。
    #[serde(rename = "type")]
    pub kind: String,
    /// 聊天标题。
    pub title: Option<String>,
    /// 公开用户名。
    pub username: Option<String>,
    /// 私聊对方名字。
    pub first_name: Option<String>,
    /// 其他官方字段。
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// 文本实体；偏移和长度使用 Telegram 的 UTF-16 单元。
/// 官方文档：<https://core.telegram.org/bots/api#messageentity>。
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct MessageEntity {
    /// 实体类型，保留未知字符串。
    #[serde(rename = "type")]
    pub kind: String,
    /// UTF-16 偏移。
    pub offset: usize,
    /// UTF-16 长度。
    pub length: usize,
    /// 其他官方字段。
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// 消息的常用类型化字段，其余内容保留在 `extra`。
///
/// `id` 映射官方 `message_id`；`date == 0` 表示不可访问的回调消息，不能被引用回复。
/// 官方文档：<https://core.telegram.org/bots/api#message>、
/// <https://core.telegram.org/bots/api#inaccessiblemessage>。
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Message {
    /// 官方消息 ID。
    #[serde(rename = "message_id")]
    pub id: i64,
    /// 消息所属聊天。
    pub chat: Chat,
    /// Unix 发送时间；不可访问消息为零。
    pub date: i64,
    /// 发送者；频道等消息可能没有。
    pub from: Option<User>,
    /// 纯文本内容。
    pub text: Option<String>,
    /// 文本实体；缺失时为空。
    #[serde(default)]
    pub entities: Vec<MessageEntity>,
    /// Mini App 发送的服务消息数据。
    pub web_app_data: Option<WebAppData>,
    /// 可用尺寸的图片。
    pub photo: Option<Vec<PhotoSize>>,
    /// 文件元数据。
    pub document: Option<Document>,
    /// 动画元数据。
    pub animation: Option<Animation>,
    /// 媒体、富消息及尚未建模的字段。
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// 内联按钮产生的回调查询。
/// 官方文档：<https://core.telegram.org/bots/api#callbackquery>。
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct CallbackQuery {
    /// 回调查询 ID，用于 `answerCallbackQuery`。
    pub id: String,
    /// 点击按钮的用户。
    pub from: User,
    /// 按钮所属消息，内联消息可能不返回此字段。
    pub message: Option<Message>,
    /// 内联消息标识符。
    pub inline_message_id: Option<String>,
    /// 聊天实例标识符。
    pub chat_instance: String,
    /// 回调数据；不代表用户有权执行该操作。
    pub data: Option<String>,
    /// 游戏短名称。
    pub game_short_name: Option<String>,
    /// 其他官方字段。
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// Telegram 更新，包含原始 `update_id`，未知事件保存在 `extra`。
/// 官方文档：<https://core.telegram.org/bots/api#update>。
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Update {
    /// 更新 ID，可供应用持久化去重。
    pub update_id: i64,
    /// 新消息。
    pub message: Option<Message>,
    /// 编辑后的消息，默认不会进入普通消息和命令处理器。
    pub edited_message: Option<Message>,
    /// 新频道消息。
    pub channel_post: Option<Message>,
    /// 编辑后的频道消息。
    pub edited_channel_post: Option<Message>,
    /// 按钮回调。
    pub callback_query: Option<CallbackQuery>,
    /// 其他事件及未来新增字段。
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// 被回复消息的选择参数。
/// 官方文档：<https://core.telegram.org/bots/api#replyparameters>。
#[derive(Clone, Debug, Serialize)]
pub struct ReplyParameters {
    /// 引用的消息 ID。
    pub message_id: i64,
    /// 跨聊天回复目标；默认当前聊天。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chat_id: Option<ChatId>,
    /// 引用消息不可用时是否仍允许发送。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_sending_without_reply: Option<bool>,
}

impl ReplyParameters {
    /// 创建对指定消息的回复引用。
    /// 官方文档：<https://core.telegram.org/bots/api#replyparameters>。
    pub fn new(message_id: i64) -> Self {
        Self {
            message_id,
            chat_id: None,
            allow_sending_without_reply: None,
        }
    }

    /// 设置跨聊天引用目标。
    /// 官方文档：<https://core.telegram.org/bots/api#replyparameters>。
    pub fn chat_id(mut self, chat_id: impl Into<ChatId>) -> Self {
        self.chat_id = Some(chat_id.into());
        self
    }

    /// 设置引用失效时是否继续发送。
    /// 官方文档：<https://core.telegram.org/bots/api#replyparameters>。
    pub fn allow_sending_without_reply(mut self, allow: bool) -> Self {
        self.allow_sending_without_reply = Some(allow);
        self
    }
}

/// 编辑消息的结果：普通消息返回 Message，内联消息返回 true。
/// 官方文档：<https://core.telegram.org/bots/api#editmessagetext>。
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(untagged)]
pub enum EditMessageResult {
    /// 编辑后的消息。
    Message(Box<Message>),
    /// 内联消息编辑成功。
    Success(bool),
}

/// 可下载文件的元数据。
/// 官方文档：<https://core.telegram.org/bots/api#file>。
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct File {
    /// 可用于下载或复用的文件 ID。
    pub file_id: String,
    /// 稳定文件标识，不能用于下载。
    pub file_unique_id: String,
    /// 文件大小。
    pub file_size: Option<u64>,
    /// `getFile` 返回的下载路径。
    pub file_path: Option<String>,
    /// 其他官方字段。
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// Telegram 命令菜单项。
/// 官方文档：<https://core.telegram.org/bots/api#botcommand>。
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct BotCommand {
    /// 不含斜线的命令名。
    pub command: String,
    /// 命令说明。
    pub description: String,
}

/// Webhook 当前状态。
/// 官方文档：<https://core.telegram.org/bots/api#webhookinfo>。
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct WebhookInfo {
    /// 已设置的 URL；未设置时为空字符串。
    pub url: String,
    /// 是否使用自签名证书。
    pub has_custom_certificate: bool,
    /// 待投递更新数量。
    pub pending_update_count: u64,
    /// 最近一次错误说明。
    pub last_error_message: Option<String>,
    /// 其他官方字段。
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// Mini App 的启动地址。
/// 官方文档：<https://core.telegram.org/bots/api#webappinfo>。
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct WebAppInfo {
    /// Mini App HTTPS URL。
    pub url: String,
}

/// Mini App 通过 `sendData` 发送的服务消息。
/// 官方文档：<https://core.telegram.org/bots/api#webappdata>。
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct WebAppData {
    /// 原始应用数据，必须由业务校验。
    pub data: String,
    /// 启动按钮的文字。
    pub button_text: String,
}

/// `answerWebAppQuery` 返回的消息标识。
/// 官方文档：<https://core.telegram.org/bots/api#sentwebappmessage>。
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct SentWebAppMessage {
    /// 已发送内联消息的可选 ID。
    pub inline_message_id: Option<String>,
}

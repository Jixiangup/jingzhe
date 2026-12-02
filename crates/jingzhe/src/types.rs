use crate::InlineKeyboard;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{any::Any, collections::BTreeMap};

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
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, Default)]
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// 用户名。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// 用户语言标记。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub language_code: Option<String>,
    /// 是否Premium。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_premium: Option<bool>,
    /// 已添加目标附件菜单。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub added_to_attachment_menu: Option<bool>,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// 公开用户名。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    /// 私聊对方名字。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub first_name: Option<String>,
    /// 姓氏。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_name: Option<String>,
    /// 是否论坛。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_forum: Option<bool>,
    /// 是否私信消息。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_direct_messages: Option<bool>,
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
    /// 访问地址。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// 用户。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<Box<User>>,
    /// 语言。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// 自定义表情标识符。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom_emoji_id: Option<String>,
    /// Unix时间。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unix_time: Option<i64>,
    /// 日期时间格式。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date_time_format: Option<String>,
    /// 其他官方字段。
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// Telegram 消息及其服务事件字段。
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub from: Option<User>,
    /// 纯文本内容。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// 文本实体；缺失时为空。
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub entities: Vec<MessageEntity>,
    /// Mini App 发送的服务消息数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub web_app_data: Option<WebAppData>,
    /// 可用尺寸的图片。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub photo: Option<Vec<PhotoSize>>,
    /// 文件元数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub document: Option<Document>,
    /// 动画元数据。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub animation: Option<Animation>,
    /// 消息所属的话题标识符。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_thread_id: Option<i64>,
    /// 私信消息话题。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direct_messages_topic: Option<Box<DirectMessagesTopic>>,
    /// 发送者聊天。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_chat: Option<Box<Chat>>,
    /// 发送者助推数量。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_boost_count: Option<i64>,
    /// 发送者商业机器人。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_business_bot: Option<Box<User>>,
    /// 发送者标签。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sender_tag: Option<String>,
    /// 接收者用户。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receiver_user: Option<Box<User>>,
    /// 临时消息标识符。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ephemeral_message_id: Option<i64>,
    /// 访客查询标识符。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guest_query_id: Option<String>,
    /// 商业账户连接标识符。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_connection_id: Option<String>,
    /// 转发来源。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forward_origin: Option<Box<MessageOrigin>>,
    /// 是否话题消息。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_topic_message: Option<bool>,
    /// 是否自动转发。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_automatic_forward: Option<bool>,
    /// 回复目标消息。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to_message: Option<Box<Message>>,
    /// 外部回复。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_reply: Option<Box<ExternalReplyInfo>>,
    /// 引用。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote: Option<Box<TextQuote>>,
    /// 回复目标故事。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to_story: Option<Box<Story>>,
    /// 回复目标清单任务标识符。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to_checklist_task_id: Option<i64>,
    /// 回复目标投票选项标识符。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_to_poll_option_id: Option<String>,
    /// 通过机器人。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub via_bot: Option<Box<User>>,
    /// 访客机器人调用者用户。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guest_bot_caller_user: Option<Box<User>>,
    /// 访客机器人调用者聊天。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guest_bot_caller_chat: Option<Box<Chat>>,
    /// 编辑日期。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edit_date: Option<i64>,
    /// 有保护内容。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_protected_content: Option<bool>,
    /// 是否来源离线。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_from_offline: Option<bool>,
    /// 是否已支付帖子。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_paid_post: Option<bool>,
    /// 媒体群组标识符。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub media_group_id: Option<String>,
    /// 作者签名。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author_signature: Option<String>,
    /// 已支付Stars数量。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_star_count: Option<i64>,
    /// 链接预览选项。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link_preview_options: Option<Box<LinkPreviewOptions>>,
    /// 建议帖子信息。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_info: Option<Box<SuggestedPostInfo>>,
    /// 效果标识符。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub effect_id: Option<String>,
    /// 富文本消息。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rich_message: Option<Box<RichMessage>>,
    /// 音频。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub audio: Option<Box<Audio>>,
    /// 实时图片。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub live_photo: Option<Box<LivePhoto>>,
    /// 已支付媒体。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_media: Option<Box<PaidMediaInfo>>,
    /// 贴纸。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sticker: Option<Box<Sticker>>,
    /// 故事。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub story: Option<Box<Story>>,
    /// 视频。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video: Option<Box<Video>>,
    /// 视频短消息。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_note: Option<Box<VideoNote>>,
    /// 语音。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice: Option<Box<Voice>>,
    /// Widget。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub widget: Option<Box<Widget>>,
    /// 媒体说明。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption: Option<String>,
    /// 媒体说明中的文本实体。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// 展示媒体说明上方媒体。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show_caption_above_media: Option<bool>,
    /// 有媒体剧透。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub has_media_spoiler: Option<bool>,
    /// 清单。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checklist: Option<Box<Checklist>>,
    /// 联系人。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contact: Option<Box<Contact>>,
    /// 骰子。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dice: Option<Box<Dice>>,
    /// 游戏。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub game: Option<Box<Game>>,
    /// 投票。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll: Option<Box<Poll>>,
    /// 场所。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub venue: Option<Box<Venue>>,
    /// 位置。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<Box<Location>>,
    /// 新聊天成员。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_chat_members: Option<Vec<User>>,
    /// 已离开聊天成员。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left_chat_member: Option<Box<User>>,
    /// 聊天所有者已离开。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_owner_left: Option<Box<ChatOwnerLeft>>,
    /// 聊天所有者变更。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_owner_changed: Option<Box<ChatOwnerChanged>>,
    /// 新聊天标题。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_chat_title: Option<String>,
    /// 新聊天图片。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_chat_photo: Option<Vec<PhotoSize>>,
    /// 删除聊天图片。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delete_chat_photo: Option<bool>,
    /// 群组聊天已创建。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_chat_created: Option<bool>,
    /// 超级群组聊天已创建。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub supergroup_chat_created: Option<bool>,
    /// 频道聊天已创建。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub channel_chat_created: Option<bool>,
    /// 消息自动删除计时器变更。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_auto_delete_timer_changed: Option<Box<MessageAutoDeleteTimerChanged>>,
    /// 迁移目标聊天标识符。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub migrate_to_chat_id: Option<i64>,
    /// 迁移来源聊天标识符。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub migrate_from_chat_id: Option<i64>,
    /// 置顶消息。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pinned_message: Option<Box<MaybeInaccessibleMessage>>,
    /// 发票。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invoice: Option<Box<Invoice>>,
    /// 成功支付。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub successful_payment: Option<Box<SuccessfulPayment>>,
    /// 退款支付。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refunded_payment: Option<Box<RefundedPayment>>,
    /// 用户已分享。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub users_shared: Option<Box<UsersShared>>,
    /// 聊天已分享。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_shared: Option<Box<ChatShared>>,
    /// 礼物。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gift: Option<Box<GiftInfo>>,
    /// 唯一礼物。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unique_gift: Option<Box<UniqueGiftInfo>>,
    /// 礼物升级已发送。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gift_upgrade_sent: Option<Box<GiftInfo>>,
    /// 已连接网站。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub connected_website: Option<String>,
    /// 写入访问允许。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub write_access_allowed: Option<Box<WriteAccessAllowed>>,
    /// Passport数据。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub passport_data: Option<Box<PassportData>>,
    /// 接近提醒触发。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proximity_alert_triggered: Option<Box<ProximityAlertTriggered>>,
    /// 助推已添加。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boost_added: Option<Box<ChatBoostAdded>>,
    /// 聊天背景设置。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_background_set: Option<Box<ChatBackground>>,
    /// 清单任务已完成。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checklist_tasks_done: Option<Box<ChecklistTasksDone>>,
    /// 清单任务已添加。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checklist_tasks_added: Option<Box<ChecklistTasksAdded>>,
    /// 社区聊天已添加。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub community_chat_added: Option<Box<CommunityChatAdded>>,
    /// 社区聊天已加入。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub community_chat_joined: Option<Box<CommunityChatJoined>>,
    /// 社区聊天已移除。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub community_chat_removed: Option<Box<CommunityChatRemoved>>,
    /// 私信消息价格变更。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direct_message_price_changed: Option<Box<DirectMessagePriceChanged>>,
    /// 论坛话题已创建。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forum_topic_created: Option<Box<ForumTopicCreated>>,
    /// 论坛话题已编辑。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forum_topic_edited: Option<Box<ForumTopicEdited>>,
    /// 论坛话题已关闭。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forum_topic_closed: Option<Box<ForumTopicClosed>>,
    /// 论坛话题已重开。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub forum_topic_reopened: Option<Box<ForumTopicReopened>>,
    /// 默认话题隐藏。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub general_forum_topic_hidden: Option<Box<GeneralForumTopicHidden>>,
    /// 默认话题已显示。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub general_forum_topic_unhidden: Option<Box<GeneralForumTopicUnhidden>>,
    /// 赠送活动已创建。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub giveaway_created: Option<Box<GiveawayCreated>>,
    /// 赠送活动。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub giveaway: Option<Box<Giveaway>>,
    /// 赠送活动获奖者。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub giveaway_winners: Option<Box<GiveawayWinners>>,
    /// 赠送活动已完成。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub giveaway_completed: Option<Box<GiveawayCompleted>>,
    /// 受管理机器人已创建。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub managed_bot_created: Option<Box<ManagedBotCreated>>,
    /// 已支付消息价格变更。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_message_price_changed: Option<Box<PaidMessagePriceChanged>>,
    /// 已支付消息已豁免。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paid_messages_waived: Option<Box<PaidMessagesWaived>>,
    /// 投票选项已添加。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll_option_added: Option<Box<PollOptionAdded>>,
    /// 投票选项已删除。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll_option_deleted: Option<Box<PollOptionDeleted>>,
    /// 建议帖子已批准。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_approved: Option<Box<SuggestedPostApproved>>,
    /// 建议帖子审批失败。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_approval_failed: Option<Box<SuggestedPostApprovalFailed>>,
    /// 建议帖子已拒绝。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_declined: Option<Box<SuggestedPostDeclined>>,
    /// 建议帖子已支付。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_paid: Option<Box<SuggestedPostPaid>>,
    /// 建议帖子退款。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suggested_post_refunded: Option<Box<SuggestedPostRefunded>>,
    /// TON钱包转移。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ton_wallet_transfer: Option<Box<TonWalletTransfer>>,
    /// 视频聊天已预约。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_chat_scheduled: Option<Box<VideoChatScheduled>>,
    /// 视频聊天已开始。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_chat_started: Option<Box<VideoChatStarted>>,
    /// 视频聊天已结束。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_chat_ended: Option<Box<VideoChatEnded>>,
    /// 视频聊天参与者已邀请。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub video_chat_participants_invited: Option<Box<VideoChatParticipantsInvited>>,
    /// 键盘或回复界面。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reply_markup: Option<Box<InlineKeyboard>>,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<Message>,
    /// 内联消息标识符。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inline_message_id: Option<String>,
    /// 聊天实例标识符。
    pub chat_instance: String,
    /// 回调数据；不代表用户有权执行该操作。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<String>,
    /// 游戏短名称。
    #[serde(skip_serializing_if = "Option::is_none")]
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message: Option<Message>,
    /// 编辑后的消息，默认不会进入普通消息和命令处理器。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edited_message: Option<Message>,
    /// 新频道消息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub channel_post: Option<Message>,
    /// 编辑后的频道消息。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub edited_channel_post: Option<Message>,
    /// 按钮回调。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub callback_query: Option<CallbackQuery>,
    /// 商业连接。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_connection: Option<Box<BusinessConnection>>,
    /// 商业消息。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub business_message: Option<Box<Message>>,
    /// 已编辑商业消息。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub edited_business_message: Option<Box<Message>>,
    /// 已删除商业消息。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deleted_business_messages: Option<Box<BusinessMessagesDeleted>>,
    /// 访客消息。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guest_message: Option<Box<Message>>,
    /// 消息回应。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_reaction: Option<Box<MessageReactionUpdated>>,
    /// 消息回应数量。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message_reaction_count: Option<Box<MessageReactionCountUpdated>>,
    /// 内联查询。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inline_query: Option<Box<InlineQuery>>,
    /// 已选内联结果。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chosen_inline_result: Option<Box<ChosenInlineResult>>,
    /// Widget查询。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub widget_query: Option<Box<WidgetQuery>>,
    /// 已分享Widget查询。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shared_widget_query: Option<Box<SharedWidgetQuery>>,
    /// 配送查询。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shipping_query: Option<Box<ShippingQuery>>,
    /// 预结账查询。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pre_checkout_query: Option<Box<PreCheckoutQuery>>,
    /// 已购买已支付媒体。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub purchased_paid_media: Option<Box<PaidMediaPurchased>>,
    /// 投票。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll: Option<Box<Poll>>,
    /// 投票回答。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll_answer: Option<Box<PollAnswer>>,
    /// 机器人聊天成员。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub my_chat_member: Option<Box<ChatMemberUpdated>>,
    /// 聊天成员。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_member: Option<Box<ChatMemberUpdated>>,
    /// 聊天加入请求。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_join_request: Option<Box<ChatJoinRequest>>,
    /// 聊天助推。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_boost: Option<Box<ChatBoostUpdated>>,
    /// 已移除聊天助推。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub removed_chat_boost: Option<Box<ChatBoostRemoved>>,
    /// 受管理机器人。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub managed_bot: Option<Box<ManagedBotUpdated>>,
    /// 订阅。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub subscription: Option<Box<BotSubscriptionUpdated>>,
    /// 已停止消息生成。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stopped_message_generation: Option<Box<MessageGenerationStopped>>,
    /// 未识别的事件及未来新增字段。
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// Telegram [`Update`] 中可接收的事件类型。
///
/// 枚举变体只标识事件位于 `Update` 的哪个可选字段，不承载事件数据。
/// 使用 `#[event(UpdateEvent::InlineQuery)]` 可将处理器绑定到对应字段和类型。
/// `#[non_exhaustive]` 允许 Bot API 新增事件时追加变体而不破坏外部穷尽匹配。
/// 官方文档：<https://core.telegram.org/bots/api#update>。
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum UpdateEvent {
    /// 任意类型的新消息。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    Message,

    /// 机器人已知消息的编辑版本。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    EditedMessage,

    /// 频道中的新帖子。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    ChannelPost,

    /// 频道帖子的编辑版本。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    EditedChannelPost,

    /// 新按钮回调查询。
    /// 官方文档：<https://core.telegram.org/bots/api#callbackquery>。
    CallbackQuery,

    /// 机器人连接、断开或修改商业账户连接。
    /// 官方文档：<https://core.telegram.org/bots/api#businessconnection>。
    BusinessConnection,

    /// 来自已连接商业账户的新消息。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    BusinessMessage,

    /// 来自已连接商业账户的消息编辑版本。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    EditedBusinessMessage,

    /// 从已连接商业账户删除的消息。
    /// 官方文档：<https://core.telegram.org/bots/api#businessmessagesdeleted>。
    DeletedBusinessMessages,

    /// 新的访客消息。
    /// 官方文档：<https://core.telegram.org/bots/api#message>、
    /// <https://core.telegram.org/bots/api#answerguestquery>。
    GuestMessage,

    /// 用户修改了消息回应。
    /// 官方文档：<https://core.telegram.org/bots/api#messagereactionupdated>。
    MessageReaction,

    /// 匿名消息回应数量发生变化。
    /// 官方文档：<https://core.telegram.org/bots/api#messagereactioncountupdated>。
    MessageReactionCount,

    /// 新的内联查询。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequery>。
    InlineQuery,

    /// 用户选择了内联查询结果。
    /// 官方文档：<https://core.telegram.org/bots/api#choseninlineresult>。
    ChosenInlineResult,

    /// 新的 Widget 查询。
    /// 官方文档：<https://core.telegram.org/bots/api#widgetquery>。
    WidgetQuery,

    /// 共享 Widget 消息中的新查询。
    /// 官方文档：<https://core.telegram.org/bots/api#sharedwidgetquery>。
    SharedWidgetQuery,

    /// 灵活价格发票的配送查询。
    /// 官方文档：<https://core.telegram.org/bots/api#shippingquery>。
    ShippingQuery,

    /// 结账前查询。
    /// 官方文档：<https://core.telegram.org/bots/api#precheckoutquery>。
    PreCheckoutQuery,

    /// 用户完成了付费媒体购买。
    /// 官方文档：<https://core.telegram.org/bots/api#paidmediapurchased>。
    PurchasedPaidMedia,

    /// 投票状态变化。
    /// 官方文档：<https://core.telegram.org/bots/api#poll>。
    Poll,

    /// 用户在非匿名投票中修改答案。
    /// 官方文档：<https://core.telegram.org/bots/api#pollanswer>。
    PollAnswer,

    /// 机器人自身的聊天成员状态变化。
    /// 官方文档：<https://core.telegram.org/bots/api#chatmemberupdated>。
    MyChatMember,

    /// 其他聊天成员的状态变化。
    /// 官方文档：<https://core.telegram.org/bots/api#chatmemberupdated>。
    ChatMember,

    /// 用户申请加入聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#chatjoinrequest>。
    ChatJoinRequest,

    /// 聊天 Boost 被添加或修改。
    /// 官方文档：<https://core.telegram.org/bots/api#chatboostupdated>。
    ChatBoost,

    /// 聊天 Boost 被移除。
    /// 官方文档：<https://core.telegram.org/bots/api#chatboostremoved>。
    RemovedChatBoost,

    /// 受管理机器人被创建，或 Token、Owner 发生变化。
    /// 官方文档：<https://core.telegram.org/bots/api#managedbotupdated>。
    ManagedBot,

    /// 用户付费订阅发生变化。
    /// 官方文档：<https://core.telegram.org/bots/api#botsubscriptionupdated>。
    Subscription,

    /// 用户要求机器人停止生成消息。
    /// 官方文档：<https://core.telegram.org/bots/api#messagegenerationstopped>。
    StoppedMessageGeneration,
}

impl UpdateEvent {
    /// 返回事件在 `Update` 中对应的 JSON 字段名。
    pub const fn field(self) -> &'static str {
        match self {
            Self::Message => "message",
            Self::EditedMessage => "edited_message",
            Self::ChannelPost => "channel_post",
            Self::EditedChannelPost => "edited_channel_post",
            Self::CallbackQuery => "callback_query",
            Self::BusinessConnection => "business_connection",
            Self::BusinessMessage => "business_message",
            Self::EditedBusinessMessage => "edited_business_message",
            Self::DeletedBusinessMessages => "deleted_business_messages",
            Self::GuestMessage => "guest_message",
            Self::MessageReaction => "message_reaction",
            Self::MessageReactionCount => "message_reaction_count",
            Self::InlineQuery => "inline_query",
            Self::ChosenInlineResult => "chosen_inline_result",
            Self::WidgetQuery => "widget_query",
            Self::SharedWidgetQuery => "shared_widget_query",
            Self::ShippingQuery => "shipping_query",
            Self::PreCheckoutQuery => "pre_checkout_query",
            Self::PurchasedPaidMedia => "purchased_paid_media",
            Self::Poll => "poll",
            Self::PollAnswer => "poll_answer",
            Self::MyChatMember => "my_chat_member",
            Self::ChatMember => "chat_member",
            Self::ChatJoinRequest => "chat_join_request",
            Self::ChatBoost => "chat_boost",
            Self::RemovedChatBoost => "removed_chat_boost",
            Self::ManagedBot => "managed_bot",
            Self::Subscription => "subscription",
            Self::StoppedMessageGeneration => "stopped_message_generation",
        }
    }
}

/// 被回复消息的选择参数。
/// 官方文档：<https://core.telegram.org/bots/api#replyparameters>。
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct ReplyParameters {
    /// 引用的消息 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_id: Option<i64>,
    /// 跨聊天回复目标；默认当前聊天。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chat_id: Option<ChatId>,
    /// 引用消息不可用时是否仍允许发送。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_sending_without_reply: Option<bool>,

    /// 临时消息标识符。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ephemeral_message_id: Option<i64>,
    /// 引用。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote: Option<String>,
    /// 引用解析模式。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote_parse_mode: Option<String>,
    /// 引用entities。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote_entities: Option<Vec<MessageEntity>>,
    /// 引用富文本文本。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote_rich_texts: Option<Vec<RichText>>,
    /// 引用位置。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quote_position: Option<i64>,
    /// 清单任务标识符。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checklist_task_id: Option<i64>,
    /// 投票选项标识符。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poll_option_id: Option<String>,
}

impl ReplyParameters {
    /// 创建对指定消息的回复引用。
    /// 官方文档：<https://core.telegram.org/bots/api#replyparameters>。
    pub fn new(message_id: i64) -> Self {
        Self {
            message_id: Some(message_id),
            chat_id: None,
            allow_sending_without_reply: None,
            ephemeral_message_id: None,
            quote: None,
            quote_parse_mode: None,
            quote_entities: None,
            quote_rich_texts: None,
            quote_position: None,
            checklist_task_id: None,
            poll_option_id: None,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_size: Option<u64>,
    /// `getFile` 返回的下载路径。
    #[serde(skip_serializing_if = "Option::is_none")]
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

    /// 是否仅用于临时消息。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_ephemeral: Option<bool>,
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
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_error_message: Option<String>,
    /// IP地址。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ip_address: Option<String>,
    /// 最近错误日期。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_error_date: Option<i64>,
    /// 最近同步错误日期。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_synchronization_error_date: Option<i64>,
    /// 最大连接。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_connections: Option<i64>,
    /// 允许更新。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub allowed_updates: Option<Vec<String>>,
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
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize, Default)]
pub struct SentWebAppMessage {
    /// 已发送内联消息的可选 ID。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub inline_message_id: Option<String>,
}

impl ResponseParameters {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#responseparameters>。
    pub fn new() -> Self {
        Self {
            migrate_to_chat_id: None,
            retry_after: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置迁移目标聊天标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#responseparameters>。
    pub fn migrate_to_chat_id(mut self, value: i64) -> Self {
        self.migrate_to_chat_id = Some(value);
        self
    }

    /// 设置距离允许重试至少等待的秒数。
    /// 官方文档：<https://core.telegram.org/bots/api#responseparameters>。
    pub fn retry_after(mut self, value: u64) -> Self {
        self.retry_after = Some(value);
        self
    }
}

impl WebhookInfo {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#webhookinfo>。
    pub fn new(
        url: impl Into<String>,
        has_custom_certificate: bool,
        pending_update_count: u64,
    ) -> Self {
        Self {
            url: url.into(),
            has_custom_certificate,
            pending_update_count,
            ip_address: None,
            last_error_date: None,
            last_error_message: None,
            last_synchronization_error_date: None,
            max_connections: None,
            allowed_updates: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置IP地址。
    /// 官方文档：<https://core.telegram.org/bots/api#webhookinfo>。
    pub fn ip_address(mut self, value: impl Into<String>) -> Self {
        self.ip_address = Some(value.into());
        self
    }

    /// 设置最近错误日期。
    /// 官方文档：<https://core.telegram.org/bots/api#webhookinfo>。
    pub fn last_error_date(mut self, value: i64) -> Self {
        self.last_error_date = Some(value);
        self
    }

    /// 设置最近错误消息。
    /// 官方文档：<https://core.telegram.org/bots/api#webhookinfo>。
    pub fn last_error_message(mut self, value: impl Into<String>) -> Self {
        self.last_error_message = Some(value.into());
        self
    }

    /// 设置最近同步错误日期。
    /// 官方文档：<https://core.telegram.org/bots/api#webhookinfo>。
    pub fn last_synchronization_error_date(mut self, value: i64) -> Self {
        self.last_synchronization_error_date = Some(value);
        self
    }

    /// 设置最大连接。
    /// 官方文档：<https://core.telegram.org/bots/api#webhookinfo>。
    pub fn max_connections(mut self, value: i64) -> Self {
        self.max_connections = Some(value);
        self
    }

    /// 设置允许更新。
    /// 官方文档：<https://core.telegram.org/bots/api#webhookinfo>。
    pub fn allowed_updates(mut self, value: impl Into<Vec<String>>) -> Self {
        self.allowed_updates = Some(value.into());
        self
    }
}

impl MessageEntity {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#messageentity>。
    pub fn new(r#type: impl Into<String>, offset: usize, length: usize) -> Self {
        Self {
            kind: r#type.into(),
            offset,
            length,
            url: None,
            user: None,
            language: None,
            custom_emoji_id: None,
            unix_time: None,
            date_time_format: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置访问地址。
    /// 官方文档：<https://core.telegram.org/bots/api#messageentity>。
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// 设置用户。
    /// 官方文档：<https://core.telegram.org/bots/api#messageentity>。
    pub fn user(mut self, value: impl Into<User>) -> Self {
        self.user = Some(Box::new(value.into()));
        self
    }

    /// 设置语言。
    /// 官方文档：<https://core.telegram.org/bots/api#messageentity>。
    pub fn language(mut self, value: impl Into<String>) -> Self {
        self.language = Some(value.into());
        self
    }

    /// 设置自定义表情标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#messageentity>。
    pub fn custom_emoji_id(mut self, value: impl Into<String>) -> Self {
        self.custom_emoji_id = Some(value.into());
        self
    }

    /// 设置Unix时间。
    /// 官方文档：<https://core.telegram.org/bots/api#messageentity>。
    pub fn unix_time(mut self, value: i64) -> Self {
        self.unix_time = Some(value);
        self
    }

    /// 设置日期时间格式。
    /// 官方文档：<https://core.telegram.org/bots/api#messageentity>。
    pub fn date_time_format(mut self, value: impl Into<String>) -> Self {
        self.date_time_format = Some(value.into());
        self
    }
}

impl Update {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#update>。
    pub fn new(update_id: i64) -> Self {
        Self {
            update_id,
            message: None,
            edited_message: None,
            channel_post: None,
            edited_channel_post: None,
            business_connection: None,
            business_message: None,
            edited_business_message: None,
            deleted_business_messages: None,
            guest_message: None,
            message_reaction: None,
            message_reaction_count: None,
            inline_query: None,
            chosen_inline_result: None,
            callback_query: None,
            widget_query: None,
            shared_widget_query: None,
            shipping_query: None,
            pre_checkout_query: None,
            purchased_paid_media: None,
            poll: None,
            poll_answer: None,
            my_chat_member: None,
            chat_member: None,
            chat_join_request: None,
            chat_boost: None,
            removed_chat_boost: None,
            managed_bot: None,
            subscription: None,
            stopped_message_generation: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置消息。
    /// 官方文档：<https://core.telegram.org/bots/api#update>。
    pub fn message(mut self, value: impl Into<Message>) -> Self {
        self.message = Some(value.into());
        self
    }

    /// 设置已编辑消息。
    /// 官方文档：<https://core.telegram.org/bots/api#update>。
    pub fn edited_message(mut self, value: impl Into<Message>) -> Self {
        self.edited_message = Some(value.into());
        self
    }

    /// 设置频道帖子。
    /// 官方文档：<https://core.telegram.org/bots/api#update>。
    pub fn channel_post(mut self, value: impl Into<Message>) -> Self {
        self.channel_post = Some(value.into());
        self
    }

    /// 设置已编辑频道帖子。
    /// 官方文档：<https://core.telegram.org/bots/api#update>。
    pub fn edited_channel_post(mut self, value: impl Into<Message>) -> Self {
        self.edited_channel_post = Some(value.into());
        self
    }

    /// 设置商业连接。
    /// 官方文档：<https://core.telegram.org/bots/api#update>。
    pub fn business_connection(mut self, value: impl Into<BusinessConnection>) -> Self {
        self.business_connection = Some(Box::new(value.into()));
        self
    }

    /// 设置商业消息。
    /// 官方文档：<https://core.telegram.org/bots/api#update>。
    pub fn business_message(mut self, value: impl Into<Message>) -> Self {
        self.business_message = Some(Box::new(value.into()));
        self
    }

    /// 设置已编辑商业消息。
    /// 官方文档：<https://core.telegram.org/bots/api#update>。
    pub fn edited_business_message(mut self, value: impl Into<Message>) -> Self {
        self.edited_business_message = Some(Box::new(value.into()));
        self
    }

    /// 设置已删除商业消息。
    /// 官方文档：<https://core.telegram.org/bots/api#update>。
    pub fn deleted_business_messages(mut self, value: impl Into<BusinessMessagesDeleted>) -> Self {
        self.deleted_business_messages = Some(Box::new(value.into()));
        self
    }

    /// 设置访客消息。
    /// 官方文档：<https://core.telegram.org/bots/api#update>。
    pub fn guest_message(mut self, value: impl Into<Message>) -> Self {
        self.guest_message = Some(Box::new(value.into()));
        self
    }

    /// 设置消息回应。
    /// 官方文档：<https://core.telegram.org/bots/api#update>。
    pub fn message_reaction(mut self, value: impl Into<MessageReactionUpdated>) -> Self {
        self.message_reaction = Some(Box::new(value.into()));
        self
    }

    /// 设置消息回应数量。
    /// 官方文档：<https://core.telegram.org/bots/api#update>。
    pub fn message_reaction_count(mut self, value: impl Into<MessageReactionCountUpdated>) -> Self {
        self.message_reaction_count = Some(Box::new(value.into()));
        self
    }

    /// 设置内联查询。
    /// 官方文档：<https://core.telegram.org/bots/api#update>。
    pub fn inline_query(mut self, value: impl Into<InlineQuery>) -> Self {
        self.inline_query = Some(Box::new(value.into()));
        self
    }

    /// 设置已选内联结果。
    /// 官方文档：<https://core.telegram.org/bots/api#update>。
    pub fn chosen_inline_result(mut self, value: impl Into<ChosenInlineResult>) -> Self {
        self.chosen_inline_result = Some(Box::new(value.into()));
        self
    }

    /// 设置回调查询。
    /// 官方文档：<https://core.telegram.org/bots/api#update>。
    pub fn callback_query(mut self, value: impl Into<CallbackQuery>) -> Self {
        self.callback_query = Some(value.into());
        self
    }

    /// 设置Widget查询。
    /// 官方文档：<https://core.telegram.org/bots/api#update>。
    pub fn widget_query(mut self, value: impl Into<WidgetQuery>) -> Self {
        self.widget_query = Some(Box::new(value.into()));
        self
    }

    /// 设置已分享Widget查询。
    /// 官方文档：<https://core.telegram.org/bots/api#update>。
    pub fn shared_widget_query(mut self, value: impl Into<SharedWidgetQuery>) -> Self {
        self.shared_widget_query = Some(Box::new(value.into()));
        self
    }

    /// 设置配送查询。
    /// 官方文档：<https://core.telegram.org/bots/api#update>。
    pub fn shipping_query(mut self, value: impl Into<ShippingQuery>) -> Self {
        self.shipping_query = Some(Box::new(value.into()));
        self
    }

    /// 设置预结账查询。
    /// 官方文档：<https://core.telegram.org/bots/api#update>。
    pub fn pre_checkout_query(mut self, value: impl Into<PreCheckoutQuery>) -> Self {
        self.pre_checkout_query = Some(Box::new(value.into()));
        self
    }

    /// 设置已购买已支付媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#update>。
    pub fn purchased_paid_media(mut self, value: impl Into<PaidMediaPurchased>) -> Self {
        self.purchased_paid_media = Some(Box::new(value.into()));
        self
    }

    /// 设置投票。
    /// 官方文档：<https://core.telegram.org/bots/api#update>。
    pub fn poll(mut self, value: impl Into<Poll>) -> Self {
        self.poll = Some(Box::new(value.into()));
        self
    }

    /// 设置投票回答。
    /// 官方文档：<https://core.telegram.org/bots/api#update>。
    pub fn poll_answer(mut self, value: impl Into<PollAnswer>) -> Self {
        self.poll_answer = Some(Box::new(value.into()));
        self
    }

    /// 设置机器人聊天成员。
    /// 官方文档：<https://core.telegram.org/bots/api#update>。
    pub fn my_chat_member(mut self, value: impl Into<ChatMemberUpdated>) -> Self {
        self.my_chat_member = Some(Box::new(value.into()));
        self
    }

    /// 设置聊天成员。
    /// 官方文档：<https://core.telegram.org/bots/api#update>。
    pub fn chat_member(mut self, value: impl Into<ChatMemberUpdated>) -> Self {
        self.chat_member = Some(Box::new(value.into()));
        self
    }

    /// 设置聊天加入请求。
    /// 官方文档：<https://core.telegram.org/bots/api#update>。
    pub fn chat_join_request(mut self, value: impl Into<ChatJoinRequest>) -> Self {
        self.chat_join_request = Some(Box::new(value.into()));
        self
    }

    /// 设置聊天助推。
    /// 官方文档：<https://core.telegram.org/bots/api#update>。
    pub fn chat_boost(mut self, value: impl Into<ChatBoostUpdated>) -> Self {
        self.chat_boost = Some(Box::new(value.into()));
        self
    }

    /// 设置已移除聊天助推。
    /// 官方文档：<https://core.telegram.org/bots/api#update>。
    pub fn removed_chat_boost(mut self, value: impl Into<ChatBoostRemoved>) -> Self {
        self.removed_chat_boost = Some(Box::new(value.into()));
        self
    }

    /// 设置受管理机器人。
    /// 官方文档：<https://core.telegram.org/bots/api#update>。
    pub fn managed_bot(mut self, value: impl Into<ManagedBotUpdated>) -> Self {
        self.managed_bot = Some(Box::new(value.into()));
        self
    }

    /// 设置订阅。
    /// 官方文档：<https://core.telegram.org/bots/api#update>。
    pub fn subscription(mut self, value: impl Into<BotSubscriptionUpdated>) -> Self {
        self.subscription = Some(Box::new(value.into()));
        self
    }

    /// 设置已停止消息生成。
    /// 官方文档：<https://core.telegram.org/bots/api#update>。
    pub fn stopped_message_generation(
        mut self,
        value: impl Into<MessageGenerationStopped>,
    ) -> Self {
        self.stopped_message_generation = Some(Box::new(value.into()));
        self
    }
}

impl CallbackQuery {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#callbackquery>。
    pub fn new(
        id: impl Into<String>,
        from: impl Into<User>,
        chat_instance: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            from: from.into(),
            message: None,
            inline_message_id: None,
            chat_instance: chat_instance.into(),
            data: None,
            game_short_name: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置消息。
    /// 官方文档：<https://core.telegram.org/bots/api#callbackquery>。
    pub fn message(mut self, value: impl Into<Message>) -> Self {
        self.message = Some(value.into());
        self
    }

    /// 设置内联消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#callbackquery>。
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.inline_message_id = Some(value.into());
        self
    }

    /// 设置业务数据。
    /// 官方文档：<https://core.telegram.org/bots/api#callbackquery>。
    pub fn data(mut self, value: impl Into<String>) -> Self {
        self.data = Some(value.into());
        self
    }

    /// 设置游戏简短名称。
    /// 官方文档：<https://core.telegram.org/bots/api#callbackquery>。
    pub fn game_short_name(mut self, value: impl Into<String>) -> Self {
        self.game_short_name = Some(value.into());
        self
    }
}

impl WebAppData {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#webappdata>。
    pub fn new(data: impl Into<String>, button_text: impl Into<String>) -> Self {
        Self {
            data: data.into(),
            button_text: button_text.into(),
        }
    }
}

impl WebAppInfo {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#webappinfo>。
    pub fn new(url: impl Into<String>) -> Self {
        Self { url: url.into() }
    }
}

impl BotFullInfo {
    #[allow(clippy::too_many_arguments)]
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#botfullinfo>。
    pub fn new(
        id: i64,
        first_name: impl Into<String>,
        can_join_groups: bool,
        can_read_all_group_messages: bool,
        supports_guest_queries: bool,
        supports_inline_queries: bool,
        needs_inline_query_location: bool,
        can_connect_to_business: bool,
        has_main_web_app: bool,
        has_topics_enabled: bool,
        allows_users_to_create_topics: bool,
        has_topic_sidebar: bool,
        can_manage_bots: bool,
        supports_join_request_queries: bool,
    ) -> Self {
        Self {
            id,
            is_bot: true,
            first_name: first_name.into(),
            username: None,
            active_usernames: None,
            can_join_groups,
            can_read_all_group_messages,
            supports_guest_queries,
            supports_inline_queries,
            inline_query_placeholder: None,
            needs_inline_query_location,
            can_connect_to_business,
            has_main_web_app,
            has_topics_enabled,
            allows_users_to_create_topics,
            has_topic_sidebar,
            can_manage_bots,
            supports_join_request_queries,
            extra: BTreeMap::new(),
        }
    }

    /// 设置用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#botfullinfo>。
    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.username = Some(value.into());
        self
    }

    /// 设置活跃用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#botfullinfo>。
    pub fn active_usernames(mut self, value: impl Into<Vec<String>>) -> Self {
        self.active_usernames = Some(value.into());
        self
    }

    /// 设置内联查询占位提示。
    /// 官方文档：<https://core.telegram.org/bots/api#botfullinfo>。
    pub fn inline_query_placeholder(mut self, value: impl Into<String>) -> Self {
        self.inline_query_placeholder = Some(value.into());
        self
    }
}

impl SentWebAppMessage {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#sentwebappmessage>。
    pub fn new() -> Self {
        Self {
            inline_message_id: None,
        }
    }

    /// 设置内联消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sentwebappmessage>。
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.inline_message_id = Some(value.into());
        self
    }
}

impl Message {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn new(message_id: i64, date: i64, chat: impl Into<Chat>) -> Self {
        Self {
            id: message_id,
            message_thread_id: None,
            direct_messages_topic: None,
            from: None,
            sender_chat: None,
            sender_boost_count: None,
            sender_business_bot: None,
            sender_tag: None,
            receiver_user: None,
            ephemeral_message_id: None,
            date,
            guest_query_id: None,
            business_connection_id: None,
            chat: chat.into(),
            forward_origin: None,
            is_topic_message: None,
            is_automatic_forward: None,
            reply_to_message: None,
            external_reply: None,
            quote: None,
            reply_to_story: None,
            reply_to_checklist_task_id: None,
            reply_to_poll_option_id: None,
            via_bot: None,
            guest_bot_caller_user: None,
            guest_bot_caller_chat: None,
            edit_date: None,
            has_protected_content: None,
            is_from_offline: None,
            is_paid_post: None,
            media_group_id: None,
            author_signature: None,
            paid_star_count: None,
            text: None,
            entities: Vec::new(),
            link_preview_options: None,
            suggested_post_info: None,
            effect_id: None,
            rich_message: None,
            animation: None,
            audio: None,
            document: None,
            live_photo: None,
            paid_media: None,
            photo: None,
            sticker: None,
            story: None,
            video: None,
            video_note: None,
            voice: None,
            widget: None,
            caption: None,
            caption_entities: None,
            show_caption_above_media: None,
            has_media_spoiler: None,
            checklist: None,
            contact: None,
            dice: None,
            game: None,
            poll: None,
            venue: None,
            location: None,
            new_chat_members: None,
            left_chat_member: None,
            chat_owner_left: None,
            chat_owner_changed: None,
            new_chat_title: None,
            new_chat_photo: None,
            delete_chat_photo: None,
            group_chat_created: None,
            supergroup_chat_created: None,
            channel_chat_created: None,
            message_auto_delete_timer_changed: None,
            migrate_to_chat_id: None,
            migrate_from_chat_id: None,
            pinned_message: None,
            invoice: None,
            successful_payment: None,
            refunded_payment: None,
            users_shared: None,
            chat_shared: None,
            gift: None,
            unique_gift: None,
            gift_upgrade_sent: None,
            connected_website: None,
            write_access_allowed: None,
            passport_data: None,
            proximity_alert_triggered: None,
            boost_added: None,
            chat_background_set: None,
            checklist_tasks_done: None,
            checklist_tasks_added: None,
            community_chat_added: None,
            community_chat_joined: None,
            community_chat_removed: None,
            direct_message_price_changed: None,
            forum_topic_created: None,
            forum_topic_edited: None,
            forum_topic_closed: None,
            forum_topic_reopened: None,
            general_forum_topic_hidden: None,
            general_forum_topic_unhidden: None,
            giveaway_created: None,
            giveaway: None,
            giveaway_winners: None,
            giveaway_completed: None,
            managed_bot_created: None,
            paid_message_price_changed: None,
            paid_messages_waived: None,
            poll_option_added: None,
            poll_option_deleted: None,
            suggested_post_approved: None,
            suggested_post_approval_failed: None,
            suggested_post_declined: None,
            suggested_post_paid: None,
            suggested_post_refunded: None,
            ton_wallet_transfer: None,
            video_chat_scheduled: None,
            video_chat_started: None,
            video_chat_ended: None,
            video_chat_participants_invited: None,
            web_app_data: None,
            reply_markup: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置消息所属的话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn message_thread_id(mut self, value: i64) -> Self {
        self.message_thread_id = Some(value);
        self
    }

    /// 设置私信消息话题。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn direct_messages_topic(mut self, value: impl Into<DirectMessagesTopic>) -> Self {
        self.direct_messages_topic = Some(Box::new(value.into()));
        self
    }

    /// 设置发起用户。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn from(mut self, value: impl Into<User>) -> Self {
        self.from = Some(value.into());
        self
    }

    /// 设置发送者聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn sender_chat(mut self, value: impl Into<Chat>) -> Self {
        self.sender_chat = Some(Box::new(value.into()));
        self
    }

    /// 设置发送者助推数量。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn sender_boost_count(mut self, value: i64) -> Self {
        self.sender_boost_count = Some(value);
        self
    }

    /// 设置发送者商业机器人。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn sender_business_bot(mut self, value: impl Into<User>) -> Self {
        self.sender_business_bot = Some(Box::new(value.into()));
        self
    }

    /// 设置发送者标签。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn sender_tag(mut self, value: impl Into<String>) -> Self {
        self.sender_tag = Some(value.into());
        self
    }

    /// 设置接收者用户。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn receiver_user(mut self, value: impl Into<User>) -> Self {
        self.receiver_user = Some(Box::new(value.into()));
        self
    }

    /// 设置临时消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn ephemeral_message_id(mut self, value: i64) -> Self {
        self.ephemeral_message_id = Some(value);
        self
    }

    /// 设置访客查询标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn guest_query_id(mut self, value: impl Into<String>) -> Self {
        self.guest_query_id = Some(value.into());
        self
    }

    /// 设置商业账户连接标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// 设置转发来源。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn forward_origin(mut self, value: impl Into<MessageOrigin>) -> Self {
        self.forward_origin = Some(Box::new(value.into()));
        self
    }

    /// 设置是否话题消息。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn is_topic_message(mut self, value: bool) -> Self {
        self.is_topic_message = Some(value);
        self
    }

    /// 设置是否自动转发。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn is_automatic_forward(mut self, value: bool) -> Self {
        self.is_automatic_forward = Some(value);
        self
    }

    /// 设置回复目标消息。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn reply_to_message(mut self, value: impl Into<Message>) -> Self {
        self.reply_to_message = Some(Box::new(value.into()));
        self
    }

    /// 设置外部回复。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn external_reply(mut self, value: impl Into<ExternalReplyInfo>) -> Self {
        self.external_reply = Some(Box::new(value.into()));
        self
    }

    /// 设置引用。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn quote(mut self, value: impl Into<TextQuote>) -> Self {
        self.quote = Some(Box::new(value.into()));
        self
    }

    /// 设置回复目标故事。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn reply_to_story(mut self, value: impl Into<Story>) -> Self {
        self.reply_to_story = Some(Box::new(value.into()));
        self
    }

    /// 设置回复目标清单任务标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn reply_to_checklist_task_id(mut self, value: i64) -> Self {
        self.reply_to_checklist_task_id = Some(value);
        self
    }

    /// 设置回复目标投票选项标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn reply_to_poll_option_id(mut self, value: impl Into<String>) -> Self {
        self.reply_to_poll_option_id = Some(value.into());
        self
    }

    /// 设置通过机器人。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn via_bot(mut self, value: impl Into<User>) -> Self {
        self.via_bot = Some(Box::new(value.into()));
        self
    }

    /// 设置访客机器人调用者用户。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn guest_bot_caller_user(mut self, value: impl Into<User>) -> Self {
        self.guest_bot_caller_user = Some(Box::new(value.into()));
        self
    }

    /// 设置访客机器人调用者聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn guest_bot_caller_chat(mut self, value: impl Into<Chat>) -> Self {
        self.guest_bot_caller_chat = Some(Box::new(value.into()));
        self
    }

    /// 设置编辑日期。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn edit_date(mut self, value: i64) -> Self {
        self.edit_date = Some(value);
        self
    }

    /// 设置有保护内容。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn has_protected_content(mut self, value: bool) -> Self {
        self.has_protected_content = Some(value);
        self
    }

    /// 设置是否来源离线。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn is_from_offline(mut self, value: bool) -> Self {
        self.is_from_offline = Some(value);
        self
    }

    /// 设置是否已支付帖子。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn is_paid_post(mut self, value: bool) -> Self {
        self.is_paid_post = Some(value);
        self
    }

    /// 设置媒体群组标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn media_group_id(mut self, value: impl Into<String>) -> Self {
        self.media_group_id = Some(value.into());
        self
    }

    /// 设置作者签名。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn author_signature(mut self, value: impl Into<String>) -> Self {
        self.author_signature = Some(value.into());
        self
    }

    /// 设置已支付Stars数量。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn paid_star_count(mut self, value: i64) -> Self {
        self.paid_star_count = Some(value);
        self
    }

    /// 设置文本内容。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    /// 设置文本实体，偏移和长度以 UTF-16 单元计数。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.entities = value.into();
        self
    }

    /// 设置链接预览选项。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn link_preview_options(mut self, value: impl Into<LinkPreviewOptions>) -> Self {
        self.link_preview_options = Some(Box::new(value.into()));
        self
    }

    /// 设置建议帖子信息。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn suggested_post_info(mut self, value: impl Into<SuggestedPostInfo>) -> Self {
        self.suggested_post_info = Some(Box::new(value.into()));
        self
    }

    /// 设置效果标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn effect_id(mut self, value: impl Into<String>) -> Self {
        self.effect_id = Some(value.into());
        self
    }

    /// 设置富文本消息。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn rich_message(mut self, value: impl Into<RichMessage>) -> Self {
        self.rich_message = Some(Box::new(value.into()));
        self
    }

    /// 设置动画。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn animation(mut self, value: impl Into<Animation>) -> Self {
        self.animation = Some(value.into());
        self
    }

    /// 设置音频。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn audio(mut self, value: impl Into<Audio>) -> Self {
        self.audio = Some(Box::new(value.into()));
        self
    }

    /// 设置文档。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn document(mut self, value: impl Into<Document>) -> Self {
        self.document = Some(value.into());
        self
    }

    /// 设置实时图片。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn live_photo(mut self, value: impl Into<LivePhoto>) -> Self {
        self.live_photo = Some(Box::new(value.into()));
        self
    }

    /// 设置已支付媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn paid_media(mut self, value: impl Into<PaidMediaInfo>) -> Self {
        self.paid_media = Some(Box::new(value.into()));
        self
    }

    /// 设置图片。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn photo(mut self, value: impl Into<Vec<PhotoSize>>) -> Self {
        self.photo = Some(value.into());
        self
    }

    /// 设置贴纸。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn sticker(mut self, value: impl Into<Sticker>) -> Self {
        self.sticker = Some(Box::new(value.into()));
        self
    }

    /// 设置故事。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn story(mut self, value: impl Into<Story>) -> Self {
        self.story = Some(Box::new(value.into()));
        self
    }

    /// 设置视频。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn video(mut self, value: impl Into<Video>) -> Self {
        self.video = Some(Box::new(value.into()));
        self
    }

    /// 设置视频短消息。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn video_note(mut self, value: impl Into<VideoNote>) -> Self {
        self.video_note = Some(Box::new(value.into()));
        self
    }

    /// 设置语音。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn voice(mut self, value: impl Into<Voice>) -> Self {
        self.voice = Some(Box::new(value.into()));
        self
    }

    /// 设置Widget。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn widget(mut self, value: impl Into<Widget>) -> Self {
        self.widget = Some(Box::new(value.into()));
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置展示媒体说明上方媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// 设置有媒体剧透。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn has_media_spoiler(mut self, value: bool) -> Self {
        self.has_media_spoiler = Some(value);
        self
    }

    /// 设置清单。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn checklist(mut self, value: impl Into<Checklist>) -> Self {
        self.checklist = Some(Box::new(value.into()));
        self
    }

    /// 设置联系人。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn contact(mut self, value: impl Into<Contact>) -> Self {
        self.contact = Some(Box::new(value.into()));
        self
    }

    /// 设置骰子。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn dice(mut self, value: impl Into<Dice>) -> Self {
        self.dice = Some(Box::new(value.into()));
        self
    }

    /// 设置游戏。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn game(mut self, value: impl Into<Game>) -> Self {
        self.game = Some(Box::new(value.into()));
        self
    }

    /// 设置投票。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn poll(mut self, value: impl Into<Poll>) -> Self {
        self.poll = Some(Box::new(value.into()));
        self
    }

    /// 设置场所。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn venue(mut self, value: impl Into<Venue>) -> Self {
        self.venue = Some(Box::new(value.into()));
        self
    }

    /// 设置位置。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn location(mut self, value: impl Into<Location>) -> Self {
        self.location = Some(Box::new(value.into()));
        self
    }

    /// 设置新聊天成员。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn new_chat_members(mut self, value: impl Into<Vec<User>>) -> Self {
        self.new_chat_members = Some(value.into());
        self
    }

    /// 设置已离开聊天成员。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn left_chat_member(mut self, value: impl Into<User>) -> Self {
        self.left_chat_member = Some(Box::new(value.into()));
        self
    }

    /// 设置聊天所有者已离开。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn chat_owner_left(mut self, value: impl Into<ChatOwnerLeft>) -> Self {
        self.chat_owner_left = Some(Box::new(value.into()));
        self
    }

    /// 设置聊天所有者变更。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn chat_owner_changed(mut self, value: impl Into<ChatOwnerChanged>) -> Self {
        self.chat_owner_changed = Some(Box::new(value.into()));
        self
    }

    /// 设置新聊天标题。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn new_chat_title(mut self, value: impl Into<String>) -> Self {
        self.new_chat_title = Some(value.into());
        self
    }

    /// 设置新聊天图片。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn new_chat_photo(mut self, value: impl Into<Vec<PhotoSize>>) -> Self {
        self.new_chat_photo = Some(value.into());
        self
    }

    /// 设置删除聊天图片。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn delete_chat_photo(mut self, value: bool) -> Self {
        self.delete_chat_photo = Some(value);
        self
    }

    /// 设置群组聊天已创建。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn group_chat_created(mut self, value: bool) -> Self {
        self.group_chat_created = Some(value);
        self
    }

    /// 设置超级群组聊天已创建。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn supergroup_chat_created(mut self, value: bool) -> Self {
        self.supergroup_chat_created = Some(value);
        self
    }

    /// 设置频道聊天已创建。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn channel_chat_created(mut self, value: bool) -> Self {
        self.channel_chat_created = Some(value);
        self
    }

    /// 设置消息自动删除计时器变更。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn message_auto_delete_timer_changed(
        mut self,
        value: impl Into<MessageAutoDeleteTimerChanged>,
    ) -> Self {
        self.message_auto_delete_timer_changed = Some(Box::new(value.into()));
        self
    }

    /// 设置迁移目标聊天标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn migrate_to_chat_id(mut self, value: i64) -> Self {
        self.migrate_to_chat_id = Some(value);
        self
    }

    /// 设置迁移来源聊天标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn migrate_from_chat_id(mut self, value: i64) -> Self {
        self.migrate_from_chat_id = Some(value);
        self
    }

    /// 设置置顶消息。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn pinned_message(mut self, value: impl Into<MaybeInaccessibleMessage>) -> Self {
        self.pinned_message = Some(Box::new(value.into()));
        self
    }

    /// 设置发票。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn invoice(mut self, value: impl Into<Invoice>) -> Self {
        self.invoice = Some(Box::new(value.into()));
        self
    }

    /// 设置成功支付。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn successful_payment(mut self, value: impl Into<SuccessfulPayment>) -> Self {
        self.successful_payment = Some(Box::new(value.into()));
        self
    }

    /// 设置退款支付。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn refunded_payment(mut self, value: impl Into<RefundedPayment>) -> Self {
        self.refunded_payment = Some(Box::new(value.into()));
        self
    }

    /// 设置用户已分享。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn users_shared(mut self, value: impl Into<UsersShared>) -> Self {
        self.users_shared = Some(Box::new(value.into()));
        self
    }

    /// 设置聊天已分享。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn chat_shared(mut self, value: impl Into<ChatShared>) -> Self {
        self.chat_shared = Some(Box::new(value.into()));
        self
    }

    /// 设置礼物。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn gift(mut self, value: impl Into<GiftInfo>) -> Self {
        self.gift = Some(Box::new(value.into()));
        self
    }

    /// 设置唯一礼物。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn unique_gift(mut self, value: impl Into<UniqueGiftInfo>) -> Self {
        self.unique_gift = Some(Box::new(value.into()));
        self
    }

    /// 设置礼物升级已发送。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn gift_upgrade_sent(mut self, value: impl Into<GiftInfo>) -> Self {
        self.gift_upgrade_sent = Some(Box::new(value.into()));
        self
    }

    /// 设置已连接网站。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn connected_website(mut self, value: impl Into<String>) -> Self {
        self.connected_website = Some(value.into());
        self
    }

    /// 设置写入访问允许。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn write_access_allowed(mut self, value: impl Into<WriteAccessAllowed>) -> Self {
        self.write_access_allowed = Some(Box::new(value.into()));
        self
    }

    /// 设置Passport数据。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn passport_data(mut self, value: impl Into<PassportData>) -> Self {
        self.passport_data = Some(Box::new(value.into()));
        self
    }

    /// 设置接近提醒触发。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn proximity_alert_triggered(mut self, value: impl Into<ProximityAlertTriggered>) -> Self {
        self.proximity_alert_triggered = Some(Box::new(value.into()));
        self
    }

    /// 设置助推已添加。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn boost_added(mut self, value: impl Into<ChatBoostAdded>) -> Self {
        self.boost_added = Some(Box::new(value.into()));
        self
    }

    /// 设置聊天背景设置。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn chat_background_set(mut self, value: impl Into<ChatBackground>) -> Self {
        self.chat_background_set = Some(Box::new(value.into()));
        self
    }

    /// 设置清单任务已完成。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn checklist_tasks_done(mut self, value: impl Into<ChecklistTasksDone>) -> Self {
        self.checklist_tasks_done = Some(Box::new(value.into()));
        self
    }

    /// 设置清单任务已添加。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn checklist_tasks_added(mut self, value: impl Into<ChecklistTasksAdded>) -> Self {
        self.checklist_tasks_added = Some(Box::new(value.into()));
        self
    }

    /// 设置社区聊天已添加。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn community_chat_added(mut self, value: impl Into<CommunityChatAdded>) -> Self {
        self.community_chat_added = Some(Box::new(value.into()));
        self
    }

    /// 设置社区聊天已加入。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn community_chat_joined(mut self, value: impl Into<CommunityChatJoined>) -> Self {
        self.community_chat_joined = Some(Box::new(value.into()));
        self
    }

    /// 设置社区聊天已移除。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn community_chat_removed(mut self, value: impl Into<CommunityChatRemoved>) -> Self {
        self.community_chat_removed = Some(Box::new(value.into()));
        self
    }

    /// 设置私信消息价格变更。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn direct_message_price_changed(
        mut self,
        value: impl Into<DirectMessagePriceChanged>,
    ) -> Self {
        self.direct_message_price_changed = Some(Box::new(value.into()));
        self
    }

    /// 设置论坛话题已创建。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn forum_topic_created(mut self, value: impl Into<ForumTopicCreated>) -> Self {
        self.forum_topic_created = Some(Box::new(value.into()));
        self
    }

    /// 设置论坛话题已编辑。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn forum_topic_edited(mut self, value: impl Into<ForumTopicEdited>) -> Self {
        self.forum_topic_edited = Some(Box::new(value.into()));
        self
    }

    /// 设置论坛话题已关闭。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn forum_topic_closed(mut self, value: impl Into<ForumTopicClosed>) -> Self {
        self.forum_topic_closed = Some(Box::new(value.into()));
        self
    }

    /// 设置论坛话题已重开。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn forum_topic_reopened(mut self, value: impl Into<ForumTopicReopened>) -> Self {
        self.forum_topic_reopened = Some(Box::new(value.into()));
        self
    }

    /// 设置默认话题隐藏。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn general_forum_topic_hidden(mut self, value: impl Into<GeneralForumTopicHidden>) -> Self {
        self.general_forum_topic_hidden = Some(Box::new(value.into()));
        self
    }

    /// 设置默认话题已显示。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn general_forum_topic_unhidden(
        mut self,
        value: impl Into<GeneralForumTopicUnhidden>,
    ) -> Self {
        self.general_forum_topic_unhidden = Some(Box::new(value.into()));
        self
    }

    /// 设置赠送活动已创建。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn giveaway_created(mut self, value: impl Into<GiveawayCreated>) -> Self {
        self.giveaway_created = Some(Box::new(value.into()));
        self
    }

    /// 设置赠送活动。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn giveaway(mut self, value: impl Into<Giveaway>) -> Self {
        self.giveaway = Some(Box::new(value.into()));
        self
    }

    /// 设置赠送活动获奖者。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn giveaway_winners(mut self, value: impl Into<GiveawayWinners>) -> Self {
        self.giveaway_winners = Some(Box::new(value.into()));
        self
    }

    /// 设置赠送活动已完成。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn giveaway_completed(mut self, value: impl Into<GiveawayCompleted>) -> Self {
        self.giveaway_completed = Some(Box::new(value.into()));
        self
    }

    /// 设置受管理机器人已创建。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn managed_bot_created(mut self, value: impl Into<ManagedBotCreated>) -> Self {
        self.managed_bot_created = Some(Box::new(value.into()));
        self
    }

    /// 设置已支付消息价格变更。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn paid_message_price_changed(mut self, value: impl Into<PaidMessagePriceChanged>) -> Self {
        self.paid_message_price_changed = Some(Box::new(value.into()));
        self
    }

    /// 设置已支付消息已豁免。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn paid_messages_waived(mut self, value: impl Into<PaidMessagesWaived>) -> Self {
        self.paid_messages_waived = Some(Box::new(value.into()));
        self
    }

    /// 设置投票选项已添加。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn poll_option_added(mut self, value: impl Into<PollOptionAdded>) -> Self {
        self.poll_option_added = Some(Box::new(value.into()));
        self
    }

    /// 设置投票选项已删除。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn poll_option_deleted(mut self, value: impl Into<PollOptionDeleted>) -> Self {
        self.poll_option_deleted = Some(Box::new(value.into()));
        self
    }

    /// 设置建议帖子已批准。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn suggested_post_approved(mut self, value: impl Into<SuggestedPostApproved>) -> Self {
        self.suggested_post_approved = Some(Box::new(value.into()));
        self
    }

    /// 设置建议帖子审批失败。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn suggested_post_approval_failed(
        mut self,
        value: impl Into<SuggestedPostApprovalFailed>,
    ) -> Self {
        self.suggested_post_approval_failed = Some(Box::new(value.into()));
        self
    }

    /// 设置建议帖子已拒绝。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn suggested_post_declined(mut self, value: impl Into<SuggestedPostDeclined>) -> Self {
        self.suggested_post_declined = Some(Box::new(value.into()));
        self
    }

    /// 设置建议帖子已支付。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn suggested_post_paid(mut self, value: impl Into<SuggestedPostPaid>) -> Self {
        self.suggested_post_paid = Some(Box::new(value.into()));
        self
    }

    /// 设置建议帖子退款。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn suggested_post_refunded(mut self, value: impl Into<SuggestedPostRefunded>) -> Self {
        self.suggested_post_refunded = Some(Box::new(value.into()));
        self
    }

    /// 设置TON钱包转移。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn ton_wallet_transfer(mut self, value: impl Into<TonWalletTransfer>) -> Self {
        self.ton_wallet_transfer = Some(Box::new(value.into()));
        self
    }

    /// 设置视频聊天已预约。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn video_chat_scheduled(mut self, value: impl Into<VideoChatScheduled>) -> Self {
        self.video_chat_scheduled = Some(Box::new(value.into()));
        self
    }

    /// 设置视频聊天已开始。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn video_chat_started(mut self, value: impl Into<VideoChatStarted>) -> Self {
        self.video_chat_started = Some(Box::new(value.into()));
        self
    }

    /// 设置视频聊天已结束。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn video_chat_ended(mut self, value: impl Into<VideoChatEnded>) -> Self {
        self.video_chat_ended = Some(Box::new(value.into()));
        self
    }

    /// 设置视频聊天参与者已邀请。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn video_chat_participants_invited(
        mut self,
        value: impl Into<VideoChatParticipantsInvited>,
    ) -> Self {
        self.video_chat_participants_invited = Some(Box::new(value.into()));
        self
    }

    /// 设置Web应用数据。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn web_app_data(mut self, value: impl Into<WebAppData>) -> Self {
        self.web_app_data = Some(value.into());
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#message>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl BotCommand {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#botcommand>。
    pub fn new(command: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            command: command.into(),
            description: description.into(),
            is_ephemeral: None,
        }
    }

    /// 设置是否仅用于临时消息。
    /// 官方文档：<https://core.telegram.org/bots/api#botcommand>。
    pub fn is_ephemeral(mut self, value: bool) -> Self {
        self.is_ephemeral = Some(value);
        self
    }
}

impl User {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#user>。
    pub fn new(id: i64, is_bot: bool, first_name: impl Into<String>) -> Self {
        Self {
            id,
            is_bot,
            first_name: first_name.into(),
            last_name: None,
            username: None,
            language_code: None,
            is_premium: None,
            added_to_attachment_menu: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置姓氏。
    /// 官方文档：<https://core.telegram.org/bots/api#user>。
    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.last_name = Some(value.into());
        self
    }

    /// 设置用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#user>。
    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.username = Some(value.into());
        self
    }

    /// 设置语言代码。
    /// 官方文档：<https://core.telegram.org/bots/api#user>。
    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.language_code = Some(value.into());
        self
    }

    /// 设置是否Premium。
    /// 官方文档：<https://core.telegram.org/bots/api#user>。
    pub fn is_premium(mut self, value: bool) -> Self {
        self.is_premium = Some(value);
        self
    }

    /// 设置已添加目标附件菜单。
    /// 官方文档：<https://core.telegram.org/bots/api#user>。
    pub fn added_to_attachment_menu(mut self, value: bool) -> Self {
        self.added_to_attachment_menu = Some(value);
        self
    }
}

impl Chat {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#chat>。
    pub fn new(id: i64, r#type: impl Into<String>) -> Self {
        Self {
            id,
            kind: r#type.into(),
            title: None,
            username: None,
            first_name: None,
            last_name: None,
            is_forum: None,
            is_direct_messages: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置标题。
    /// 官方文档：<https://core.telegram.org/bots/api#chat>。
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// 设置用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#chat>。
    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.username = Some(value.into());
        self
    }

    /// 设置名字。
    /// 官方文档：<https://core.telegram.org/bots/api#chat>。
    pub fn first_name(mut self, value: impl Into<String>) -> Self {
        self.first_name = Some(value.into());
        self
    }

    /// 设置姓氏。
    /// 官方文档：<https://core.telegram.org/bots/api#chat>。
    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.last_name = Some(value.into());
        self
    }

    /// 设置是否论坛。
    /// 官方文档：<https://core.telegram.org/bots/api#chat>。
    pub fn is_forum(mut self, value: bool) -> Self {
        self.is_forum = Some(value);
        self
    }

    /// 设置是否私信消息。
    /// 官方文档：<https://core.telegram.org/bots/api#chat>。
    pub fn is_direct_messages(mut self, value: bool) -> Self {
        self.is_direct_messages = Some(value);
        self
    }
}

impl ReplyParameters {
    /// 设置消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#replyparameters>。
    pub fn message_id(mut self, value: i64) -> Self {
        self.message_id = Some(value);
        self
    }
}

impl ReplyParameters {
    /// 设置临时消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#replyparameters>。
    pub fn ephemeral_message_id(mut self, value: i64) -> Self {
        self.ephemeral_message_id = Some(value);
        self
    }
}

impl ReplyParameters {
    /// 设置引用。
    /// 官方文档：<https://core.telegram.org/bots/api#replyparameters>。
    pub fn quote(mut self, value: impl Into<String>) -> Self {
        self.quote = Some(value.into());
        self
    }
}

impl ReplyParameters {
    /// 设置引用解析模式。
    /// 官方文档：<https://core.telegram.org/bots/api#replyparameters>。
    pub fn quote_parse_mode(mut self, value: impl Into<String>) -> Self {
        self.quote_parse_mode = Some(value.into());
        self
    }
}

impl ReplyParameters {
    /// 设置引用entities。
    /// 官方文档：<https://core.telegram.org/bots/api#replyparameters>。
    pub fn quote_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.quote_entities = Some(value.into());
        self
    }
}

impl ReplyParameters {
    /// 设置引用富文本文本。
    /// 官方文档：<https://core.telegram.org/bots/api#replyparameters>。
    pub fn quote_rich_texts(mut self, value: impl Into<Vec<RichText>>) -> Self {
        self.quote_rich_texts = Some(value.into());
        self
    }
}

impl ReplyParameters {
    /// 设置引用位置。
    /// 官方文档：<https://core.telegram.org/bots/api#replyparameters>。
    pub fn quote_position(mut self, value: i64) -> Self {
        self.quote_position = Some(value);
        self
    }
}

impl ReplyParameters {
    /// 设置清单任务标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#replyparameters>。
    pub fn checklist_task_id(mut self, value: i64) -> Self {
        self.checklist_task_id = Some(value);
        self
    }
}

impl ReplyParameters {
    /// 设置投票选项标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#replyparameters>。
    pub fn poll_option_id(mut self, value: impl Into<String>) -> Self {
        self.poll_option_id = Some(value.into());
        self
    }
}

impl File {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#file>。
    pub fn new(file_id: impl Into<String>, file_unique_id: impl Into<String>) -> Self {
        Self {
            file_id: file_id.into(),
            file_unique_id: file_unique_id.into(),
            file_size: None,
            file_path: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置文件大小（字节）。
    /// 官方文档：<https://core.telegram.org/bots/api#file>。
    pub fn file_size(mut self, value: u64) -> Self {
        self.file_size = Some(value);
        self
    }

    /// 设置文件路径。
    /// 官方文档：<https://core.telegram.org/bots/api#file>。
    pub fn file_path(mut self, value: impl Into<String>) -> Self {
        self.file_path = Some(value.into());
        self
    }
}

mod business;
mod tags;
pub use business::*;
mod chats;
pub use chats::*;
mod common;
pub use common::*;
mod games;
pub use games::*;
mod gifts;
pub use gifts::*;
mod inline;
pub use inline::*;
mod keyboard;
pub use keyboard::*;
mod media;
pub use media::*;
mod messages;
pub use messages::*;
mod passport;
pub use passport::*;
mod payments;
pub use payments::*;
mod rich;
pub use rich::*;
mod stickers;
pub use stickers::*;
mod stories;
pub use stories::*;
mod widgets;
pub use widgets::*;

impl Update {
    pub(crate) fn event_ref(&self, field: &str) -> Option<&(dyn Any + Send + Sync)> {
        match field {
            "message" => self
                .message
                .as_ref()
                .map(|event| event as &(dyn Any + Send + Sync)),
            "edited_message" => self
                .edited_message
                .as_ref()
                .map(|event| event as &(dyn Any + Send + Sync)),
            "channel_post" => self
                .channel_post
                .as_ref()
                .map(|event| event as &(dyn Any + Send + Sync)),
            "edited_channel_post" => self
                .edited_channel_post
                .as_ref()
                .map(|event| event as &(dyn Any + Send + Sync)),
            "callback_query" => self
                .callback_query
                .as_ref()
                .map(|event| event as &(dyn Any + Send + Sync)),
            "business_connection" => self
                .business_connection
                .as_deref()
                .map(|event| event as &(dyn Any + Send + Sync)),
            "business_message" => self
                .business_message
                .as_deref()
                .map(|event| event as &(dyn Any + Send + Sync)),
            "edited_business_message" => self
                .edited_business_message
                .as_deref()
                .map(|event| event as &(dyn Any + Send + Sync)),
            "deleted_business_messages" => self
                .deleted_business_messages
                .as_deref()
                .map(|event| event as &(dyn Any + Send + Sync)),
            "guest_message" => self
                .guest_message
                .as_deref()
                .map(|event| event as &(dyn Any + Send + Sync)),
            "message_reaction" => self
                .message_reaction
                .as_deref()
                .map(|event| event as &(dyn Any + Send + Sync)),
            "message_reaction_count" => self
                .message_reaction_count
                .as_deref()
                .map(|event| event as &(dyn Any + Send + Sync)),
            "inline_query" => self
                .inline_query
                .as_deref()
                .map(|event| event as &(dyn Any + Send + Sync)),
            "chosen_inline_result" => self
                .chosen_inline_result
                .as_deref()
                .map(|event| event as &(dyn Any + Send + Sync)),
            "widget_query" => self
                .widget_query
                .as_deref()
                .map(|event| event as &(dyn Any + Send + Sync)),
            "shared_widget_query" => self
                .shared_widget_query
                .as_deref()
                .map(|event| event as &(dyn Any + Send + Sync)),
            "shipping_query" => self
                .shipping_query
                .as_deref()
                .map(|event| event as &(dyn Any + Send + Sync)),
            "pre_checkout_query" => self
                .pre_checkout_query
                .as_deref()
                .map(|event| event as &(dyn Any + Send + Sync)),
            "purchased_paid_media" => self
                .purchased_paid_media
                .as_deref()
                .map(|event| event as &(dyn Any + Send + Sync)),
            "poll" => self
                .poll
                .as_deref()
                .map(|event| event as &(dyn Any + Send + Sync)),
            "poll_answer" => self
                .poll_answer
                .as_deref()
                .map(|event| event as &(dyn Any + Send + Sync)),
            "my_chat_member" => self
                .my_chat_member
                .as_deref()
                .map(|event| event as &(dyn Any + Send + Sync)),
            "chat_member" => self
                .chat_member
                .as_deref()
                .map(|event| event as &(dyn Any + Send + Sync)),
            "chat_join_request" => self
                .chat_join_request
                .as_deref()
                .map(|event| event as &(dyn Any + Send + Sync)),
            "chat_boost" => self
                .chat_boost
                .as_deref()
                .map(|event| event as &(dyn Any + Send + Sync)),
            "removed_chat_boost" => self
                .removed_chat_boost
                .as_deref()
                .map(|event| event as &(dyn Any + Send + Sync)),
            "managed_bot" => self
                .managed_bot
                .as_deref()
                .map(|event| event as &(dyn Any + Send + Sync)),
            "subscription" => self
                .subscription
                .as_deref()
                .map(|event| event as &(dyn Any + Send + Sync)),
            "stopped_message_generation" => self
                .stopped_message_generation
                .as_deref()
                .map(|event| event as &(dyn Any + Send + Sync)),
            _ => self
                .extra
                .get(field)
                .filter(|event| !event.is_null())
                .map(|event| event as &(dyn Any + Send + Sync)),
        }
    }
}

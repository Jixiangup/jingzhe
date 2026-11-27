use crate::files::CollectAttachments;
use crate::{
    Attachment, ChatId, EditMessageResult, EphemeralMessageParameters, Error, InlineKeyboard,
    InlineQueryResult, InputChecklist, InputMedia, InputRichMessage, LinkPreviewOptions, Message,
    MessageEntity, MessageId, Method, ParseMode, Poll, ReactionType, ReplyMarkup, ReplyParameters,
    Request, Result, SentGuestMessage, SuggestedPostParameters,
};
use serde::{Deserialize, Serialize};

/// 发送文字消息，默认纯文本，无隐式格式化。
/// 官方文档：<https://core.telegram.org/bots/api#sendmessage>。
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct SendMessage {
    #[serde(skip_serializing_if = "Option::is_none")]
    chat_id: Option<ChatId>,
    text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_markup: Option<ReplyMarkup>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_parameters: Option<ReplyParameters>,
    #[serde(skip_serializing_if = "Option::is_none")]
    disable_notification: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    protect_content: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    message_thread_id: Option<i64>,
    /// 商业账户连接标识符。
    #[serde(skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    /// 频道私信话题标识符。
    #[serde(skip_serializing_if = "Option::is_none")]
    direct_messages_topic_id: Option<i64>,
    /// 临时消息的接收者及回调参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    ephemeral_message_parameters: Option<EphemeralMessageParameters>,
    /// 文本实体，偏移和长度以 UTF-16 单元计数。
    #[serde(skip_serializing_if = "Option::is_none")]
    entities: Option<Vec<MessageEntity>>,
    /// 链接预览选项。
    #[serde(skip_serializing_if = "Option::is_none")]
    link_preview_options: Option<LinkPreviewOptions>,
    /// 是否允许付费广播，启用后可能扣除 Stars。
    #[serde(skip_serializing_if = "Option::is_none")]
    allow_paid_broadcast: Option<bool>,
    /// 消息效果标识符。
    #[serde(skip_serializing_if = "Option::is_none")]
    message_effect_id: Option<String>,
    /// 建议帖子参数。
    #[serde(skip_serializing_if = "Option::is_none")]
    suggested_post_parameters: Option<SuggestedPostParameters>,
}

impl SendMessage {
    /// 指定聊天与文本，构造不联网；文本不能为空且最多 4096 个字符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendmessage>。
    pub fn new(chat_id: impl Into<ChatId>, text: impl Into<String>) -> Self {
        Self::for_target(Some(chat_id.into()), text.into())
    }

    /// 回答回调查询并发送临时消息，无需指定聊天目标。
    /// 官方文档：<https://core.telegram.org/bots/api#sendmessage>。
    pub fn ephemeral(text: impl Into<String>, parameters: EphemeralMessageParameters) -> Self {
        Self::for_target(None, text.into()).ephemeral_message_parameters(parameters)
    }

    fn for_target(chat_id: Option<ChatId>, text: String) -> Self {
        Self {
            business_connection_id: None,
            direct_messages_topic_id: None,
            ephemeral_message_parameters: None,
            entities: None,
            link_preview_options: None,
            allow_paid_broadcast: None,
            message_effect_id: None,
            suggested_post_parameters: None,

            chat_id,
            text,
            parse_mode: None,
            reply_markup: None,
            reply_parameters: None,
            disable_notification: None,
            protect_content: None,
            message_thread_id: None,
        }
    }

    setters! { "https://core.telegram.org/bots/api#sendmessage";
        parse_mode: ParseMode => "显式设置格式化模式。",
        reply_parameters: ReplyParameters => "显式选择被回复的消息。",
        disable_notification: bool => "是否静默发送。",
        protect_content: bool => "是否保护消息内容。",
        message_thread_id: i64 => "选择论坛话题。"
    }

    /// 设置内联键盘、回复键盘、移除键盘或强制回复提示，不产生网络请求。
    /// 官方文档：<https://core.telegram.org/bots/api#sendmessage>。
    pub fn reply_markup(mut self, markup: impl Into<ReplyMarkup>) -> Self {
        self.reply_markup = Some(markup.into());
        self
    }
}

impl Request for SendMessage {
    type Response = Message;
    const METHOD: Method = Method::SendMessage;

    fn validate(&self) -> Result<()> {
        if self.chat_id.is_none() && self.ephemeral_message_parameters.is_none() {
            return Err(Error::InvalidParameter {
                message: "发送消息需要聊天目标，或通过 ephemeral 指定临时消息参数",
            });
        }
        validate_text(&self.text, self.parse_mode.is_none())
    }
}

/// 编辑普通消息或内联消息的文字。
/// 官方文档：<https://core.telegram.org/bots/api#editmessagetext>。
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct EditMessageText {
    #[serde(skip_serializing_if = "Option::is_none")]
    chat_id: Option<ChatId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    message_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    inline_message_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_markup: Option<InlineKeyboard>,
    /// 商业账户连接标识符。
    #[serde(skip_serializing_if = "Option::is_none")]
    business_connection_id: Option<String>,
    /// 文本实体，偏移和长度以 UTF-16 单元计数。
    #[serde(skip_serializing_if = "Option::is_none")]
    entities: Option<Vec<MessageEntity>>,
    /// 链接预览选项。
    #[serde(skip_serializing_if = "Option::is_none")]
    link_preview_options: Option<LinkPreviewOptions>,
    /// 富文本消息。
    #[serde(skip_serializing_if = "Option::is_none")]
    rich_message: Option<InputRichMessage>,
}

impl EditMessageText {
    /// 选择聊天中的消息并指定新文字。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagetext>。
    pub fn new(chat_id: impl Into<ChatId>, message_id: i64, text: impl Into<String>) -> Self {
        Self {
            business_connection_id: None,
            entities: None,
            link_preview_options: None,
            rich_message: None,

            chat_id: Some(chat_id.into()),
            message_id: Some(message_id),
            inline_message_id: None,
            text: Some(text.into()),
            parse_mode: None,
            reply_markup: None,
        }
    }

    /// 按内联消息 ID 指定目标。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagetext>。
    pub fn inline(inline_message_id: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            business_connection_id: None,
            entities: None,
            link_preview_options: None,
            rich_message: None,

            chat_id: None,
            message_id: None,
            inline_message_id: Some(inline_message_id.into()),
            text: Some(text.into()),
            parse_mode: None,
            reply_markup: None,
        }
    }

    setters! { "https://core.telegram.org/bots/api#editmessagetext";
        parse_mode: ParseMode => "显式设置文本格式。",
        reply_markup: InlineKeyboard => "替换内联键盘。"
    }
}

impl Request for EditMessageText {
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.rich_message.collect("/rich_message", &mut attachments);
        attachments
    }

    type Response = EditMessageResult;
    const METHOD: Method = Method::EditMessageText;

    fn validate(&self) -> Result<()> {
        match (&self.text, &self.rich_message) {
            (Some(text), None) => validate_text(text, self.parse_mode.is_none()),
            (None, Some(rich_message)) => rich_message.validate(),
            _ => Err(Error::InvalidParameter {
                message: "编辑消息需要且只能指定 text 或 rich_message，请选择普通文字或富消息",
            }),
        }
    }
}

/// 删除消息；权限与删除时间限制由 Telegram 校验。
/// 官方文档：<https://core.telegram.org/bots/api#deletemessage>。
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct DeleteMessage {
    chat_id: ChatId,
    message_id: i64,
}

impl DeleteMessage {
    /// 指定要删除的消息。
    /// 官方文档：<https://core.telegram.org/bots/api#deletemessage>。
    pub fn new(chat_id: impl Into<ChatId>, message_id: i64) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_id,
        }
    }
}

impl Request for DeleteMessage {
    type Response = bool;
    const METHOD: Method = Method::DeleteMessage;
}

/// 回答按钮回调，结束客户端加载状态或展示提示。
/// 官方文档：<https://core.telegram.org/bots/api#answercallbackquery>。
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct AnswerCallbackQuery {
    pub(crate) callback_query_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    show_alert: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    cache_time: Option<u32>,
}

impl AnswerCallbackQuery {
    /// 指定要回答的回调 ID。
    /// 官方文档：<https://core.telegram.org/bots/api#answercallbackquery>。
    pub fn new(callback_query_id: impl Into<String>) -> Self {
        Self {
            callback_query_id: callback_query_id.into(),
            text: None,
            show_alert: None,
            url: None,
            cache_time: None,
        }
    }

    string_setters! { "https://core.telegram.org/bots/api#answercallbackquery";
        text => "设置不超过 200 个字符的提示。",
        url => "设置官方支持的跳转 URL。"
    }
    setters! { "https://core.telegram.org/bots/api#answercallbackquery";
        show_alert: bool => "是否显示弹窗。",
        cache_time: u32 => "客户端缓存答案的秒数。"
    }
}

impl Request for AnswerCallbackQuery {
    type Response = bool;
    const METHOD: Method = Method::AnswerCallbackQuery;

    fn validate(&self) -> Result<()> {
        if self.callback_query_id.is_empty()
            || self
                .text
                .as_ref()
                .is_some_and(|text| text.chars().count() > 200)
        {
            return Err(Error::InvalidParameter {
                message: "回调 ID 不能为空，提示文字不能超过 200 个字符",
            });
        }
        Ok(())
    }
}

fn validate_text(text: &str, plain_text: bool) -> Result<()> {
    // 格式化标记不计入官方解析后的长度，含标记的文本交由 Telegram 校验长度。
    if text.is_empty() || (plain_text && text.chars().count() > 4096) {
        return Err(Error::InvalidParameter {
            message: "消息文字必须为 1–4096 个字符，请检查文本内容",
        });
    }
    Ok(())
}

impl SendMessage {
    /// 设置商业账户连接标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendmessage>。
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// 设置频道私信话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendmessage>。
    pub fn direct_messages_topic_id(mut self, value: i64) -> Self {
        self.direct_messages_topic_id = Some(value);
        self
    }

    /// 设置临时消息的接收者及回调参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendmessage>。
    pub fn ephemeral_message_parameters(
        mut self,
        value: impl Into<EphemeralMessageParameters>,
    ) -> Self {
        self.ephemeral_message_parameters = Some(value.into());
        self
    }

    /// 设置文本实体，偏移和长度以 UTF-16 单元计数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendmessage>。
    pub fn entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.entities = Some(value.into());
        self
    }

    /// 设置链接预览选项。
    /// 官方文档：<https://core.telegram.org/bots/api#sendmessage>。
    pub fn link_preview_options(mut self, value: impl Into<LinkPreviewOptions>) -> Self {
        self.link_preview_options = Some(value.into());
        self
    }

    /// 设置是否允许付费广播，启用后可能扣除 Stars。
    /// 官方文档：<https://core.telegram.org/bots/api#sendmessage>。
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// 设置消息效果标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendmessage>。
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// 设置建议帖子参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendmessage>。
    pub fn suggested_post_parameters(mut self, value: impl Into<SuggestedPostParameters>) -> Self {
        self.suggested_post_parameters = Some(value.into());
        self
    }
}

impl EditMessageText {
    /// 设置商业账户连接标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagetext>。
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// 设置文本实体，偏移和长度以 UTF-16 单元计数。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagetext>。
    pub fn entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.entities = Some(value.into());
        self
    }

    /// 设置链接预览选项。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagetext>。
    pub fn link_preview_options(mut self, value: impl Into<LinkPreviewOptions>) -> Self {
        self.link_preview_options = Some(value.into());
        self
    }

    /// 设置富文本消息。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagetext>。
    pub fn rich_message(mut self, value: impl Into<InputRichMessage>) -> Self {
        self.text = None;
        self.rich_message = Some(value.into());
        self
    }
}

/// 回答访客查询请求。
/// 官方文档：<https://core.telegram.org/bots/api#answerguestquery>。
#[derive(Clone, Serialize, Deserialize)]
pub struct AnswerGuestQuery {
    /// 访客查询标识符。
    guest_query_id: String,
    /// 查询结果。
    result: Box<InlineQueryResult>,
}

impl std::fmt::Debug for AnswerGuestQuery {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AnswerGuestQuery")
            .finish_non_exhaustive()
    }
}

impl AnswerGuestQuery {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#answerguestquery>。
    pub fn new(guest_query_id: impl Into<String>, result: impl Into<InlineQueryResult>) -> Self {
        Self {
            guest_query_id: guest_query_id.into(),
            result: Box::new(result.into()),
        }
    }
}

impl Request for AnswerGuestQuery {
    type Response = SentGuestMessage;
    const METHOD: Method = Method::AnswerGuestQuery;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.result.collect("/result", &mut attachments);
        attachments
    }
}

/// 批准建议帖子请求。
/// 官方文档：<https://core.telegram.org/bots/api#approvesuggestedpost>。
#[derive(Clone, Serialize, Deserialize)]
pub struct ApproveSuggestedPost {
    /// 聊天标识符或公开用户名。
    chat_id: i64,
    /// 消息标识符。
    message_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 发送日期。
    send_date: Option<i64>,
}

impl std::fmt::Debug for ApproveSuggestedPost {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ApproveSuggestedPost")
            .finish_non_exhaustive()
    }
}

impl ApproveSuggestedPost {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#approvesuggestedpost>。
    pub fn new(chat_id: i64, message_id: i64) -> Self {
        Self {
            chat_id,
            message_id,
            send_date: None,
        }
    }

    /// 设置发送日期。
    /// 官方文档：<https://core.telegram.org/bots/api#approvesuggestedpost>。
    pub fn send_date(mut self, value: i64) -> Self {
        self.send_date = Some(value);
        self
    }
}

impl Request for ApproveSuggestedPost {
    type Response = bool;
    const METHOD: Method = Method::ApproveSuggestedPost;
}

/// 复制消息请求。
/// 官方文档：<https://core.telegram.org/bots/api#copymessage>。
#[derive(Clone, Serialize, Deserialize)]
pub struct CopyMessage {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 消息所属的话题标识符。
    message_thread_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 频道私信话题标识符。
    direct_messages_topic_id: Option<i64>,
    /// 来源聊天标识符。
    from_chat_id: ChatId,
    /// 消息标识符。
    message_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 视频开始时间戳。
    video_start_timestamp: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    caption: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 文本格式，支持 HTML 或 MarkdownV2。
    parse_mode: Option<ParseMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 媒体说明中的文本实体。
    caption_entities: Option<Vec<MessageEntity>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 展示媒体说明上方媒体。
    show_caption_above_media: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 是否静默发送。
    disable_notification: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 是否保护消息内容。
    protect_content: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 是否允许付费广播，启用后可能扣除 Stars。
    allow_paid_broadcast: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 消息效果标识符。
    message_effect_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 建议帖子参数。
    suggested_post_parameters: Option<Box<SuggestedPostParameters>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 被回复消息及引用参数。
    reply_parameters: Option<Box<ReplyParameters>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    reply_markup: Option<Box<ReplyMarkup>>,
}

impl std::fmt::Debug for CopyMessage {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CopyMessage")
            .finish_non_exhaustive()
    }
}

impl CopyMessage {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#copymessage>。
    pub fn new(
        chat_id: impl Into<ChatId>,
        from_chat_id: impl Into<ChatId>,
        message_id: i64,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_thread_id: None,
            direct_messages_topic_id: None,
            from_chat_id: from_chat_id.into(),
            message_id,
            video_start_timestamp: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            disable_notification: None,
            protect_content: None,
            allow_paid_broadcast: None,
            message_effect_id: None,
            suggested_post_parameters: None,
            reply_parameters: None,
            reply_markup: None,
        }
    }

    /// 设置消息所属的话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#copymessage>。
    pub fn message_thread_id(mut self, value: i64) -> Self {
        self.message_thread_id = Some(value);
        self
    }

    /// 设置频道私信话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#copymessage>。
    pub fn direct_messages_topic_id(mut self, value: i64) -> Self {
        self.direct_messages_topic_id = Some(value);
        self
    }

    /// 设置视频开始时间戳。
    /// 官方文档：<https://core.telegram.org/bots/api#copymessage>。
    pub fn video_start_timestamp(mut self, value: i64) -> Self {
        self.video_start_timestamp = Some(value);
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#copymessage>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#copymessage>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#copymessage>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置展示媒体说明上方媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#copymessage>。
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// 设置是否静默发送。
    /// 官方文档：<https://core.telegram.org/bots/api#copymessage>。
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// 设置是否保护消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#copymessage>。
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// 设置是否允许付费广播，启用后可能扣除 Stars。
    /// 官方文档：<https://core.telegram.org/bots/api#copymessage>。
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// 设置消息效果标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#copymessage>。
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// 设置建议帖子参数。
    /// 官方文档：<https://core.telegram.org/bots/api#copymessage>。
    pub fn suggested_post_parameters(mut self, value: impl Into<SuggestedPostParameters>) -> Self {
        self.suggested_post_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置被回复消息及引用参数。
    /// 官方文档：<https://core.telegram.org/bots/api#copymessage>。
    pub fn reply_parameters(mut self, value: impl Into<ReplyParameters>) -> Self {
        self.reply_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#copymessage>。
    pub fn reply_markup(mut self, value: impl Into<ReplyMarkup>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for CopyMessage {
    type Response = MessageId;
    const METHOD: Method = Method::CopyMessage;
}

/// 复制消息请求。
/// 官方文档：<https://core.telegram.org/bots/api#copymessages>。
#[derive(Clone, Serialize, Deserialize)]
pub struct CopyMessages {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 消息所属的话题标识符。
    message_thread_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 频道私信话题标识符。
    direct_messages_topic_id: Option<i64>,
    /// 来源聊天标识符。
    from_chat_id: ChatId,
    /// 消息标识符列表。
    message_ids: Vec<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 是否静默发送。
    disable_notification: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 是否保护消息内容。
    protect_content: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 移除媒体说明。
    remove_caption: Option<bool>,
}

impl std::fmt::Debug for CopyMessages {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CopyMessages")
            .finish_non_exhaustive()
    }
}

impl CopyMessages {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#copymessages>。
    pub fn new(
        chat_id: impl Into<ChatId>,
        from_chat_id: impl Into<ChatId>,
        message_ids: impl Into<Vec<i64>>,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_thread_id: None,
            direct_messages_topic_id: None,
            from_chat_id: from_chat_id.into(),
            message_ids: message_ids.into(),
            disable_notification: None,
            protect_content: None,
            remove_caption: None,
        }
    }

    /// 设置消息所属的话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#copymessages>。
    pub fn message_thread_id(mut self, value: i64) -> Self {
        self.message_thread_id = Some(value);
        self
    }

    /// 设置频道私信话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#copymessages>。
    pub fn direct_messages_topic_id(mut self, value: i64) -> Self {
        self.direct_messages_topic_id = Some(value);
        self
    }

    /// 设置是否静默发送。
    /// 官方文档：<https://core.telegram.org/bots/api#copymessages>。
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// 设置是否保护消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#copymessages>。
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// 设置移除媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#copymessages>。
    pub fn remove_caption(mut self, value: bool) -> Self {
        self.remove_caption = Some(value);
        self
    }
}

impl Request for CopyMessages {
    type Response = Vec<MessageId>;
    const METHOD: Method = Method::CopyMessages;
}

/// 拒绝建议帖子请求。
/// 官方文档：<https://core.telegram.org/bots/api#declinesuggestedpost>。
#[derive(Clone, Serialize, Deserialize)]
pub struct DeclineSuggestedPost {
    /// 聊天标识符或公开用户名。
    chat_id: i64,
    /// 消息标识符。
    message_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 备注。
    comment: Option<String>,
}

impl std::fmt::Debug for DeclineSuggestedPost {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DeclineSuggestedPost")
            .finish_non_exhaustive()
    }
}

impl DeclineSuggestedPost {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#declinesuggestedpost>。
    pub fn new(chat_id: i64, message_id: i64) -> Self {
        Self {
            chat_id,
            message_id,
            comment: None,
        }
    }

    /// 设置备注。
    /// 官方文档：<https://core.telegram.org/bots/api#declinesuggestedpost>。
    pub fn comment(mut self, value: impl Into<String>) -> Self {
        self.comment = Some(value.into());
        self
    }
}

impl Request for DeclineSuggestedPost {
    type Response = bool;
    const METHOD: Method = Method::DeclineSuggestedPost;
}

/// 删除全部消息回应请求。
/// 官方文档：<https://core.telegram.org/bots/api#deleteallmessagereactions>。
#[derive(Clone, Serialize, Deserialize)]
pub struct DeleteAllMessageReactions {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 用户标识符。
    user_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 操作者聊天标识符。
    actor_chat_id: Option<i64>,
}

impl std::fmt::Debug for DeleteAllMessageReactions {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DeleteAllMessageReactions")
            .finish_non_exhaustive()
    }
}

impl DeleteAllMessageReactions {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#deleteallmessagereactions>。
    pub fn new(chat_id: impl Into<ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
            user_id: None,
            actor_chat_id: None,
        }
    }

    /// 设置用户标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#deleteallmessagereactions>。
    pub fn user_id(mut self, value: i64) -> Self {
        self.user_id = Some(value);
        self
    }

    /// 设置操作者聊天标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#deleteallmessagereactions>。
    pub fn actor_chat_id(mut self, value: i64) -> Self {
        self.actor_chat_id = Some(value);
        self
    }
}

impl Request for DeleteAllMessageReactions {
    type Response = bool;
    const METHOD: Method = Method::DeleteAllMessageReactions;
}

/// 删除临时消息请求。
/// 官方文档：<https://core.telegram.org/bots/api#deleteephemeralmessage>。
#[derive(Clone, Serialize, Deserialize)]
pub struct DeleteEphemeralMessage {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 接收者用户标识符。
    receiver_user_id: i64,
    /// 临时消息标识符。
    ephemeral_message_id: i64,
}

impl std::fmt::Debug for DeleteEphemeralMessage {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DeleteEphemeralMessage")
            .finish_non_exhaustive()
    }
}

impl DeleteEphemeralMessage {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#deleteephemeralmessage>。
    pub fn new(
        chat_id: impl Into<ChatId>,
        receiver_user_id: i64,
        ephemeral_message_id: i64,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            receiver_user_id,
            ephemeral_message_id,
        }
    }
}

impl Request for DeleteEphemeralMessage {
    type Response = bool;
    const METHOD: Method = Method::DeleteEphemeralMessage;
}

/// 删除消息回应请求。
/// 官方文档：<https://core.telegram.org/bots/api#deletemessagereaction>。
#[derive(Clone, Serialize, Deserialize)]
pub struct DeleteMessageReaction {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 消息标识符。
    message_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 用户标识符。
    user_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 操作者聊天标识符。
    actor_chat_id: Option<i64>,
}

impl std::fmt::Debug for DeleteMessageReaction {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DeleteMessageReaction")
            .finish_non_exhaustive()
    }
}

impl DeleteMessageReaction {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#deletemessagereaction>。
    pub fn new(chat_id: impl Into<ChatId>, message_id: i64) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_id,
            user_id: None,
            actor_chat_id: None,
        }
    }

    /// 设置用户标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#deletemessagereaction>。
    pub fn user_id(mut self, value: i64) -> Self {
        self.user_id = Some(value);
        self
    }

    /// 设置操作者聊天标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#deletemessagereaction>。
    pub fn actor_chat_id(mut self, value: i64) -> Self {
        self.actor_chat_id = Some(value);
        self
    }
}

impl Request for DeleteMessageReaction {
    type Response = bool;
    const METHOD: Method = Method::DeleteMessageReaction;
}

/// 删除消息请求。
/// 官方文档：<https://core.telegram.org/bots/api#deletemessages>。
#[derive(Clone, Serialize, Deserialize)]
pub struct DeleteMessages {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 消息标识符列表。
    message_ids: Vec<i64>,
}

impl std::fmt::Debug for DeleteMessages {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DeleteMessages")
            .finish_non_exhaustive()
    }
}

impl DeleteMessages {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#deletemessages>。
    pub fn new(chat_id: impl Into<ChatId>, message_ids: impl Into<Vec<i64>>) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_ids: message_ids.into(),
        }
    }
}

impl Request for DeleteMessages {
    type Response = bool;
    const METHOD: Method = Method::DeleteMessages;
}

/// 编辑临时消息媒体说明请求。
/// 官方文档：<https://core.telegram.org/bots/api#editephemeralmessagecaption>。
#[derive(Clone, Serialize, Deserialize)]
pub struct EditEphemeralMessageCaption {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 接收者用户标识符。
    receiver_user_id: i64,
    /// 临时消息标识符。
    ephemeral_message_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    caption: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 文本格式，支持 HTML 或 MarkdownV2。
    parse_mode: Option<ParseMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 媒体说明中的文本实体。
    caption_entities: Option<Vec<MessageEntity>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 展示媒体说明上方媒体。
    show_caption_above_media: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    reply_markup: Option<Box<InlineKeyboard>>,
}

impl std::fmt::Debug for EditEphemeralMessageCaption {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EditEphemeralMessageCaption")
            .finish_non_exhaustive()
    }
}

impl EditEphemeralMessageCaption {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#editephemeralmessagecaption>。
    pub fn new(
        chat_id: impl Into<ChatId>,
        receiver_user_id: i64,
        ephemeral_message_id: i64,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            receiver_user_id,
            ephemeral_message_id,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
        }
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#editephemeralmessagecaption>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#editephemeralmessagecaption>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#editephemeralmessagecaption>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置展示媒体说明上方媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#editephemeralmessagecaption>。
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#editephemeralmessagecaption>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for EditEphemeralMessageCaption {
    type Response = bool;
    const METHOD: Method = Method::EditEphemeralMessageCaption;
}

/// 编辑临时消息媒体请求。
/// 官方文档：<https://core.telegram.org/bots/api#editephemeralmessagemedia>。
#[derive(Clone, Serialize, Deserialize)]
pub struct EditEphemeralMessageMedia {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 接收者用户标识符。
    receiver_user_id: i64,
    /// 临时消息标识符。
    ephemeral_message_id: i64,
    /// 媒体内容或待上传文件。
    media: Box<InputMedia>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    reply_markup: Option<Box<InlineKeyboard>>,
}

impl std::fmt::Debug for EditEphemeralMessageMedia {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EditEphemeralMessageMedia")
            .finish_non_exhaustive()
    }
}

impl EditEphemeralMessageMedia {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#editephemeralmessagemedia>。
    pub fn new(
        chat_id: impl Into<ChatId>,
        receiver_user_id: i64,
        ephemeral_message_id: i64,
        media: impl Into<InputMedia>,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            receiver_user_id,
            ephemeral_message_id,
            media: Box::new(media.into()),
            reply_markup: None,
        }
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#editephemeralmessagemedia>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for EditEphemeralMessageMedia {
    type Response = bool;
    const METHOD: Method = Method::EditEphemeralMessageMedia;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.media.collect("/media", &mut attachments);
        attachments
    }
}

/// 编辑临时消息回复标记请求。
/// 官方文档：<https://core.telegram.org/bots/api#editephemeralmessagereplymarkup>。
#[derive(Clone, Serialize, Deserialize)]
pub struct EditEphemeralMessageReplyMarkup {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 接收者用户标识符。
    receiver_user_id: i64,
    /// 临时消息标识符。
    ephemeral_message_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    reply_markup: Option<Box<InlineKeyboard>>,
}

impl std::fmt::Debug for EditEphemeralMessageReplyMarkup {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EditEphemeralMessageReplyMarkup")
            .finish_non_exhaustive()
    }
}

impl EditEphemeralMessageReplyMarkup {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#editephemeralmessagereplymarkup>。
    pub fn new(
        chat_id: impl Into<ChatId>,
        receiver_user_id: i64,
        ephemeral_message_id: i64,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            receiver_user_id,
            ephemeral_message_id,
            reply_markup: None,
        }
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#editephemeralmessagereplymarkup>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for EditEphemeralMessageReplyMarkup {
    type Response = bool;
    const METHOD: Method = Method::EditEphemeralMessageReplyMarkup;
}

/// 编辑临时消息文本请求。
/// 官方文档：<https://core.telegram.org/bots/api#editephemeralmessagetext>。
#[derive(Clone, Serialize, Deserialize)]
pub struct EditEphemeralMessageText {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 接收者用户标识符。
    receiver_user_id: i64,
    /// 临时消息标识符。
    ephemeral_message_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 文本内容。
    text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 文本格式，支持 HTML 或 MarkdownV2。
    parse_mode: Option<ParseMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 文本实体，偏移和长度以 UTF-16 单元计数。
    entities: Option<Vec<MessageEntity>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 富文本消息。
    rich_message: Option<Box<InputRichMessage>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 链接预览选项。
    link_preview_options: Option<Box<LinkPreviewOptions>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    reply_markup: Option<Box<InlineKeyboard>>,
}

impl std::fmt::Debug for EditEphemeralMessageText {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EditEphemeralMessageText")
            .finish_non_exhaustive()
    }
}

impl EditEphemeralMessageText {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#editephemeralmessagetext>。
    pub fn new(
        chat_id: impl Into<ChatId>,
        receiver_user_id: i64,
        ephemeral_message_id: i64,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            receiver_user_id,
            ephemeral_message_id,
            text: None,
            parse_mode: None,
            entities: None,
            rich_message: None,
            link_preview_options: None,
            reply_markup: None,
        }
    }

    /// 设置文本内容。
    /// 官方文档：<https://core.telegram.org/bots/api#editephemeralmessagetext>。
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#editephemeralmessagetext>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置文本实体，偏移和长度以 UTF-16 单元计数。
    /// 官方文档：<https://core.telegram.org/bots/api#editephemeralmessagetext>。
    pub fn entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.entities = Some(value.into());
        self
    }

    /// 设置富文本消息。
    /// 官方文档：<https://core.telegram.org/bots/api#editephemeralmessagetext>。
    pub fn rich_message(mut self, value: impl Into<InputRichMessage>) -> Self {
        self.rich_message = Some(Box::new(value.into()));
        self
    }

    /// 设置链接预览选项。
    /// 官方文档：<https://core.telegram.org/bots/api#editephemeralmessagetext>。
    pub fn link_preview_options(mut self, value: impl Into<LinkPreviewOptions>) -> Self {
        self.link_preview_options = Some(Box::new(value.into()));
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#editephemeralmessagetext>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for EditEphemeralMessageText {
    type Response = bool;
    const METHOD: Method = Method::EditEphemeralMessageText;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.rich_message.collect("/rich_message", &mut attachments);
        attachments
    }
}

/// 编辑消息媒体说明请求。
/// 官方文档：<https://core.telegram.org/bots/api#editmessagecaption>。
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct EditMessageCaption {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 商业账户连接标识符。
    business_connection_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 聊天标识符或公开用户名。
    chat_id: Option<ChatId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 消息标识符。
    message_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 内联消息标识符。
    inline_message_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    caption: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 文本格式，支持 HTML 或 MarkdownV2。
    parse_mode: Option<ParseMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 媒体说明中的文本实体。
    caption_entities: Option<Vec<MessageEntity>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 展示媒体说明上方媒体。
    show_caption_above_media: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    reply_markup: Option<Box<InlineKeyboard>>,
}

impl std::fmt::Debug for EditMessageCaption {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EditMessageCaption")
            .finish_non_exhaustive()
    }
}

impl EditMessageCaption {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagecaption>。
    pub fn new(chat_id: impl Into<ChatId>, message_id: i64) -> Self {
        Self::for_target(Some(chat_id.into()), Some(message_id), None)
    }

    /// 编辑内联消息，避免构造虚假的聊天或消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagecaption>。
    pub fn inline(inline_message_id: impl Into<String>) -> Self {
        Self::for_target(None, None, Some(inline_message_id.into()))
    }
    fn for_target(
        chat_id: Option<ChatId>,
        message_id: Option<i64>,
        inline_message_id: Option<String>,
    ) -> Self {
        Self {
            business_connection_id: None,
            chat_id,
            message_id,
            inline_message_id,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
        }
    }

    /// 设置商业账户连接标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagecaption>。
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// 设置聊天标识符或公开用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagecaption>。
    pub fn chat_id(mut self, value: impl Into<ChatId>) -> Self {
        self.chat_id = Some(value.into());
        self
    }

    /// 设置消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagecaption>。
    pub fn message_id(mut self, value: i64) -> Self {
        self.message_id = Some(value);
        self
    }

    /// 设置内联消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagecaption>。
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.inline_message_id = Some(value.into());
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagecaption>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagecaption>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagecaption>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置展示媒体说明上方媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagecaption>。
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagecaption>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for EditMessageCaption {
    type Response = EditMessageResult;
    const METHOD: Method = Method::EditMessageCaption;
}

/// 编辑消息清单请求。
/// 官方文档：<https://core.telegram.org/bots/api#editmessagechecklist>。
#[derive(Clone, Serialize, Deserialize)]
pub struct EditMessageChecklist {
    /// 商业账户连接标识符。
    business_connection_id: String,
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 消息标识符。
    message_id: i64,
    /// 清单。
    checklist: Box<InputChecklist>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    reply_markup: Option<Box<InlineKeyboard>>,
}

impl std::fmt::Debug for EditMessageChecklist {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EditMessageChecklist")
            .finish_non_exhaustive()
    }
}

impl EditMessageChecklist {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagechecklist>。
    pub fn new(
        business_connection_id: impl Into<String>,
        chat_id: impl Into<ChatId>,
        message_id: i64,
        checklist: impl Into<InputChecklist>,
    ) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            chat_id: chat_id.into(),
            message_id,
            checklist: Box::new(checklist.into()),
            reply_markup: None,
        }
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagechecklist>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for EditMessageChecklist {
    type Response = Message;
    const METHOD: Method = Method::EditMessageChecklist;
}

/// 编辑消息实时位置请求。
/// 官方文档：<https://core.telegram.org/bots/api#editmessagelivelocation>。
#[derive(Clone, Serialize, Deserialize)]
pub struct EditMessageLiveLocation {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 商业账户连接标识符。
    business_connection_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 聊天标识符或公开用户名。
    chat_id: Option<ChatId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 消息标识符。
    message_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 内联消息标识符。
    inline_message_id: Option<String>,
    /// 纬度。
    latitude: f64,
    /// 经度。
    longitude: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 实时周期。
    live_period: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 水平精度。
    horizontal_accuracy: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 标题。
    heading: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 接近提醒半径。
    proximity_alert_radius: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    reply_markup: Option<Box<InlineKeyboard>>,
}

impl std::fmt::Debug for EditMessageLiveLocation {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EditMessageLiveLocation")
            .finish_non_exhaustive()
    }
}

impl EditMessageLiveLocation {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagelivelocation>。
    pub fn new(chat_id: impl Into<ChatId>, message_id: i64, latitude: f64, longitude: f64) -> Self {
        Self::for_target(
            Some(chat_id.into()),
            Some(message_id),
            None,
            latitude,
            longitude,
        )
    }

    /// 编辑内联消息，避免构造虚假的聊天或消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagelivelocation>。
    pub fn inline(inline_message_id: impl Into<String>, latitude: f64, longitude: f64) -> Self {
        Self::for_target(
            None,
            None,
            Some(inline_message_id.into()),
            latitude,
            longitude,
        )
    }
    fn for_target(
        chat_id: Option<ChatId>,
        message_id: Option<i64>,
        inline_message_id: Option<String>,
        latitude: f64,
        longitude: f64,
    ) -> Self {
        Self {
            business_connection_id: None,
            chat_id,
            message_id,
            inline_message_id,
            latitude,
            longitude,
            live_period: None,
            horizontal_accuracy: None,
            heading: None,
            proximity_alert_radius: None,
            reply_markup: None,
        }
    }

    /// 设置商业账户连接标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagelivelocation>。
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// 设置聊天标识符或公开用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagelivelocation>。
    pub fn chat_id(mut self, value: impl Into<ChatId>) -> Self {
        self.chat_id = Some(value.into());
        self
    }

    /// 设置消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagelivelocation>。
    pub fn message_id(mut self, value: i64) -> Self {
        self.message_id = Some(value);
        self
    }

    /// 设置内联消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagelivelocation>。
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.inline_message_id = Some(value.into());
        self
    }

    /// 设置实时周期。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagelivelocation>。
    pub fn live_period(mut self, value: i64) -> Self {
        self.live_period = Some(value);
        self
    }

    /// 设置水平精度。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagelivelocation>。
    pub fn horizontal_accuracy(mut self, value: f64) -> Self {
        self.horizontal_accuracy = Some(value);
        self
    }

    /// 设置标题。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagelivelocation>。
    pub fn heading(mut self, value: i64) -> Self {
        self.heading = Some(value);
        self
    }

    /// 设置接近提醒半径。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagelivelocation>。
    pub fn proximity_alert_radius(mut self, value: i64) -> Self {
        self.proximity_alert_radius = Some(value);
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagelivelocation>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for EditMessageLiveLocation {
    type Response = EditMessageResult;
    const METHOD: Method = Method::EditMessageLiveLocation;
}

/// 编辑消息媒体请求。
/// 官方文档：<https://core.telegram.org/bots/api#editmessagemedia>。
#[derive(Clone, Serialize, Deserialize)]
pub struct EditMessageMedia {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 商业账户连接标识符。
    business_connection_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 聊天标识符或公开用户名。
    chat_id: Option<ChatId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 消息标识符。
    message_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 内联消息标识符。
    inline_message_id: Option<String>,
    /// 媒体内容或待上传文件。
    media: Box<InputMedia>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    reply_markup: Option<Box<InlineKeyboard>>,
}

impl std::fmt::Debug for EditMessageMedia {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EditMessageMedia")
            .finish_non_exhaustive()
    }
}

impl EditMessageMedia {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagemedia>。
    pub fn new(chat_id: impl Into<ChatId>, message_id: i64, media: impl Into<InputMedia>) -> Self {
        Self::for_target(Some(chat_id.into()), Some(message_id), None, media)
    }

    /// 编辑内联消息，避免构造虚假的聊天或消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagemedia>。
    pub fn inline(inline_message_id: impl Into<String>, media: impl Into<InputMedia>) -> Self {
        Self::for_target(None, None, Some(inline_message_id.into()), media)
    }
    fn for_target(
        chat_id: Option<ChatId>,
        message_id: Option<i64>,
        inline_message_id: Option<String>,
        media: impl Into<InputMedia>,
    ) -> Self {
        Self {
            business_connection_id: None,
            chat_id,
            message_id,
            inline_message_id,
            media: Box::new(media.into()),
            reply_markup: None,
        }
    }

    /// 设置商业账户连接标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagemedia>。
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// 设置聊天标识符或公开用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagemedia>。
    pub fn chat_id(mut self, value: impl Into<ChatId>) -> Self {
        self.chat_id = Some(value.into());
        self
    }

    /// 设置消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagemedia>。
    pub fn message_id(mut self, value: i64) -> Self {
        self.message_id = Some(value);
        self
    }

    /// 设置内联消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagemedia>。
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.inline_message_id = Some(value.into());
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagemedia>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for EditMessageMedia {
    type Response = EditMessageResult;
    const METHOD: Method = Method::EditMessageMedia;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.media.collect("/media", &mut attachments);
        attachments
    }
}

/// 编辑消息回复标记请求。
/// 官方文档：<https://core.telegram.org/bots/api#editmessagereplymarkup>。
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct EditMessageReplyMarkup {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 商业账户连接标识符。
    business_connection_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 聊天标识符或公开用户名。
    chat_id: Option<ChatId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 消息标识符。
    message_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 内联消息标识符。
    inline_message_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    reply_markup: Option<Box<InlineKeyboard>>,
}

impl std::fmt::Debug for EditMessageReplyMarkup {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EditMessageReplyMarkup")
            .finish_non_exhaustive()
    }
}

impl EditMessageReplyMarkup {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagereplymarkup>。
    pub fn new(chat_id: impl Into<ChatId>, message_id: i64) -> Self {
        Self::for_target(Some(chat_id.into()), Some(message_id), None)
    }

    /// 编辑内联消息，避免构造虚假的聊天或消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagereplymarkup>。
    pub fn inline(inline_message_id: impl Into<String>) -> Self {
        Self::for_target(None, None, Some(inline_message_id.into()))
    }
    fn for_target(
        chat_id: Option<ChatId>,
        message_id: Option<i64>,
        inline_message_id: Option<String>,
    ) -> Self {
        Self {
            business_connection_id: None,
            chat_id,
            message_id,
            inline_message_id,
            reply_markup: None,
        }
    }

    /// 设置商业账户连接标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagereplymarkup>。
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// 设置聊天标识符或公开用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagereplymarkup>。
    pub fn chat_id(mut self, value: impl Into<ChatId>) -> Self {
        self.chat_id = Some(value.into());
        self
    }

    /// 设置消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagereplymarkup>。
    pub fn message_id(mut self, value: i64) -> Self {
        self.message_id = Some(value);
        self
    }

    /// 设置内联消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagereplymarkup>。
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.inline_message_id = Some(value.into());
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagereplymarkup>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for EditMessageReplyMarkup {
    type Response = EditMessageResult;
    const METHOD: Method = Method::EditMessageReplyMarkup;
}

/// 转发消息请求。
/// 官方文档：<https://core.telegram.org/bots/api#forwardmessage>。
#[derive(Clone, Serialize, Deserialize)]
pub struct ForwardMessage {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 消息所属的话题标识符。
    message_thread_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 频道私信话题标识符。
    direct_messages_topic_id: Option<i64>,
    /// 来源聊天标识符。
    from_chat_id: ChatId,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 视频开始时间戳。
    video_start_timestamp: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 是否静默发送。
    disable_notification: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 是否保护消息内容。
    protect_content: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 消息效果标识符。
    message_effect_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 建议帖子参数。
    suggested_post_parameters: Option<Box<SuggestedPostParameters>>,
    /// 消息标识符。
    message_id: i64,
}

impl std::fmt::Debug for ForwardMessage {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ForwardMessage")
            .finish_non_exhaustive()
    }
}

impl ForwardMessage {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#forwardmessage>。
    pub fn new(
        chat_id: impl Into<ChatId>,
        from_chat_id: impl Into<ChatId>,
        message_id: i64,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_thread_id: None,
            direct_messages_topic_id: None,
            from_chat_id: from_chat_id.into(),
            video_start_timestamp: None,
            disable_notification: None,
            protect_content: None,
            message_effect_id: None,
            suggested_post_parameters: None,
            message_id,
        }
    }

    /// 设置消息所属的话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#forwardmessage>。
    pub fn message_thread_id(mut self, value: i64) -> Self {
        self.message_thread_id = Some(value);
        self
    }

    /// 设置频道私信话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#forwardmessage>。
    pub fn direct_messages_topic_id(mut self, value: i64) -> Self {
        self.direct_messages_topic_id = Some(value);
        self
    }

    /// 设置视频开始时间戳。
    /// 官方文档：<https://core.telegram.org/bots/api#forwardmessage>。
    pub fn video_start_timestamp(mut self, value: i64) -> Self {
        self.video_start_timestamp = Some(value);
        self
    }

    /// 设置是否静默发送。
    /// 官方文档：<https://core.telegram.org/bots/api#forwardmessage>。
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// 设置是否保护消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#forwardmessage>。
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// 设置消息效果标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#forwardmessage>。
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// 设置建议帖子参数。
    /// 官方文档：<https://core.telegram.org/bots/api#forwardmessage>。
    pub fn suggested_post_parameters(mut self, value: impl Into<SuggestedPostParameters>) -> Self {
        self.suggested_post_parameters = Some(Box::new(value.into()));
        self
    }
}

impl Request for ForwardMessage {
    type Response = Message;
    const METHOD: Method = Method::ForwardMessage;
}

/// 转发消息请求。
/// 官方文档：<https://core.telegram.org/bots/api#forwardmessages>。
#[derive(Clone, Serialize, Deserialize)]
pub struct ForwardMessages {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 消息所属的话题标识符。
    message_thread_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 频道私信话题标识符。
    direct_messages_topic_id: Option<i64>,
    /// 来源聊天标识符。
    from_chat_id: ChatId,
    /// 消息标识符列表。
    message_ids: Vec<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 是否静默发送。
    disable_notification: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 是否保护消息内容。
    protect_content: Option<bool>,
}

impl std::fmt::Debug for ForwardMessages {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ForwardMessages")
            .finish_non_exhaustive()
    }
}

impl ForwardMessages {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#forwardmessages>。
    pub fn new(
        chat_id: impl Into<ChatId>,
        from_chat_id: impl Into<ChatId>,
        message_ids: impl Into<Vec<i64>>,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_thread_id: None,
            direct_messages_topic_id: None,
            from_chat_id: from_chat_id.into(),
            message_ids: message_ids.into(),
            disable_notification: None,
            protect_content: None,
        }
    }

    /// 设置消息所属的话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#forwardmessages>。
    pub fn message_thread_id(mut self, value: i64) -> Self {
        self.message_thread_id = Some(value);
        self
    }

    /// 设置频道私信话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#forwardmessages>。
    pub fn direct_messages_topic_id(mut self, value: i64) -> Self {
        self.direct_messages_topic_id = Some(value);
        self
    }

    /// 设置是否静默发送。
    /// 官方文档：<https://core.telegram.org/bots/api#forwardmessages>。
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// 设置是否保护消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#forwardmessages>。
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }
}

impl Request for ForwardMessages {
    type Response = Vec<MessageId>;
    const METHOD: Method = Method::ForwardMessages;
}

/// 移除机器人资料图片请求。
/// 官方文档：<https://core.telegram.org/bots/api#removemyprofilephoto>。
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct RemoveMyProfilePhoto {}

impl std::fmt::Debug for RemoveMyProfilePhoto {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RemoveMyProfilePhoto")
            .finish_non_exhaustive()
    }
}

impl RemoveMyProfilePhoto {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#removemyprofilephoto>。
    pub fn new() -> Self {
        Self {}
    }
}

impl Request for RemoveMyProfilePhoto {
    type Response = bool;
    const METHOD: Method = Method::RemoveMyProfilePhoto;
}

/// 发送聊天操作请求。
/// 官方文档：<https://core.telegram.org/bots/api#sendchataction>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SendChatAction {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 商业账户连接标识符。
    business_connection_id: Option<String>,
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 消息所属的话题标识符。
    message_thread_id: Option<i64>,
    /// 操作。
    action: String,
}

impl std::fmt::Debug for SendChatAction {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SendChatAction")
            .finish_non_exhaustive()
    }
}

impl SendChatAction {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#sendchataction>。
    pub fn new(chat_id: impl Into<ChatId>, action: impl Into<String>) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_thread_id: None,
            action: action.into(),
        }
    }

    /// 设置商业账户连接标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendchataction>。
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// 设置消息所属的话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendchataction>。
    pub fn message_thread_id(mut self, value: i64) -> Self {
        self.message_thread_id = Some(value);
        self
    }
}

impl Request for SendChatAction {
    type Response = bool;
    const METHOD: Method = Method::SendChatAction;
}

/// 发送清单请求。
/// 官方文档：<https://core.telegram.org/bots/api#sendchecklist>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SendChecklist {
    /// 商业账户连接标识符。
    business_connection_id: String,
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 清单。
    checklist: Box<InputChecklist>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 是否静默发送。
    disable_notification: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 是否保护消息内容。
    protect_content: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 消息效果标识符。
    message_effect_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 被回复消息及引用参数。
    reply_parameters: Option<Box<ReplyParameters>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    reply_markup: Option<Box<InlineKeyboard>>,
}

impl std::fmt::Debug for SendChecklist {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SendChecklist")
            .finish_non_exhaustive()
    }
}

impl SendChecklist {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#sendchecklist>。
    pub fn new(
        business_connection_id: impl Into<String>,
        chat_id: impl Into<ChatId>,
        checklist: impl Into<InputChecklist>,
    ) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            chat_id: chat_id.into(),
            checklist: Box::new(checklist.into()),
            disable_notification: None,
            protect_content: None,
            message_effect_id: None,
            reply_parameters: None,
            reply_markup: None,
        }
    }

    /// 设置是否静默发送。
    /// 官方文档：<https://core.telegram.org/bots/api#sendchecklist>。
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// 设置是否保护消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#sendchecklist>。
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// 设置消息效果标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendchecklist>。
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// 设置被回复消息及引用参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendchecklist>。
    pub fn reply_parameters(mut self, value: impl Into<ReplyParameters>) -> Self {
        self.reply_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#sendchecklist>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for SendChecklist {
    type Response = Message;
    const METHOD: Method = Method::SendChecklist;
}

/// 发送消息草稿请求。
/// 官方文档：<https://core.telegram.org/bots/api#sendmessagedraft>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SendMessageDraft {
    /// 聊天标识符或公开用户名。
    chat_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 消息所属的话题标识符。
    message_thread_id: Option<i64>,
    /// 草稿标识符。
    draft_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 文本内容。
    text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 文本格式，支持 HTML 或 MarkdownV2。
    parse_mode: Option<ParseMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 文本实体，偏移和长度以 UTF-16 单元计数。
    entities: Option<Vec<MessageEntity>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 可停止。
    can_stop: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 保留结束停止。
    keep_on_stop: Option<bool>,
}

impl std::fmt::Debug for SendMessageDraft {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SendMessageDraft")
            .finish_non_exhaustive()
    }
}

impl SendMessageDraft {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#sendmessagedraft>。
    pub fn new(chat_id: i64, draft_id: i64) -> Self {
        Self {
            chat_id,
            message_thread_id: None,
            draft_id,
            text: None,
            parse_mode: None,
            entities: None,
            can_stop: None,
            keep_on_stop: None,
        }
    }

    /// 设置消息所属的话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendmessagedraft>。
    pub fn message_thread_id(mut self, value: i64) -> Self {
        self.message_thread_id = Some(value);
        self
    }

    /// 设置文本内容。
    /// 官方文档：<https://core.telegram.org/bots/api#sendmessagedraft>。
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#sendmessagedraft>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置文本实体，偏移和长度以 UTF-16 单元计数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendmessagedraft>。
    pub fn entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.entities = Some(value.into());
        self
    }

    /// 设置可停止。
    /// 官方文档：<https://core.telegram.org/bots/api#sendmessagedraft>。
    pub fn can_stop(mut self, value: bool) -> Self {
        self.can_stop = Some(value);
        self
    }

    /// 设置保留结束停止。
    /// 官方文档：<https://core.telegram.org/bots/api#sendmessagedraft>。
    pub fn keep_on_stop(mut self, value: bool) -> Self {
        self.keep_on_stop = Some(value);
        self
    }
}

impl Request for SendMessageDraft {
    type Response = bool;
    const METHOD: Method = Method::SendMessageDraft;
}

/// 设置消息回应请求。
/// 官方文档：<https://core.telegram.org/bots/api#setmessagereaction>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SetMessageReaction {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 消息标识符。
    message_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 回应。
    reaction: Option<Vec<ReactionType>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 是否大型。
    is_big: Option<bool>,
}

impl std::fmt::Debug for SetMessageReaction {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetMessageReaction")
            .finish_non_exhaustive()
    }
}

impl SetMessageReaction {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setmessagereaction>。
    pub fn new(chat_id: impl Into<ChatId>, message_id: i64) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_id,
            reaction: None,
            is_big: None,
        }
    }

    /// 设置回应。
    /// 官方文档：<https://core.telegram.org/bots/api#setmessagereaction>。
    pub fn reaction(mut self, value: impl Into<Vec<ReactionType>>) -> Self {
        self.reaction = Some(value.into());
        self
    }

    /// 设置是否大型。
    /// 官方文档：<https://core.telegram.org/bots/api#setmessagereaction>。
    pub fn is_big(mut self, value: bool) -> Self {
        self.is_big = Some(value);
        self
    }
}

impl Request for SetMessageReaction {
    type Response = bool;
    const METHOD: Method = Method::SetMessageReaction;
}

/// 停止消息实时位置请求。
/// 官方文档：<https://core.telegram.org/bots/api#stopmessagelivelocation>。
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct StopMessageLiveLocation {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 商业账户连接标识符。
    business_connection_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 聊天标识符或公开用户名。
    chat_id: Option<ChatId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 消息标识符。
    message_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 内联消息标识符。
    inline_message_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    reply_markup: Option<Box<InlineKeyboard>>,
}

impl std::fmt::Debug for StopMessageLiveLocation {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("StopMessageLiveLocation")
            .finish_non_exhaustive()
    }
}

impl StopMessageLiveLocation {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#stopmessagelivelocation>。
    pub fn new(chat_id: impl Into<ChatId>, message_id: i64) -> Self {
        Self::for_target(Some(chat_id.into()), Some(message_id), None)
    }

    /// 编辑内联消息，避免构造虚假的聊天或消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#stopmessagelivelocation>。
    pub fn inline(inline_message_id: impl Into<String>) -> Self {
        Self::for_target(None, None, Some(inline_message_id.into()))
    }
    fn for_target(
        chat_id: Option<ChatId>,
        message_id: Option<i64>,
        inline_message_id: Option<String>,
    ) -> Self {
        Self {
            business_connection_id: None,
            chat_id,
            message_id,
            inline_message_id,
            reply_markup: None,
        }
    }

    /// 设置商业账户连接标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#stopmessagelivelocation>。
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// 设置聊天标识符或公开用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#stopmessagelivelocation>。
    pub fn chat_id(mut self, value: impl Into<ChatId>) -> Self {
        self.chat_id = Some(value.into());
        self
    }

    /// 设置消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#stopmessagelivelocation>。
    pub fn message_id(mut self, value: i64) -> Self {
        self.message_id = Some(value);
        self
    }

    /// 设置内联消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#stopmessagelivelocation>。
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.inline_message_id = Some(value.into());
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#stopmessagelivelocation>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for StopMessageLiveLocation {
    type Response = EditMessageResult;
    const METHOD: Method = Method::StopMessageLiveLocation;
}

/// 停止投票请求。
/// 官方文档：<https://core.telegram.org/bots/api#stoppoll>。
#[derive(Clone, Serialize, Deserialize)]
pub struct StopPoll {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 商业账户连接标识符。
    business_connection_id: Option<String>,
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 消息标识符。
    message_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    reply_markup: Option<Box<InlineKeyboard>>,
}

impl std::fmt::Debug for StopPoll {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("StopPoll").finish_non_exhaustive()
    }
}

impl StopPoll {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#stoppoll>。
    pub fn new(chat_id: impl Into<ChatId>, message_id: i64) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_id,
            reply_markup: None,
        }
    }

    /// 设置商业账户连接标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#stoppoll>。
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#stoppoll>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for StopPoll {
    type Response = Poll;
    const METHOD: Method = Method::StopPoll;
}

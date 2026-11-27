use crate::Result;
use crate::files::CollectAttachments;
use crate::{
    Attachment, ChatId, EphemeralMessageParameters, InputRichMessage, Message, Method, ReplyMarkup,
    ReplyParameters, Request, SuggestedPostParameters,
};
use serde::{Deserialize, Serialize};

/// 发送富文本消息请求。
/// 官方文档：<https://core.telegram.org/bots/api#sendrichmessage>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SendRichMessage {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 商业账户连接标识符。
    business_connection_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 聊天标识符或公开用户名。
    chat_id: Option<ChatId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 消息所属的话题标识符。
    message_thread_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 频道私信话题标识符。
    direct_messages_topic_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 临时消息的接收者及回调参数。
    ephemeral_message_parameters: Option<Box<EphemeralMessageParameters>>,
    /// 富文本消息。
    rich_message: Box<InputRichMessage>,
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

impl std::fmt::Debug for SendRichMessage {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SendRichMessage")
            .finish_non_exhaustive()
    }
}

impl SendRichMessage {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#sendrichmessage>。
    pub fn new(chat_id: impl Into<ChatId>, rich_message: impl Into<InputRichMessage>) -> Self {
        Self::for_target(Some(chat_id.into()), rich_message)
    }

    /// 使用回调参数发送临时消息，无需指定聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#sendrichmessage>。
    pub fn ephemeral(
        parameters: EphemeralMessageParameters,
        rich_message: impl Into<InputRichMessage>,
    ) -> Self {
        Self::for_target(None, rich_message).ephemeral_message_parameters(parameters)
    }
    fn for_target(chat_id: Option<ChatId>, rich_message: impl Into<InputRichMessage>) -> Self {
        Self {
            business_connection_id: None,
            chat_id,
            message_thread_id: None,
            direct_messages_topic_id: None,
            ephemeral_message_parameters: None,
            rich_message: Box::new(rich_message.into()),
            disable_notification: None,
            protect_content: None,
            allow_paid_broadcast: None,
            message_effect_id: None,
            suggested_post_parameters: None,
            reply_parameters: None,
            reply_markup: None,
        }
    }

    /// 设置商业账户连接标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendrichmessage>。
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// 设置聊天标识符或公开用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#sendrichmessage>。
    pub fn chat_id(mut self, value: impl Into<ChatId>) -> Self {
        self.chat_id = Some(value.into());
        self
    }

    /// 设置消息所属的话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendrichmessage>。
    pub fn message_thread_id(mut self, value: i64) -> Self {
        self.message_thread_id = Some(value);
        self
    }

    /// 设置频道私信话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendrichmessage>。
    pub fn direct_messages_topic_id(mut self, value: i64) -> Self {
        self.direct_messages_topic_id = Some(value);
        self
    }

    /// 设置临时消息的接收者及回调参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendrichmessage>。
    pub fn ephemeral_message_parameters(
        mut self,
        value: impl Into<EphemeralMessageParameters>,
    ) -> Self {
        self.ephemeral_message_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置是否静默发送。
    /// 官方文档：<https://core.telegram.org/bots/api#sendrichmessage>。
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// 设置是否保护消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#sendrichmessage>。
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// 设置是否允许付费广播，启用后可能扣除 Stars。
    /// 官方文档：<https://core.telegram.org/bots/api#sendrichmessage>。
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// 设置消息效果标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendrichmessage>。
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// 设置建议帖子参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendrichmessage>。
    pub fn suggested_post_parameters(mut self, value: impl Into<SuggestedPostParameters>) -> Self {
        self.suggested_post_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置被回复消息及引用参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendrichmessage>。
    pub fn reply_parameters(mut self, value: impl Into<ReplyParameters>) -> Self {
        self.reply_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#sendrichmessage>。
    pub fn reply_markup(mut self, value: impl Into<ReplyMarkup>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for SendRichMessage {
    fn validate(&self) -> Result<()> {
        self.rich_message.validate()
    }

    type Response = Message;
    const METHOD: Method = Method::SendRichMessage;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.rich_message.collect("/rich_message", &mut attachments);
        attachments
    }
}

/// 发送富文本消息草稿请求。
/// 官方文档：<https://core.telegram.org/bots/api#sendrichmessagedraft>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SendRichMessageDraft {
    /// 聊天标识符或公开用户名。
    chat_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 消息所属的话题标识符。
    message_thread_id: Option<i64>,
    /// 草稿标识符。
    draft_id: i64,
    /// 富文本消息。
    rich_message: Box<InputRichMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 可停止。
    can_stop: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 保留结束停止。
    keep_on_stop: Option<bool>,
}

impl std::fmt::Debug for SendRichMessageDraft {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SendRichMessageDraft")
            .finish_non_exhaustive()
    }
}

impl SendRichMessageDraft {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#sendrichmessagedraft>。
    pub fn new(chat_id: i64, draft_id: i64, rich_message: impl Into<InputRichMessage>) -> Self {
        Self {
            chat_id,
            message_thread_id: None,
            draft_id,
            rich_message: Box::new(rich_message.into()),
            can_stop: None,
            keep_on_stop: None,
        }
    }

    /// 设置消息所属的话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendrichmessagedraft>。
    pub fn message_thread_id(mut self, value: i64) -> Self {
        self.message_thread_id = Some(value);
        self
    }

    /// 设置可停止。
    /// 官方文档：<https://core.telegram.org/bots/api#sendrichmessagedraft>。
    pub fn can_stop(mut self, value: bool) -> Self {
        self.can_stop = Some(value);
        self
    }

    /// 设置保留结束停止。
    /// 官方文档：<https://core.telegram.org/bots/api#sendrichmessagedraft>。
    pub fn keep_on_stop(mut self, value: bool) -> Self {
        self.keep_on_stop = Some(value);
        self
    }
}

impl Request for SendRichMessageDraft {
    fn validate(&self) -> Result<()> {
        self.rich_message.validate()
    }

    type Response = bool;
    const METHOD: Method = Method::SendRichMessageDraft;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.rich_message.collect("/rich_message", &mut attachments);
        attachments
    }
}

use crate::ParseMode;
use crate::{ChatId, Message, MessageEntity, Method, ReplyMarkup, ReplyParameters, Request};
use serde::{Deserialize, Serialize};

/// 回答Widget查询请求。
/// 官方文档：<https://core.telegram.org/bots/api#answerwidgetquery>。
#[derive(Clone, Serialize, Deserialize)]
pub struct AnswerWidgetQuery {
    /// Widget查询标识符。
    widget_query_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 业务数据。
    data: Option<String>,
}

impl std::fmt::Debug for AnswerWidgetQuery {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AnswerWidgetQuery")
            .finish_non_exhaustive()
    }
}

impl AnswerWidgetQuery {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#answerwidgetquery>。
    pub fn new(widget_query_id: impl Into<String>) -> Self {
        Self {
            widget_query_id: widget_query_id.into(),
            data: None,
        }
    }

    /// 设置业务数据。
    /// 官方文档：<https://core.telegram.org/bots/api#answerwidgetquery>。
    pub fn data(mut self, value: impl Into<String>) -> Self {
        self.data = Some(value.into());
        self
    }
}

impl Request for AnswerWidgetQuery {
    type Response = bool;
    const METHOD: Method = Method::AnswerWidgetQuery;
}

/// 编辑消息Widget数据请求。
/// 官方文档：<https://core.telegram.org/bots/api#editmessagewidgetdata>。
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct EditMessageWidgetData {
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
    /// 公开数据。
    public_data: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 聊天数据。
    chat_data: Option<String>,
}

impl std::fmt::Debug for EditMessageWidgetData {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EditMessageWidgetData")
            .finish_non_exhaustive()
    }
}

impl EditMessageWidgetData {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagewidgetdata>。
    pub fn new(chat_id: impl Into<ChatId>, message_id: i64) -> Self {
        Self::for_target(Some(chat_id.into()), Some(message_id), None)
    }

    /// 编辑内联消息，避免构造虚假的聊天或消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagewidgetdata>。
    pub fn inline(inline_message_id: impl Into<String>) -> Self {
        Self::for_target(None, None, Some(inline_message_id.into()))
    }
    fn for_target(
        chat_id: Option<ChatId>,
        message_id: Option<i64>,
        inline_message_id: Option<String>,
    ) -> Self {
        Self {
            chat_id,
            message_id,
            inline_message_id,
            public_data: None,
            chat_data: None,
        }
    }

    /// 设置聊天标识符或公开用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagewidgetdata>。
    pub fn chat_id(mut self, value: impl Into<ChatId>) -> Self {
        self.chat_id = Some(value.into());
        self
    }

    /// 设置消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagewidgetdata>。
    pub fn message_id(mut self, value: i64) -> Self {
        self.message_id = Some(value);
        self
    }

    /// 设置内联消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagewidgetdata>。
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.inline_message_id = Some(value.into());
        self
    }

    /// 设置公开数据。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagewidgetdata>。
    pub fn public_data(mut self, value: impl Into<String>) -> Self {
        self.public_data = Some(value.into());
        self
    }

    /// 设置聊天数据。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagewidgetdata>。
    pub fn chat_data(mut self, value: impl Into<String>) -> Self {
        self.chat_data = Some(value.into());
        self
    }
}

impl Request for EditMessageWidgetData {
    type Response = bool;
    const METHOD: Method = Method::EditMessageWidgetData;
}

/// 编辑已分享Widget数据请求。
/// 官方文档：<https://core.telegram.org/bots/api#editsharedwidgetdata>。
#[derive(Clone, Serialize, Deserialize)]
pub struct EditSharedWidgetData {
    /// Widget标识符。
    widget_id: String,
    /// 公开数据。
    public_data: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 客户端缓存结果的秒数。
    cache_time: Option<i64>,
}

impl std::fmt::Debug for EditSharedWidgetData {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EditSharedWidgetData")
            .finish_non_exhaustive()
    }
}

impl EditSharedWidgetData {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#editsharedwidgetdata>。
    pub fn new(widget_id: impl Into<String>, public_data: impl Into<String>) -> Self {
        Self {
            widget_id: widget_id.into(),
            public_data: public_data.into(),
            cache_time: None,
        }
    }

    /// 设置客户端缓存结果的秒数。
    /// 官方文档：<https://core.telegram.org/bots/api#editsharedwidgetdata>。
    pub fn cache_time(mut self, value: i64) -> Self {
        self.cache_time = Some(value);
        self
    }
}

impl Request for EditSharedWidgetData {
    type Response = bool;
    const METHOD: Method = Method::EditSharedWidgetData;
}

/// 发送已分享Widget请求。
/// 官方文档：<https://core.telegram.org/bots/api#sendsharedwidget>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SendSharedWidget {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 消息所属的话题标识符。
    message_thread_id: Option<i64>,
    /// Widget标识符。
    widget_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 聊天数据。
    chat_data: Option<String>,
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
    /// 被回复消息及引用参数。
    reply_parameters: Option<Box<ReplyParameters>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    reply_markup: Option<Box<ReplyMarkup>>,
}

impl std::fmt::Debug for SendSharedWidget {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SendSharedWidget")
            .finish_non_exhaustive()
    }
}

impl SendSharedWidget {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#sendsharedwidget>。
    pub fn new(chat_id: impl Into<ChatId>, widget_id: impl Into<String>) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_thread_id: None,
            widget_id: widget_id.into(),
            chat_data: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            disable_notification: None,
            protect_content: None,
            allow_paid_broadcast: None,
            message_effect_id: None,
            reply_parameters: None,
            reply_markup: None,
        }
    }

    /// 设置消息所属的话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendsharedwidget>。
    pub fn message_thread_id(mut self, value: i64) -> Self {
        self.message_thread_id = Some(value);
        self
    }

    /// 设置聊天数据。
    /// 官方文档：<https://core.telegram.org/bots/api#sendsharedwidget>。
    pub fn chat_data(mut self, value: impl Into<String>) -> Self {
        self.chat_data = Some(value.into());
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#sendsharedwidget>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#sendsharedwidget>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#sendsharedwidget>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置展示媒体说明上方媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#sendsharedwidget>。
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// 设置是否静默发送。
    /// 官方文档：<https://core.telegram.org/bots/api#sendsharedwidget>。
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// 设置是否保护消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#sendsharedwidget>。
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// 设置是否允许付费广播，启用后可能扣除 Stars。
    /// 官方文档：<https://core.telegram.org/bots/api#sendsharedwidget>。
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// 设置消息效果标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendsharedwidget>。
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// 设置被回复消息及引用参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendsharedwidget>。
    pub fn reply_parameters(mut self, value: impl Into<ReplyParameters>) -> Self {
        self.reply_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#sendsharedwidget>。
    pub fn reply_markup(mut self, value: impl Into<ReplyMarkup>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for SendSharedWidget {
    type Response = Message;
    const METHOD: Method = Method::SendSharedWidget;
}

/// 发送Widget请求。
/// 官方文档：<https://core.telegram.org/bots/api#sendwidget>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SendWidget {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 消息所属的话题标识符。
    message_thread_id: Option<i64>,
    /// HTML 内容。
    html: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 宽度（像素）。
    width: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 高度（像素）。
    height: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 公开数据。
    public_data: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 聊天数据。
    chat_data: Option<String>,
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
    /// 允许查询。
    allow_queries: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 是否已分享。
    is_shared: Option<bool>,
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
    /// 被回复消息及引用参数。
    reply_parameters: Option<Box<ReplyParameters>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    reply_markup: Option<Box<ReplyMarkup>>,
}

impl std::fmt::Debug for SendWidget {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("SendWidget").finish_non_exhaustive()
    }
}

impl SendWidget {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#sendwidget>。
    pub fn new(chat_id: impl Into<ChatId>, html: impl Into<String>) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_thread_id: None,
            html: html.into(),
            width: None,
            height: None,
            public_data: None,
            chat_data: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            allow_queries: None,
            is_shared: None,
            disable_notification: None,
            protect_content: None,
            allow_paid_broadcast: None,
            message_effect_id: None,
            reply_parameters: None,
            reply_markup: None,
        }
    }

    /// 设置消息所属的话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendwidget>。
    pub fn message_thread_id(mut self, value: i64) -> Self {
        self.message_thread_id = Some(value);
        self
    }

    /// 设置宽度（像素）。
    /// 官方文档：<https://core.telegram.org/bots/api#sendwidget>。
    pub fn width(mut self, value: i64) -> Self {
        self.width = Some(value);
        self
    }

    /// 设置高度（像素）。
    /// 官方文档：<https://core.telegram.org/bots/api#sendwidget>。
    pub fn height(mut self, value: i64) -> Self {
        self.height = Some(value);
        self
    }

    /// 设置公开数据。
    /// 官方文档：<https://core.telegram.org/bots/api#sendwidget>。
    pub fn public_data(mut self, value: impl Into<String>) -> Self {
        self.public_data = Some(value.into());
        self
    }

    /// 设置聊天数据。
    /// 官方文档：<https://core.telegram.org/bots/api#sendwidget>。
    pub fn chat_data(mut self, value: impl Into<String>) -> Self {
        self.chat_data = Some(value.into());
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#sendwidget>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#sendwidget>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#sendwidget>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置展示媒体说明上方媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#sendwidget>。
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// 设置允许查询。
    /// 官方文档：<https://core.telegram.org/bots/api#sendwidget>。
    pub fn allow_queries(mut self, value: bool) -> Self {
        self.allow_queries = Some(value);
        self
    }

    /// 设置是否已分享。
    /// 官方文档：<https://core.telegram.org/bots/api#sendwidget>。
    pub fn is_shared(mut self, value: bool) -> Self {
        self.is_shared = Some(value);
        self
    }

    /// 设置是否静默发送。
    /// 官方文档：<https://core.telegram.org/bots/api#sendwidget>。
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// 设置是否保护消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#sendwidget>。
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// 设置是否允许付费广播，启用后可能扣除 Stars。
    /// 官方文档：<https://core.telegram.org/bots/api#sendwidget>。
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// 设置消息效果标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendwidget>。
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// 设置被回复消息及引用参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendwidget>。
    pub fn reply_parameters(mut self, value: impl Into<ReplyParameters>) -> Self {
        self.reply_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#sendwidget>。
    pub fn reply_markup(mut self, value: impl Into<ReplyMarkup>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for SendWidget {
    type Response = Message;
    const METHOD: Method = Method::SendWidget;
}

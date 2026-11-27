use serde::Serialize;
use serde_json::Value;

use super::{Method, Request};
use crate::{
    ChatId, EditMessageResult, Error, InlineKeyboard, Message, ParseMode, ReplyMarkup,
    ReplyParameters, Result, SentWebAppMessage,
};

/// 发送文字消息，默认纯文本，无隐式格式化。
/// 官方文档：<https://core.telegram.org/bots/api#sendmessage>。
#[derive(Debug, Serialize)]
pub struct SendMessage {
    chat_id: ChatId,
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
}

impl SendMessage {
    /// 指定聊天与文本，构造不联网；文本不能为空且最多 4096 个字符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendmessage>。
    pub fn new(chat_id: impl Into<ChatId>, text: impl Into<String>) -> Self {
        Self {
            chat_id: chat_id.into(),
            text: text.into(),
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
        validate_text(&self.text, self.parse_mode.is_none())
    }
}

/// 编辑普通消息或内联消息的文字。
/// 官方文档：<https://core.telegram.org/bots/api#editmessagetext>。
#[derive(Debug, Serialize)]
pub struct EditMessageText {
    #[serde(skip_serializing_if = "Option::is_none")]
    chat_id: Option<ChatId>,
    #[serde(skip_serializing_if = "Option::is_none")]
    message_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    inline_message_id: Option<String>,
    text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    parse_mode: Option<ParseMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    reply_markup: Option<InlineKeyboard>,
}

impl EditMessageText {
    /// 选择聊天中的消息并指定新文字。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagetext>。
    pub fn new(chat_id: impl Into<ChatId>, message_id: i64, text: impl Into<String>) -> Self {
        Self {
            chat_id: Some(chat_id.into()),
            message_id: Some(message_id),
            inline_message_id: None,
            text: text.into(),
            parse_mode: None,
            reply_markup: None,
        }
    }

    /// 按内联消息 ID 指定目标。
    /// 官方文档：<https://core.telegram.org/bots/api#editmessagetext>。
    pub fn inline(inline_message_id: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            chat_id: None,
            message_id: None,
            inline_message_id: Some(inline_message_id.into()),
            text: text.into(),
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
    type Response = EditMessageResult;
    const METHOD: Method = Method::EditMessageText;

    fn validate(&self) -> Result<()> {
        validate_text(&self.text, self.parse_mode.is_none())
    }
}

/// 删除消息；权限与删除时间限制由 Telegram 校验。
/// 官方文档：<https://core.telegram.org/bots/api#deletemessage>。
#[derive(Debug, Serialize)]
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
#[derive(Debug, Serialize)]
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

/// 回答 Mini App 查询，结果对象遵循官方 InlineQueryResult 协议。
/// 官方文档：<https://core.telegram.org/bots/api#answerwebappquery>。
#[derive(Debug, Serialize)]
pub struct AnswerWebAppQuery {
    web_app_query_id: String,
    result: Value,
}

impl AnswerWebAppQuery {
    /// 指定查询 ID 和官方内联结果 JSON；具体结果字段由调用方构造。
    /// 官方文档：<https://core.telegram.org/bots/api#answerwebappquery>。
    pub fn new(web_app_query_id: impl Into<String>, result: Value) -> Self {
        Self {
            web_app_query_id: web_app_query_id.into(),
            result,
        }
    }
}

impl Request for AnswerWebAppQuery {
    type Response = SentWebAppMessage;
    const METHOD: Method = Method::AnswerWebAppQuery;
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

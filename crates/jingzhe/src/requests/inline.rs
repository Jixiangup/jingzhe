use crate::files::CollectAttachments;
use crate::{
    Attachment, InlineQueryResult, InlineQueryResultsButton, KeyboardButton, Method,
    PreparedInlineMessage, PreparedKeyboardButton, Request, SentWebAppMessage,
};
use crate::{Error, Result};
use serde::{Deserialize, Serialize};

/// 回答内联查询请求。
/// 官方文档：<https://core.telegram.org/bots/api#answerinlinequery>。
#[derive(Clone, Serialize, Deserialize)]
pub struct AnswerInlineQuery {
    /// 内联查询标识符。
    inline_query_id: String,
    /// 查询结果列表。
    results: Vec<InlineQueryResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 客户端缓存结果的秒数。
    cache_time: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 是否个人。
    is_personal: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 下一offset。
    next_offset: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 按钮。
    button: Option<Box<InlineQueryResultsButton>>,
}

impl std::fmt::Debug for AnswerInlineQuery {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AnswerInlineQuery")
            .finish_non_exhaustive()
    }
}

impl AnswerInlineQuery {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#answerinlinequery>。
    pub fn new(
        inline_query_id: impl Into<String>,
        results: impl Into<Vec<InlineQueryResult>>,
    ) -> Self {
        Self {
            inline_query_id: inline_query_id.into(),
            results: results.into(),
            cache_time: None,
            is_personal: None,
            next_offset: None,
            button: None,
        }
    }

    /// 设置客户端缓存结果的秒数。
    /// 官方文档：<https://core.telegram.org/bots/api#answerinlinequery>。
    pub fn cache_time(mut self, value: i64) -> Self {
        self.cache_time = Some(value);
        self
    }

    /// 设置是否个人。
    /// 官方文档：<https://core.telegram.org/bots/api#answerinlinequery>。
    pub fn is_personal(mut self, value: bool) -> Self {
        self.is_personal = Some(value);
        self
    }

    /// 设置下一offset。
    /// 官方文档：<https://core.telegram.org/bots/api#answerinlinequery>。
    pub fn next_offset(mut self, value: impl Into<String>) -> Self {
        self.next_offset = Some(value.into());
        self
    }

    /// 设置按钮。
    /// 官方文档：<https://core.telegram.org/bots/api#answerinlinequery>。
    pub fn button(mut self, value: impl Into<InlineQueryResultsButton>) -> Self {
        self.button = Some(Box::new(value.into()));
        self
    }
}

impl Request for AnswerInlineQuery {
    fn validate(&self) -> Result<()> {
        if self.inline_query_id.is_empty()
            || self.results.len() > 50
            || self.cache_time.is_some_and(|seconds| seconds < 0)
        {
            return Err(Error::InvalidParameter {
                message: "内联查询 ID 不能为空，结果最多 50 项，缓存时间不能为负数",
            });
        }
        Ok(())
    }

    type Response = bool;
    const METHOD: Method = Method::AnswerInlineQuery;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.results.collect("/results", &mut attachments);
        attachments
    }
}

/// 回答Web应用查询请求。
/// 官方文档：<https://core.telegram.org/bots/api#answerwebappquery>。
#[derive(Clone, Serialize, Deserialize)]
pub struct AnswerWebAppQuery {
    /// Web应用查询标识符。
    web_app_query_id: String,
    /// 查询结果。
    result: Box<InlineQueryResult>,
}

impl std::fmt::Debug for AnswerWebAppQuery {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AnswerWebAppQuery")
            .finish_non_exhaustive()
    }
}

impl AnswerWebAppQuery {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#answerwebappquery>。
    pub fn new(web_app_query_id: impl Into<String>, result: impl Into<InlineQueryResult>) -> Self {
        Self {
            web_app_query_id: web_app_query_id.into(),
            result: Box::new(result.into()),
        }
    }
}

impl Request for AnswerWebAppQuery {
    fn validate(&self) -> Result<()> {
        if self.web_app_query_id.is_empty() {
            return Err(Error::InvalidParameter {
                message: "Mini App 查询 ID 不能为空，请使用当前事件的查询标识符",
            });
        }
        Ok(())
    }

    type Response = SentWebAppMessage;
    const METHOD: Method = Method::AnswerWebAppQuery;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.result.collect("/result", &mut attachments);
        attachments
    }
}

/// 保存预制内联消息请求。
/// 官方文档：<https://core.telegram.org/bots/api#savepreparedinlinemessage>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SavePreparedInlineMessage {
    /// 用户标识符。
    user_id: i64,
    /// 查询结果。
    result: Box<InlineQueryResult>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 允许用户聊天。
    allow_user_chats: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 允许机器人聊天。
    allow_bot_chats: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 允许群组聊天。
    allow_group_chats: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 允许频道聊天。
    allow_channel_chats: Option<bool>,
}

impl std::fmt::Debug for SavePreparedInlineMessage {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SavePreparedInlineMessage")
            .finish_non_exhaustive()
    }
}

impl SavePreparedInlineMessage {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#savepreparedinlinemessage>。
    pub fn new(user_id: i64, result: impl Into<InlineQueryResult>) -> Self {
        Self {
            user_id,
            result: Box::new(result.into()),
            allow_user_chats: None,
            allow_bot_chats: None,
            allow_group_chats: None,
            allow_channel_chats: None,
        }
    }

    /// 设置允许用户聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#savepreparedinlinemessage>。
    pub fn allow_user_chats(mut self, value: bool) -> Self {
        self.allow_user_chats = Some(value);
        self
    }

    /// 设置允许机器人聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#savepreparedinlinemessage>。
    pub fn allow_bot_chats(mut self, value: bool) -> Self {
        self.allow_bot_chats = Some(value);
        self
    }

    /// 设置允许群组聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#savepreparedinlinemessage>。
    pub fn allow_group_chats(mut self, value: bool) -> Self {
        self.allow_group_chats = Some(value);
        self
    }

    /// 设置允许频道聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#savepreparedinlinemessage>。
    pub fn allow_channel_chats(mut self, value: bool) -> Self {
        self.allow_channel_chats = Some(value);
        self
    }
}

impl Request for SavePreparedInlineMessage {
    type Response = PreparedInlineMessage;
    const METHOD: Method = Method::SavePreparedInlineMessage;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.result.collect("/result", &mut attachments);
        attachments
    }
}

/// 保存预制键盘按钮请求。
/// 官方文档：<https://core.telegram.org/bots/api#savepreparedkeyboardbutton>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SavePreparedKeyboardButton {
    /// 用户标识符。
    user_id: i64,
    /// 按钮。
    button: Box<KeyboardButton>,
}

impl std::fmt::Debug for SavePreparedKeyboardButton {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SavePreparedKeyboardButton")
            .finish_non_exhaustive()
    }
}

impl SavePreparedKeyboardButton {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#savepreparedkeyboardbutton>。
    pub fn new(user_id: i64, button: impl Into<KeyboardButton>) -> Self {
        Self {
            user_id,
            button: Box::new(button.into()),
        }
    }
}

impl Request for SavePreparedKeyboardButton {
    type Response = PreparedKeyboardButton;
    const METHOD: Method = Method::SavePreparedKeyboardButton;
}

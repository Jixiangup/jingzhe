use crate::{
    ChatId, EditMessageResult, GameHighScore, InlineKeyboard, Message, Method, ReplyParameters,
    Request,
};
use serde::{Deserialize, Serialize};

/// 获取游戏最高分数请求。
/// 官方文档：<https://core.telegram.org/bots/api#getgamehighscores>。
#[derive(Clone, Serialize, Deserialize)]
pub struct GetGameHighScores {
    /// 用户标识符。
    user_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 聊天标识符或公开用户名。
    chat_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 消息标识符。
    message_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 内联消息标识符。
    inline_message_id: Option<String>,
}

impl std::fmt::Debug for GetGameHighScores {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GetGameHighScores")
            .finish_non_exhaustive()
    }
}

impl GetGameHighScores {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getgamehighscores>。
    pub fn new(user_id: i64) -> Self {
        Self {
            user_id,
            chat_id: None,
            message_id: None,
            inline_message_id: None,
        }
    }

    /// 设置聊天标识符或公开用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#getgamehighscores>。
    pub fn chat_id(mut self, value: i64) -> Self {
        self.chat_id = Some(value);
        self
    }

    /// 设置消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#getgamehighscores>。
    pub fn message_id(mut self, value: i64) -> Self {
        self.message_id = Some(value);
        self
    }

    /// 设置内联消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#getgamehighscores>。
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.inline_message_id = Some(value.into());
        self
    }
}

impl Request for GetGameHighScores {
    type Response = Vec<GameHighScore>;
    const METHOD: Method = Method::GetGameHighScores;
}

/// 发送游戏请求。
/// 官方文档：<https://core.telegram.org/bots/api#sendgame>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SendGame {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 商业账户连接标识符。
    business_connection_id: Option<String>,
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 消息所属的话题标识符。
    message_thread_id: Option<i64>,
    /// 游戏简短名称。
    game_short_name: String,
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
    reply_markup: Option<Box<InlineKeyboard>>,
}

impl std::fmt::Debug for SendGame {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("SendGame").finish_non_exhaustive()
    }
}

impl SendGame {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#sendgame>。
    pub fn new(chat_id: impl Into<ChatId>, game_short_name: impl Into<String>) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_thread_id: None,
            game_short_name: game_short_name.into(),
            disable_notification: None,
            protect_content: None,
            allow_paid_broadcast: None,
            message_effect_id: None,
            reply_parameters: None,
            reply_markup: None,
        }
    }

    /// 设置商业账户连接标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendgame>。
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// 设置消息所属的话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendgame>。
    pub fn message_thread_id(mut self, value: i64) -> Self {
        self.message_thread_id = Some(value);
        self
    }

    /// 设置是否静默发送。
    /// 官方文档：<https://core.telegram.org/bots/api#sendgame>。
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// 设置是否保护消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#sendgame>。
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// 设置是否允许付费广播，启用后可能扣除 Stars。
    /// 官方文档：<https://core.telegram.org/bots/api#sendgame>。
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// 设置消息效果标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendgame>。
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// 设置被回复消息及引用参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendgame>。
    pub fn reply_parameters(mut self, value: impl Into<ReplyParameters>) -> Self {
        self.reply_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#sendgame>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for SendGame {
    type Response = Message;
    const METHOD: Method = Method::SendGame;
}

/// 设置游戏分数请求。
/// 官方文档：<https://core.telegram.org/bots/api#setgamescore>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SetGameScore {
    /// 用户标识符。
    user_id: i64,
    /// 分数。
    score: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 强制。
    force: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 禁用编辑消息。
    disable_edit_message: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 聊天标识符或公开用户名。
    chat_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 消息标识符。
    message_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 内联消息标识符。
    inline_message_id: Option<String>,
}

impl std::fmt::Debug for SetGameScore {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetGameScore")
            .finish_non_exhaustive()
    }
}

impl SetGameScore {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setgamescore>。
    pub fn new(user_id: i64, score: i64) -> Self {
        Self {
            user_id,
            score,
            force: None,
            disable_edit_message: None,
            chat_id: None,
            message_id: None,
            inline_message_id: None,
        }
    }

    /// 设置强制。
    /// 官方文档：<https://core.telegram.org/bots/api#setgamescore>。
    pub fn force(mut self, value: bool) -> Self {
        self.force = Some(value);
        self
    }

    /// 设置禁用编辑消息。
    /// 官方文档：<https://core.telegram.org/bots/api#setgamescore>。
    pub fn disable_edit_message(mut self, value: bool) -> Self {
        self.disable_edit_message = Some(value);
        self
    }

    /// 设置聊天标识符或公开用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#setgamescore>。
    pub fn chat_id(mut self, value: i64) -> Self {
        self.chat_id = Some(value);
        self
    }

    /// 设置消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#setgamescore>。
    pub fn message_id(mut self, value: i64) -> Self {
        self.message_id = Some(value);
        self
    }

    /// 设置内联消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#setgamescore>。
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.inline_message_id = Some(value.into());
        self
    }
}

impl Request for SetGameScore {
    type Response = EditMessageResult;
    const METHOD: Method = Method::SetGameScore;
}

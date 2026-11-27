use crate::{Animation, MessageEntity, PhotoSize, User};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// 游戏。
/// 官方文档：<https://core.telegram.org/bots/api#game>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Game {
    /// 标题。
    pub title: String,
    /// 说明。
    pub description: String,
    /// 图片。
    pub photo: Vec<PhotoSize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本内容。
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本entities。
    pub text_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 动画。
    pub animation: Option<Box<Animation>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl Game {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#game>。
    pub fn new(
        title: impl Into<String>,
        description: impl Into<String>,
        photo: impl Into<Vec<PhotoSize>>,
    ) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            photo: photo.into(),
            text: None,
            text_entities: None,
            animation: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置文本内容。
    /// 官方文档：<https://core.telegram.org/bots/api#game>。
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    /// 设置文本entities。
    /// 官方文档：<https://core.telegram.org/bots/api#game>。
    pub fn text_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.text_entities = Some(value.into());
        self
    }

    /// 设置动画。
    /// 官方文档：<https://core.telegram.org/bots/api#game>。
    pub fn animation(mut self, value: impl Into<Animation>) -> Self {
        self.animation = Some(Box::new(value.into()));
        self
    }
}

/// 回调游戏。
/// 官方文档：<https://core.telegram.org/bots/api#callbackgame>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct CallbackGame {
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl CallbackGame {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#callbackgame>。
    pub fn new() -> Self {
        Self {
            extra: BTreeMap::new(),
        }
    }
}

/// 游戏最高分数。
/// 官方文档：<https://core.telegram.org/bots/api#gamehighscore>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GameHighScore {
    /// 位置。
    pub position: i64,
    /// 用户。
    pub user: Box<User>,
    /// 分数。
    pub score: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl GameHighScore {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#gamehighscore>。
    pub fn new(position: i64, user: impl Into<User>, score: i64) -> Self {
        Self {
            position,
            user: Box::new(user.into()),
            score,
            extra: BTreeMap::new(),
        }
    }
}

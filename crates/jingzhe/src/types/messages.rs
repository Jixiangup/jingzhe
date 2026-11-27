use super::tags::{
    MessageOriginChannelType, MessageOriginChatType, MessageOriginHiddenUserType,
    MessageOriginUserType, ReactionTypeCustomEmojiType, ReactionTypeEmojiType,
    ReactionTypePaidType,
};
use crate::ParseMode;
use crate::{
    Animation, Audio, Chat, Contact, Dice, Document, Game, Giveaway, GiveawayWinners, Invoice,
    LivePhoto, Location, Message, MessageEntity, PaidMediaInfo, PhotoSize, Poll, RichText,
    StarAmount, Sticker, Story, User, Venue, Video, VideoNote, Voice, Widget,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// 消息标识符。
/// 官方文档：<https://core.telegram.org/bots/api#messageid>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MessageId {
    /// 消息标识符。
    pub message_id: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl MessageId {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#messageid>。
    pub fn new(message_id: i64) -> Self {
        Self {
            message_id,
            extra: BTreeMap::new(),
        }
    }
}

/// 不可访问消息。
/// 官方文档：<https://core.telegram.org/bots/api#inaccessiblemessage>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InaccessibleMessage {
    /// 聊天。
    pub chat: Box<Chat>,
    /// 消息标识符。
    pub message_id: i64,
    /// Unix 时间戳（秒）。
    pub date: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InaccessibleMessage {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inaccessiblemessage>。
    pub fn new(chat: impl Into<Chat>, message_id: i64, date: i64) -> Self {
        Self {
            chat: Box::new(chat.into()),
            message_id,
            date,
            extra: BTreeMap::new(),
        }
    }
}

/// 回调中的普通消息或不可访问消息。
/// 官方文档：<https://core.telegram.org/bots/api#maybeinaccessiblemessage>。
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum MaybeInaccessibleMessage {
    /// 消息。
    Message(Box<Message>),
    /// 不可访问消息。
    InaccessibleMessage(Box<InaccessibleMessage>),
}

impl From<Message> for MaybeInaccessibleMessage {
    fn from(value: Message) -> Self {
        Self::Message(Box::new(value))
    }
}

impl From<InaccessibleMessage> for MaybeInaccessibleMessage {
    fn from(value: InaccessibleMessage) -> Self {
        Self::InaccessibleMessage(Box::new(value))
    }
}

impl<'de> Deserialize<'de> for MaybeInaccessibleMessage {
    fn deserialize<D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> std::result::Result<Self, D::Error> {
        let value = Value::deserialize(deserializer)?;
        if value.get("date").and_then(Value::as_i64) == Some(0) {
            serde_json::from_value(value)
                .map(|message| Self::InaccessibleMessage(Box::new(message)))
                .map_err(serde::de::Error::custom)
        } else {
            serde_json::from_value(value)
                .map(|message| Self::Message(Box::new(message)))
                .map_err(serde::de::Error::custom)
        }
    }
}

/// 文本引用。
/// 官方文档：<https://core.telegram.org/bots/api#textquote>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TextQuote {
    /// 文本内容。
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本实体，偏移和长度以 UTF-16 单元计数。
    pub entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 富文本文本。
    pub rich_texts: Option<Vec<RichText>>,
    /// 位置。
    pub position: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否手动。
    pub is_manual: Option<bool>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl TextQuote {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#textquote>。
    pub fn new(text: impl Into<String>, position: i64) -> Self {
        Self {
            text: text.into(),
            entities: None,
            rich_texts: None,
            position,
            is_manual: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置文本实体，偏移和长度以 UTF-16 单元计数。
    /// 官方文档：<https://core.telegram.org/bots/api#textquote>。
    pub fn entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.entities = Some(value.into());
        self
    }

    /// 设置富文本文本。
    /// 官方文档：<https://core.telegram.org/bots/api#textquote>。
    pub fn rich_texts(mut self, value: impl Into<Vec<RichText>>) -> Self {
        self.rich_texts = Some(value.into());
        self
    }

    /// 设置是否手动。
    /// 官方文档：<https://core.telegram.org/bots/api#textquote>。
    pub fn is_manual(mut self, value: bool) -> Self {
        self.is_manual = Some(value);
        self
    }
}

/// 外部回复信息。
/// 官方文档：<https://core.telegram.org/bots/api#externalreplyinfo>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ExternalReplyInfo {
    /// 来源。
    pub origin: Box<MessageOrigin>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 聊天。
    pub chat: Option<Box<Chat>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 消息标识符。
    pub message_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 链接预览选项。
    pub link_preview_options: Option<Box<LinkPreviewOptions>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 动画。
    pub animation: Option<Box<Animation>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 音频。
    pub audio: Option<Box<Audio>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文档。
    pub document: Option<Box<Document>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 实时图片。
    pub live_photo: Option<Box<LivePhoto>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 已支付媒体。
    pub paid_media: Option<Box<PaidMediaInfo>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 图片。
    pub photo: Option<Vec<PhotoSize>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 贴纸。
    pub sticker: Option<Box<Sticker>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 故事。
    pub story: Option<Box<Story>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 视频。
    pub video: Option<Box<Video>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 视频短消息。
    pub video_note: Option<Box<VideoNote>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 语音。
    pub voice: Option<Box<Voice>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Widget。
    pub widget: Option<Box<Widget>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 有媒体剧透。
    pub has_media_spoiler: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 清单。
    pub checklist: Option<Box<Checklist>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 联系人。
    pub contact: Option<Box<Contact>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 骰子。
    pub dice: Option<Box<Dice>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 游戏。
    pub game: Option<Box<Game>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 赠送活动。
    pub giveaway: Option<Box<Giveaway>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 赠送活动获奖者。
    pub giveaway_winners: Option<Box<GiveawayWinners>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 发票。
    pub invoice: Option<Box<Invoice>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 位置。
    pub location: Option<Box<Location>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 投票。
    pub poll: Option<Box<Poll>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 场所。
    pub venue: Option<Box<Venue>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ExternalReplyInfo {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#externalreplyinfo>。
    pub fn new(origin: impl Into<MessageOrigin>) -> Self {
        Self {
            origin: Box::new(origin.into()),
            chat: None,
            message_id: None,
            link_preview_options: None,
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
            has_media_spoiler: None,
            checklist: None,
            contact: None,
            dice: None,
            game: None,
            giveaway: None,
            giveaway_winners: None,
            invoice: None,
            location: None,
            poll: None,
            venue: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#externalreplyinfo>。
    pub fn chat(mut self, value: impl Into<Chat>) -> Self {
        self.chat = Some(Box::new(value.into()));
        self
    }

    /// 设置消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#externalreplyinfo>。
    pub fn message_id(mut self, value: i64) -> Self {
        self.message_id = Some(value);
        self
    }

    /// 设置链接预览选项。
    /// 官方文档：<https://core.telegram.org/bots/api#externalreplyinfo>。
    pub fn link_preview_options(mut self, value: impl Into<LinkPreviewOptions>) -> Self {
        self.link_preview_options = Some(Box::new(value.into()));
        self
    }

    /// 设置动画。
    /// 官方文档：<https://core.telegram.org/bots/api#externalreplyinfo>。
    pub fn animation(mut self, value: impl Into<Animation>) -> Self {
        self.animation = Some(Box::new(value.into()));
        self
    }

    /// 设置音频。
    /// 官方文档：<https://core.telegram.org/bots/api#externalreplyinfo>。
    pub fn audio(mut self, value: impl Into<Audio>) -> Self {
        self.audio = Some(Box::new(value.into()));
        self
    }

    /// 设置文档。
    /// 官方文档：<https://core.telegram.org/bots/api#externalreplyinfo>。
    pub fn document(mut self, value: impl Into<Document>) -> Self {
        self.document = Some(Box::new(value.into()));
        self
    }

    /// 设置实时图片。
    /// 官方文档：<https://core.telegram.org/bots/api#externalreplyinfo>。
    pub fn live_photo(mut self, value: impl Into<LivePhoto>) -> Self {
        self.live_photo = Some(Box::new(value.into()));
        self
    }

    /// 设置已支付媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#externalreplyinfo>。
    pub fn paid_media(mut self, value: impl Into<PaidMediaInfo>) -> Self {
        self.paid_media = Some(Box::new(value.into()));
        self
    }

    /// 设置图片。
    /// 官方文档：<https://core.telegram.org/bots/api#externalreplyinfo>。
    pub fn photo(mut self, value: impl Into<Vec<PhotoSize>>) -> Self {
        self.photo = Some(value.into());
        self
    }

    /// 设置贴纸。
    /// 官方文档：<https://core.telegram.org/bots/api#externalreplyinfo>。
    pub fn sticker(mut self, value: impl Into<Sticker>) -> Self {
        self.sticker = Some(Box::new(value.into()));
        self
    }

    /// 设置故事。
    /// 官方文档：<https://core.telegram.org/bots/api#externalreplyinfo>。
    pub fn story(mut self, value: impl Into<Story>) -> Self {
        self.story = Some(Box::new(value.into()));
        self
    }

    /// 设置视频。
    /// 官方文档：<https://core.telegram.org/bots/api#externalreplyinfo>。
    pub fn video(mut self, value: impl Into<Video>) -> Self {
        self.video = Some(Box::new(value.into()));
        self
    }

    /// 设置视频短消息。
    /// 官方文档：<https://core.telegram.org/bots/api#externalreplyinfo>。
    pub fn video_note(mut self, value: impl Into<VideoNote>) -> Self {
        self.video_note = Some(Box::new(value.into()));
        self
    }

    /// 设置语音。
    /// 官方文档：<https://core.telegram.org/bots/api#externalreplyinfo>。
    pub fn voice(mut self, value: impl Into<Voice>) -> Self {
        self.voice = Some(Box::new(value.into()));
        self
    }

    /// 设置Widget。
    /// 官方文档：<https://core.telegram.org/bots/api#externalreplyinfo>。
    pub fn widget(mut self, value: impl Into<Widget>) -> Self {
        self.widget = Some(Box::new(value.into()));
        self
    }

    /// 设置有媒体剧透。
    /// 官方文档：<https://core.telegram.org/bots/api#externalreplyinfo>。
    pub fn has_media_spoiler(mut self, value: bool) -> Self {
        self.has_media_spoiler = Some(value);
        self
    }

    /// 设置清单。
    /// 官方文档：<https://core.telegram.org/bots/api#externalreplyinfo>。
    pub fn checklist(mut self, value: impl Into<Checklist>) -> Self {
        self.checklist = Some(Box::new(value.into()));
        self
    }

    /// 设置联系人。
    /// 官方文档：<https://core.telegram.org/bots/api#externalreplyinfo>。
    pub fn contact(mut self, value: impl Into<Contact>) -> Self {
        self.contact = Some(Box::new(value.into()));
        self
    }

    /// 设置骰子。
    /// 官方文档：<https://core.telegram.org/bots/api#externalreplyinfo>。
    pub fn dice(mut self, value: impl Into<Dice>) -> Self {
        self.dice = Some(Box::new(value.into()));
        self
    }

    /// 设置游戏。
    /// 官方文档：<https://core.telegram.org/bots/api#externalreplyinfo>。
    pub fn game(mut self, value: impl Into<Game>) -> Self {
        self.game = Some(Box::new(value.into()));
        self
    }

    /// 设置赠送活动。
    /// 官方文档：<https://core.telegram.org/bots/api#externalreplyinfo>。
    pub fn giveaway(mut self, value: impl Into<Giveaway>) -> Self {
        self.giveaway = Some(Box::new(value.into()));
        self
    }

    /// 设置赠送活动获奖者。
    /// 官方文档：<https://core.telegram.org/bots/api#externalreplyinfo>。
    pub fn giveaway_winners(mut self, value: impl Into<GiveawayWinners>) -> Self {
        self.giveaway_winners = Some(Box::new(value.into()));
        self
    }

    /// 设置发票。
    /// 官方文档：<https://core.telegram.org/bots/api#externalreplyinfo>。
    pub fn invoice(mut self, value: impl Into<Invoice>) -> Self {
        self.invoice = Some(Box::new(value.into()));
        self
    }

    /// 设置位置。
    /// 官方文档：<https://core.telegram.org/bots/api#externalreplyinfo>。
    pub fn location(mut self, value: impl Into<Location>) -> Self {
        self.location = Some(Box::new(value.into()));
        self
    }

    /// 设置投票。
    /// 官方文档：<https://core.telegram.org/bots/api#externalreplyinfo>。
    pub fn poll(mut self, value: impl Into<Poll>) -> Self {
        self.poll = Some(Box::new(value.into()));
        self
    }

    /// 设置场所。
    /// 官方文档：<https://core.telegram.org/bots/api#externalreplyinfo>。
    pub fn venue(mut self, value: impl Into<Venue>) -> Self {
        self.venue = Some(Box::new(value.into()));
        self
    }
}

/// 临时消息参数。
/// 官方文档：<https://core.telegram.org/bots/api#ephemeralmessageparameters>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct EphemeralMessageParameters {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 接收者用户标识符。
    pub receiver_user_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 按钮回调查询标识符。
    pub callback_query_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 替换回调查询消息。
    pub replace_callback_query_message: Option<bool>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl EphemeralMessageParameters {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#ephemeralmessageparameters>。
    pub fn new() -> Self {
        Self {
            receiver_user_id: None,
            callback_query_id: None,
            replace_callback_query_message: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置接收者用户标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#ephemeralmessageparameters>。
    pub fn receiver_user_id(mut self, value: i64) -> Self {
        self.receiver_user_id = Some(value);
        self
    }

    /// 设置按钮回调查询标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#ephemeralmessageparameters>。
    pub fn callback_query_id(mut self, value: impl Into<String>) -> Self {
        self.callback_query_id = Some(value.into());
        self
    }

    /// 设置替换回调查询消息。
    /// 官方文档：<https://core.telegram.org/bots/api#ephemeralmessageparameters>。
    pub fn replace_callback_query_message(mut self, value: bool) -> Self {
        self.replace_callback_query_message = Some(value);
        self
    }
}

/// 消息来源。
/// 官方文档：<https://core.telegram.org/bots/api#messageorigin>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum MessageOrigin {
    /// 用户。
    User(Box<MessageOriginUser>),
    /// 隐藏用户。
    HiddenUser(Box<MessageOriginHiddenUser>),
    /// 聊天。
    Chat(Box<MessageOriginChat>),
    /// 频道。
    Channel(Box<MessageOriginChannel>),
}

impl From<MessageOriginUser> for MessageOrigin {
    fn from(value: MessageOriginUser) -> Self {
        Self::User(Box::new(value))
    }
}

impl From<MessageOriginHiddenUser> for MessageOrigin {
    fn from(value: MessageOriginHiddenUser) -> Self {
        Self::HiddenUser(Box::new(value))
    }
}

impl From<MessageOriginChat> for MessageOrigin {
    fn from(value: MessageOriginChat) -> Self {
        Self::Chat(Box::new(value))
    }
}

impl From<MessageOriginChannel> for MessageOrigin {
    fn from(value: MessageOriginChannel) -> Self {
        Self::Channel(Box::new(value))
    }
}

/// 消息来源用户。
/// 官方文档：<https://core.telegram.org/bots/api#messageoriginuser>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MessageOriginUser {
    r#type: MessageOriginUserType,
    /// Unix 时间戳（秒）。
    pub date: i64,
    /// 发送者用户。
    pub sender_user: Box<User>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl MessageOriginUser {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#messageoriginuser>。
    pub fn new(date: i64, sender_user: impl Into<User>) -> Self {
        Self {
            r#type: Default::default(),
            date,
            sender_user: Box::new(sender_user.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 消息来源隐藏用户。
/// 官方文档：<https://core.telegram.org/bots/api#messageoriginhiddenuser>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MessageOriginHiddenUser {
    r#type: MessageOriginHiddenUserType,
    /// Unix 时间戳（秒）。
    pub date: i64,
    /// 发送者用户名称。
    pub sender_user_name: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl MessageOriginHiddenUser {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#messageoriginhiddenuser>。
    pub fn new(date: i64, sender_user_name: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            date,
            sender_user_name: sender_user_name.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 消息来源聊天。
/// 官方文档：<https://core.telegram.org/bots/api#messageoriginchat>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MessageOriginChat {
    r#type: MessageOriginChatType,
    /// Unix 时间戳（秒）。
    pub date: i64,
    /// 发送者聊天。
    pub sender_chat: Box<Chat>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 作者签名。
    pub author_signature: Option<String>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl MessageOriginChat {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#messageoriginchat>。
    pub fn new(date: i64, sender_chat: impl Into<Chat>) -> Self {
        Self {
            r#type: Default::default(),
            date,
            sender_chat: Box::new(sender_chat.into()),
            author_signature: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置作者签名。
    /// 官方文档：<https://core.telegram.org/bots/api#messageoriginchat>。
    pub fn author_signature(mut self, value: impl Into<String>) -> Self {
        self.author_signature = Some(value.into());
        self
    }
}

/// 消息来源频道。
/// 官方文档：<https://core.telegram.org/bots/api#messageoriginchannel>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MessageOriginChannel {
    r#type: MessageOriginChannelType,
    /// Unix 时间戳（秒）。
    pub date: i64,
    /// 聊天。
    pub chat: Box<Chat>,
    /// 消息标识符。
    pub message_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 作者签名。
    pub author_signature: Option<String>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl MessageOriginChannel {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#messageoriginchannel>。
    pub fn new(date: i64, chat: impl Into<Chat>, message_id: i64) -> Self {
        Self {
            r#type: Default::default(),
            date,
            chat: Box::new(chat.into()),
            message_id,
            author_signature: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置作者签名。
    /// 官方文档：<https://core.telegram.org/bots/api#messageoriginchannel>。
    pub fn author_signature(mut self, value: impl Into<String>) -> Self {
        self.author_signature = Some(value.into());
        self
    }
}

/// 链接。
/// 官方文档：<https://core.telegram.org/bots/api#link>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Link {
    /// 访问地址。
    pub url: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl Link {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#link>。
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 清单任务。
/// 官方文档：<https://core.telegram.org/bots/api#checklisttask>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChecklistTask {
    /// 唯一标识符。
    pub id: i64,
    /// 文本内容。
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本entities。
    pub text_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 已完成由用户。
    pub completed_by_user: Option<Box<User>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 已完成由聊天。
    pub completed_by_chat: Option<Box<Chat>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 完成日期。
    pub completion_date: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChecklistTask {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#checklisttask>。
    pub fn new(id: i64, text: impl Into<String>) -> Self {
        Self {
            id,
            text: text.into(),
            text_entities: None,
            completed_by_user: None,
            completed_by_chat: None,
            completion_date: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置文本entities。
    /// 官方文档：<https://core.telegram.org/bots/api#checklisttask>。
    pub fn text_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.text_entities = Some(value.into());
        self
    }

    /// 设置已完成由用户。
    /// 官方文档：<https://core.telegram.org/bots/api#checklisttask>。
    pub fn completed_by_user(mut self, value: impl Into<User>) -> Self {
        self.completed_by_user = Some(Box::new(value.into()));
        self
    }

    /// 设置已完成由聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#checklisttask>。
    pub fn completed_by_chat(mut self, value: impl Into<Chat>) -> Self {
        self.completed_by_chat = Some(Box::new(value.into()));
        self
    }

    /// 设置完成日期。
    /// 官方文档：<https://core.telegram.org/bots/api#checklisttask>。
    pub fn completion_date(mut self, value: i64) -> Self {
        self.completion_date = Some(value);
        self
    }
}

/// 清单。
/// 官方文档：<https://core.telegram.org/bots/api#checklist>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Checklist {
    /// 标题。
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 标题entities。
    pub title_entities: Option<Vec<MessageEntity>>,
    /// 任务。
    pub tasks: Vec<ChecklistTask>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 他人可添加任务。
    pub others_can_add_tasks: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 他人可标记任务作为已完成。
    pub others_can_mark_tasks_as_done: Option<bool>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl Checklist {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#checklist>。
    pub fn new(title: impl Into<String>, tasks: impl Into<Vec<ChecklistTask>>) -> Self {
        Self {
            title: title.into(),
            title_entities: None,
            tasks: tasks.into(),
            others_can_add_tasks: None,
            others_can_mark_tasks_as_done: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置标题entities。
    /// 官方文档：<https://core.telegram.org/bots/api#checklist>。
    pub fn title_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.title_entities = Some(value.into());
        self
    }

    /// 设置他人可添加任务。
    /// 官方文档：<https://core.telegram.org/bots/api#checklist>。
    pub fn others_can_add_tasks(mut self, value: bool) -> Self {
        self.others_can_add_tasks = Some(value);
        self
    }

    /// 设置他人可标记任务作为已完成。
    /// 官方文档：<https://core.telegram.org/bots/api#checklist>。
    pub fn others_can_mark_tasks_as_done(mut self, value: bool) -> Self {
        self.others_can_mark_tasks_as_done = Some(value);
        self
    }
}

/// 输入清单任务。
/// 官方文档：<https://core.telegram.org/bots/api#inputchecklisttask>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputChecklistTask {
    /// 唯一标识符。
    pub id: i64,
    /// 文本内容。
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本格式，支持 HTML 或 MarkdownV2。
    pub parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本entities。
    pub text_entities: Option<Vec<MessageEntity>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputChecklistTask {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputchecklisttask>。
    pub fn new(id: i64, text: impl Into<String>) -> Self {
        Self {
            id,
            text: text.into(),
            parse_mode: None,
            text_entities: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#inputchecklisttask>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置文本entities。
    /// 官方文档：<https://core.telegram.org/bots/api#inputchecklisttask>。
    pub fn text_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.text_entities = Some(value.into());
        self
    }
}

/// 输入清单。
/// 官方文档：<https://core.telegram.org/bots/api#inputchecklist>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputChecklist {
    /// 标题。
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本格式，支持 HTML 或 MarkdownV2。
    pub parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 标题entities。
    pub title_entities: Option<Vec<MessageEntity>>,
    /// 任务。
    pub tasks: Vec<InputChecklistTask>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 他人可添加任务。
    pub others_can_add_tasks: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 他人可标记任务作为已完成。
    pub others_can_mark_tasks_as_done: Option<bool>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputChecklist {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputchecklist>。
    pub fn new(title: impl Into<String>, tasks: impl Into<Vec<InputChecklistTask>>) -> Self {
        Self {
            title: title.into(),
            parse_mode: None,
            title_entities: None,
            tasks: tasks.into(),
            others_can_add_tasks: None,
            others_can_mark_tasks_as_done: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#inputchecklist>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置标题entities。
    /// 官方文档：<https://core.telegram.org/bots/api#inputchecklist>。
    pub fn title_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.title_entities = Some(value.into());
        self
    }

    /// 设置他人可添加任务。
    /// 官方文档：<https://core.telegram.org/bots/api#inputchecklist>。
    pub fn others_can_add_tasks(mut self, value: bool) -> Self {
        self.others_can_add_tasks = Some(value);
        self
    }

    /// 设置他人可标记任务作为已完成。
    /// 官方文档：<https://core.telegram.org/bots/api#inputchecklist>。
    pub fn others_can_mark_tasks_as_done(mut self, value: bool) -> Self {
        self.others_can_mark_tasks_as_done = Some(value);
        self
    }
}

/// 接近提醒触发。
/// 官方文档：<https://core.telegram.org/bots/api#proximityalerttriggered>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProximityAlertTriggered {
    /// 到访者。
    pub traveler: Box<User>,
    /// 观察者。
    pub watcher: Box<User>,
    /// 距离。
    pub distance: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ProximityAlertTriggered {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#proximityalerttriggered>。
    pub fn new(traveler: impl Into<User>, watcher: impl Into<User>, distance: i64) -> Self {
        Self {
            traveler: Box::new(traveler.into()),
            watcher: Box::new(watcher.into()),
            distance,
            extra: BTreeMap::new(),
        }
    }
}

/// 消息自动删除计时器变更。
/// 官方文档：<https://core.telegram.org/bots/api#messageautodeletetimerchanged>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MessageAutoDeleteTimerChanged {
    /// 消息自动删除时间。
    pub message_auto_delete_time: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl MessageAutoDeleteTimerChanged {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#messageautodeletetimerchanged>。
    pub fn new(message_auto_delete_time: i64) -> Self {
        Self {
            message_auto_delete_time,
            extra: BTreeMap::new(),
        }
    }
}

/// 消息生成已停止。
/// 官方文档：<https://core.telegram.org/bots/api#messagegenerationstopped>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MessageGenerationStopped {
    /// 聊天。
    pub chat: Box<Chat>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 消息所属的话题标识符。
    pub message_thread_id: Option<i64>,
    /// 草稿标识符。
    pub draft_id: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl MessageGenerationStopped {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#messagegenerationstopped>。
    pub fn new(chat: impl Into<Chat>, draft_id: i64) -> Self {
        Self {
            chat: Box::new(chat.into()),
            message_thread_id: None,
            draft_id,
            extra: BTreeMap::new(),
        }
    }

    /// 设置消息所属的话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#messagegenerationstopped>。
    pub fn message_thread_id(mut self, value: i64) -> Self {
        self.message_thread_id = Some(value);
        self
    }
}

/// 清单任务已完成。
/// 官方文档：<https://core.telegram.org/bots/api#checklisttasksdone>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct ChecklistTasksDone {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 清单消息。
    pub checklist_message: Option<Box<Message>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 标记作为已完成任务标识符列表。
    pub marked_as_done_task_ids: Option<Vec<i64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 标记作为否已完成任务标识符列表。
    pub marked_as_not_done_task_ids: Option<Vec<i64>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChecklistTasksDone {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#checklisttasksdone>。
    pub fn new() -> Self {
        Self {
            checklist_message: None,
            marked_as_done_task_ids: None,
            marked_as_not_done_task_ids: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置清单消息。
    /// 官方文档：<https://core.telegram.org/bots/api#checklisttasksdone>。
    pub fn checklist_message(mut self, value: impl Into<Message>) -> Self {
        self.checklist_message = Some(Box::new(value.into()));
        self
    }

    /// 设置标记作为已完成任务标识符列表。
    /// 官方文档：<https://core.telegram.org/bots/api#checklisttasksdone>。
    pub fn marked_as_done_task_ids(mut self, value: impl Into<Vec<i64>>) -> Self {
        self.marked_as_done_task_ids = Some(value.into());
        self
    }

    /// 设置标记作为否已完成任务标识符列表。
    /// 官方文档：<https://core.telegram.org/bots/api#checklisttasksdone>。
    pub fn marked_as_not_done_task_ids(mut self, value: impl Into<Vec<i64>>) -> Self {
        self.marked_as_not_done_task_ids = Some(value.into());
        self
    }
}

/// 清单任务已添加。
/// 官方文档：<https://core.telegram.org/bots/api#checklisttasksadded>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChecklistTasksAdded {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 清单消息。
    pub checklist_message: Option<Box<Message>>,
    /// 任务。
    pub tasks: Vec<ChecklistTask>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChecklistTasksAdded {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#checklisttasksadded>。
    pub fn new(tasks: impl Into<Vec<ChecklistTask>>) -> Self {
        Self {
            checklist_message: None,
            tasks: tasks.into(),
            extra: BTreeMap::new(),
        }
    }

    /// 设置清单消息。
    /// 官方文档：<https://core.telegram.org/bots/api#checklisttasksadded>。
    pub fn checklist_message(mut self, value: impl Into<Message>) -> Self {
        self.checklist_message = Some(Box::new(value.into()));
        self
    }
}

/// 已分享用户。
/// 官方文档：<https://core.telegram.org/bots/api#shareduser>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SharedUser {
    /// 用户标识符。
    pub user_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 名字。
    pub first_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 姓氏。
    pub last_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 用户名。
    pub username: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 图片。
    pub photo: Option<Vec<PhotoSize>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl SharedUser {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#shareduser>。
    pub fn new(user_id: i64) -> Self {
        Self {
            user_id,
            first_name: None,
            last_name: None,
            username: None,
            photo: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置名字。
    /// 官方文档：<https://core.telegram.org/bots/api#shareduser>。
    pub fn first_name(mut self, value: impl Into<String>) -> Self {
        self.first_name = Some(value.into());
        self
    }

    /// 设置姓氏。
    /// 官方文档：<https://core.telegram.org/bots/api#shareduser>。
    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.last_name = Some(value.into());
        self
    }

    /// 设置用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#shareduser>。
    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.username = Some(value.into());
        self
    }

    /// 设置图片。
    /// 官方文档：<https://core.telegram.org/bots/api#shareduser>。
    pub fn photo(mut self, value: impl Into<Vec<PhotoSize>>) -> Self {
        self.photo = Some(value.into());
        self
    }
}

/// 用户已分享。
/// 官方文档：<https://core.telegram.org/bots/api#usersshared>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UsersShared {
    /// 同一消息内唯一的请求标识符。
    pub request_id: i64,
    /// 用户。
    pub users: Vec<SharedUser>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl UsersShared {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#usersshared>。
    pub fn new(request_id: i64, users: impl Into<Vec<SharedUser>>) -> Self {
        Self {
            request_id,
            users: users.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 聊天已分享。
/// 官方文档：<https://core.telegram.org/bots/api#chatshared>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatShared {
    /// 同一消息内唯一的请求标识符。
    pub request_id: i64,
    /// 聊天标识符或公开用户名。
    pub chat_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 标题。
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 用户名。
    pub username: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 图片。
    pub photo: Option<Vec<PhotoSize>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChatShared {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#chatshared>。
    pub fn new(request_id: i64, chat_id: i64) -> Self {
        Self {
            request_id,
            chat_id,
            title: None,
            username: None,
            photo: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置标题。
    /// 官方文档：<https://core.telegram.org/bots/api#chatshared>。
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// 设置用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#chatshared>。
    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.username = Some(value.into());
        self
    }

    /// 设置图片。
    /// 官方文档：<https://core.telegram.org/bots/api#chatshared>。
    pub fn photo(mut self, value: impl Into<Vec<PhotoSize>>) -> Self {
        self.photo = Some(value.into());
        self
    }
}

/// 写入访问允许。
/// 官方文档：<https://core.telegram.org/bots/api#writeaccessallowed>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct WriteAccessAllowed {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 来源请求。
    pub from_request: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Web应用名称。
    pub web_app_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 来源附件菜单。
    pub from_attachment_menu: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 邀请者。
    pub inviter: Option<Box<User>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl WriteAccessAllowed {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#writeaccessallowed>。
    pub fn new() -> Self {
        Self {
            from_request: None,
            web_app_name: None,
            from_attachment_menu: None,
            inviter: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置来源请求。
    /// 官方文档：<https://core.telegram.org/bots/api#writeaccessallowed>。
    pub fn from_request(mut self, value: bool) -> Self {
        self.from_request = Some(value);
        self
    }

    /// 设置Web应用名称。
    /// 官方文档：<https://core.telegram.org/bots/api#writeaccessallowed>。
    pub fn web_app_name(mut self, value: impl Into<String>) -> Self {
        self.web_app_name = Some(value.into());
        self
    }

    /// 设置来源附件菜单。
    /// 官方文档：<https://core.telegram.org/bots/api#writeaccessallowed>。
    pub fn from_attachment_menu(mut self, value: bool) -> Self {
        self.from_attachment_menu = Some(value);
        self
    }

    /// 设置邀请者。
    /// 官方文档：<https://core.telegram.org/bots/api#writeaccessallowed>。
    pub fn inviter(mut self, value: impl Into<User>) -> Self {
        self.inviter = Some(Box::new(value.into()));
        self
    }
}

/// 已支付消息价格变更。
/// 官方文档：<https://core.telegram.org/bots/api#paidmessagepricechanged>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PaidMessagePriceChanged {
    /// 已支付消息Stars数量。
    pub paid_message_star_count: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl PaidMessagePriceChanged {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#paidmessagepricechanged>。
    pub fn new(paid_message_star_count: i64) -> Self {
        Self {
            paid_message_star_count,
            extra: BTreeMap::new(),
        }
    }
}

/// 私信消息价格变更。
/// 官方文档：<https://core.telegram.org/bots/api#directmessagepricechanged>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DirectMessagePriceChanged {
    /// 是否私信消息已启用。
    pub are_direct_messages_enabled: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 私信消息Stars数量。
    pub direct_message_star_count: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl DirectMessagePriceChanged {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#directmessagepricechanged>。
    pub fn new(are_direct_messages_enabled: bool) -> Self {
        Self {
            are_direct_messages_enabled,
            direct_message_star_count: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置私信消息Stars数量。
    /// 官方文档：<https://core.telegram.org/bots/api#directmessagepricechanged>。
    pub fn direct_message_star_count(mut self, value: i64) -> Self {
        self.direct_message_star_count = Some(value);
        self
    }
}

/// 建议帖子已批准。
/// 官方文档：<https://core.telegram.org/bots/api#suggestedpostapproved>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SuggestedPostApproved {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 建议帖子消息。
    pub suggested_post_message: Option<Box<Message>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 价格。
    pub price: Option<Box<SuggestedPostPrice>>,
    /// 发送日期。
    pub send_date: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl SuggestedPostApproved {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#suggestedpostapproved>。
    pub fn new(send_date: i64) -> Self {
        Self {
            suggested_post_message: None,
            price: None,
            send_date,
            extra: BTreeMap::new(),
        }
    }

    /// 设置建议帖子消息。
    /// 官方文档：<https://core.telegram.org/bots/api#suggestedpostapproved>。
    pub fn suggested_post_message(mut self, value: impl Into<Message>) -> Self {
        self.suggested_post_message = Some(Box::new(value.into()));
        self
    }

    /// 设置价格。
    /// 官方文档：<https://core.telegram.org/bots/api#suggestedpostapproved>。
    pub fn price(mut self, value: impl Into<SuggestedPostPrice>) -> Self {
        self.price = Some(Box::new(value.into()));
        self
    }
}

/// 建议帖子审批失败。
/// 官方文档：<https://core.telegram.org/bots/api#suggestedpostapprovalfailed>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SuggestedPostApprovalFailed {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 建议帖子消息。
    pub suggested_post_message: Option<Box<Message>>,
    /// 价格。
    pub price: Box<SuggestedPostPrice>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl SuggestedPostApprovalFailed {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#suggestedpostapprovalfailed>。
    pub fn new(price: impl Into<SuggestedPostPrice>) -> Self {
        Self {
            suggested_post_message: None,
            price: Box::new(price.into()),
            extra: BTreeMap::new(),
        }
    }

    /// 设置建议帖子消息。
    /// 官方文档：<https://core.telegram.org/bots/api#suggestedpostapprovalfailed>。
    pub fn suggested_post_message(mut self, value: impl Into<Message>) -> Self {
        self.suggested_post_message = Some(Box::new(value.into()));
        self
    }
}

/// 建议帖子已拒绝。
/// 官方文档：<https://core.telegram.org/bots/api#suggestedpostdeclined>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct SuggestedPostDeclined {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 建议帖子消息。
    pub suggested_post_message: Option<Box<Message>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 备注。
    pub comment: Option<String>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl SuggestedPostDeclined {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#suggestedpostdeclined>。
    pub fn new() -> Self {
        Self {
            suggested_post_message: None,
            comment: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置建议帖子消息。
    /// 官方文档：<https://core.telegram.org/bots/api#suggestedpostdeclined>。
    pub fn suggested_post_message(mut self, value: impl Into<Message>) -> Self {
        self.suggested_post_message = Some(Box::new(value.into()));
        self
    }

    /// 设置备注。
    /// 官方文档：<https://core.telegram.org/bots/api#suggestedpostdeclined>。
    pub fn comment(mut self, value: impl Into<String>) -> Self {
        self.comment = Some(value.into());
        self
    }
}

/// 建议帖子已支付。
/// 官方文档：<https://core.telegram.org/bots/api#suggestedpostpaid>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SuggestedPostPaid {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 建议帖子消息。
    pub suggested_post_message: Option<Box<Message>>,
    /// 货币代码；Stars 使用 XTR。
    pub currency: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 以货币最小单位计的金额。
    pub amount: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Stars金额。
    pub star_amount: Option<Box<StarAmount>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl SuggestedPostPaid {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#suggestedpostpaid>。
    pub fn new(currency: impl Into<String>) -> Self {
        Self {
            suggested_post_message: None,
            currency: currency.into(),
            amount: None,
            star_amount: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置建议帖子消息。
    /// 官方文档：<https://core.telegram.org/bots/api#suggestedpostpaid>。
    pub fn suggested_post_message(mut self, value: impl Into<Message>) -> Self {
        self.suggested_post_message = Some(Box::new(value.into()));
        self
    }

    /// 设置以货币最小单位计的金额。
    /// 官方文档：<https://core.telegram.org/bots/api#suggestedpostpaid>。
    pub fn amount(mut self, value: i64) -> Self {
        self.amount = Some(value);
        self
    }

    /// 设置Stars金额。
    /// 官方文档：<https://core.telegram.org/bots/api#suggestedpostpaid>。
    pub fn star_amount(mut self, value: impl Into<StarAmount>) -> Self {
        self.star_amount = Some(Box::new(value.into()));
        self
    }
}

/// 建议帖子退款。
/// 官方文档：<https://core.telegram.org/bots/api#suggestedpostrefunded>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SuggestedPostRefunded {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 建议帖子消息。
    pub suggested_post_message: Option<Box<Message>>,
    /// 原因。
    pub reason: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl SuggestedPostRefunded {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#suggestedpostrefunded>。
    pub fn new(reason: impl Into<String>) -> Self {
        Self {
            suggested_post_message: None,
            reason: reason.into(),
            extra: BTreeMap::new(),
        }
    }

    /// 设置建议帖子消息。
    /// 官方文档：<https://core.telegram.org/bots/api#suggestedpostrefunded>。
    pub fn suggested_post_message(mut self, value: impl Into<Message>) -> Self {
        self.suggested_post_message = Some(Box::new(value.into()));
        self
    }
}

/// 链接预览选项。
/// 官方文档：<https://core.telegram.org/bots/api#linkpreviewoptions>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct LinkPreviewOptions {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否禁用。
    pub is_disabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 访问地址。
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 优先小型媒体。
    pub prefer_small_media: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 优先大型媒体。
    pub prefer_large_media: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 展示上方文本。
    pub show_above_text: Option<bool>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl LinkPreviewOptions {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#linkpreviewoptions>。
    pub fn new() -> Self {
        Self {
            is_disabled: None,
            url: None,
            prefer_small_media: None,
            prefer_large_media: None,
            show_above_text: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置是否禁用。
    /// 官方文档：<https://core.telegram.org/bots/api#linkpreviewoptions>。
    pub fn is_disabled(mut self, value: bool) -> Self {
        self.is_disabled = Some(value);
        self
    }

    /// 设置访问地址。
    /// 官方文档：<https://core.telegram.org/bots/api#linkpreviewoptions>。
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// 设置优先小型媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#linkpreviewoptions>。
    pub fn prefer_small_media(mut self, value: bool) -> Self {
        self.prefer_small_media = Some(value);
        self
    }

    /// 设置优先大型媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#linkpreviewoptions>。
    pub fn prefer_large_media(mut self, value: bool) -> Self {
        self.prefer_large_media = Some(value);
        self
    }

    /// 设置展示上方文本。
    /// 官方文档：<https://core.telegram.org/bots/api#linkpreviewoptions>。
    pub fn show_above_text(mut self, value: bool) -> Self {
        self.show_above_text = Some(value);
        self
    }
}

/// 建议帖子价格。
/// 官方文档：<https://core.telegram.org/bots/api#suggestedpostprice>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SuggestedPostPrice {
    /// 货币代码；Stars 使用 XTR。
    pub currency: String,
    /// 以货币最小单位计的金额。
    pub amount: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl SuggestedPostPrice {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#suggestedpostprice>。
    pub fn new(currency: impl Into<String>, amount: i64) -> Self {
        Self {
            currency: currency.into(),
            amount,
            extra: BTreeMap::new(),
        }
    }
}

/// 建议帖子信息。
/// 官方文档：<https://core.telegram.org/bots/api#suggestedpostinfo>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SuggestedPostInfo {
    /// 状态。
    pub state: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 价格。
    pub price: Option<Box<SuggestedPostPrice>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 发送日期。
    pub send_date: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl SuggestedPostInfo {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#suggestedpostinfo>。
    pub fn new(state: impl Into<String>) -> Self {
        Self {
            state: state.into(),
            price: None,
            send_date: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置价格。
    /// 官方文档：<https://core.telegram.org/bots/api#suggestedpostinfo>。
    pub fn price(mut self, value: impl Into<SuggestedPostPrice>) -> Self {
        self.price = Some(Box::new(value.into()));
        self
    }

    /// 设置发送日期。
    /// 官方文档：<https://core.telegram.org/bots/api#suggestedpostinfo>。
    pub fn send_date(mut self, value: i64) -> Self {
        self.send_date = Some(value);
        self
    }
}

/// 建议帖子参数。
/// 官方文档：<https://core.telegram.org/bots/api#suggestedpostparameters>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct SuggestedPostParameters {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 价格。
    pub price: Option<Box<SuggestedPostPrice>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 发送日期。
    pub send_date: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl SuggestedPostParameters {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#suggestedpostparameters>。
    pub fn new() -> Self {
        Self {
            price: None,
            send_date: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置价格。
    /// 官方文档：<https://core.telegram.org/bots/api#suggestedpostparameters>。
    pub fn price(mut self, value: impl Into<SuggestedPostPrice>) -> Self {
        self.price = Some(Box::new(value.into()));
        self
    }

    /// 设置发送日期。
    /// 官方文档：<https://core.telegram.org/bots/api#suggestedpostparameters>。
    pub fn send_date(mut self, value: i64) -> Self {
        self.send_date = Some(value);
        self
    }
}

/// 私信消息话题。
/// 官方文档：<https://core.telegram.org/bots/api#directmessagestopic>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DirectMessagesTopic {
    /// 话题标识符。
    pub topic_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 用户。
    pub user: Option<Box<User>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl DirectMessagesTopic {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#directmessagestopic>。
    pub fn new(topic_id: i64) -> Self {
        Self {
            topic_id,
            user: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置用户。
    /// 官方文档：<https://core.telegram.org/bots/api#directmessagestopic>。
    pub fn user(mut self, value: impl Into<User>) -> Self {
        self.user = Some(Box::new(value.into()));
        self
    }
}

/// 用户评级。
/// 官方文档：<https://core.telegram.org/bots/api#userrating>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UserRating {
    /// 等级。
    pub level: i64,
    /// 评级。
    pub rating: i64,
    /// 当前等级评级。
    pub current_level_rating: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 下一等级评级。
    pub next_level_rating: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl UserRating {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#userrating>。
    pub fn new(level: i64, rating: i64, current_level_rating: i64) -> Self {
        Self {
            level,
            rating,
            current_level_rating,
            next_level_rating: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置下一等级评级。
    /// 官方文档：<https://core.telegram.org/bots/api#userrating>。
    pub fn next_level_rating(mut self, value: i64) -> Self {
        self.next_level_rating = Some(value);
        self
    }
}

/// 回应类型。
/// 官方文档：<https://core.telegram.org/bots/api#reactiontype>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ReactionType {
    /// 表情。
    Emoji(Box<ReactionTypeEmoji>),
    /// 自定义表情。
    CustomEmoji(Box<ReactionTypeCustomEmoji>),
    /// 已支付。
    Paid(Box<ReactionTypePaid>),
}

impl From<ReactionTypeEmoji> for ReactionType {
    fn from(value: ReactionTypeEmoji) -> Self {
        Self::Emoji(Box::new(value))
    }
}

impl From<ReactionTypeCustomEmoji> for ReactionType {
    fn from(value: ReactionTypeCustomEmoji) -> Self {
        Self::CustomEmoji(Box::new(value))
    }
}

impl From<ReactionTypePaid> for ReactionType {
    fn from(value: ReactionTypePaid) -> Self {
        Self::Paid(Box::new(value))
    }
}

/// 回应类型表情。
/// 官方文档：<https://core.telegram.org/bots/api#reactiontypeemoji>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReactionTypeEmoji {
    r#type: ReactionTypeEmojiType,
    /// 表情。
    pub emoji: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ReactionTypeEmoji {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#reactiontypeemoji>。
    pub fn new(emoji: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            emoji: emoji.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 回应类型自定义表情。
/// 官方文档：<https://core.telegram.org/bots/api#reactiontypecustomemoji>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReactionTypeCustomEmoji {
    r#type: ReactionTypeCustomEmojiType,
    /// 自定义表情标识符。
    pub custom_emoji_id: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ReactionTypeCustomEmoji {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#reactiontypecustomemoji>。
    pub fn new(custom_emoji_id: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            custom_emoji_id: custom_emoji_id.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 回应类型已支付。
/// 官方文档：<https://core.telegram.org/bots/api#reactiontypepaid>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct ReactionTypePaid {
    r#type: ReactionTypePaidType,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ReactionTypePaid {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#reactiontypepaid>。
    pub fn new() -> Self {
        Self {
            r#type: Default::default(),
            extra: BTreeMap::new(),
        }
    }
}

/// 回应数量。
/// 官方文档：<https://core.telegram.org/bots/api#reactioncount>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ReactionCount {
    /// 对象类型。
    pub r#type: Box<ReactionType>,
    /// 总数量。
    pub total_count: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ReactionCount {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#reactioncount>。
    pub fn new(r#type: impl Into<ReactionType>, total_count: i64) -> Self {
        Self {
            r#type: Box::new(r#type.into()),
            total_count,
            extra: BTreeMap::new(),
        }
    }
}

/// 消息回应变更。
/// 官方文档：<https://core.telegram.org/bots/api#messagereactionupdated>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MessageReactionUpdated {
    /// 聊天。
    pub chat: Box<Chat>,
    /// 消息标识符。
    pub message_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 用户。
    pub user: Option<Box<User>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 操作者聊天。
    pub actor_chat: Option<Box<Chat>>,
    /// Unix 时间戳（秒）。
    pub date: i64,
    /// 原有回应。
    pub old_reaction: Vec<ReactionType>,
    /// 新回应。
    pub new_reaction: Vec<ReactionType>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl MessageReactionUpdated {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#messagereactionupdated>。
    pub fn new(
        chat: impl Into<Chat>,
        message_id: i64,
        date: i64,
        old_reaction: impl Into<Vec<ReactionType>>,
        new_reaction: impl Into<Vec<ReactionType>>,
    ) -> Self {
        Self {
            chat: Box::new(chat.into()),
            message_id,
            user: None,
            actor_chat: None,
            date,
            old_reaction: old_reaction.into(),
            new_reaction: new_reaction.into(),
            extra: BTreeMap::new(),
        }
    }

    /// 设置用户。
    /// 官方文档：<https://core.telegram.org/bots/api#messagereactionupdated>。
    pub fn user(mut self, value: impl Into<User>) -> Self {
        self.user = Some(Box::new(value.into()));
        self
    }

    /// 设置操作者聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#messagereactionupdated>。
    pub fn actor_chat(mut self, value: impl Into<Chat>) -> Self {
        self.actor_chat = Some(Box::new(value.into()));
        self
    }
}

/// 消息回应数量变更。
/// 官方文档：<https://core.telegram.org/bots/api#messagereactioncountupdated>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MessageReactionCountUpdated {
    /// 聊天。
    pub chat: Box<Chat>,
    /// 消息标识符。
    pub message_id: i64,
    /// Unix 时间戳（秒）。
    pub date: i64,
    /// 回应。
    pub reactions: Vec<ReactionCount>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl MessageReactionCountUpdated {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#messagereactioncountupdated>。
    pub fn new(
        chat: impl Into<Chat>,
        message_id: i64,
        date: i64,
        reactions: impl Into<Vec<ReactionCount>>,
    ) -> Self {
        Self {
            chat: Box::new(chat.into()),
            message_id,
            date,
            reactions: reactions.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 已发送访客消息。
/// 官方文档：<https://core.telegram.org/bots/api#sentguestmessage>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SentGuestMessage {
    /// 内联消息标识符。
    pub inline_message_id: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl SentGuestMessage {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#sentguestmessage>。
    pub fn new(inline_message_id: impl Into<String>) -> Self {
        Self {
            inline_message_id: inline_message_id.into(),
            extra: BTreeMap::new(),
        }
    }
}

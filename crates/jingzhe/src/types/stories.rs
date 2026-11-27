use super::tags::{
    ChatShareThemeEmojiType, EmojiTypeCustomEmojiType, EmojiTypeEmojiType,
    InputStoryContentPhotoType, InputStoryContentVideoType, StoryAreaTypeLinkType,
    StoryAreaTypeLocationType, StoryAreaTypeSuggestedReactionType, StoryAreaTypeWeatherType,
};
use crate::files::CollectAttachments;
use crate::{
    Attachment, Chat, ChatShareThemeUniqueGift, InputFile, LocationAddress, ReactionType,
    StoryAreaTypeUniqueGift, UniqueGift, UniqueGiftBackdropColors,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// 故事。
/// 官方文档：<https://core.telegram.org/bots/api#story>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Story {
    /// 聊天。
    pub chat: Box<Chat>,
    /// 唯一标识符。
    pub id: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl Story {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#story>。
    pub fn new(chat: impl Into<Chat>, id: i64) -> Self {
        Self {
            chat: Box::new(chat.into()),
            id,
            extra: BTreeMap::new(),
        }
    }
}

/// TON钱包转移。
/// 官方文档：<https://core.telegram.org/bots/api#tonwallettransfer>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TonWalletTransfer {
    /// 交易标识符。
    pub transaction_id: String,
    /// 对方地址。
    pub peer_address: String,
    /// 以货币最小单位计的金额。
    pub amount: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 备注。
    pub comment: Option<String>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl TonWalletTransfer {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#tonwallettransfer>。
    pub fn new(
        transaction_id: impl Into<String>,
        peer_address: impl Into<String>,
        amount: impl Into<String>,
    ) -> Self {
        Self {
            transaction_id: transaction_id.into(),
            peer_address: peer_address.into(),
            amount: amount.into(),
            comment: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置备注。
    /// 官方文档：<https://core.telegram.org/bots/api#tonwallettransfer>。
    pub fn comment(mut self, value: impl Into<String>) -> Self {
        self.comment = Some(value.into());
        self
    }
}

/// 区域位置。
/// 官方文档：<https://core.telegram.org/bots/api#areaposition>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AreaPosition {
    /// 横向百分比。
    pub x_percentage: f64,
    /// 纵向百分比。
    pub y_percentage: f64,
    /// 宽度百分比。
    pub width_percentage: f64,
    /// 高度百分比。
    pub height_percentage: f64,
    /// 旋转角度。
    pub rotation_angle: f64,
    /// 圆角半径百分比。
    pub corner_radius_percentage: f64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl AreaPosition {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#areaposition>。
    pub fn new(
        x_percentage: f64,
        y_percentage: f64,
        width_percentage: f64,
        height_percentage: f64,
        rotation_angle: f64,
        corner_radius_percentage: f64,
    ) -> Self {
        Self {
            x_percentage,
            y_percentage,
            width_percentage,
            height_percentage,
            rotation_angle,
            corner_radius_percentage,
            extra: BTreeMap::new(),
        }
    }
}

/// TONNFT。
/// 官方文档：<https://core.telegram.org/bots/api#tonnft>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TonNft {
    /// 地址。
    pub address: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 集合地址。
    pub collection_address: Option<String>,
    /// 索引。
    pub index: String,
    /// 名称。
    pub name: String,
    /// 说明。
    pub description: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 属性。
    pub attributes: Option<Vec<TonNftAttribute>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 礼物。
    pub gift: Option<Box<UniqueGift>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl TonNft {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#tonnft>。
    pub fn new(
        address: impl Into<String>,
        index: impl Into<String>,
        name: impl Into<String>,
        description: impl Into<String>,
    ) -> Self {
        Self {
            address: address.into(),
            collection_address: None,
            index: index.into(),
            name: name.into(),
            description: description.into(),
            attributes: None,
            gift: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置集合地址。
    /// 官方文档：<https://core.telegram.org/bots/api#tonnft>。
    pub fn collection_address(mut self, value: impl Into<String>) -> Self {
        self.collection_address = Some(value.into());
        self
    }

    /// 设置属性。
    /// 官方文档：<https://core.telegram.org/bots/api#tonnft>。
    pub fn attributes(mut self, value: impl Into<Vec<TonNftAttribute>>) -> Self {
        self.attributes = Some(value.into());
        self
    }

    /// 设置礼物。
    /// 官方文档：<https://core.telegram.org/bots/api#tonnft>。
    pub fn gift(mut self, value: impl Into<UniqueGift>) -> Self {
        self.gift = Some(Box::new(value.into()));
        self
    }
}

/// TONNFT属性。
/// 官方文档：<https://core.telegram.org/bots/api#tonnftattribute>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TonNftAttribute {
    /// 特征类型。
    pub trait_type: String,
    /// 值。
    pub value: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl TonNftAttribute {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#tonnftattribute>。
    pub fn new(trait_type: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            trait_type: trait_type.into(),
            value: value.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// TON钱包卡片贴纸。
/// 官方文档：<https://core.telegram.org/bots/api#tonwalletcardsticker>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TonWalletCardSticker {
    /// 位置。
    pub position: Box<AreaPosition>,
    /// NFT。
    pub nft: Box<TonNft>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl TonWalletCardSticker {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#tonwalletcardsticker>。
    pub fn new(position: impl Into<AreaPosition>, nft: impl Into<TonNft>) -> Self {
        Self {
            position: Box::new(position.into()),
            nft: Box::new(nft.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// TON钱包卡片。
/// 官方文档：<https://core.telegram.org/bots/api#tonwalletcard>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TonWalletCard {
    /// 地址。
    pub address: String,
    /// 以货币最小单位计的金额。
    pub amount: String,
    /// 贴纸。
    pub stickers: Vec<TonWalletCardSticker>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 背景NFT地址。
    pub background_nft_address: Option<String>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl TonWalletCard {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#tonwalletcard>。
    pub fn new(
        address: impl Into<String>,
        amount: impl Into<String>,
        stickers: impl Into<Vec<TonWalletCardSticker>>,
    ) -> Self {
        Self {
            address: address.into(),
            amount: amount.into(),
            stickers: stickers.into(),
            background_nft_address: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置背景NFT地址。
    /// 官方文档：<https://core.telegram.org/bots/api#tonwalletcard>。
    pub fn background_nft_address(mut self, value: impl Into<String>) -> Self {
        self.background_nft_address = Some(value.into());
        self
    }
}

/// 表情类型。
/// 官方文档：<https://core.telegram.org/bots/api#emojitype>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum EmojiType {
    /// 表情。
    Emoji(Box<EmojiTypeEmoji>),
    /// 自定义表情。
    CustomEmoji(Box<EmojiTypeCustomEmoji>),
}

impl From<EmojiTypeEmoji> for EmojiType {
    fn from(value: EmojiTypeEmoji) -> Self {
        Self::Emoji(Box::new(value))
    }
}

impl From<EmojiTypeCustomEmoji> for EmojiType {
    fn from(value: EmojiTypeCustomEmoji) -> Self {
        Self::CustomEmoji(Box::new(value))
    }
}

/// 表情类型表情。
/// 官方文档：<https://core.telegram.org/bots/api#emojitypeemoji>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EmojiTypeEmoji {
    r#type: EmojiTypeEmojiType,
    /// 表情。
    pub emoji: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl EmojiTypeEmoji {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#emojitypeemoji>。
    pub fn new(emoji: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            emoji: emoji.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 表情类型自定义表情。
/// 官方文档：<https://core.telegram.org/bots/api#emojitypecustomemoji>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EmojiTypeCustomEmoji {
    r#type: EmojiTypeCustomEmojiType,
    /// 自定义表情标识符。
    pub custom_emoji_id: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl EmojiTypeCustomEmoji {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#emojitypecustomemoji>。
    pub fn new(custom_emoji_id: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            custom_emoji_id: custom_emoji_id.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 聊天分享主题。
/// 官方文档：<https://core.telegram.org/bots/api#chatsharetheme>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ChatShareTheme {
    /// 表情。
    Emoji(Box<ChatShareThemeEmoji>),
    /// 唯一礼物。
    UniqueGift(Box<ChatShareThemeUniqueGift>),
}

impl From<ChatShareThemeEmoji> for ChatShareTheme {
    fn from(value: ChatShareThemeEmoji) -> Self {
        Self::Emoji(Box::new(value))
    }
}

impl From<ChatShareThemeUniqueGift> for ChatShareTheme {
    fn from(value: ChatShareThemeUniqueGift) -> Self {
        Self::UniqueGift(Box::new(value))
    }
}

/// 聊天分享主题表情。
/// 官方文档：<https://core.telegram.org/bots/api#chatsharethemeemoji>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatShareThemeEmoji {
    r#type: ChatShareThemeEmojiType,
    /// 表情。
    pub emojis: Vec<EmojiType>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 背景背景标识符。
    pub background_backdrop_id: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChatShareThemeEmoji {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#chatsharethemeemoji>。
    pub fn new(emojis: impl Into<Vec<EmojiType>>) -> Self {
        Self {
            r#type: Default::default(),
            emojis: emojis.into(),
            background_backdrop_id: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置背景背景标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#chatsharethemeemoji>。
    pub fn background_backdrop_id(mut self, value: i64) -> Self {
        self.background_backdrop_id = Some(value);
        self
    }
}

/// 聊天分享主题背景。
/// 官方文档：<https://core.telegram.org/bots/api#chatsharethemebackdrops>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatShareThemeBackdrops {
    /// 背景。
    pub backdrops: Vec<ChatShareThemeBackdrop>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChatShareThemeBackdrops {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#chatsharethemebackdrops>。
    pub fn new(backdrops: impl Into<Vec<ChatShareThemeBackdrop>>) -> Self {
        Self {
            backdrops: backdrops.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 聊天分享主题背景。
/// 官方文档：<https://core.telegram.org/bots/api#chatsharethemebackdrop>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatShareThemeBackdrop {
    /// 唯一标识符。
    pub id: i64,
    /// 名称。
    pub name: String,
    /// 颜色。
    pub colors: Box<UniqueGiftBackdropColors>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChatShareThemeBackdrop {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#chatsharethemebackdrop>。
    pub fn new(
        id: i64,
        name: impl Into<String>,
        colors: impl Into<UniqueGiftBackdropColors>,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            colors: Box::new(colors.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 故事区域类型。
/// 官方文档：<https://core.telegram.org/bots/api#storyareatype>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum StoryAreaType {
    /// 位置。
    Location(Box<StoryAreaTypeLocation>),
    /// 建议回应。
    SuggestedReaction(Box<StoryAreaTypeSuggestedReaction>),
    /// 链接。
    Link(Box<StoryAreaTypeLink>),
    /// 天气。
    Weather(Box<StoryAreaTypeWeather>),
    /// 唯一礼物。
    UniqueGift(Box<StoryAreaTypeUniqueGift>),
}

impl From<StoryAreaTypeLocation> for StoryAreaType {
    fn from(value: StoryAreaTypeLocation) -> Self {
        Self::Location(Box::new(value))
    }
}

impl From<StoryAreaTypeSuggestedReaction> for StoryAreaType {
    fn from(value: StoryAreaTypeSuggestedReaction) -> Self {
        Self::SuggestedReaction(Box::new(value))
    }
}

impl From<StoryAreaTypeLink> for StoryAreaType {
    fn from(value: StoryAreaTypeLink) -> Self {
        Self::Link(Box::new(value))
    }
}

impl From<StoryAreaTypeWeather> for StoryAreaType {
    fn from(value: StoryAreaTypeWeather) -> Self {
        Self::Weather(Box::new(value))
    }
}

impl From<StoryAreaTypeUniqueGift> for StoryAreaType {
    fn from(value: StoryAreaTypeUniqueGift) -> Self {
        Self::UniqueGift(Box::new(value))
    }
}

/// 故事区域类型位置。
/// 官方文档：<https://core.telegram.org/bots/api#storyareatypelocation>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StoryAreaTypeLocation {
    r#type: StoryAreaTypeLocationType,
    /// 纬度。
    pub latitude: f64,
    /// 经度。
    pub longitude: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 地址。
    pub address: Option<Box<LocationAddress>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl StoryAreaTypeLocation {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#storyareatypelocation>。
    pub fn new(latitude: f64, longitude: f64) -> Self {
        Self {
            r#type: Default::default(),
            latitude,
            longitude,
            address: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置地址。
    /// 官方文档：<https://core.telegram.org/bots/api#storyareatypelocation>。
    pub fn address(mut self, value: impl Into<LocationAddress>) -> Self {
        self.address = Some(Box::new(value.into()));
        self
    }
}

/// 故事区域类型建议回应。
/// 官方文档：<https://core.telegram.org/bots/api#storyareatypesuggestedreaction>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StoryAreaTypeSuggestedReaction {
    r#type: StoryAreaTypeSuggestedReactionType,
    /// 回应类型。
    pub reaction_type: Box<ReactionType>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否深色。
    pub is_dark: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否翻转。
    pub is_flipped: Option<bool>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl StoryAreaTypeSuggestedReaction {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#storyareatypesuggestedreaction>。
    pub fn new(reaction_type: impl Into<ReactionType>) -> Self {
        Self {
            r#type: Default::default(),
            reaction_type: Box::new(reaction_type.into()),
            is_dark: None,
            is_flipped: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置是否深色。
    /// 官方文档：<https://core.telegram.org/bots/api#storyareatypesuggestedreaction>。
    pub fn is_dark(mut self, value: bool) -> Self {
        self.is_dark = Some(value);
        self
    }

    /// 设置是否翻转。
    /// 官方文档：<https://core.telegram.org/bots/api#storyareatypesuggestedreaction>。
    pub fn is_flipped(mut self, value: bool) -> Self {
        self.is_flipped = Some(value);
        self
    }
}

/// 故事区域类型链接。
/// 官方文档：<https://core.telegram.org/bots/api#storyareatypelink>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StoryAreaTypeLink {
    r#type: StoryAreaTypeLinkType,
    /// 访问地址。
    pub url: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl StoryAreaTypeLink {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#storyareatypelink>。
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            url: url.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 故事区域类型天气。
/// 官方文档：<https://core.telegram.org/bots/api#storyareatypeweather>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StoryAreaTypeWeather {
    r#type: StoryAreaTypeWeatherType,
    /// 温度。
    pub temperature: f64,
    /// 表情。
    pub emoji: String,
    /// 背景颜色。
    pub background_color: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl StoryAreaTypeWeather {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#storyareatypeweather>。
    pub fn new(temperature: f64, emoji: impl Into<String>, background_color: i64) -> Self {
        Self {
            r#type: Default::default(),
            temperature,
            emoji: emoji.into(),
            background_color,
            extra: BTreeMap::new(),
        }
    }
}

/// 故事区域。
/// 官方文档：<https://core.telegram.org/bots/api#storyarea>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StoryArea {
    /// 位置。
    pub position: Box<AreaPosition>,
    /// 对象类型。
    pub r#type: Box<StoryAreaType>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl StoryArea {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#storyarea>。
    pub fn new(position: impl Into<AreaPosition>, r#type: impl Into<StoryAreaType>) -> Self {
        Self {
            position: Box::new(position.into()),
            r#type: Box::new(r#type.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 输入故事内容。
/// 官方文档：<https://core.telegram.org/bots/api#inputstorycontent>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum InputStoryContent {
    /// 图片。
    Photo(Box<InputStoryContentPhoto>),
    /// 视频。
    Video(Box<InputStoryContentVideo>),
}

impl From<InputStoryContentPhoto> for InputStoryContent {
    fn from(value: InputStoryContentPhoto) -> Self {
        Self::Photo(Box::new(value))
    }
}

impl From<InputStoryContentVideo> for InputStoryContent {
    fn from(value: InputStoryContentVideo) -> Self {
        Self::Video(Box::new(value))
    }
}

impl CollectAttachments for InputStoryContent {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        match self {
            Self::Photo(value) => value.collect(pointer, attachments),
            Self::Video(value) => value.collect(pointer, attachments),
        }
    }
}

/// 输入故事内容图片。
/// 官方文档：<https://core.telegram.org/bots/api#inputstorycontentphoto>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputStoryContentPhoto {
    r#type: InputStoryContentPhotoType,
    /// 图片。
    pub photo: InputFile,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputStoryContentPhoto {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputstorycontentphoto>。
    pub fn new(photo: impl Into<InputFile>) -> Self {
        Self {
            r#type: Default::default(),
            photo: photo.into(),
            extra: BTreeMap::new(),
        }
    }
}

impl CollectAttachments for InputStoryContentPhoto {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.photo.collect(&format!("{pointer}/photo"), attachments);
    }
}

/// 输入故事内容视频。
/// 官方文档：<https://core.telegram.org/bots/api#inputstorycontentvideo>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputStoryContentVideo {
    r#type: InputStoryContentVideoType,
    /// 视频。
    pub video: InputFile,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 时长（秒）。
    pub duration: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 封面帧时间戳。
    pub cover_frame_timestamp: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否动画。
    pub is_animation: Option<bool>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputStoryContentVideo {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputstorycontentvideo>。
    pub fn new(video: impl Into<InputFile>) -> Self {
        Self {
            r#type: Default::default(),
            video: video.into(),
            duration: None,
            cover_frame_timestamp: None,
            is_animation: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置时长（秒）。
    /// 官方文档：<https://core.telegram.org/bots/api#inputstorycontentvideo>。
    pub fn duration(mut self, value: f64) -> Self {
        self.duration = Some(value);
        self
    }

    /// 设置封面帧时间戳。
    /// 官方文档：<https://core.telegram.org/bots/api#inputstorycontentvideo>。
    pub fn cover_frame_timestamp(mut self, value: f64) -> Self {
        self.cover_frame_timestamp = Some(value);
        self
    }

    /// 设置是否动画。
    /// 官方文档：<https://core.telegram.org/bots/api#inputstorycontentvideo>。
    pub fn is_animation(mut self, value: bool) -> Self {
        self.is_animation = Some(value);
        self
    }
}

impl CollectAttachments for InputStoryContentVideo {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.video.collect(&format!("{pointer}/video"), attachments);
    }
}

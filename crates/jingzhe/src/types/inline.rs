use super::tags::{
    InlineQueryResultArticleType, InlineQueryResultAudioType, InlineQueryResultCachedAudioType,
    InlineQueryResultCachedDocumentType, InlineQueryResultCachedGifType,
    InlineQueryResultCachedMpeg4GifType, InlineQueryResultCachedPhotoType,
    InlineQueryResultCachedStickerType, InlineQueryResultCachedVideoType,
    InlineQueryResultCachedVoiceType, InlineQueryResultContactType, InlineQueryResultDocumentType,
    InlineQueryResultGameType, InlineQueryResultGifType, InlineQueryResultLocationType,
    InlineQueryResultMpeg4GifType, InlineQueryResultPhotoType, InlineQueryResultVenueType,
    InlineQueryResultVideoType, InlineQueryResultVoiceType,
};
use crate::ParseMode;
use crate::files::CollectAttachments;
use crate::{
    Attachment, InlineKeyboard, InputRichMessageContent, InputSharedWidgetMessageContent,
    InputWidgetMessageContent, LabeledPrice, LinkPreviewOptions, Location, MessageEntity, User,
    WebAppInfo,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// 登录URL。
/// 官方文档：<https://core.telegram.org/bots/api#loginurl>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LoginUrl {
    /// 访问地址。
    pub url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 转发文本。
    pub forward_text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 机器人用户名。
    pub bot_username: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 请求写入访问。
    pub request_write_access: Option<bool>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl LoginUrl {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#loginurl>。
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            forward_text: None,
            bot_username: None,
            request_write_access: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置转发文本。
    /// 官方文档：<https://core.telegram.org/bots/api#loginurl>。
    pub fn forward_text(mut self, value: impl Into<String>) -> Self {
        self.forward_text = Some(value.into());
        self
    }

    /// 设置机器人用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#loginurl>。
    pub fn bot_username(mut self, value: impl Into<String>) -> Self {
        self.bot_username = Some(value.into());
        self
    }

    /// 设置请求写入访问。
    /// 官方文档：<https://core.telegram.org/bots/api#loginurl>。
    pub fn request_write_access(mut self, value: bool) -> Self {
        self.request_write_access = Some(value);
        self
    }
}

/// 切换内联查询已选聊天。
/// 官方文档：<https://core.telegram.org/bots/api#switchinlinequerychosenchat>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct SwitchInlineQueryChosenChat {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 查询文本。
    pub query: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 允许用户聊天。
    pub allow_user_chats: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 允许机器人聊天。
    pub allow_bot_chats: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 允许群组聊天。
    pub allow_group_chats: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 允许频道聊天。
    pub allow_channel_chats: Option<bool>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl SwitchInlineQueryChosenChat {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#switchinlinequerychosenchat>。
    pub fn new() -> Self {
        Self {
            query: None,
            allow_user_chats: None,
            allow_bot_chats: None,
            allow_group_chats: None,
            allow_channel_chats: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置查询文本。
    /// 官方文档：<https://core.telegram.org/bots/api#switchinlinequerychosenchat>。
    pub fn query(mut self, value: impl Into<String>) -> Self {
        self.query = Some(value.into());
        self
    }

    /// 设置允许用户聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#switchinlinequerychosenchat>。
    pub fn allow_user_chats(mut self, value: bool) -> Self {
        self.allow_user_chats = Some(value);
        self
    }

    /// 设置允许机器人聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#switchinlinequerychosenchat>。
    pub fn allow_bot_chats(mut self, value: bool) -> Self {
        self.allow_bot_chats = Some(value);
        self
    }

    /// 设置允许群组聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#switchinlinequerychosenchat>。
    pub fn allow_group_chats(mut self, value: bool) -> Self {
        self.allow_group_chats = Some(value);
        self
    }

    /// 设置允许频道聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#switchinlinequerychosenchat>。
    pub fn allow_channel_chats(mut self, value: bool) -> Self {
        self.allow_channel_chats = Some(value);
        self
    }
}

/// 复制文本按钮。
/// 官方文档：<https://core.telegram.org/bots/api#copytextbutton>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CopyTextButton {
    /// 文本内容。
    pub text: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl CopyTextButton {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#copytextbutton>。
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 预制内联消息。
/// 官方文档：<https://core.telegram.org/bots/api#preparedinlinemessage>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PreparedInlineMessage {
    /// 唯一标识符。
    pub id: String,
    /// 过期日期。
    pub expiration_date: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl PreparedInlineMessage {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#preparedinlinemessage>。
    pub fn new(id: impl Into<String>, expiration_date: i64) -> Self {
        Self {
            id: id.into(),
            expiration_date,
            extra: BTreeMap::new(),
        }
    }
}

/// 预制键盘按钮。
/// 官方文档：<https://core.telegram.org/bots/api#preparedkeyboardbutton>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PreparedKeyboardButton {
    /// 唯一标识符。
    pub id: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl PreparedKeyboardButton {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#preparedkeyboardbutton>。
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 内联查询。
/// 官方文档：<https://core.telegram.org/bots/api#inlinequery>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQuery {
    /// 唯一标识符。
    pub id: String,
    /// 发起用户。
    pub from: Box<User>,
    /// 查询文本。
    pub query: String,
    /// 偏移量。
    pub offset: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 聊天类型。
    pub chat_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 位置。
    pub location: Option<Box<Location>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InlineQuery {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequery>。
    pub fn new(
        id: impl Into<String>,
        from: impl Into<User>,
        query: impl Into<String>,
        offset: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            from: Box::new(from.into()),
            query: query.into(),
            offset: offset.into(),
            chat_type: None,
            location: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置聊天类型。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequery>。
    pub fn chat_type(mut self, value: impl Into<String>) -> Self {
        self.chat_type = Some(value.into());
        self
    }

    /// 设置位置。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequery>。
    pub fn location(mut self, value: impl Into<Location>) -> Self {
        self.location = Some(Box::new(value.into()));
        self
    }
}

/// 内联查询结果按钮。
/// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultsbutton>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultsButton {
    /// 文本内容。
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Web应用。
    pub web_app: Option<Box<WebAppInfo>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 开始参数。
    pub start_parameter: Option<String>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InlineQueryResultsButton {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultsbutton>。
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            web_app: None,
            start_parameter: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置Web应用。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultsbutton>。
    pub fn web_app(mut self, value: impl Into<WebAppInfo>) -> Self {
        self.web_app = Some(Box::new(value.into()));
        self
    }

    /// 设置开始参数。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultsbutton>。
    pub fn start_parameter(mut self, value: impl Into<String>) -> Self {
        self.start_parameter = Some(value.into());
        self
    }
}

/// 内联查询结果。
/// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresult>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum InlineQueryResult {
    /// 缓存音频。
    CachedAudio(Box<InlineQueryResultCachedAudio>),
    /// 缓存文档。
    CachedDocument(Box<InlineQueryResultCachedDocument>),
    /// 缓存GIF。
    CachedGif(Box<InlineQueryResultCachedGif>),
    /// 缓存MPEG4GIF。
    CachedMpeg4Gif(Box<InlineQueryResultCachedMpeg4Gif>),
    /// 缓存图片。
    CachedPhoto(Box<InlineQueryResultCachedPhoto>),
    /// 缓存贴纸。
    CachedSticker(Box<InlineQueryResultCachedSticker>),
    /// 缓存视频。
    CachedVideo(Box<InlineQueryResultCachedVideo>),
    /// 缓存语音。
    CachedVoice(Box<InlineQueryResultCachedVoice>),
    /// 文章。
    Article(Box<InlineQueryResultArticle>),
    /// 音频。
    Audio(Box<InlineQueryResultAudio>),
    /// 联系人。
    Contact(Box<InlineQueryResultContact>),
    /// 游戏。
    Game(Box<InlineQueryResultGame>),
    /// 文档。
    Document(Box<InlineQueryResultDocument>),
    /// GIF。
    Gif(Box<InlineQueryResultGif>),
    /// 位置。
    Location(Box<InlineQueryResultLocation>),
    /// MPEG4GIF。
    Mpeg4Gif(Box<InlineQueryResultMpeg4Gif>),
    /// 图片。
    Photo(Box<InlineQueryResultPhoto>),
    /// 场所。
    Venue(Box<InlineQueryResultVenue>),
    /// 视频。
    Video(Box<InlineQueryResultVideo>),
    /// 语音。
    Voice(Box<InlineQueryResultVoice>),
}

impl From<InlineQueryResultCachedAudio> for InlineQueryResult {
    fn from(value: InlineQueryResultCachedAudio) -> Self {
        Self::CachedAudio(Box::new(value))
    }
}

impl From<InlineQueryResultCachedDocument> for InlineQueryResult {
    fn from(value: InlineQueryResultCachedDocument) -> Self {
        Self::CachedDocument(Box::new(value))
    }
}

impl From<InlineQueryResultCachedGif> for InlineQueryResult {
    fn from(value: InlineQueryResultCachedGif) -> Self {
        Self::CachedGif(Box::new(value))
    }
}

impl From<InlineQueryResultCachedMpeg4Gif> for InlineQueryResult {
    fn from(value: InlineQueryResultCachedMpeg4Gif) -> Self {
        Self::CachedMpeg4Gif(Box::new(value))
    }
}

impl From<InlineQueryResultCachedPhoto> for InlineQueryResult {
    fn from(value: InlineQueryResultCachedPhoto) -> Self {
        Self::CachedPhoto(Box::new(value))
    }
}

impl From<InlineQueryResultCachedSticker> for InlineQueryResult {
    fn from(value: InlineQueryResultCachedSticker) -> Self {
        Self::CachedSticker(Box::new(value))
    }
}

impl From<InlineQueryResultCachedVideo> for InlineQueryResult {
    fn from(value: InlineQueryResultCachedVideo) -> Self {
        Self::CachedVideo(Box::new(value))
    }
}

impl From<InlineQueryResultCachedVoice> for InlineQueryResult {
    fn from(value: InlineQueryResultCachedVoice) -> Self {
        Self::CachedVoice(Box::new(value))
    }
}

impl From<InlineQueryResultArticle> for InlineQueryResult {
    fn from(value: InlineQueryResultArticle) -> Self {
        Self::Article(Box::new(value))
    }
}

impl From<InlineQueryResultAudio> for InlineQueryResult {
    fn from(value: InlineQueryResultAudio) -> Self {
        Self::Audio(Box::new(value))
    }
}

impl From<InlineQueryResultContact> for InlineQueryResult {
    fn from(value: InlineQueryResultContact) -> Self {
        Self::Contact(Box::new(value))
    }
}

impl From<InlineQueryResultGame> for InlineQueryResult {
    fn from(value: InlineQueryResultGame) -> Self {
        Self::Game(Box::new(value))
    }
}

impl From<InlineQueryResultDocument> for InlineQueryResult {
    fn from(value: InlineQueryResultDocument) -> Self {
        Self::Document(Box::new(value))
    }
}

impl From<InlineQueryResultGif> for InlineQueryResult {
    fn from(value: InlineQueryResultGif) -> Self {
        Self::Gif(Box::new(value))
    }
}

impl From<InlineQueryResultLocation> for InlineQueryResult {
    fn from(value: InlineQueryResultLocation) -> Self {
        Self::Location(Box::new(value))
    }
}

impl From<InlineQueryResultMpeg4Gif> for InlineQueryResult {
    fn from(value: InlineQueryResultMpeg4Gif) -> Self {
        Self::Mpeg4Gif(Box::new(value))
    }
}

impl From<InlineQueryResultPhoto> for InlineQueryResult {
    fn from(value: InlineQueryResultPhoto) -> Self {
        Self::Photo(Box::new(value))
    }
}

impl From<InlineQueryResultVenue> for InlineQueryResult {
    fn from(value: InlineQueryResultVenue) -> Self {
        Self::Venue(Box::new(value))
    }
}

impl From<InlineQueryResultVideo> for InlineQueryResult {
    fn from(value: InlineQueryResultVideo) -> Self {
        Self::Video(Box::new(value))
    }
}

impl From<InlineQueryResultVoice> for InlineQueryResult {
    fn from(value: InlineQueryResultVoice) -> Self {
        Self::Voice(Box::new(value))
    }
}

impl CollectAttachments for InlineQueryResult {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        match self {
            Self::CachedAudio(value) => value.collect(pointer, attachments),
            Self::CachedDocument(value) => value.collect(pointer, attachments),
            Self::CachedGif(value) => value.collect(pointer, attachments),
            Self::CachedMpeg4Gif(value) => value.collect(pointer, attachments),
            Self::CachedPhoto(value) => value.collect(pointer, attachments),
            Self::CachedSticker(value) => value.collect(pointer, attachments),
            Self::CachedVideo(value) => value.collect(pointer, attachments),
            Self::CachedVoice(value) => value.collect(pointer, attachments),
            Self::Article(value) => value.collect(pointer, attachments),
            Self::Audio(value) => value.collect(pointer, attachments),
            Self::Contact(value) => value.collect(pointer, attachments),
            Self::Game(_) => {}
            Self::Document(value) => value.collect(pointer, attachments),
            Self::Gif(value) => value.collect(pointer, attachments),
            Self::Location(value) => value.collect(pointer, attachments),
            Self::Mpeg4Gif(value) => value.collect(pointer, attachments),
            Self::Photo(value) => value.collect(pointer, attachments),
            Self::Venue(value) => value.collect(pointer, attachments),
            Self::Video(value) => value.collect(pointer, attachments),
            Self::Voice(value) => value.collect(pointer, attachments),
        }
    }
}

/// 内联查询结果文章。
/// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultarticle>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultArticle {
    r#type: InlineQueryResultArticleType,
    /// 唯一标识符。
    pub id: String,
    /// 标题。
    pub title: String,
    /// 输入消息内容。
    pub input_message_content: Box<InputMessageContent>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    pub reply_markup: Option<Box<InlineKeyboard>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 访问地址。
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 说明。
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 缩略图URL。
    pub thumbnail_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 缩略图宽度。
    pub thumbnail_width: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 缩略图高度。
    pub thumbnail_height: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InlineQueryResultArticle {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultarticle>。
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        input_message_content: impl Into<InputMessageContent>,
    ) -> Self {
        Self {
            r#type: Default::default(),
            id: id.into(),
            title: title.into(),
            input_message_content: Box::new(input_message_content.into()),
            reply_markup: None,
            url: None,
            description: None,
            thumbnail_url: None,
            thumbnail_width: None,
            thumbnail_height: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultarticle>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }

    /// 设置访问地址。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultarticle>。
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// 设置说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultarticle>。
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// 设置缩略图URL。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultarticle>。
    pub fn thumbnail_url(mut self, value: impl Into<String>) -> Self {
        self.thumbnail_url = Some(value.into());
        self
    }

    /// 设置缩略图宽度。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultarticle>。
    pub fn thumbnail_width(mut self, value: i64) -> Self {
        self.thumbnail_width = Some(value);
        self
    }

    /// 设置缩略图高度。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultarticle>。
    pub fn thumbnail_height(mut self, value: i64) -> Self {
        self.thumbnail_height = Some(value);
        self
    }
}

impl CollectAttachments for InlineQueryResultArticle {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.input_message_content
            .collect(&format!("{pointer}/input_message_content"), attachments);
    }
}

/// 内联查询结果图片。
/// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultphoto>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultPhoto {
    r#type: InlineQueryResultPhotoType,
    /// 唯一标识符。
    pub id: String,
    /// 图片URL。
    pub photo_url: String,
    /// 缩略图URL。
    pub thumbnail_url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 图片宽度。
    pub photo_width: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 图片高度。
    pub photo_height: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 标题。
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 说明。
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本格式，支持 HTML 或 MarkdownV2。
    pub parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明中的文本实体。
    pub caption_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 展示媒体说明上方媒体。
    pub show_caption_above_media: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    pub reply_markup: Option<Box<InlineKeyboard>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 输入消息内容。
    pub input_message_content: Option<Box<InputMessageContent>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InlineQueryResultPhoto {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultphoto>。
    pub fn new(
        id: impl Into<String>,
        photo_url: impl Into<String>,
        thumbnail_url: impl Into<String>,
    ) -> Self {
        Self {
            r#type: Default::default(),
            id: id.into(),
            photo_url: photo_url.into(),
            thumbnail_url: thumbnail_url.into(),
            photo_width: None,
            photo_height: None,
            title: None,
            description: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
            input_message_content: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置图片宽度。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultphoto>。
    pub fn photo_width(mut self, value: i64) -> Self {
        self.photo_width = Some(value);
        self
    }

    /// 设置图片高度。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultphoto>。
    pub fn photo_height(mut self, value: i64) -> Self {
        self.photo_height = Some(value);
        self
    }

    /// 设置标题。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultphoto>。
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// 设置说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultphoto>。
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultphoto>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultphoto>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultphoto>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置展示媒体说明上方媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultphoto>。
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultphoto>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }

    /// 设置输入消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultphoto>。
    pub fn input_message_content(mut self, value: impl Into<InputMessageContent>) -> Self {
        self.input_message_content = Some(Box::new(value.into()));
        self
    }
}

impl CollectAttachments for InlineQueryResultPhoto {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.input_message_content
            .collect(&format!("{pointer}/input_message_content"), attachments);
    }
}

/// 内联查询结果GIF。
/// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultgif>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultGif {
    r#type: InlineQueryResultGifType,
    /// 唯一标识符。
    pub id: String,
    /// GIFURL。
    pub gif_url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// GIF宽度。
    pub gif_width: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// GIF高度。
    pub gif_height: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// GIF时长。
    pub gif_duration: Option<i64>,
    /// 缩略图URL。
    pub thumbnail_url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 缩略图MIME类型。
    pub thumbnail_mime_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 标题。
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本格式，支持 HTML 或 MarkdownV2。
    pub parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明中的文本实体。
    pub caption_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 展示媒体说明上方媒体。
    pub show_caption_above_media: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    pub reply_markup: Option<Box<InlineKeyboard>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 输入消息内容。
    pub input_message_content: Option<Box<InputMessageContent>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InlineQueryResultGif {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultgif>。
    pub fn new(
        id: impl Into<String>,
        gif_url: impl Into<String>,
        thumbnail_url: impl Into<String>,
    ) -> Self {
        Self {
            r#type: Default::default(),
            id: id.into(),
            gif_url: gif_url.into(),
            gif_width: None,
            gif_height: None,
            gif_duration: None,
            thumbnail_url: thumbnail_url.into(),
            thumbnail_mime_type: None,
            title: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
            input_message_content: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置GIF宽度。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultgif>。
    pub fn gif_width(mut self, value: i64) -> Self {
        self.gif_width = Some(value);
        self
    }

    /// 设置GIF高度。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultgif>。
    pub fn gif_height(mut self, value: i64) -> Self {
        self.gif_height = Some(value);
        self
    }

    /// 设置GIF时长。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultgif>。
    pub fn gif_duration(mut self, value: i64) -> Self {
        self.gif_duration = Some(value);
        self
    }

    /// 设置缩略图MIME类型。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultgif>。
    pub fn thumbnail_mime_type(mut self, value: impl Into<String>) -> Self {
        self.thumbnail_mime_type = Some(value.into());
        self
    }

    /// 设置标题。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultgif>。
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultgif>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultgif>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultgif>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置展示媒体说明上方媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultgif>。
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultgif>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }

    /// 设置输入消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultgif>。
    pub fn input_message_content(mut self, value: impl Into<InputMessageContent>) -> Self {
        self.input_message_content = Some(Box::new(value.into()));
        self
    }
}

impl CollectAttachments for InlineQueryResultGif {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.input_message_content
            .collect(&format!("{pointer}/input_message_content"), attachments);
    }
}

/// 内联查询结果MPEG4GIF。
/// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultMpeg4Gif {
    r#type: InlineQueryResultMpeg4GifType,
    /// 唯一标识符。
    pub id: String,
    /// MPEG4URL。
    pub mpeg4_url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// MPEG4宽度。
    pub mpeg4_width: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// MPEG4高度。
    pub mpeg4_height: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// MPEG4时长。
    pub mpeg4_duration: Option<i64>,
    /// 缩略图URL。
    pub thumbnail_url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 缩略图MIME类型。
    pub thumbnail_mime_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 标题。
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本格式，支持 HTML 或 MarkdownV2。
    pub parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明中的文本实体。
    pub caption_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 展示媒体说明上方媒体。
    pub show_caption_above_media: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    pub reply_markup: Option<Box<InlineKeyboard>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 输入消息内容。
    pub input_message_content: Option<Box<InputMessageContent>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InlineQueryResultMpeg4Gif {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif>。
    pub fn new(
        id: impl Into<String>,
        mpeg4_url: impl Into<String>,
        thumbnail_url: impl Into<String>,
    ) -> Self {
        Self {
            r#type: Default::default(),
            id: id.into(),
            mpeg4_url: mpeg4_url.into(),
            mpeg4_width: None,
            mpeg4_height: None,
            mpeg4_duration: None,
            thumbnail_url: thumbnail_url.into(),
            thumbnail_mime_type: None,
            title: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
            input_message_content: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置MPEG4宽度。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif>。
    pub fn mpeg4_width(mut self, value: i64) -> Self {
        self.mpeg4_width = Some(value);
        self
    }

    /// 设置MPEG4高度。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif>。
    pub fn mpeg4_height(mut self, value: i64) -> Self {
        self.mpeg4_height = Some(value);
        self
    }

    /// 设置MPEG4时长。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif>。
    pub fn mpeg4_duration(mut self, value: i64) -> Self {
        self.mpeg4_duration = Some(value);
        self
    }

    /// 设置缩略图MIME类型。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif>。
    pub fn thumbnail_mime_type(mut self, value: impl Into<String>) -> Self {
        self.thumbnail_mime_type = Some(value.into());
        self
    }

    /// 设置标题。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif>。
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置展示媒体说明上方媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif>。
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }

    /// 设置输入消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif>。
    pub fn input_message_content(mut self, value: impl Into<InputMessageContent>) -> Self {
        self.input_message_content = Some(Box::new(value.into()));
        self
    }
}

impl CollectAttachments for InlineQueryResultMpeg4Gif {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.input_message_content
            .collect(&format!("{pointer}/input_message_content"), attachments);
    }
}

/// 内联查询结果视频。
/// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultvideo>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultVideo {
    r#type: InlineQueryResultVideoType,
    /// 唯一标识符。
    pub id: String,
    /// 视频URL。
    pub video_url: String,
    /// MIME类型。
    pub mime_type: String,
    /// 缩略图URL。
    pub thumbnail_url: String,
    /// 标题。
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本格式，支持 HTML 或 MarkdownV2。
    pub parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明中的文本实体。
    pub caption_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 展示媒体说明上方媒体。
    pub show_caption_above_media: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 视频宽度。
    pub video_width: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 视频高度。
    pub video_height: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 视频时长。
    pub video_duration: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 说明。
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    pub reply_markup: Option<Box<InlineKeyboard>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 输入消息内容。
    pub input_message_content: Option<Box<InputMessageContent>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InlineQueryResultVideo {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultvideo>。
    pub fn new(
        id: impl Into<String>,
        video_url: impl Into<String>,
        mime_type: impl Into<String>,
        thumbnail_url: impl Into<String>,
        title: impl Into<String>,
    ) -> Self {
        Self {
            r#type: Default::default(),
            id: id.into(),
            video_url: video_url.into(),
            mime_type: mime_type.into(),
            thumbnail_url: thumbnail_url.into(),
            title: title.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            video_width: None,
            video_height: None,
            video_duration: None,
            description: None,
            reply_markup: None,
            input_message_content: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultvideo>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultvideo>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultvideo>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置展示媒体说明上方媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultvideo>。
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// 设置视频宽度。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultvideo>。
    pub fn video_width(mut self, value: i64) -> Self {
        self.video_width = Some(value);
        self
    }

    /// 设置视频高度。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultvideo>。
    pub fn video_height(mut self, value: i64) -> Self {
        self.video_height = Some(value);
        self
    }

    /// 设置视频时长。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultvideo>。
    pub fn video_duration(mut self, value: i64) -> Self {
        self.video_duration = Some(value);
        self
    }

    /// 设置说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultvideo>。
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultvideo>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }

    /// 设置输入消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultvideo>。
    pub fn input_message_content(mut self, value: impl Into<InputMessageContent>) -> Self {
        self.input_message_content = Some(Box::new(value.into()));
        self
    }
}

impl CollectAttachments for InlineQueryResultVideo {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.input_message_content
            .collect(&format!("{pointer}/input_message_content"), attachments);
    }
}

/// 内联查询结果音频。
/// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultaudio>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultAudio {
    r#type: InlineQueryResultAudioType,
    /// 唯一标识符。
    pub id: String,
    /// 音频URL。
    pub audio_url: String,
    /// 标题。
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本格式，支持 HTML 或 MarkdownV2。
    pub parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明中的文本实体。
    pub caption_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 表演者。
    pub performer: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 音频时长。
    pub audio_duration: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    pub reply_markup: Option<Box<InlineKeyboard>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 输入消息内容。
    pub input_message_content: Option<Box<InputMessageContent>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InlineQueryResultAudio {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultaudio>。
    pub fn new(
        id: impl Into<String>,
        audio_url: impl Into<String>,
        title: impl Into<String>,
    ) -> Self {
        Self {
            r#type: Default::default(),
            id: id.into(),
            audio_url: audio_url.into(),
            title: title.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            performer: None,
            audio_duration: None,
            reply_markup: None,
            input_message_content: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultaudio>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultaudio>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultaudio>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置表演者。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultaudio>。
    pub fn performer(mut self, value: impl Into<String>) -> Self {
        self.performer = Some(value.into());
        self
    }

    /// 设置音频时长。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultaudio>。
    pub fn audio_duration(mut self, value: i64) -> Self {
        self.audio_duration = Some(value);
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultaudio>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }

    /// 设置输入消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultaudio>。
    pub fn input_message_content(mut self, value: impl Into<InputMessageContent>) -> Self {
        self.input_message_content = Some(Box::new(value.into()));
        self
    }
}

impl CollectAttachments for InlineQueryResultAudio {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.input_message_content
            .collect(&format!("{pointer}/input_message_content"), attachments);
    }
}

/// 内联查询结果语音。
/// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultvoice>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultVoice {
    r#type: InlineQueryResultVoiceType,
    /// 唯一标识符。
    pub id: String,
    /// 语音URL。
    pub voice_url: String,
    /// 标题。
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本格式，支持 HTML 或 MarkdownV2。
    pub parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明中的文本实体。
    pub caption_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 语音时长。
    pub voice_duration: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    pub reply_markup: Option<Box<InlineKeyboard>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 输入消息内容。
    pub input_message_content: Option<Box<InputMessageContent>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InlineQueryResultVoice {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultvoice>。
    pub fn new(
        id: impl Into<String>,
        voice_url: impl Into<String>,
        title: impl Into<String>,
    ) -> Self {
        Self {
            r#type: Default::default(),
            id: id.into(),
            voice_url: voice_url.into(),
            title: title.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            voice_duration: None,
            reply_markup: None,
            input_message_content: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultvoice>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultvoice>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultvoice>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置语音时长。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultvoice>。
    pub fn voice_duration(mut self, value: i64) -> Self {
        self.voice_duration = Some(value);
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultvoice>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }

    /// 设置输入消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultvoice>。
    pub fn input_message_content(mut self, value: impl Into<InputMessageContent>) -> Self {
        self.input_message_content = Some(Box::new(value.into()));
        self
    }
}

impl CollectAttachments for InlineQueryResultVoice {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.input_message_content
            .collect(&format!("{pointer}/input_message_content"), attachments);
    }
}

/// 内联查询结果文档。
/// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultdocument>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultDocument {
    r#type: InlineQueryResultDocumentType,
    /// 唯一标识符。
    pub id: String,
    /// 标题。
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本格式，支持 HTML 或 MarkdownV2。
    pub parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明中的文本实体。
    pub caption_entities: Option<Vec<MessageEntity>>,
    /// 文档URL。
    pub document_url: String,
    /// MIME类型。
    pub mime_type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 说明。
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    pub reply_markup: Option<Box<InlineKeyboard>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 输入消息内容。
    pub input_message_content: Option<Box<InputMessageContent>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 缩略图URL。
    pub thumbnail_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 缩略图宽度。
    pub thumbnail_width: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 缩略图高度。
    pub thumbnail_height: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InlineQueryResultDocument {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultdocument>。
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        document_url: impl Into<String>,
        mime_type: impl Into<String>,
    ) -> Self {
        Self {
            r#type: Default::default(),
            id: id.into(),
            title: title.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            document_url: document_url.into(),
            mime_type: mime_type.into(),
            description: None,
            reply_markup: None,
            input_message_content: None,
            thumbnail_url: None,
            thumbnail_width: None,
            thumbnail_height: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultdocument>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultdocument>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultdocument>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultdocument>。
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultdocument>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }

    /// 设置输入消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultdocument>。
    pub fn input_message_content(mut self, value: impl Into<InputMessageContent>) -> Self {
        self.input_message_content = Some(Box::new(value.into()));
        self
    }

    /// 设置缩略图URL。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultdocument>。
    pub fn thumbnail_url(mut self, value: impl Into<String>) -> Self {
        self.thumbnail_url = Some(value.into());
        self
    }

    /// 设置缩略图宽度。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultdocument>。
    pub fn thumbnail_width(mut self, value: i64) -> Self {
        self.thumbnail_width = Some(value);
        self
    }

    /// 设置缩略图高度。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultdocument>。
    pub fn thumbnail_height(mut self, value: i64) -> Self {
        self.thumbnail_height = Some(value);
        self
    }
}

impl CollectAttachments for InlineQueryResultDocument {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.input_message_content
            .collect(&format!("{pointer}/input_message_content"), attachments);
    }
}

/// 内联查询结果位置。
/// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultlocation>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultLocation {
    r#type: InlineQueryResultLocationType,
    /// 唯一标识符。
    pub id: String,
    /// 纬度。
    pub latitude: f64,
    /// 经度。
    pub longitude: f64,
    /// 标题。
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 水平精度。
    pub horizontal_accuracy: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 实时周期。
    pub live_period: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 标题。
    pub heading: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 接近提醒半径。
    pub proximity_alert_radius: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    pub reply_markup: Option<Box<InlineKeyboard>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 输入消息内容。
    pub input_message_content: Option<Box<InputMessageContent>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 缩略图URL。
    pub thumbnail_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 缩略图宽度。
    pub thumbnail_width: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 缩略图高度。
    pub thumbnail_height: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InlineQueryResultLocation {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultlocation>。
    pub fn new(
        id: impl Into<String>,
        latitude: f64,
        longitude: f64,
        title: impl Into<String>,
    ) -> Self {
        Self {
            r#type: Default::default(),
            id: id.into(),
            latitude,
            longitude,
            title: title.into(),
            horizontal_accuracy: None,
            live_period: None,
            heading: None,
            proximity_alert_radius: None,
            reply_markup: None,
            input_message_content: None,
            thumbnail_url: None,
            thumbnail_width: None,
            thumbnail_height: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置水平精度。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultlocation>。
    pub fn horizontal_accuracy(mut self, value: f64) -> Self {
        self.horizontal_accuracy = Some(value);
        self
    }

    /// 设置实时周期。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultlocation>。
    pub fn live_period(mut self, value: i64) -> Self {
        self.live_period = Some(value);
        self
    }

    /// 设置标题。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultlocation>。
    pub fn heading(mut self, value: i64) -> Self {
        self.heading = Some(value);
        self
    }

    /// 设置接近提醒半径。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultlocation>。
    pub fn proximity_alert_radius(mut self, value: i64) -> Self {
        self.proximity_alert_radius = Some(value);
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultlocation>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }

    /// 设置输入消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultlocation>。
    pub fn input_message_content(mut self, value: impl Into<InputMessageContent>) -> Self {
        self.input_message_content = Some(Box::new(value.into()));
        self
    }

    /// 设置缩略图URL。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultlocation>。
    pub fn thumbnail_url(mut self, value: impl Into<String>) -> Self {
        self.thumbnail_url = Some(value.into());
        self
    }

    /// 设置缩略图宽度。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultlocation>。
    pub fn thumbnail_width(mut self, value: i64) -> Self {
        self.thumbnail_width = Some(value);
        self
    }

    /// 设置缩略图高度。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultlocation>。
    pub fn thumbnail_height(mut self, value: i64) -> Self {
        self.thumbnail_height = Some(value);
        self
    }
}

impl CollectAttachments for InlineQueryResultLocation {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.input_message_content
            .collect(&format!("{pointer}/input_message_content"), attachments);
    }
}

/// 内联查询结果场所。
/// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultvenue>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultVenue {
    r#type: InlineQueryResultVenueType,
    /// 唯一标识符。
    pub id: String,
    /// 纬度。
    pub latitude: f64,
    /// 经度。
    pub longitude: f64,
    /// 标题。
    pub title: String,
    /// 地址。
    pub address: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Foursquare标识符。
    pub foursquare_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Foursquare类型。
    pub foursquare_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Google地点标识符。
    pub google_place_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Google地点类型。
    pub google_place_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    pub reply_markup: Option<Box<InlineKeyboard>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 输入消息内容。
    pub input_message_content: Option<Box<InputMessageContent>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 缩略图URL。
    pub thumbnail_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 缩略图宽度。
    pub thumbnail_width: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 缩略图高度。
    pub thumbnail_height: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InlineQueryResultVenue {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultvenue>。
    pub fn new(
        id: impl Into<String>,
        latitude: f64,
        longitude: f64,
        title: impl Into<String>,
        address: impl Into<String>,
    ) -> Self {
        Self {
            r#type: Default::default(),
            id: id.into(),
            latitude,
            longitude,
            title: title.into(),
            address: address.into(),
            foursquare_id: None,
            foursquare_type: None,
            google_place_id: None,
            google_place_type: None,
            reply_markup: None,
            input_message_content: None,
            thumbnail_url: None,
            thumbnail_width: None,
            thumbnail_height: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置Foursquare标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultvenue>。
    pub fn foursquare_id(mut self, value: impl Into<String>) -> Self {
        self.foursquare_id = Some(value.into());
        self
    }

    /// 设置Foursquare类型。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultvenue>。
    pub fn foursquare_type(mut self, value: impl Into<String>) -> Self {
        self.foursquare_type = Some(value.into());
        self
    }

    /// 设置Google地点标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultvenue>。
    pub fn google_place_id(mut self, value: impl Into<String>) -> Self {
        self.google_place_id = Some(value.into());
        self
    }

    /// 设置Google地点类型。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultvenue>。
    pub fn google_place_type(mut self, value: impl Into<String>) -> Self {
        self.google_place_type = Some(value.into());
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultvenue>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }

    /// 设置输入消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultvenue>。
    pub fn input_message_content(mut self, value: impl Into<InputMessageContent>) -> Self {
        self.input_message_content = Some(Box::new(value.into()));
        self
    }

    /// 设置缩略图URL。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultvenue>。
    pub fn thumbnail_url(mut self, value: impl Into<String>) -> Self {
        self.thumbnail_url = Some(value.into());
        self
    }

    /// 设置缩略图宽度。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultvenue>。
    pub fn thumbnail_width(mut self, value: i64) -> Self {
        self.thumbnail_width = Some(value);
        self
    }

    /// 设置缩略图高度。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultvenue>。
    pub fn thumbnail_height(mut self, value: i64) -> Self {
        self.thumbnail_height = Some(value);
        self
    }
}

impl CollectAttachments for InlineQueryResultVenue {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.input_message_content
            .collect(&format!("{pointer}/input_message_content"), attachments);
    }
}

/// 内联查询结果联系人。
/// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcontact>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultContact {
    r#type: InlineQueryResultContactType,
    /// 唯一标识符。
    pub id: String,
    /// 电话号码。
    pub phone_number: String,
    /// 名字。
    pub first_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 姓氏。
    pub last_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// vCard。
    pub vcard: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    pub reply_markup: Option<Box<InlineKeyboard>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 输入消息内容。
    pub input_message_content: Option<Box<InputMessageContent>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 缩略图URL。
    pub thumbnail_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 缩略图宽度。
    pub thumbnail_width: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 缩略图高度。
    pub thumbnail_height: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InlineQueryResultContact {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcontact>。
    pub fn new(
        id: impl Into<String>,
        phone_number: impl Into<String>,
        first_name: impl Into<String>,
    ) -> Self {
        Self {
            r#type: Default::default(),
            id: id.into(),
            phone_number: phone_number.into(),
            first_name: first_name.into(),
            last_name: None,
            vcard: None,
            reply_markup: None,
            input_message_content: None,
            thumbnail_url: None,
            thumbnail_width: None,
            thumbnail_height: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置姓氏。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcontact>。
    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.last_name = Some(value.into());
        self
    }

    /// 设置vCard。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcontact>。
    pub fn vcard(mut self, value: impl Into<String>) -> Self {
        self.vcard = Some(value.into());
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcontact>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }

    /// 设置输入消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcontact>。
    pub fn input_message_content(mut self, value: impl Into<InputMessageContent>) -> Self {
        self.input_message_content = Some(Box::new(value.into()));
        self
    }

    /// 设置缩略图URL。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcontact>。
    pub fn thumbnail_url(mut self, value: impl Into<String>) -> Self {
        self.thumbnail_url = Some(value.into());
        self
    }

    /// 设置缩略图宽度。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcontact>。
    pub fn thumbnail_width(mut self, value: i64) -> Self {
        self.thumbnail_width = Some(value);
        self
    }

    /// 设置缩略图高度。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcontact>。
    pub fn thumbnail_height(mut self, value: i64) -> Self {
        self.thumbnail_height = Some(value);
        self
    }
}

impl CollectAttachments for InlineQueryResultContact {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.input_message_content
            .collect(&format!("{pointer}/input_message_content"), attachments);
    }
}

/// 内联查询结果游戏。
/// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultgame>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultGame {
    r#type: InlineQueryResultGameType,
    /// 唯一标识符。
    pub id: String,
    /// 游戏简短名称。
    pub game_short_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    pub reply_markup: Option<Box<InlineKeyboard>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InlineQueryResultGame {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultgame>。
    pub fn new(id: impl Into<String>, game_short_name: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            id: id.into(),
            game_short_name: game_short_name.into(),
            reply_markup: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultgame>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

/// 内联查询结果缓存图片。
/// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedphoto>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultCachedPhoto {
    r#type: InlineQueryResultCachedPhotoType,
    /// 唯一标识符。
    pub id: String,
    /// 图片文件标识符。
    pub photo_file_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 标题。
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 说明。
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本格式，支持 HTML 或 MarkdownV2。
    pub parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明中的文本实体。
    pub caption_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 展示媒体说明上方媒体。
    pub show_caption_above_media: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    pub reply_markup: Option<Box<InlineKeyboard>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 输入消息内容。
    pub input_message_content: Option<Box<InputMessageContent>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InlineQueryResultCachedPhoto {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedphoto>。
    pub fn new(id: impl Into<String>, photo_file_id: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            id: id.into(),
            photo_file_id: photo_file_id.into(),
            title: None,
            description: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
            input_message_content: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置标题。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedphoto>。
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// 设置说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedphoto>。
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedphoto>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedphoto>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedphoto>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置展示媒体说明上方媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedphoto>。
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedphoto>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }

    /// 设置输入消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedphoto>。
    pub fn input_message_content(mut self, value: impl Into<InputMessageContent>) -> Self {
        self.input_message_content = Some(Box::new(value.into()));
        self
    }
}

impl CollectAttachments for InlineQueryResultCachedPhoto {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.input_message_content
            .collect(&format!("{pointer}/input_message_content"), attachments);
    }
}

/// 内联查询结果缓存GIF。
/// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedgif>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultCachedGif {
    r#type: InlineQueryResultCachedGifType,
    /// 唯一标识符。
    pub id: String,
    /// GIF文件标识符。
    pub gif_file_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 标题。
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本格式，支持 HTML 或 MarkdownV2。
    pub parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明中的文本实体。
    pub caption_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 展示媒体说明上方媒体。
    pub show_caption_above_media: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    pub reply_markup: Option<Box<InlineKeyboard>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 输入消息内容。
    pub input_message_content: Option<Box<InputMessageContent>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InlineQueryResultCachedGif {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedgif>。
    pub fn new(id: impl Into<String>, gif_file_id: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            id: id.into(),
            gif_file_id: gif_file_id.into(),
            title: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
            input_message_content: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置标题。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedgif>。
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedgif>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedgif>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedgif>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置展示媒体说明上方媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedgif>。
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedgif>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }

    /// 设置输入消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedgif>。
    pub fn input_message_content(mut self, value: impl Into<InputMessageContent>) -> Self {
        self.input_message_content = Some(Box::new(value.into()));
        self
    }
}

impl CollectAttachments for InlineQueryResultCachedGif {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.input_message_content
            .collect(&format!("{pointer}/input_message_content"), attachments);
    }
}

/// 内联查询结果缓存MPEG4GIF。
/// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultCachedMpeg4Gif {
    r#type: InlineQueryResultCachedMpeg4GifType,
    /// 唯一标识符。
    pub id: String,
    /// MPEG4文件标识符。
    pub mpeg4_file_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 标题。
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本格式，支持 HTML 或 MarkdownV2。
    pub parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明中的文本实体。
    pub caption_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 展示媒体说明上方媒体。
    pub show_caption_above_media: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    pub reply_markup: Option<Box<InlineKeyboard>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 输入消息内容。
    pub input_message_content: Option<Box<InputMessageContent>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InlineQueryResultCachedMpeg4Gif {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif>。
    pub fn new(id: impl Into<String>, mpeg4_file_id: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            id: id.into(),
            mpeg4_file_id: mpeg4_file_id.into(),
            title: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
            input_message_content: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置标题。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif>。
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置展示媒体说明上方媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif>。
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }

    /// 设置输入消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif>。
    pub fn input_message_content(mut self, value: impl Into<InputMessageContent>) -> Self {
        self.input_message_content = Some(Box::new(value.into()));
        self
    }
}

impl CollectAttachments for InlineQueryResultCachedMpeg4Gif {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.input_message_content
            .collect(&format!("{pointer}/input_message_content"), attachments);
    }
}

/// 内联查询结果缓存贴纸。
/// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedsticker>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultCachedSticker {
    r#type: InlineQueryResultCachedStickerType,
    /// 唯一标识符。
    pub id: String,
    /// 贴纸文件标识符。
    pub sticker_file_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    pub reply_markup: Option<Box<InlineKeyboard>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 输入消息内容。
    pub input_message_content: Option<Box<InputMessageContent>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InlineQueryResultCachedSticker {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedsticker>。
    pub fn new(id: impl Into<String>, sticker_file_id: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            id: id.into(),
            sticker_file_id: sticker_file_id.into(),
            reply_markup: None,
            input_message_content: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedsticker>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }

    /// 设置输入消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedsticker>。
    pub fn input_message_content(mut self, value: impl Into<InputMessageContent>) -> Self {
        self.input_message_content = Some(Box::new(value.into()));
        self
    }
}

impl CollectAttachments for InlineQueryResultCachedSticker {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.input_message_content
            .collect(&format!("{pointer}/input_message_content"), attachments);
    }
}

/// 内联查询结果缓存文档。
/// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcacheddocument>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultCachedDocument {
    r#type: InlineQueryResultCachedDocumentType,
    /// 唯一标识符。
    pub id: String,
    /// 标题。
    pub title: String,
    /// 文档文件标识符。
    pub document_file_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 说明。
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本格式，支持 HTML 或 MarkdownV2。
    pub parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明中的文本实体。
    pub caption_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    pub reply_markup: Option<Box<InlineKeyboard>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 输入消息内容。
    pub input_message_content: Option<Box<InputMessageContent>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InlineQueryResultCachedDocument {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcacheddocument>。
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        document_file_id: impl Into<String>,
    ) -> Self {
        Self {
            r#type: Default::default(),
            id: id.into(),
            title: title.into(),
            document_file_id: document_file_id.into(),
            description: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            reply_markup: None,
            input_message_content: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcacheddocument>。
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcacheddocument>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcacheddocument>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcacheddocument>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcacheddocument>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }

    /// 设置输入消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcacheddocument>。
    pub fn input_message_content(mut self, value: impl Into<InputMessageContent>) -> Self {
        self.input_message_content = Some(Box::new(value.into()));
        self
    }
}

impl CollectAttachments for InlineQueryResultCachedDocument {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.input_message_content
            .collect(&format!("{pointer}/input_message_content"), attachments);
    }
}

/// 内联查询结果缓存视频。
/// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedvideo>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultCachedVideo {
    r#type: InlineQueryResultCachedVideoType,
    /// 唯一标识符。
    pub id: String,
    /// 视频文件标识符。
    pub video_file_id: String,
    /// 标题。
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 说明。
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本格式，支持 HTML 或 MarkdownV2。
    pub parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明中的文本实体。
    pub caption_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 展示媒体说明上方媒体。
    pub show_caption_above_media: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    pub reply_markup: Option<Box<InlineKeyboard>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 输入消息内容。
    pub input_message_content: Option<Box<InputMessageContent>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InlineQueryResultCachedVideo {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedvideo>。
    pub fn new(
        id: impl Into<String>,
        video_file_id: impl Into<String>,
        title: impl Into<String>,
    ) -> Self {
        Self {
            r#type: Default::default(),
            id: id.into(),
            video_file_id: video_file_id.into(),
            title: title.into(),
            description: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            reply_markup: None,
            input_message_content: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedvideo>。
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedvideo>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedvideo>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedvideo>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置展示媒体说明上方媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedvideo>。
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedvideo>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }

    /// 设置输入消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedvideo>。
    pub fn input_message_content(mut self, value: impl Into<InputMessageContent>) -> Self {
        self.input_message_content = Some(Box::new(value.into()));
        self
    }
}

impl CollectAttachments for InlineQueryResultCachedVideo {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.input_message_content
            .collect(&format!("{pointer}/input_message_content"), attachments);
    }
}

/// 内联查询结果缓存语音。
/// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedvoice>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultCachedVoice {
    r#type: InlineQueryResultCachedVoiceType,
    /// 唯一标识符。
    pub id: String,
    /// 语音文件标识符。
    pub voice_file_id: String,
    /// 标题。
    pub title: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本格式，支持 HTML 或 MarkdownV2。
    pub parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明中的文本实体。
    pub caption_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    pub reply_markup: Option<Box<InlineKeyboard>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 输入消息内容。
    pub input_message_content: Option<Box<InputMessageContent>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InlineQueryResultCachedVoice {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedvoice>。
    pub fn new(
        id: impl Into<String>,
        voice_file_id: impl Into<String>,
        title: impl Into<String>,
    ) -> Self {
        Self {
            r#type: Default::default(),
            id: id.into(),
            voice_file_id: voice_file_id.into(),
            title: title.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            reply_markup: None,
            input_message_content: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedvoice>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedvoice>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedvoice>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedvoice>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }

    /// 设置输入消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedvoice>。
    pub fn input_message_content(mut self, value: impl Into<InputMessageContent>) -> Self {
        self.input_message_content = Some(Box::new(value.into()));
        self
    }
}

impl CollectAttachments for InlineQueryResultCachedVoice {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.input_message_content
            .collect(&format!("{pointer}/input_message_content"), attachments);
    }
}

/// 内联查询结果缓存音频。
/// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedaudio>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InlineQueryResultCachedAudio {
    r#type: InlineQueryResultCachedAudioType,
    /// 唯一标识符。
    pub id: String,
    /// 音频文件标识符。
    pub audio_file_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本格式，支持 HTML 或 MarkdownV2。
    pub parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明中的文本实体。
    pub caption_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    pub reply_markup: Option<Box<InlineKeyboard>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 输入消息内容。
    pub input_message_content: Option<Box<InputMessageContent>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InlineQueryResultCachedAudio {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedaudio>。
    pub fn new(id: impl Into<String>, audio_file_id: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            id: id.into(),
            audio_file_id: audio_file_id.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            reply_markup: None,
            input_message_content: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedaudio>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedaudio>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedaudio>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedaudio>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }

    /// 设置输入消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#inlinequeryresultcachedaudio>。
    pub fn input_message_content(mut self, value: impl Into<InputMessageContent>) -> Self {
        self.input_message_content = Some(Box::new(value.into()));
        self
    }
}

impl CollectAttachments for InlineQueryResultCachedAudio {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.input_message_content
            .collect(&format!("{pointer}/input_message_content"), attachments);
    }
}

/// 输入消息内容。
/// 官方文档：<https://core.telegram.org/bots/api#inputmessagecontent>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum InputMessageContent {
    /// 输入发票消息内容。
    InputInvoiceMessageContent(Box<InputInvoiceMessageContent>),
    /// 输入场所消息内容。
    InputVenueMessageContent(Box<InputVenueMessageContent>),
    /// 输入位置消息内容。
    InputLocationMessageContent(Box<InputLocationMessageContent>),
    /// 输入联系人消息内容。
    InputContactMessageContent(Box<InputContactMessageContent>),
    /// 输入文本消息内容。
    InputTextMessageContent(Box<InputTextMessageContent>),
    /// 输入富文本消息内容。
    InputRichMessageContent(Box<InputRichMessageContent>),
    /// 输入Widget消息内容。
    InputWidgetMessageContent(Box<InputWidgetMessageContent>),
    /// 输入已分享Widget消息内容。
    InputSharedWidgetMessageContent(Box<InputSharedWidgetMessageContent>),
}

impl From<InputInvoiceMessageContent> for InputMessageContent {
    fn from(value: InputInvoiceMessageContent) -> Self {
        Self::InputInvoiceMessageContent(Box::new(value))
    }
}

impl From<InputVenueMessageContent> for InputMessageContent {
    fn from(value: InputVenueMessageContent) -> Self {
        Self::InputVenueMessageContent(Box::new(value))
    }
}

impl From<InputLocationMessageContent> for InputMessageContent {
    fn from(value: InputLocationMessageContent) -> Self {
        Self::InputLocationMessageContent(Box::new(value))
    }
}

impl From<InputContactMessageContent> for InputMessageContent {
    fn from(value: InputContactMessageContent) -> Self {
        Self::InputContactMessageContent(Box::new(value))
    }
}

impl From<InputTextMessageContent> for InputMessageContent {
    fn from(value: InputTextMessageContent) -> Self {
        Self::InputTextMessageContent(Box::new(value))
    }
}

impl From<InputRichMessageContent> for InputMessageContent {
    fn from(value: InputRichMessageContent) -> Self {
        Self::InputRichMessageContent(Box::new(value))
    }
}

impl From<InputWidgetMessageContent> for InputMessageContent {
    fn from(value: InputWidgetMessageContent) -> Self {
        Self::InputWidgetMessageContent(Box::new(value))
    }
}

impl From<InputSharedWidgetMessageContent> for InputMessageContent {
    fn from(value: InputSharedWidgetMessageContent) -> Self {
        Self::InputSharedWidgetMessageContent(Box::new(value))
    }
}

impl CollectAttachments for InputMessageContent {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        match self {
            Self::InputInvoiceMessageContent(_) => {}
            Self::InputVenueMessageContent(_) => {}
            Self::InputLocationMessageContent(_) => {}
            Self::InputContactMessageContent(_) => {}
            Self::InputTextMessageContent(_) => {}
            Self::InputRichMessageContent(value) => value.collect(pointer, attachments),
            Self::InputWidgetMessageContent(_) => {}
            Self::InputSharedWidgetMessageContent(_) => {}
        }
    }
}

/// 输入文本消息内容。
/// 官方文档：<https://core.telegram.org/bots/api#inputtextmessagecontent>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputTextMessageContent {
    /// 消息文本。
    pub message_text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本格式，支持 HTML 或 MarkdownV2。
    pub parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本实体，偏移和长度以 UTF-16 单元计数。
    pub entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 链接预览选项。
    pub link_preview_options: Option<Box<LinkPreviewOptions>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputTextMessageContent {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputtextmessagecontent>。
    pub fn new(message_text: impl Into<String>) -> Self {
        Self {
            message_text: message_text.into(),
            parse_mode: None,
            entities: None,
            link_preview_options: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#inputtextmessagecontent>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置文本实体，偏移和长度以 UTF-16 单元计数。
    /// 官方文档：<https://core.telegram.org/bots/api#inputtextmessagecontent>。
    pub fn entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.entities = Some(value.into());
        self
    }

    /// 设置链接预览选项。
    /// 官方文档：<https://core.telegram.org/bots/api#inputtextmessagecontent>。
    pub fn link_preview_options(mut self, value: impl Into<LinkPreviewOptions>) -> Self {
        self.link_preview_options = Some(Box::new(value.into()));
        self
    }
}

/// 输入位置消息内容。
/// 官方文档：<https://core.telegram.org/bots/api#inputlocationmessagecontent>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputLocationMessageContent {
    /// 纬度。
    pub latitude: f64,
    /// 经度。
    pub longitude: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 水平精度。
    pub horizontal_accuracy: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 实时周期。
    pub live_period: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 标题。
    pub heading: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 接近提醒半径。
    pub proximity_alert_radius: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputLocationMessageContent {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputlocationmessagecontent>。
    pub fn new(latitude: f64, longitude: f64) -> Self {
        Self {
            latitude,
            longitude,
            horizontal_accuracy: None,
            live_period: None,
            heading: None,
            proximity_alert_radius: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置水平精度。
    /// 官方文档：<https://core.telegram.org/bots/api#inputlocationmessagecontent>。
    pub fn horizontal_accuracy(mut self, value: f64) -> Self {
        self.horizontal_accuracy = Some(value);
        self
    }

    /// 设置实时周期。
    /// 官方文档：<https://core.telegram.org/bots/api#inputlocationmessagecontent>。
    pub fn live_period(mut self, value: i64) -> Self {
        self.live_period = Some(value);
        self
    }

    /// 设置标题。
    /// 官方文档：<https://core.telegram.org/bots/api#inputlocationmessagecontent>。
    pub fn heading(mut self, value: i64) -> Self {
        self.heading = Some(value);
        self
    }

    /// 设置接近提醒半径。
    /// 官方文档：<https://core.telegram.org/bots/api#inputlocationmessagecontent>。
    pub fn proximity_alert_radius(mut self, value: i64) -> Self {
        self.proximity_alert_radius = Some(value);
        self
    }
}

/// 输入场所消息内容。
/// 官方文档：<https://core.telegram.org/bots/api#inputvenuemessagecontent>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputVenueMessageContent {
    /// 纬度。
    pub latitude: f64,
    /// 经度。
    pub longitude: f64,
    /// 标题。
    pub title: String,
    /// 地址。
    pub address: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Foursquare标识符。
    pub foursquare_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Foursquare类型。
    pub foursquare_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Google地点标识符。
    pub google_place_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Google地点类型。
    pub google_place_type: Option<String>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputVenueMessageContent {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputvenuemessagecontent>。
    pub fn new(
        latitude: f64,
        longitude: f64,
        title: impl Into<String>,
        address: impl Into<String>,
    ) -> Self {
        Self {
            latitude,
            longitude,
            title: title.into(),
            address: address.into(),
            foursquare_id: None,
            foursquare_type: None,
            google_place_id: None,
            google_place_type: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置Foursquare标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#inputvenuemessagecontent>。
    pub fn foursquare_id(mut self, value: impl Into<String>) -> Self {
        self.foursquare_id = Some(value.into());
        self
    }

    /// 设置Foursquare类型。
    /// 官方文档：<https://core.telegram.org/bots/api#inputvenuemessagecontent>。
    pub fn foursquare_type(mut self, value: impl Into<String>) -> Self {
        self.foursquare_type = Some(value.into());
        self
    }

    /// 设置Google地点标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#inputvenuemessagecontent>。
    pub fn google_place_id(mut self, value: impl Into<String>) -> Self {
        self.google_place_id = Some(value.into());
        self
    }

    /// 设置Google地点类型。
    /// 官方文档：<https://core.telegram.org/bots/api#inputvenuemessagecontent>。
    pub fn google_place_type(mut self, value: impl Into<String>) -> Self {
        self.google_place_type = Some(value.into());
        self
    }
}

/// 输入联系人消息内容。
/// 官方文档：<https://core.telegram.org/bots/api#inputcontactmessagecontent>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputContactMessageContent {
    /// 电话号码。
    pub phone_number: String,
    /// 名字。
    pub first_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 姓氏。
    pub last_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// vCard。
    pub vcard: Option<String>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputContactMessageContent {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputcontactmessagecontent>。
    pub fn new(phone_number: impl Into<String>, first_name: impl Into<String>) -> Self {
        Self {
            phone_number: phone_number.into(),
            first_name: first_name.into(),
            last_name: None,
            vcard: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置姓氏。
    /// 官方文档：<https://core.telegram.org/bots/api#inputcontactmessagecontent>。
    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.last_name = Some(value.into());
        self
    }

    /// 设置vCard。
    /// 官方文档：<https://core.telegram.org/bots/api#inputcontactmessagecontent>。
    pub fn vcard(mut self, value: impl Into<String>) -> Self {
        self.vcard = Some(value.into());
        self
    }
}

/// 输入发票消息内容。
/// 官方文档：<https://core.telegram.org/bots/api#inputinvoicemessagecontent>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputInvoiceMessageContent {
    /// 标题。
    pub title: String,
    /// 说明。
    pub description: String,
    /// 由业务定义的原始载荷。
    pub payload: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 提供方令牌。
    pub provider_token: Option<String>,
    /// 货币代码；Stars 使用 XTR。
    pub currency: String,
    /// 价格组成列表。
    pub prices: Vec<LabeledPrice>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 最大小费金额。
    pub max_tip_amount: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 建议小费金额列表。
    pub suggested_tip_amounts: Option<Vec<i64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 提供方数据。
    pub provider_data: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 图片URL。
    pub photo_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 图片大小。
    pub photo_size: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 图片宽度。
    pub photo_width: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 图片高度。
    pub photo_height: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 需要名称。
    pub need_name: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 需要电话号码。
    pub need_phone_number: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 需要邮箱。
    pub need_email: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 需要配送地址。
    pub need_shipping_address: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 发送电话号码目标提供方。
    pub send_phone_number_to_provider: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 发送邮箱目标提供方。
    pub send_email_to_provider: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否灵活。
    pub is_flexible: Option<bool>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputInvoiceMessageContent {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputinvoicemessagecontent>。
    pub fn new(
        title: impl Into<String>,
        description: impl Into<String>,
        payload: impl Into<String>,
        currency: impl Into<String>,
        prices: impl Into<Vec<LabeledPrice>>,
    ) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            payload: payload.into(),
            provider_token: None,
            currency: currency.into(),
            prices: prices.into(),
            max_tip_amount: None,
            suggested_tip_amounts: None,
            provider_data: None,
            photo_url: None,
            photo_size: None,
            photo_width: None,
            photo_height: None,
            need_name: None,
            need_phone_number: None,
            need_email: None,
            need_shipping_address: None,
            send_phone_number_to_provider: None,
            send_email_to_provider: None,
            is_flexible: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置提供方令牌。
    /// 官方文档：<https://core.telegram.org/bots/api#inputinvoicemessagecontent>。
    pub fn provider_token(mut self, value: impl Into<String>) -> Self {
        self.provider_token = Some(value.into());
        self
    }

    /// 设置最大小费金额。
    /// 官方文档：<https://core.telegram.org/bots/api#inputinvoicemessagecontent>。
    pub fn max_tip_amount(mut self, value: i64) -> Self {
        self.max_tip_amount = Some(value);
        self
    }

    /// 设置建议小费金额列表。
    /// 官方文档：<https://core.telegram.org/bots/api#inputinvoicemessagecontent>。
    pub fn suggested_tip_amounts(mut self, value: impl Into<Vec<i64>>) -> Self {
        self.suggested_tip_amounts = Some(value.into());
        self
    }

    /// 设置提供方数据。
    /// 官方文档：<https://core.telegram.org/bots/api#inputinvoicemessagecontent>。
    pub fn provider_data(mut self, value: impl Into<String>) -> Self {
        self.provider_data = Some(value.into());
        self
    }

    /// 设置图片URL。
    /// 官方文档：<https://core.telegram.org/bots/api#inputinvoicemessagecontent>。
    pub fn photo_url(mut self, value: impl Into<String>) -> Self {
        self.photo_url = Some(value.into());
        self
    }

    /// 设置图片大小。
    /// 官方文档：<https://core.telegram.org/bots/api#inputinvoicemessagecontent>。
    pub fn photo_size(mut self, value: i64) -> Self {
        self.photo_size = Some(value);
        self
    }

    /// 设置图片宽度。
    /// 官方文档：<https://core.telegram.org/bots/api#inputinvoicemessagecontent>。
    pub fn photo_width(mut self, value: i64) -> Self {
        self.photo_width = Some(value);
        self
    }

    /// 设置图片高度。
    /// 官方文档：<https://core.telegram.org/bots/api#inputinvoicemessagecontent>。
    pub fn photo_height(mut self, value: i64) -> Self {
        self.photo_height = Some(value);
        self
    }

    /// 设置需要名称。
    /// 官方文档：<https://core.telegram.org/bots/api#inputinvoicemessagecontent>。
    pub fn need_name(mut self, value: bool) -> Self {
        self.need_name = Some(value);
        self
    }

    /// 设置需要电话号码。
    /// 官方文档：<https://core.telegram.org/bots/api#inputinvoicemessagecontent>。
    pub fn need_phone_number(mut self, value: bool) -> Self {
        self.need_phone_number = Some(value);
        self
    }

    /// 设置需要邮箱。
    /// 官方文档：<https://core.telegram.org/bots/api#inputinvoicemessagecontent>。
    pub fn need_email(mut self, value: bool) -> Self {
        self.need_email = Some(value);
        self
    }

    /// 设置需要配送地址。
    /// 官方文档：<https://core.telegram.org/bots/api#inputinvoicemessagecontent>。
    pub fn need_shipping_address(mut self, value: bool) -> Self {
        self.need_shipping_address = Some(value);
        self
    }

    /// 设置发送电话号码目标提供方。
    /// 官方文档：<https://core.telegram.org/bots/api#inputinvoicemessagecontent>。
    pub fn send_phone_number_to_provider(mut self, value: bool) -> Self {
        self.send_phone_number_to_provider = Some(value);
        self
    }

    /// 设置发送邮箱目标提供方。
    /// 官方文档：<https://core.telegram.org/bots/api#inputinvoicemessagecontent>。
    pub fn send_email_to_provider(mut self, value: bool) -> Self {
        self.send_email_to_provider = Some(value);
        self
    }

    /// 设置是否灵活。
    /// 官方文档：<https://core.telegram.org/bots/api#inputinvoicemessagecontent>。
    pub fn is_flexible(mut self, value: bool) -> Self {
        self.is_flexible = Some(value);
        self
    }
}

/// 已选内联结果。
/// 官方文档：<https://core.telegram.org/bots/api#choseninlineresult>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChosenInlineResult {
    /// 结果标识符。
    pub result_id: String,
    /// 发起用户。
    pub from: Box<User>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 位置。
    pub location: Option<Box<Location>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 内联消息标识符。
    pub inline_message_id: Option<String>,
    /// 查询文本。
    pub query: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChosenInlineResult {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#choseninlineresult>。
    pub fn new(
        result_id: impl Into<String>,
        from: impl Into<User>,
        query: impl Into<String>,
    ) -> Self {
        Self {
            result_id: result_id.into(),
            from: Box::new(from.into()),
            location: None,
            inline_message_id: None,
            query: query.into(),
            extra: BTreeMap::new(),
        }
    }

    /// 设置位置。
    /// 官方文档：<https://core.telegram.org/bots/api#choseninlineresult>。
    pub fn location(mut self, value: impl Into<Location>) -> Self {
        self.location = Some(Box::new(value.into()));
        self
    }

    /// 设置内联消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#choseninlineresult>。
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.inline_message_id = Some(value.into());
        self
    }
}

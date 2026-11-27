use super::{validate_caption, validate_file};
use crate::Error;
use crate::ParseMode;
use crate::Result;
use crate::files::CollectAttachments;
use crate::{
    AlbumMedia, Attachment, ChatId, EphemeralMessageParameters, File, InputFile, InputPaidMedia,
    InputPollMedia, InputPollOption, Message, MessageEntity, Method, ReplyMarkup, ReplyParameters,
    Request, SuggestedPostParameters, UserProfileAudios, UserProfilePhotos,
};
use serde::{Deserialize, Serialize};

/// 获取文件下载元数据，后续可调用 `Bot::download` 下载。
/// 官方文档：<https://core.telegram.org/bots/api#getfile>。
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct GetFile {
    file_id: String,
}

impl GetFile {
    /// 指定 Telegram 文件 ID。
    /// 官方文档：<https://core.telegram.org/bots/api#getfile>。
    pub fn new(file_id: impl Into<String>) -> Self {
        Self {
            file_id: file_id.into(),
        }
    }
}

impl Request for GetFile {
    type Response = File;
    const METHOD: Method = Method::GetFile;
}

/// 获取用户资料音频请求。
/// 官方文档：<https://core.telegram.org/bots/api#getuserprofileaudios>。
#[derive(Clone, Serialize, Deserialize)]
pub struct GetUserProfileAudios {
    /// 用户标识符。
    user_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 偏移量。
    offset: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 返回数量上限。
    limit: Option<i64>,
}

impl std::fmt::Debug for GetUserProfileAudios {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GetUserProfileAudios")
            .finish_non_exhaustive()
    }
}

impl GetUserProfileAudios {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getuserprofileaudios>。
    pub fn new(user_id: i64) -> Self {
        Self {
            user_id,
            offset: None,
            limit: None,
        }
    }

    /// 设置偏移量。
    /// 官方文档：<https://core.telegram.org/bots/api#getuserprofileaudios>。
    pub fn offset(mut self, value: i64) -> Self {
        self.offset = Some(value);
        self
    }

    /// 设置返回数量上限。
    /// 官方文档：<https://core.telegram.org/bots/api#getuserprofileaudios>。
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }
}

impl Request for GetUserProfileAudios {
    type Response = UserProfileAudios;
    const METHOD: Method = Method::GetUserProfileAudios;
}

/// 获取用户资料图片请求。
/// 官方文档：<https://core.telegram.org/bots/api#getuserprofilephotos>。
#[derive(Clone, Serialize, Deserialize)]
pub struct GetUserProfilePhotos {
    /// 用户标识符。
    user_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 偏移量。
    offset: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 返回数量上限。
    limit: Option<i64>,
}

impl std::fmt::Debug for GetUserProfilePhotos {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GetUserProfilePhotos")
            .finish_non_exhaustive()
    }
}

impl GetUserProfilePhotos {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getuserprofilephotos>。
    pub fn new(user_id: i64) -> Self {
        Self {
            user_id,
            offset: None,
            limit: None,
        }
    }

    /// 设置偏移量。
    /// 官方文档：<https://core.telegram.org/bots/api#getuserprofilephotos>。
    pub fn offset(mut self, value: i64) -> Self {
        self.offset = Some(value);
        self
    }

    /// 设置返回数量上限。
    /// 官方文档：<https://core.telegram.org/bots/api#getuserprofilephotos>。
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }
}

impl Request for GetUserProfilePhotos {
    type Response = UserProfilePhotos;
    const METHOD: Method = Method::GetUserProfilePhotos;
}

/// 发送动画请求。
/// 官方文档：<https://core.telegram.org/bots/api#sendanimation>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SendAnimation {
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
    /// 动画。
    animation: InputFile,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 时长（秒）。
    duration: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 宽度（像素）。
    width: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 高度（像素）。
    height: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 待上传的缩略图。
    thumbnail: Option<InputFile>,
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
    /// 有剧透。
    has_spoiler: Option<bool>,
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

impl std::fmt::Debug for SendAnimation {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SendAnimation")
            .finish_non_exhaustive()
    }
}

impl SendAnimation {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#sendanimation>。
    pub fn new(chat_id: impl Into<ChatId>, animation: impl Into<InputFile>) -> Self {
        Self::for_target(Some(chat_id.into()), animation)
    }

    /// 使用回调参数发送临时消息，无需指定聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#sendanimation>。
    pub fn ephemeral(
        parameters: EphemeralMessageParameters,
        animation: impl Into<InputFile>,
    ) -> Self {
        Self::for_target(None, animation).ephemeral_message_parameters(parameters)
    }
    fn for_target(chat_id: Option<ChatId>, animation: impl Into<InputFile>) -> Self {
        Self {
            business_connection_id: None,
            chat_id,
            message_thread_id: None,
            direct_messages_topic_id: None,
            ephemeral_message_parameters: None,
            animation: animation.into(),
            duration: None,
            width: None,
            height: None,
            thumbnail: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            has_spoiler: None,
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
    /// 官方文档：<https://core.telegram.org/bots/api#sendanimation>。
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// 设置聊天标识符或公开用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#sendanimation>。
    pub fn chat_id(mut self, value: impl Into<ChatId>) -> Self {
        self.chat_id = Some(value.into());
        self
    }

    /// 设置消息所属的话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendanimation>。
    pub fn message_thread_id(mut self, value: i64) -> Self {
        self.message_thread_id = Some(value);
        self
    }

    /// 设置频道私信话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendanimation>。
    pub fn direct_messages_topic_id(mut self, value: i64) -> Self {
        self.direct_messages_topic_id = Some(value);
        self
    }

    /// 设置临时消息的接收者及回调参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendanimation>。
    pub fn ephemeral_message_parameters(
        mut self,
        value: impl Into<EphemeralMessageParameters>,
    ) -> Self {
        self.ephemeral_message_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置时长（秒）。
    /// 官方文档：<https://core.telegram.org/bots/api#sendanimation>。
    pub fn duration(mut self, value: i64) -> Self {
        self.duration = Some(value);
        self
    }

    /// 设置宽度（像素）。
    /// 官方文档：<https://core.telegram.org/bots/api#sendanimation>。
    pub fn width(mut self, value: i64) -> Self {
        self.width = Some(value);
        self
    }

    /// 设置高度（像素）。
    /// 官方文档：<https://core.telegram.org/bots/api#sendanimation>。
    pub fn height(mut self, value: i64) -> Self {
        self.height = Some(value);
        self
    }

    /// 设置待上传的缩略图。
    /// 官方文档：<https://core.telegram.org/bots/api#sendanimation>。
    pub fn thumbnail(mut self, value: impl Into<InputFile>) -> Self {
        self.thumbnail = Some(value.into());
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#sendanimation>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#sendanimation>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#sendanimation>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置展示媒体说明上方媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#sendanimation>。
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// 设置有剧透。
    /// 官方文档：<https://core.telegram.org/bots/api#sendanimation>。
    pub fn has_spoiler(mut self, value: bool) -> Self {
        self.has_spoiler = Some(value);
        self
    }

    /// 设置是否静默发送。
    /// 官方文档：<https://core.telegram.org/bots/api#sendanimation>。
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// 设置是否保护消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#sendanimation>。
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// 设置是否允许付费广播，启用后可能扣除 Stars。
    /// 官方文档：<https://core.telegram.org/bots/api#sendanimation>。
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// 设置消息效果标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendanimation>。
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// 设置建议帖子参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendanimation>。
    pub fn suggested_post_parameters(mut self, value: impl Into<SuggestedPostParameters>) -> Self {
        self.suggested_post_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置被回复消息及引用参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendanimation>。
    pub fn reply_parameters(mut self, value: impl Into<ReplyParameters>) -> Self {
        self.reply_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#sendanimation>。
    pub fn reply_markup(mut self, value: impl Into<ReplyMarkup>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for SendAnimation {
    fn validate(&self) -> Result<()> {
        validate_file(&self.animation)?;
        validate_caption(
            self.caption.as_deref(),
            self.parse_mode.is_some() || self.caption_entities.is_some(),
        )?;
        Ok(())
    }

    type Response = Message;
    const METHOD: Method = Method::SendAnimation;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.animation.collect("/animation", &mut attachments);
        self.thumbnail.collect("/thumbnail", &mut attachments);
        attachments
    }
}

/// 发送音频请求。
/// 官方文档：<https://core.telegram.org/bots/api#sendaudio>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SendAudio {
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
    /// 音频。
    audio: InputFile,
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
    /// 时长（秒）。
    duration: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 表演者。
    performer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 标题。
    title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 待上传的缩略图。
    thumbnail: Option<InputFile>,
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

impl std::fmt::Debug for SendAudio {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("SendAudio").finish_non_exhaustive()
    }
}

impl SendAudio {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#sendaudio>。
    pub fn new(chat_id: impl Into<ChatId>, audio: impl Into<InputFile>) -> Self {
        Self::for_target(Some(chat_id.into()), audio)
    }

    /// 使用回调参数发送临时消息，无需指定聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#sendaudio>。
    pub fn ephemeral(parameters: EphemeralMessageParameters, audio: impl Into<InputFile>) -> Self {
        Self::for_target(None, audio).ephemeral_message_parameters(parameters)
    }
    fn for_target(chat_id: Option<ChatId>, audio: impl Into<InputFile>) -> Self {
        Self {
            business_connection_id: None,
            chat_id,
            message_thread_id: None,
            direct_messages_topic_id: None,
            ephemeral_message_parameters: None,
            audio: audio.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            duration: None,
            performer: None,
            title: None,
            thumbnail: None,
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
    /// 官方文档：<https://core.telegram.org/bots/api#sendaudio>。
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// 设置聊天标识符或公开用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#sendaudio>。
    pub fn chat_id(mut self, value: impl Into<ChatId>) -> Self {
        self.chat_id = Some(value.into());
        self
    }

    /// 设置消息所属的话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendaudio>。
    pub fn message_thread_id(mut self, value: i64) -> Self {
        self.message_thread_id = Some(value);
        self
    }

    /// 设置频道私信话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendaudio>。
    pub fn direct_messages_topic_id(mut self, value: i64) -> Self {
        self.direct_messages_topic_id = Some(value);
        self
    }

    /// 设置临时消息的接收者及回调参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendaudio>。
    pub fn ephemeral_message_parameters(
        mut self,
        value: impl Into<EphemeralMessageParameters>,
    ) -> Self {
        self.ephemeral_message_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#sendaudio>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#sendaudio>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#sendaudio>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置时长（秒）。
    /// 官方文档：<https://core.telegram.org/bots/api#sendaudio>。
    pub fn duration(mut self, value: i64) -> Self {
        self.duration = Some(value);
        self
    }

    /// 设置表演者。
    /// 官方文档：<https://core.telegram.org/bots/api#sendaudio>。
    pub fn performer(mut self, value: impl Into<String>) -> Self {
        self.performer = Some(value.into());
        self
    }

    /// 设置标题。
    /// 官方文档：<https://core.telegram.org/bots/api#sendaudio>。
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// 设置待上传的缩略图。
    /// 官方文档：<https://core.telegram.org/bots/api#sendaudio>。
    pub fn thumbnail(mut self, value: impl Into<InputFile>) -> Self {
        self.thumbnail = Some(value.into());
        self
    }

    /// 设置是否静默发送。
    /// 官方文档：<https://core.telegram.org/bots/api#sendaudio>。
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// 设置是否保护消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#sendaudio>。
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// 设置是否允许付费广播，启用后可能扣除 Stars。
    /// 官方文档：<https://core.telegram.org/bots/api#sendaudio>。
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// 设置消息效果标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendaudio>。
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// 设置建议帖子参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendaudio>。
    pub fn suggested_post_parameters(mut self, value: impl Into<SuggestedPostParameters>) -> Self {
        self.suggested_post_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置被回复消息及引用参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendaudio>。
    pub fn reply_parameters(mut self, value: impl Into<ReplyParameters>) -> Self {
        self.reply_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#sendaudio>。
    pub fn reply_markup(mut self, value: impl Into<ReplyMarkup>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for SendAudio {
    fn validate(&self) -> Result<()> {
        validate_file(&self.audio)?;
        validate_caption(
            self.caption.as_deref(),
            self.parse_mode.is_some() || self.caption_entities.is_some(),
        )?;
        Ok(())
    }

    type Response = Message;
    const METHOD: Method = Method::SendAudio;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.audio.collect("/audio", &mut attachments);
        self.thumbnail.collect("/thumbnail", &mut attachments);
        attachments
    }
}

/// 发送联系人请求。
/// 官方文档：<https://core.telegram.org/bots/api#sendcontact>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SendContact {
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
    /// 电话号码。
    phone_number: String,
    /// 名字。
    first_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 姓氏。
    last_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// vCard。
    vcard: Option<String>,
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

impl std::fmt::Debug for SendContact {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SendContact")
            .finish_non_exhaustive()
    }
}

impl SendContact {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#sendcontact>。
    pub fn new(
        chat_id: impl Into<ChatId>,
        phone_number: impl Into<String>,
        first_name: impl Into<String>,
    ) -> Self {
        Self::for_target(Some(chat_id.into()), phone_number, first_name)
    }

    /// 使用回调参数发送临时消息，无需指定聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#sendcontact>。
    pub fn ephemeral(
        parameters: EphemeralMessageParameters,
        phone_number: impl Into<String>,
        first_name: impl Into<String>,
    ) -> Self {
        Self::for_target(None, phone_number, first_name).ephemeral_message_parameters(parameters)
    }
    fn for_target(
        chat_id: Option<ChatId>,
        phone_number: impl Into<String>,
        first_name: impl Into<String>,
    ) -> Self {
        Self {
            business_connection_id: None,
            chat_id,
            message_thread_id: None,
            direct_messages_topic_id: None,
            ephemeral_message_parameters: None,
            phone_number: phone_number.into(),
            first_name: first_name.into(),
            last_name: None,
            vcard: None,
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
    /// 官方文档：<https://core.telegram.org/bots/api#sendcontact>。
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// 设置聊天标识符或公开用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#sendcontact>。
    pub fn chat_id(mut self, value: impl Into<ChatId>) -> Self {
        self.chat_id = Some(value.into());
        self
    }

    /// 设置消息所属的话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendcontact>。
    pub fn message_thread_id(mut self, value: i64) -> Self {
        self.message_thread_id = Some(value);
        self
    }

    /// 设置频道私信话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendcontact>。
    pub fn direct_messages_topic_id(mut self, value: i64) -> Self {
        self.direct_messages_topic_id = Some(value);
        self
    }

    /// 设置临时消息的接收者及回调参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendcontact>。
    pub fn ephemeral_message_parameters(
        mut self,
        value: impl Into<EphemeralMessageParameters>,
    ) -> Self {
        self.ephemeral_message_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置姓氏。
    /// 官方文档：<https://core.telegram.org/bots/api#sendcontact>。
    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.last_name = Some(value.into());
        self
    }

    /// 设置vCard。
    /// 官方文档：<https://core.telegram.org/bots/api#sendcontact>。
    pub fn vcard(mut self, value: impl Into<String>) -> Self {
        self.vcard = Some(value.into());
        self
    }

    /// 设置是否静默发送。
    /// 官方文档：<https://core.telegram.org/bots/api#sendcontact>。
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// 设置是否保护消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#sendcontact>。
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// 设置是否允许付费广播，启用后可能扣除 Stars。
    /// 官方文档：<https://core.telegram.org/bots/api#sendcontact>。
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// 设置消息效果标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendcontact>。
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// 设置建议帖子参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendcontact>。
    pub fn suggested_post_parameters(mut self, value: impl Into<SuggestedPostParameters>) -> Self {
        self.suggested_post_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置被回复消息及引用参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendcontact>。
    pub fn reply_parameters(mut self, value: impl Into<ReplyParameters>) -> Self {
        self.reply_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#sendcontact>。
    pub fn reply_markup(mut self, value: impl Into<ReplyMarkup>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for SendContact {
    type Response = Message;
    const METHOD: Method = Method::SendContact;
}

/// 发送骰子请求。
/// 官方文档：<https://core.telegram.org/bots/api#senddice>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SendDice {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 商业账户连接标识符。
    business_connection_id: Option<String>,
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 消息所属的话题标识符。
    message_thread_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 频道私信话题标识符。
    direct_messages_topic_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 表情。
    emoji: Option<String>,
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

impl std::fmt::Debug for SendDice {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("SendDice").finish_non_exhaustive()
    }
}

impl SendDice {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#senddice>。
    pub fn new(chat_id: impl Into<ChatId>) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_thread_id: None,
            direct_messages_topic_id: None,
            emoji: None,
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
    /// 官方文档：<https://core.telegram.org/bots/api#senddice>。
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// 设置消息所属的话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#senddice>。
    pub fn message_thread_id(mut self, value: i64) -> Self {
        self.message_thread_id = Some(value);
        self
    }

    /// 设置频道私信话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#senddice>。
    pub fn direct_messages_topic_id(mut self, value: i64) -> Self {
        self.direct_messages_topic_id = Some(value);
        self
    }

    /// 设置表情。
    /// 官方文档：<https://core.telegram.org/bots/api#senddice>。
    pub fn emoji(mut self, value: impl Into<String>) -> Self {
        self.emoji = Some(value.into());
        self
    }

    /// 设置是否静默发送。
    /// 官方文档：<https://core.telegram.org/bots/api#senddice>。
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// 设置是否保护消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#senddice>。
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// 设置是否允许付费广播，启用后可能扣除 Stars。
    /// 官方文档：<https://core.telegram.org/bots/api#senddice>。
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// 设置消息效果标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#senddice>。
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// 设置建议帖子参数。
    /// 官方文档：<https://core.telegram.org/bots/api#senddice>。
    pub fn suggested_post_parameters(mut self, value: impl Into<SuggestedPostParameters>) -> Self {
        self.suggested_post_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置被回复消息及引用参数。
    /// 官方文档：<https://core.telegram.org/bots/api#senddice>。
    pub fn reply_parameters(mut self, value: impl Into<ReplyParameters>) -> Self {
        self.reply_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#senddice>。
    pub fn reply_markup(mut self, value: impl Into<ReplyMarkup>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for SendDice {
    type Response = Message;
    const METHOD: Method = Method::SendDice;
}

/// 发送文档请求。
/// 官方文档：<https://core.telegram.org/bots/api#senddocument>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SendDocument {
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
    /// 文档。
    document: InputFile,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 待上传的缩略图。
    thumbnail: Option<InputFile>,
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
    /// 禁用内容类型检测。
    disable_content_type_detection: Option<bool>,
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

impl std::fmt::Debug for SendDocument {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SendDocument")
            .finish_non_exhaustive()
    }
}

impl SendDocument {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#senddocument>。
    pub fn new(chat_id: impl Into<ChatId>, document: impl Into<InputFile>) -> Self {
        Self::for_target(Some(chat_id.into()), document)
    }

    /// 使用回调参数发送临时消息，无需指定聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#senddocument>。
    pub fn ephemeral(
        parameters: EphemeralMessageParameters,
        document: impl Into<InputFile>,
    ) -> Self {
        Self::for_target(None, document).ephemeral_message_parameters(parameters)
    }
    fn for_target(chat_id: Option<ChatId>, document: impl Into<InputFile>) -> Self {
        Self {
            business_connection_id: None,
            chat_id,
            message_thread_id: None,
            direct_messages_topic_id: None,
            ephemeral_message_parameters: None,
            document: document.into(),
            thumbnail: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            disable_content_type_detection: None,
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
    /// 官方文档：<https://core.telegram.org/bots/api#senddocument>。
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// 设置聊天标识符或公开用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#senddocument>。
    pub fn chat_id(mut self, value: impl Into<ChatId>) -> Self {
        self.chat_id = Some(value.into());
        self
    }

    /// 设置消息所属的话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#senddocument>。
    pub fn message_thread_id(mut self, value: i64) -> Self {
        self.message_thread_id = Some(value);
        self
    }

    /// 设置频道私信话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#senddocument>。
    pub fn direct_messages_topic_id(mut self, value: i64) -> Self {
        self.direct_messages_topic_id = Some(value);
        self
    }

    /// 设置临时消息的接收者及回调参数。
    /// 官方文档：<https://core.telegram.org/bots/api#senddocument>。
    pub fn ephemeral_message_parameters(
        mut self,
        value: impl Into<EphemeralMessageParameters>,
    ) -> Self {
        self.ephemeral_message_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置待上传的缩略图。
    /// 官方文档：<https://core.telegram.org/bots/api#senddocument>。
    pub fn thumbnail(mut self, value: impl Into<InputFile>) -> Self {
        self.thumbnail = Some(value.into());
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#senddocument>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#senddocument>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#senddocument>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置禁用内容类型检测。
    /// 官方文档：<https://core.telegram.org/bots/api#senddocument>。
    pub fn disable_content_type_detection(mut self, value: bool) -> Self {
        self.disable_content_type_detection = Some(value);
        self
    }

    /// 设置是否静默发送。
    /// 官方文档：<https://core.telegram.org/bots/api#senddocument>。
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// 设置是否保护消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#senddocument>。
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// 设置是否允许付费广播，启用后可能扣除 Stars。
    /// 官方文档：<https://core.telegram.org/bots/api#senddocument>。
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// 设置消息效果标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#senddocument>。
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// 设置建议帖子参数。
    /// 官方文档：<https://core.telegram.org/bots/api#senddocument>。
    pub fn suggested_post_parameters(mut self, value: impl Into<SuggestedPostParameters>) -> Self {
        self.suggested_post_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置被回复消息及引用参数。
    /// 官方文档：<https://core.telegram.org/bots/api#senddocument>。
    pub fn reply_parameters(mut self, value: impl Into<ReplyParameters>) -> Self {
        self.reply_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#senddocument>。
    pub fn reply_markup(mut self, value: impl Into<ReplyMarkup>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for SendDocument {
    fn validate(&self) -> Result<()> {
        validate_file(&self.document)?;
        validate_caption(
            self.caption.as_deref(),
            self.parse_mode.is_some() || self.caption_entities.is_some(),
        )?;
        Ok(())
    }

    type Response = Message;
    const METHOD: Method = Method::SendDocument;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.document.collect("/document", &mut attachments);
        self.thumbnail.collect("/thumbnail", &mut attachments);
        attachments
    }
}

/// 发送实时图片请求。
/// 官方文档：<https://core.telegram.org/bots/api#sendlivephoto>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SendLivePhoto {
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
    /// 实时图片。
    live_photo: InputFile,
    /// 图片。
    photo: InputFile,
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
    /// 有剧透。
    has_spoiler: Option<bool>,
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

impl std::fmt::Debug for SendLivePhoto {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SendLivePhoto")
            .finish_non_exhaustive()
    }
}

impl SendLivePhoto {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlivephoto>。
    pub fn new(
        chat_id: impl Into<ChatId>,
        live_photo: impl Into<InputFile>,
        photo: impl Into<InputFile>,
    ) -> Self {
        Self::for_target(Some(chat_id.into()), live_photo, photo)
    }

    /// 使用回调参数发送临时消息，无需指定聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlivephoto>。
    pub fn ephemeral(
        parameters: EphemeralMessageParameters,
        live_photo: impl Into<InputFile>,
        photo: impl Into<InputFile>,
    ) -> Self {
        Self::for_target(None, live_photo, photo).ephemeral_message_parameters(parameters)
    }
    fn for_target(
        chat_id: Option<ChatId>,
        live_photo: impl Into<InputFile>,
        photo: impl Into<InputFile>,
    ) -> Self {
        Self {
            business_connection_id: None,
            chat_id,
            message_thread_id: None,
            direct_messages_topic_id: None,
            ephemeral_message_parameters: None,
            live_photo: live_photo.into(),
            photo: photo.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            has_spoiler: None,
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
    /// 官方文档：<https://core.telegram.org/bots/api#sendlivephoto>。
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// 设置聊天标识符或公开用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlivephoto>。
    pub fn chat_id(mut self, value: impl Into<ChatId>) -> Self {
        self.chat_id = Some(value.into());
        self
    }

    /// 设置消息所属的话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlivephoto>。
    pub fn message_thread_id(mut self, value: i64) -> Self {
        self.message_thread_id = Some(value);
        self
    }

    /// 设置频道私信话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlivephoto>。
    pub fn direct_messages_topic_id(mut self, value: i64) -> Self {
        self.direct_messages_topic_id = Some(value);
        self
    }

    /// 设置临时消息的接收者及回调参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlivephoto>。
    pub fn ephemeral_message_parameters(
        mut self,
        value: impl Into<EphemeralMessageParameters>,
    ) -> Self {
        self.ephemeral_message_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlivephoto>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlivephoto>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlivephoto>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置展示媒体说明上方媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlivephoto>。
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// 设置有剧透。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlivephoto>。
    pub fn has_spoiler(mut self, value: bool) -> Self {
        self.has_spoiler = Some(value);
        self
    }

    /// 设置是否静默发送。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlivephoto>。
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// 设置是否保护消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlivephoto>。
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// 设置是否允许付费广播，启用后可能扣除 Stars。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlivephoto>。
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// 设置消息效果标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlivephoto>。
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// 设置建议帖子参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlivephoto>。
    pub fn suggested_post_parameters(mut self, value: impl Into<SuggestedPostParameters>) -> Self {
        self.suggested_post_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置被回复消息及引用参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlivephoto>。
    pub fn reply_parameters(mut self, value: impl Into<ReplyParameters>) -> Self {
        self.reply_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlivephoto>。
    pub fn reply_markup(mut self, value: impl Into<ReplyMarkup>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for SendLivePhoto {
    type Response = Message;
    const METHOD: Method = Method::SendLivePhoto;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.live_photo.collect("/live_photo", &mut attachments);
        self.photo.collect("/photo", &mut attachments);
        attachments
    }
}

/// 发送位置请求。
/// 官方文档：<https://core.telegram.org/bots/api#sendlocation>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SendLocation {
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
    /// 纬度。
    latitude: f64,
    /// 经度。
    longitude: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 水平精度。
    horizontal_accuracy: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 实时周期。
    live_period: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 标题。
    heading: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 接近提醒半径。
    proximity_alert_radius: Option<i64>,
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

impl std::fmt::Debug for SendLocation {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SendLocation")
            .finish_non_exhaustive()
    }
}

impl SendLocation {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlocation>。
    pub fn new(chat_id: impl Into<ChatId>, latitude: f64, longitude: f64) -> Self {
        Self::for_target(Some(chat_id.into()), latitude, longitude)
    }

    /// 使用回调参数发送临时消息，无需指定聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlocation>。
    pub fn ephemeral(
        parameters: EphemeralMessageParameters,
        latitude: f64,
        longitude: f64,
    ) -> Self {
        Self::for_target(None, latitude, longitude).ephemeral_message_parameters(parameters)
    }
    fn for_target(chat_id: Option<ChatId>, latitude: f64, longitude: f64) -> Self {
        Self {
            business_connection_id: None,
            chat_id,
            message_thread_id: None,
            direct_messages_topic_id: None,
            ephemeral_message_parameters: None,
            latitude,
            longitude,
            horizontal_accuracy: None,
            live_period: None,
            heading: None,
            proximity_alert_radius: None,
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
    /// 官方文档：<https://core.telegram.org/bots/api#sendlocation>。
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// 设置聊天标识符或公开用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlocation>。
    pub fn chat_id(mut self, value: impl Into<ChatId>) -> Self {
        self.chat_id = Some(value.into());
        self
    }

    /// 设置消息所属的话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlocation>。
    pub fn message_thread_id(mut self, value: i64) -> Self {
        self.message_thread_id = Some(value);
        self
    }

    /// 设置频道私信话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlocation>。
    pub fn direct_messages_topic_id(mut self, value: i64) -> Self {
        self.direct_messages_topic_id = Some(value);
        self
    }

    /// 设置临时消息的接收者及回调参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlocation>。
    pub fn ephemeral_message_parameters(
        mut self,
        value: impl Into<EphemeralMessageParameters>,
    ) -> Self {
        self.ephemeral_message_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置水平精度。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlocation>。
    pub fn horizontal_accuracy(mut self, value: f64) -> Self {
        self.horizontal_accuracy = Some(value);
        self
    }

    /// 设置实时周期。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlocation>。
    pub fn live_period(mut self, value: i64) -> Self {
        self.live_period = Some(value);
        self
    }

    /// 设置标题。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlocation>。
    pub fn heading(mut self, value: i64) -> Self {
        self.heading = Some(value);
        self
    }

    /// 设置接近提醒半径。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlocation>。
    pub fn proximity_alert_radius(mut self, value: i64) -> Self {
        self.proximity_alert_radius = Some(value);
        self
    }

    /// 设置是否静默发送。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlocation>。
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// 设置是否保护消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlocation>。
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// 设置是否允许付费广播，启用后可能扣除 Stars。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlocation>。
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// 设置消息效果标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlocation>。
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// 设置建议帖子参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlocation>。
    pub fn suggested_post_parameters(mut self, value: impl Into<SuggestedPostParameters>) -> Self {
        self.suggested_post_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置被回复消息及引用参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlocation>。
    pub fn reply_parameters(mut self, value: impl Into<ReplyParameters>) -> Self {
        self.reply_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#sendlocation>。
    pub fn reply_markup(mut self, value: impl Into<ReplyMarkup>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for SendLocation {
    type Response = Message;
    const METHOD: Method = Method::SendLocation;
}

/// 发送媒体群组请求。
/// 官方文档：<https://core.telegram.org/bots/api#sendmediagroup>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SendMediaGroup {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 商业账户连接标识符。
    business_connection_id: Option<String>,
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 消息所属的话题标识符。
    message_thread_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 频道私信话题标识符。
    direct_messages_topic_id: Option<i64>,
    /// 媒体内容或待上传文件。
    media: Vec<AlbumMedia>,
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
}

impl std::fmt::Debug for SendMediaGroup {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SendMediaGroup")
            .finish_non_exhaustive()
    }
}

impl SendMediaGroup {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#sendmediagroup>。
    pub fn new(chat_id: impl Into<ChatId>, media: impl Into<Vec<AlbumMedia>>) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_thread_id: None,
            direct_messages_topic_id: None,
            media: media.into(),
            disable_notification: None,
            protect_content: None,
            allow_paid_broadcast: None,
            message_effect_id: None,
            reply_parameters: None,
        }
    }

    /// 设置商业账户连接标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendmediagroup>。
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// 设置消息所属的话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendmediagroup>。
    pub fn message_thread_id(mut self, value: i64) -> Self {
        self.message_thread_id = Some(value);
        self
    }

    /// 设置频道私信话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendmediagroup>。
    pub fn direct_messages_topic_id(mut self, value: i64) -> Self {
        self.direct_messages_topic_id = Some(value);
        self
    }

    /// 设置是否静默发送。
    /// 官方文档：<https://core.telegram.org/bots/api#sendmediagroup>。
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// 设置是否保护消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#sendmediagroup>。
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// 设置是否允许付费广播，启用后可能扣除 Stars。
    /// 官方文档：<https://core.telegram.org/bots/api#sendmediagroup>。
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// 设置消息效果标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendmediagroup>。
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// 设置被回复消息及引用参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendmediagroup>。
    pub fn reply_parameters(mut self, value: impl Into<ReplyParameters>) -> Self {
        self.reply_parameters = Some(Box::new(value.into()));
        self
    }
}

impl Request for SendMediaGroup {
    fn validate(&self) -> Result<()> {
        if !(2..=10).contains(&self.media.len()) {
            return Err(Error::InvalidParameter {
                message: "媒体组必须包含 2–10 项，请调整媒体数量",
            });
        }
        let has_audio = self
            .media
            .iter()
            .any(|media| matches!(media, AlbumMedia::InputMediaAudio(_)));
        let has_document = self
            .media
            .iter()
            .any(|media| matches!(media, AlbumMedia::InputMediaDocument(_)));
        for media in &self.media {
            if (has_audio && !matches!(media, AlbumMedia::InputMediaAudio(_)))
                || (has_document && !matches!(media, AlbumMedia::InputMediaDocument(_)))
            {
                return Err(Error::InvalidParameter {
                    message: "音频或文档媒体组只能包含相同类型的媒体，请分别发送",
                });
            }
            let file = match media {
                AlbumMedia::InputMediaAudio(media) => &media.media,
                AlbumMedia::InputMediaDocument(media) => &media.media,
                AlbumMedia::InputMediaLivePhoto(media) => &media.media,
                AlbumMedia::InputMediaPhoto(media) => &media.media,
                AlbumMedia::InputMediaVideo(media) => &media.media,
            };
            validate_file(file)?;
        }
        Ok(())
    }

    type Response = Vec<Message>;
    const METHOD: Method = Method::SendMediaGroup;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.media.collect("/media", &mut attachments);
        attachments
    }
}

/// 发送已支付媒体请求。
/// 官方文档：<https://core.telegram.org/bots/api#sendpaidmedia>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SendPaidMedia {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 商业账户连接标识符。
    business_connection_id: Option<String>,
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 消息所属的话题标识符。
    message_thread_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 频道私信话题标识符。
    direct_messages_topic_id: Option<i64>,
    /// Stars数量。
    star_count: i64,
    /// 媒体内容或待上传文件。
    media: Vec<InputPaidMedia>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 由业务定义的原始载荷。
    payload: Option<String>,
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
    /// 建议帖子参数。
    suggested_post_parameters: Option<Box<SuggestedPostParameters>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 被回复消息及引用参数。
    reply_parameters: Option<Box<ReplyParameters>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    reply_markup: Option<Box<ReplyMarkup>>,
}

impl std::fmt::Debug for SendPaidMedia {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SendPaidMedia")
            .finish_non_exhaustive()
    }
}

impl SendPaidMedia {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpaidmedia>。
    pub fn new(
        chat_id: impl Into<ChatId>,
        star_count: i64,
        media: impl Into<Vec<InputPaidMedia>>,
    ) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_thread_id: None,
            direct_messages_topic_id: None,
            star_count,
            media: media.into(),
            payload: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            disable_notification: None,
            protect_content: None,
            allow_paid_broadcast: None,
            suggested_post_parameters: None,
            reply_parameters: None,
            reply_markup: None,
        }
    }

    /// 设置商业账户连接标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpaidmedia>。
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// 设置消息所属的话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpaidmedia>。
    pub fn message_thread_id(mut self, value: i64) -> Self {
        self.message_thread_id = Some(value);
        self
    }

    /// 设置频道私信话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpaidmedia>。
    pub fn direct_messages_topic_id(mut self, value: i64) -> Self {
        self.direct_messages_topic_id = Some(value);
        self
    }

    /// 设置由业务定义的原始载荷。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpaidmedia>。
    pub fn payload(mut self, value: impl Into<String>) -> Self {
        self.payload = Some(value.into());
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpaidmedia>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpaidmedia>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpaidmedia>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置展示媒体说明上方媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpaidmedia>。
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// 设置是否静默发送。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpaidmedia>。
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// 设置是否保护消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpaidmedia>。
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// 设置是否允许付费广播，启用后可能扣除 Stars。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpaidmedia>。
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// 设置建议帖子参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpaidmedia>。
    pub fn suggested_post_parameters(mut self, value: impl Into<SuggestedPostParameters>) -> Self {
        self.suggested_post_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置被回复消息及引用参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpaidmedia>。
    pub fn reply_parameters(mut self, value: impl Into<ReplyParameters>) -> Self {
        self.reply_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpaidmedia>。
    pub fn reply_markup(mut self, value: impl Into<ReplyMarkup>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for SendPaidMedia {
    type Response = Message;
    const METHOD: Method = Method::SendPaidMedia;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.media.collect("/media", &mut attachments);
        attachments
    }
}

/// 发送图片请求。
/// 官方文档：<https://core.telegram.org/bots/api#sendphoto>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SendPhoto {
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
    /// 图片。
    photo: InputFile,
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
    /// 有剧透。
    has_spoiler: Option<bool>,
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

impl std::fmt::Debug for SendPhoto {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("SendPhoto").finish_non_exhaustive()
    }
}

impl SendPhoto {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#sendphoto>。
    pub fn new(chat_id: impl Into<ChatId>, photo: impl Into<InputFile>) -> Self {
        Self::for_target(Some(chat_id.into()), photo)
    }

    /// 使用回调参数发送临时消息，无需指定聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#sendphoto>。
    pub fn ephemeral(parameters: EphemeralMessageParameters, photo: impl Into<InputFile>) -> Self {
        Self::for_target(None, photo).ephemeral_message_parameters(parameters)
    }
    fn for_target(chat_id: Option<ChatId>, photo: impl Into<InputFile>) -> Self {
        Self {
            business_connection_id: None,
            chat_id,
            message_thread_id: None,
            direct_messages_topic_id: None,
            ephemeral_message_parameters: None,
            photo: photo.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            has_spoiler: None,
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
    /// 官方文档：<https://core.telegram.org/bots/api#sendphoto>。
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// 设置聊天标识符或公开用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#sendphoto>。
    pub fn chat_id(mut self, value: impl Into<ChatId>) -> Self {
        self.chat_id = Some(value.into());
        self
    }

    /// 设置消息所属的话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendphoto>。
    pub fn message_thread_id(mut self, value: i64) -> Self {
        self.message_thread_id = Some(value);
        self
    }

    /// 设置频道私信话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendphoto>。
    pub fn direct_messages_topic_id(mut self, value: i64) -> Self {
        self.direct_messages_topic_id = Some(value);
        self
    }

    /// 设置临时消息的接收者及回调参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendphoto>。
    pub fn ephemeral_message_parameters(
        mut self,
        value: impl Into<EphemeralMessageParameters>,
    ) -> Self {
        self.ephemeral_message_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#sendphoto>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#sendphoto>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#sendphoto>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置展示媒体说明上方媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#sendphoto>。
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// 设置有剧透。
    /// 官方文档：<https://core.telegram.org/bots/api#sendphoto>。
    pub fn has_spoiler(mut self, value: bool) -> Self {
        self.has_spoiler = Some(value);
        self
    }

    /// 设置是否静默发送。
    /// 官方文档：<https://core.telegram.org/bots/api#sendphoto>。
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// 设置是否保护消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#sendphoto>。
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// 设置是否允许付费广播，启用后可能扣除 Stars。
    /// 官方文档：<https://core.telegram.org/bots/api#sendphoto>。
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// 设置消息效果标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendphoto>。
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// 设置建议帖子参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendphoto>。
    pub fn suggested_post_parameters(mut self, value: impl Into<SuggestedPostParameters>) -> Self {
        self.suggested_post_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置被回复消息及引用参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendphoto>。
    pub fn reply_parameters(mut self, value: impl Into<ReplyParameters>) -> Self {
        self.reply_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#sendphoto>。
    pub fn reply_markup(mut self, value: impl Into<ReplyMarkup>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for SendPhoto {
    fn validate(&self) -> Result<()> {
        validate_file(&self.photo)?;
        validate_caption(
            self.caption.as_deref(),
            self.parse_mode.is_some() || self.caption_entities.is_some(),
        )?;
        Ok(())
    }

    type Response = Message;
    const METHOD: Method = Method::SendPhoto;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.photo.collect("/photo", &mut attachments);
        attachments
    }
}

/// 发送投票请求。
/// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SendPoll {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 商业账户连接标识符。
    business_connection_id: Option<String>,
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 消息所属的话题标识符。
    message_thread_id: Option<i64>,
    /// 问题。
    question: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 问题解析模式。
    question_parse_mode: Option<ParseMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 问题entities。
    question_entities: Option<Vec<MessageEntity>>,
    /// 选项。
    options: Vec<InputPollOption>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 是否匿名。
    is_anonymous: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 对象类型。
    r#type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 允许多个答案。
    allows_multiple_answers: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 允许重新投票。
    allows_revoting: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 打乱选项。
    shuffle_options: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 允许添加选项。
    allow_adding_options: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 隐藏结果截止关闭。
    hide_results_until_closes: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 成员仅。
    members_only: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 国家代码列表。
    country_codes: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 正确选项标识符列表。
    correct_option_ids: Option<Vec<i64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 解释。
    explanation: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 解释解析模式。
    explanation_parse_mode: Option<ParseMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 解释entities。
    explanation_entities: Option<Vec<MessageEntity>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 解释媒体。
    explanation_media: Option<Box<InputPollMedia>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 开放周期。
    open_period: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 关闭日期。
    close_date: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 是否已关闭。
    is_closed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 说明。
    description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 描述解析模式。
    description_parse_mode: Option<ParseMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 描述entities。
    description_entities: Option<Vec<MessageEntity>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 媒体内容或待上传文件。
    media: Option<Box<InputPollMedia>>,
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

impl std::fmt::Debug for SendPoll {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("SendPoll").finish_non_exhaustive()
    }
}

impl SendPoll {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn new(
        chat_id: impl Into<ChatId>,
        question: impl Into<String>,
        options: impl Into<Vec<InputPollOption>>,
    ) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_thread_id: None,
            question: question.into(),
            question_parse_mode: None,
            question_entities: None,
            options: options.into(),
            is_anonymous: None,
            r#type: None,
            allows_multiple_answers: None,
            allows_revoting: None,
            shuffle_options: None,
            allow_adding_options: None,
            hide_results_until_closes: None,
            members_only: None,
            country_codes: None,
            correct_option_ids: None,
            explanation: None,
            explanation_parse_mode: None,
            explanation_entities: None,
            explanation_media: None,
            open_period: None,
            close_date: None,
            is_closed: None,
            description: None,
            description_parse_mode: None,
            description_entities: None,
            media: None,
            disable_notification: None,
            protect_content: None,
            allow_paid_broadcast: None,
            message_effect_id: None,
            reply_parameters: None,
            reply_markup: None,
        }
    }

    /// 设置商业账户连接标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// 设置消息所属的话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn message_thread_id(mut self, value: i64) -> Self {
        self.message_thread_id = Some(value);
        self
    }

    /// 设置问题解析模式。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn question_parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.question_parse_mode = Some(value.into());
        self
    }

    /// 设置问题entities。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn question_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.question_entities = Some(value.into());
        self
    }

    /// 设置是否匿名。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn is_anonymous(mut self, value: bool) -> Self {
        self.is_anonymous = Some(value);
        self
    }

    /// 设置对象类型。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }

    /// 设置允许多个答案。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn allows_multiple_answers(mut self, value: bool) -> Self {
        self.allows_multiple_answers = Some(value);
        self
    }

    /// 设置允许重新投票。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn allows_revoting(mut self, value: bool) -> Self {
        self.allows_revoting = Some(value);
        self
    }

    /// 设置打乱选项。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn shuffle_options(mut self, value: bool) -> Self {
        self.shuffle_options = Some(value);
        self
    }

    /// 设置允许添加选项。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn allow_adding_options(mut self, value: bool) -> Self {
        self.allow_adding_options = Some(value);
        self
    }

    /// 设置隐藏结果截止关闭。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn hide_results_until_closes(mut self, value: bool) -> Self {
        self.hide_results_until_closes = Some(value);
        self
    }

    /// 设置成员仅。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn members_only(mut self, value: bool) -> Self {
        self.members_only = Some(value);
        self
    }

    /// 设置国家代码列表。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn country_codes(mut self, value: impl Into<Vec<String>>) -> Self {
        self.country_codes = Some(value.into());
        self
    }

    /// 设置正确选项标识符列表。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn correct_option_ids(mut self, value: impl Into<Vec<i64>>) -> Self {
        self.correct_option_ids = Some(value.into());
        self
    }

    /// 设置解释。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn explanation(mut self, value: impl Into<String>) -> Self {
        self.explanation = Some(value.into());
        self
    }

    /// 设置解释解析模式。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn explanation_parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.explanation_parse_mode = Some(value.into());
        self
    }

    /// 设置解释entities。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn explanation_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.explanation_entities = Some(value.into());
        self
    }

    /// 设置解释媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn explanation_media(mut self, value: impl Into<InputPollMedia>) -> Self {
        self.explanation_media = Some(Box::new(value.into()));
        self
    }

    /// 设置开放周期。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn open_period(mut self, value: i64) -> Self {
        self.open_period = Some(value);
        self
    }

    /// 设置关闭日期。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn close_date(mut self, value: i64) -> Self {
        self.close_date = Some(value);
        self
    }

    /// 设置是否已关闭。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn is_closed(mut self, value: bool) -> Self {
        self.is_closed = Some(value);
        self
    }

    /// 设置说明。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// 设置描述解析模式。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn description_parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.description_parse_mode = Some(value.into());
        self
    }

    /// 设置描述entities。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn description_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.description_entities = Some(value.into());
        self
    }

    /// 设置媒体内容或待上传文件。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn media(mut self, value: impl Into<InputPollMedia>) -> Self {
        self.media = Some(Box::new(value.into()));
        self
    }

    /// 设置是否静默发送。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// 设置是否保护消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// 设置是否允许付费广播，启用后可能扣除 Stars。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// 设置消息效果标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// 设置被回复消息及引用参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn reply_parameters(mut self, value: impl Into<ReplyParameters>) -> Self {
        self.reply_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#sendpoll>。
    pub fn reply_markup(mut self, value: impl Into<ReplyMarkup>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for SendPoll {
    type Response = Message;
    const METHOD: Method = Method::SendPoll;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.options.collect("/options", &mut attachments);
        self.explanation_media
            .collect("/explanation_media", &mut attachments);
        self.media.collect("/media", &mut attachments);
        attachments
    }
}

/// 发送场所请求。
/// 官方文档：<https://core.telegram.org/bots/api#sendvenue>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SendVenue {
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
    /// 纬度。
    latitude: f64,
    /// 经度。
    longitude: f64,
    /// 标题。
    title: String,
    /// 地址。
    address: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// Foursquare标识符。
    foursquare_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// Foursquare类型。
    foursquare_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// Google地点标识符。
    google_place_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// Google地点类型。
    google_place_type: Option<String>,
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

impl std::fmt::Debug for SendVenue {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("SendVenue").finish_non_exhaustive()
    }
}

impl SendVenue {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvenue>。
    pub fn new(
        chat_id: impl Into<ChatId>,
        latitude: f64,
        longitude: f64,
        title: impl Into<String>,
        address: impl Into<String>,
    ) -> Self {
        Self::for_target(Some(chat_id.into()), latitude, longitude, title, address)
    }

    /// 使用回调参数发送临时消息，无需指定聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvenue>。
    pub fn ephemeral(
        parameters: EphemeralMessageParameters,
        latitude: f64,
        longitude: f64,
        title: impl Into<String>,
        address: impl Into<String>,
    ) -> Self {
        Self::for_target(None, latitude, longitude, title, address)
            .ephemeral_message_parameters(parameters)
    }
    fn for_target(
        chat_id: Option<ChatId>,
        latitude: f64,
        longitude: f64,
        title: impl Into<String>,
        address: impl Into<String>,
    ) -> Self {
        Self {
            business_connection_id: None,
            chat_id,
            message_thread_id: None,
            direct_messages_topic_id: None,
            ephemeral_message_parameters: None,
            latitude,
            longitude,
            title: title.into(),
            address: address.into(),
            foursquare_id: None,
            foursquare_type: None,
            google_place_id: None,
            google_place_type: None,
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
    /// 官方文档：<https://core.telegram.org/bots/api#sendvenue>。
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// 设置聊天标识符或公开用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvenue>。
    pub fn chat_id(mut self, value: impl Into<ChatId>) -> Self {
        self.chat_id = Some(value.into());
        self
    }

    /// 设置消息所属的话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvenue>。
    pub fn message_thread_id(mut self, value: i64) -> Self {
        self.message_thread_id = Some(value);
        self
    }

    /// 设置频道私信话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvenue>。
    pub fn direct_messages_topic_id(mut self, value: i64) -> Self {
        self.direct_messages_topic_id = Some(value);
        self
    }

    /// 设置临时消息的接收者及回调参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvenue>。
    pub fn ephemeral_message_parameters(
        mut self,
        value: impl Into<EphemeralMessageParameters>,
    ) -> Self {
        self.ephemeral_message_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置Foursquare标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvenue>。
    pub fn foursquare_id(mut self, value: impl Into<String>) -> Self {
        self.foursquare_id = Some(value.into());
        self
    }

    /// 设置Foursquare类型。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvenue>。
    pub fn foursquare_type(mut self, value: impl Into<String>) -> Self {
        self.foursquare_type = Some(value.into());
        self
    }

    /// 设置Google地点标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvenue>。
    pub fn google_place_id(mut self, value: impl Into<String>) -> Self {
        self.google_place_id = Some(value.into());
        self
    }

    /// 设置Google地点类型。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvenue>。
    pub fn google_place_type(mut self, value: impl Into<String>) -> Self {
        self.google_place_type = Some(value.into());
        self
    }

    /// 设置是否静默发送。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvenue>。
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// 设置是否保护消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvenue>。
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// 设置是否允许付费广播，启用后可能扣除 Stars。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvenue>。
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// 设置消息效果标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvenue>。
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// 设置建议帖子参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvenue>。
    pub fn suggested_post_parameters(mut self, value: impl Into<SuggestedPostParameters>) -> Self {
        self.suggested_post_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置被回复消息及引用参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvenue>。
    pub fn reply_parameters(mut self, value: impl Into<ReplyParameters>) -> Self {
        self.reply_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvenue>。
    pub fn reply_markup(mut self, value: impl Into<ReplyMarkup>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for SendVenue {
    type Response = Message;
    const METHOD: Method = Method::SendVenue;
}

/// 发送视频请求。
/// 官方文档：<https://core.telegram.org/bots/api#sendvideo>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SendVideo {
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
    /// 视频。
    video: InputFile,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 时长（秒）。
    duration: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 宽度（像素）。
    width: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 高度（像素）。
    height: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 待上传的缩略图。
    thumbnail: Option<InputFile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 封面。
    cover: Option<InputFile>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 开始时间戳。
    start_timestamp: Option<i64>,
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
    /// 有剧透。
    has_spoiler: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 支持流式播放。
    supports_streaming: Option<bool>,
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

impl std::fmt::Debug for SendVideo {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("SendVideo").finish_non_exhaustive()
    }
}

impl SendVideo {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideo>。
    pub fn new(chat_id: impl Into<ChatId>, video: impl Into<InputFile>) -> Self {
        Self::for_target(Some(chat_id.into()), video)
    }

    /// 使用回调参数发送临时消息，无需指定聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideo>。
    pub fn ephemeral(parameters: EphemeralMessageParameters, video: impl Into<InputFile>) -> Self {
        Self::for_target(None, video).ephemeral_message_parameters(parameters)
    }
    fn for_target(chat_id: Option<ChatId>, video: impl Into<InputFile>) -> Self {
        Self {
            business_connection_id: None,
            chat_id,
            message_thread_id: None,
            direct_messages_topic_id: None,
            ephemeral_message_parameters: None,
            video: video.into(),
            duration: None,
            width: None,
            height: None,
            thumbnail: None,
            cover: None,
            start_timestamp: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            has_spoiler: None,
            supports_streaming: None,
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
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideo>。
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// 设置聊天标识符或公开用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideo>。
    pub fn chat_id(mut self, value: impl Into<ChatId>) -> Self {
        self.chat_id = Some(value.into());
        self
    }

    /// 设置消息所属的话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideo>。
    pub fn message_thread_id(mut self, value: i64) -> Self {
        self.message_thread_id = Some(value);
        self
    }

    /// 设置频道私信话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideo>。
    pub fn direct_messages_topic_id(mut self, value: i64) -> Self {
        self.direct_messages_topic_id = Some(value);
        self
    }

    /// 设置临时消息的接收者及回调参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideo>。
    pub fn ephemeral_message_parameters(
        mut self,
        value: impl Into<EphemeralMessageParameters>,
    ) -> Self {
        self.ephemeral_message_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置时长（秒）。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideo>。
    pub fn duration(mut self, value: i64) -> Self {
        self.duration = Some(value);
        self
    }

    /// 设置宽度（像素）。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideo>。
    pub fn width(mut self, value: i64) -> Self {
        self.width = Some(value);
        self
    }

    /// 设置高度（像素）。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideo>。
    pub fn height(mut self, value: i64) -> Self {
        self.height = Some(value);
        self
    }

    /// 设置待上传的缩略图。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideo>。
    pub fn thumbnail(mut self, value: impl Into<InputFile>) -> Self {
        self.thumbnail = Some(value.into());
        self
    }

    /// 设置封面。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideo>。
    pub fn cover(mut self, value: impl Into<InputFile>) -> Self {
        self.cover = Some(value.into());
        self
    }

    /// 设置开始时间戳。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideo>。
    pub fn start_timestamp(mut self, value: i64) -> Self {
        self.start_timestamp = Some(value);
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideo>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideo>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideo>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置展示媒体说明上方媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideo>。
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// 设置有剧透。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideo>。
    pub fn has_spoiler(mut self, value: bool) -> Self {
        self.has_spoiler = Some(value);
        self
    }

    /// 设置支持流式播放。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideo>。
    pub fn supports_streaming(mut self, value: bool) -> Self {
        self.supports_streaming = Some(value);
        self
    }

    /// 设置是否静默发送。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideo>。
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// 设置是否保护消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideo>。
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// 设置是否允许付费广播，启用后可能扣除 Stars。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideo>。
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// 设置消息效果标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideo>。
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// 设置建议帖子参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideo>。
    pub fn suggested_post_parameters(mut self, value: impl Into<SuggestedPostParameters>) -> Self {
        self.suggested_post_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置被回复消息及引用参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideo>。
    pub fn reply_parameters(mut self, value: impl Into<ReplyParameters>) -> Self {
        self.reply_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideo>。
    pub fn reply_markup(mut self, value: impl Into<ReplyMarkup>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for SendVideo {
    fn validate(&self) -> Result<()> {
        validate_file(&self.video)?;
        validate_caption(
            self.caption.as_deref(),
            self.parse_mode.is_some() || self.caption_entities.is_some(),
        )?;
        Ok(())
    }

    type Response = Message;
    const METHOD: Method = Method::SendVideo;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.video.collect("/video", &mut attachments);
        self.thumbnail.collect("/thumbnail", &mut attachments);
        self.cover.collect("/cover", &mut attachments);
        attachments
    }
}

/// 发送视频短消息请求。
/// 官方文档：<https://core.telegram.org/bots/api#sendvideonote>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SendVideoNote {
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
    /// 视频短消息。
    video_note: InputFile,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 时长（秒）。
    duration: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 长度。
    length: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 待上传的缩略图。
    thumbnail: Option<InputFile>,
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

impl std::fmt::Debug for SendVideoNote {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SendVideoNote")
            .finish_non_exhaustive()
    }
}

impl SendVideoNote {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideonote>。
    pub fn new(chat_id: impl Into<ChatId>, video_note: impl Into<InputFile>) -> Self {
        Self::for_target(Some(chat_id.into()), video_note)
    }

    /// 使用回调参数发送临时消息，无需指定聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideonote>。
    pub fn ephemeral(
        parameters: EphemeralMessageParameters,
        video_note: impl Into<InputFile>,
    ) -> Self {
        Self::for_target(None, video_note).ephemeral_message_parameters(parameters)
    }
    fn for_target(chat_id: Option<ChatId>, video_note: impl Into<InputFile>) -> Self {
        Self {
            business_connection_id: None,
            chat_id,
            message_thread_id: None,
            direct_messages_topic_id: None,
            ephemeral_message_parameters: None,
            video_note: video_note.into(),
            duration: None,
            length: None,
            thumbnail: None,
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
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideonote>。
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// 设置聊天标识符或公开用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideonote>。
    pub fn chat_id(mut self, value: impl Into<ChatId>) -> Self {
        self.chat_id = Some(value.into());
        self
    }

    /// 设置消息所属的话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideonote>。
    pub fn message_thread_id(mut self, value: i64) -> Self {
        self.message_thread_id = Some(value);
        self
    }

    /// 设置频道私信话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideonote>。
    pub fn direct_messages_topic_id(mut self, value: i64) -> Self {
        self.direct_messages_topic_id = Some(value);
        self
    }

    /// 设置临时消息的接收者及回调参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideonote>。
    pub fn ephemeral_message_parameters(
        mut self,
        value: impl Into<EphemeralMessageParameters>,
    ) -> Self {
        self.ephemeral_message_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置时长（秒）。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideonote>。
    pub fn duration(mut self, value: i64) -> Self {
        self.duration = Some(value);
        self
    }

    /// 设置长度。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideonote>。
    pub fn length(mut self, value: i64) -> Self {
        self.length = Some(value);
        self
    }

    /// 设置待上传的缩略图。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideonote>。
    pub fn thumbnail(mut self, value: impl Into<InputFile>) -> Self {
        self.thumbnail = Some(value.into());
        self
    }

    /// 设置是否静默发送。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideonote>。
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// 设置是否保护消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideonote>。
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// 设置是否允许付费广播，启用后可能扣除 Stars。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideonote>。
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// 设置消息效果标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideonote>。
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// 设置建议帖子参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideonote>。
    pub fn suggested_post_parameters(mut self, value: impl Into<SuggestedPostParameters>) -> Self {
        self.suggested_post_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置被回复消息及引用参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideonote>。
    pub fn reply_parameters(mut self, value: impl Into<ReplyParameters>) -> Self {
        self.reply_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvideonote>。
    pub fn reply_markup(mut self, value: impl Into<ReplyMarkup>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for SendVideoNote {
    fn validate(&self) -> Result<()> {
        validate_file(&self.video_note)?;
        Ok(())
    }

    type Response = Message;
    const METHOD: Method = Method::SendVideoNote;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.video_note.collect("/video_note", &mut attachments);
        self.thumbnail.collect("/thumbnail", &mut attachments);
        attachments
    }
}

/// 发送语音请求。
/// 官方文档：<https://core.telegram.org/bots/api#sendvoice>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SendVoice {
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
    /// 语音。
    voice: InputFile,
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
    /// 时长（秒）。
    duration: Option<i64>,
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

impl std::fmt::Debug for SendVoice {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("SendVoice").finish_non_exhaustive()
    }
}

impl SendVoice {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvoice>。
    pub fn new(chat_id: impl Into<ChatId>, voice: impl Into<InputFile>) -> Self {
        Self::for_target(Some(chat_id.into()), voice)
    }

    /// 使用回调参数发送临时消息，无需指定聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvoice>。
    pub fn ephemeral(parameters: EphemeralMessageParameters, voice: impl Into<InputFile>) -> Self {
        Self::for_target(None, voice).ephemeral_message_parameters(parameters)
    }
    fn for_target(chat_id: Option<ChatId>, voice: impl Into<InputFile>) -> Self {
        Self {
            business_connection_id: None,
            chat_id,
            message_thread_id: None,
            direct_messages_topic_id: None,
            ephemeral_message_parameters: None,
            voice: voice.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            duration: None,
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
    /// 官方文档：<https://core.telegram.org/bots/api#sendvoice>。
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// 设置聊天标识符或公开用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvoice>。
    pub fn chat_id(mut self, value: impl Into<ChatId>) -> Self {
        self.chat_id = Some(value.into());
        self
    }

    /// 设置消息所属的话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvoice>。
    pub fn message_thread_id(mut self, value: i64) -> Self {
        self.message_thread_id = Some(value);
        self
    }

    /// 设置频道私信话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvoice>。
    pub fn direct_messages_topic_id(mut self, value: i64) -> Self {
        self.direct_messages_topic_id = Some(value);
        self
    }

    /// 设置临时消息的接收者及回调参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvoice>。
    pub fn ephemeral_message_parameters(
        mut self,
        value: impl Into<EphemeralMessageParameters>,
    ) -> Self {
        self.ephemeral_message_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvoice>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvoice>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvoice>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置时长（秒）。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvoice>。
    pub fn duration(mut self, value: i64) -> Self {
        self.duration = Some(value);
        self
    }

    /// 设置是否静默发送。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvoice>。
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// 设置是否保护消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvoice>。
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// 设置是否允许付费广播，启用后可能扣除 Stars。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvoice>。
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// 设置消息效果标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvoice>。
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// 设置建议帖子参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvoice>。
    pub fn suggested_post_parameters(mut self, value: impl Into<SuggestedPostParameters>) -> Self {
        self.suggested_post_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置被回复消息及引用参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvoice>。
    pub fn reply_parameters(mut self, value: impl Into<ReplyParameters>) -> Self {
        self.reply_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#sendvoice>。
    pub fn reply_markup(mut self, value: impl Into<ReplyMarkup>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for SendVoice {
    fn validate(&self) -> Result<()> {
        validate_file(&self.voice)?;
        validate_caption(
            self.caption.as_deref(),
            self.parse_mode.is_some() || self.caption_entities.is_some(),
        )?;
        Ok(())
    }

    type Response = Message;
    const METHOD: Method = Method::SendVoice;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.voice.collect("/voice", &mut attachments);
        attachments
    }
}

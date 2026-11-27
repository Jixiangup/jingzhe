use crate::files::CollectAttachments;
use crate::{
    Attachment, ChatId, EphemeralMessageParameters, File, InputFile, InputSticker, MaskPosition,
    Message, Method, ReplyMarkup, ReplyParameters, Request, Sticker, StickerSet,
    SuggestedPostParameters,
};
use serde::{Deserialize, Serialize};

/// 向贴纸集添加贴纸。
/// 官方文档：<https://core.telegram.org/bots/api#addstickertoset>。
#[derive(Clone, Serialize, Deserialize)]
pub struct AddStickerToSet {
    /// 用户标识符。
    user_id: i64,
    /// 名称。
    name: String,
    /// 贴纸。
    sticker: Box<InputSticker>,
}

impl std::fmt::Debug for AddStickerToSet {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AddStickerToSet")
            .finish_non_exhaustive()
    }
}

impl AddStickerToSet {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#addstickertoset>。
    pub fn new(user_id: i64, name: impl Into<String>, sticker: impl Into<InputSticker>) -> Self {
        Self {
            user_id,
            name: name.into(),
            sticker: Box::new(sticker.into()),
        }
    }
}

impl Request for AddStickerToSet {
    type Response = bool;
    const METHOD: Method = Method::AddStickerToSet;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.sticker.collect("/sticker", &mut attachments);
        attachments
    }
}

/// 创建新贴纸集请求。
/// 官方文档：<https://core.telegram.org/bots/api#createnewstickerset>。
#[derive(Clone, Serialize, Deserialize)]
pub struct CreateNewStickerSet {
    /// 用户标识符。
    user_id: i64,
    /// 名称。
    name: String,
    /// 标题。
    title: String,
    /// 贴纸。
    stickers: Vec<InputSticker>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 贴纸类型。
    sticker_type: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 需要重绘。
    needs_repainting: Option<bool>,
}

impl std::fmt::Debug for CreateNewStickerSet {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CreateNewStickerSet")
            .finish_non_exhaustive()
    }
}

impl CreateNewStickerSet {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#createnewstickerset>。
    pub fn new(
        user_id: i64,
        name: impl Into<String>,
        title: impl Into<String>,
        stickers: impl Into<Vec<InputSticker>>,
    ) -> Self {
        Self {
            user_id,
            name: name.into(),
            title: title.into(),
            stickers: stickers.into(),
            sticker_type: None,
            needs_repainting: None,
        }
    }

    /// 设置贴纸类型。
    /// 官方文档：<https://core.telegram.org/bots/api#createnewstickerset>。
    pub fn sticker_type(mut self, value: impl Into<String>) -> Self {
        self.sticker_type = Some(value.into());
        self
    }

    /// 设置需要重绘。
    /// 官方文档：<https://core.telegram.org/bots/api#createnewstickerset>。
    pub fn needs_repainting(mut self, value: bool) -> Self {
        self.needs_repainting = Some(value);
        self
    }
}

impl Request for CreateNewStickerSet {
    type Response = bool;
    const METHOD: Method = Method::CreateNewStickerSet;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.stickers.collect("/stickers", &mut attachments);
        attachments
    }
}

/// 删除贴纸来源设置请求。
/// 官方文档：<https://core.telegram.org/bots/api#deletestickerfromset>。
#[derive(Clone, Serialize, Deserialize)]
pub struct DeleteStickerFromSet {
    /// 贴纸。
    sticker: String,
}

impl std::fmt::Debug for DeleteStickerFromSet {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DeleteStickerFromSet")
            .finish_non_exhaustive()
    }
}

impl DeleteStickerFromSet {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#deletestickerfromset>。
    pub fn new(sticker: impl Into<String>) -> Self {
        Self {
            sticker: sticker.into(),
        }
    }
}

impl Request for DeleteStickerFromSet {
    type Response = bool;
    const METHOD: Method = Method::DeleteStickerFromSet;
}

/// 删除贴纸集请求。
/// 官方文档：<https://core.telegram.org/bots/api#deletestickerset>。
#[derive(Clone, Serialize, Deserialize)]
pub struct DeleteStickerSet {
    /// 名称。
    name: String,
}

impl std::fmt::Debug for DeleteStickerSet {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DeleteStickerSet")
            .finish_non_exhaustive()
    }
}

impl DeleteStickerSet {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#deletestickerset>。
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}

impl Request for DeleteStickerSet {
    type Response = bool;
    const METHOD: Method = Method::DeleteStickerSet;
}

/// 获取自定义表情贴纸请求。
/// 官方文档：<https://core.telegram.org/bots/api#getcustomemojistickers>。
#[derive(Clone, Serialize, Deserialize)]
pub struct GetCustomEmojiStickers {
    /// 自定义表情标识符列表。
    custom_emoji_ids: Vec<String>,
}

impl std::fmt::Debug for GetCustomEmojiStickers {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GetCustomEmojiStickers")
            .finish_non_exhaustive()
    }
}

impl GetCustomEmojiStickers {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getcustomemojistickers>。
    pub fn new(custom_emoji_ids: impl Into<Vec<String>>) -> Self {
        Self {
            custom_emoji_ids: custom_emoji_ids.into(),
        }
    }
}

impl Request for GetCustomEmojiStickers {
    type Response = Vec<Sticker>;
    const METHOD: Method = Method::GetCustomEmojiStickers;
}

/// 获取贴纸集请求。
/// 官方文档：<https://core.telegram.org/bots/api#getstickerset>。
#[derive(Clone, Serialize, Deserialize)]
pub struct GetStickerSet {
    /// 名称。
    name: String,
}

impl std::fmt::Debug for GetStickerSet {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GetStickerSet")
            .finish_non_exhaustive()
    }
}

impl GetStickerSet {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getstickerset>。
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}

impl Request for GetStickerSet {
    type Response = StickerSet;
    const METHOD: Method = Method::GetStickerSet;
}

/// 替换贴纸内设置请求。
/// 官方文档：<https://core.telegram.org/bots/api#replacestickerinset>。
#[derive(Clone, Serialize, Deserialize)]
pub struct ReplaceStickerInSet {
    /// 用户标识符。
    user_id: i64,
    /// 名称。
    name: String,
    /// 原有贴纸。
    old_sticker: String,
    /// 贴纸。
    sticker: Box<InputSticker>,
}

impl std::fmt::Debug for ReplaceStickerInSet {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ReplaceStickerInSet")
            .finish_non_exhaustive()
    }
}

impl ReplaceStickerInSet {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#replacestickerinset>。
    pub fn new(
        user_id: i64,
        name: impl Into<String>,
        old_sticker: impl Into<String>,
        sticker: impl Into<InputSticker>,
    ) -> Self {
        Self {
            user_id,
            name: name.into(),
            old_sticker: old_sticker.into(),
            sticker: Box::new(sticker.into()),
        }
    }
}

impl Request for ReplaceStickerInSet {
    type Response = bool;
    const METHOD: Method = Method::ReplaceStickerInSet;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.sticker.collect("/sticker", &mut attachments);
        attachments
    }
}

/// 发送贴纸请求。
/// 官方文档：<https://core.telegram.org/bots/api#sendsticker>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SendSticker {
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
    /// 贴纸。
    sticker: InputFile,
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

impl std::fmt::Debug for SendSticker {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SendSticker")
            .finish_non_exhaustive()
    }
}

impl SendSticker {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#sendsticker>。
    pub fn new(chat_id: impl Into<ChatId>, sticker: impl Into<InputFile>) -> Self {
        Self::for_target(Some(chat_id.into()), sticker)
    }

    /// 使用回调参数发送临时消息，无需指定聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#sendsticker>。
    pub fn ephemeral(
        parameters: EphemeralMessageParameters,
        sticker: impl Into<InputFile>,
    ) -> Self {
        Self::for_target(None, sticker).ephemeral_message_parameters(parameters)
    }
    fn for_target(chat_id: Option<ChatId>, sticker: impl Into<InputFile>) -> Self {
        Self {
            business_connection_id: None,
            chat_id,
            message_thread_id: None,
            direct_messages_topic_id: None,
            ephemeral_message_parameters: None,
            sticker: sticker.into(),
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
    /// 官方文档：<https://core.telegram.org/bots/api#sendsticker>。
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// 设置聊天标识符或公开用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#sendsticker>。
    pub fn chat_id(mut self, value: impl Into<ChatId>) -> Self {
        self.chat_id = Some(value.into());
        self
    }

    /// 设置消息所属的话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendsticker>。
    pub fn message_thread_id(mut self, value: i64) -> Self {
        self.message_thread_id = Some(value);
        self
    }

    /// 设置频道私信话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendsticker>。
    pub fn direct_messages_topic_id(mut self, value: i64) -> Self {
        self.direct_messages_topic_id = Some(value);
        self
    }

    /// 设置临时消息的接收者及回调参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendsticker>。
    pub fn ephemeral_message_parameters(
        mut self,
        value: impl Into<EphemeralMessageParameters>,
    ) -> Self {
        self.ephemeral_message_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置表情。
    /// 官方文档：<https://core.telegram.org/bots/api#sendsticker>。
    pub fn emoji(mut self, value: impl Into<String>) -> Self {
        self.emoji = Some(value.into());
        self
    }

    /// 设置是否静默发送。
    /// 官方文档：<https://core.telegram.org/bots/api#sendsticker>。
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// 设置是否保护消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#sendsticker>。
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// 设置是否允许付费广播，启用后可能扣除 Stars。
    /// 官方文档：<https://core.telegram.org/bots/api#sendsticker>。
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// 设置消息效果标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendsticker>。
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// 设置建议帖子参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendsticker>。
    pub fn suggested_post_parameters(mut self, value: impl Into<SuggestedPostParameters>) -> Self {
        self.suggested_post_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置被回复消息及引用参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendsticker>。
    pub fn reply_parameters(mut self, value: impl Into<ReplyParameters>) -> Self {
        self.reply_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#sendsticker>。
    pub fn reply_markup(mut self, value: impl Into<ReplyMarkup>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for SendSticker {
    type Response = Message;
    const METHOD: Method = Method::SendSticker;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.sticker.collect("/sticker", &mut attachments);
        attachments
    }
}

/// 设置自定义表情贴纸集缩略图请求。
/// 官方文档：<https://core.telegram.org/bots/api#setcustomemojistickersetthumbnail>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SetCustomEmojiStickerSetThumbnail {
    /// 名称。
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 自定义表情标识符。
    custom_emoji_id: Option<String>,
}

impl std::fmt::Debug for SetCustomEmojiStickerSetThumbnail {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetCustomEmojiStickerSetThumbnail")
            .finish_non_exhaustive()
    }
}

impl SetCustomEmojiStickerSetThumbnail {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setcustomemojistickersetthumbnail>。
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            custom_emoji_id: None,
        }
    }

    /// 设置自定义表情标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#setcustomemojistickersetthumbnail>。
    pub fn custom_emoji_id(mut self, value: impl Into<String>) -> Self {
        self.custom_emoji_id = Some(value.into());
        self
    }
}

impl Request for SetCustomEmojiStickerSetThumbnail {
    type Response = bool;
    const METHOD: Method = Method::SetCustomEmojiStickerSetThumbnail;
}

/// 设置贴纸表情列表请求。
/// 官方文档：<https://core.telegram.org/bots/api#setstickeremojilist>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SetStickerEmojiList {
    /// 贴纸。
    sticker: String,
    /// 表情列表。
    emoji_list: Vec<String>,
}

impl std::fmt::Debug for SetStickerEmojiList {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetStickerEmojiList")
            .finish_non_exhaustive()
    }
}

impl SetStickerEmojiList {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setstickeremojilist>。
    pub fn new(sticker: impl Into<String>, emoji_list: impl Into<Vec<String>>) -> Self {
        Self {
            sticker: sticker.into(),
            emoji_list: emoji_list.into(),
        }
    }
}

impl Request for SetStickerEmojiList {
    type Response = bool;
    const METHOD: Method = Method::SetStickerEmojiList;
}

/// 设置贴纸关键词请求。
/// 官方文档：<https://core.telegram.org/bots/api#setstickerkeywords>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SetStickerKeywords {
    /// 贴纸。
    sticker: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 关键词。
    keywords: Option<Vec<String>>,
}

impl std::fmt::Debug for SetStickerKeywords {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetStickerKeywords")
            .finish_non_exhaustive()
    }
}

impl SetStickerKeywords {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setstickerkeywords>。
    pub fn new(sticker: impl Into<String>) -> Self {
        Self {
            sticker: sticker.into(),
            keywords: None,
        }
    }

    /// 设置关键词。
    /// 官方文档：<https://core.telegram.org/bots/api#setstickerkeywords>。
    pub fn keywords(mut self, value: impl Into<Vec<String>>) -> Self {
        self.keywords = Some(value.into());
        self
    }
}

impl Request for SetStickerKeywords {
    type Response = bool;
    const METHOD: Method = Method::SetStickerKeywords;
}

/// 设置贴纸蒙版位置请求。
/// 官方文档：<https://core.telegram.org/bots/api#setstickermaskposition>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SetStickerMaskPosition {
    /// 贴纸。
    sticker: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 蒙版位置。
    mask_position: Option<Box<MaskPosition>>,
}

impl std::fmt::Debug for SetStickerMaskPosition {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetStickerMaskPosition")
            .finish_non_exhaustive()
    }
}

impl SetStickerMaskPosition {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setstickermaskposition>。
    pub fn new(sticker: impl Into<String>) -> Self {
        Self {
            sticker: sticker.into(),
            mask_position: None,
        }
    }

    /// 设置蒙版位置。
    /// 官方文档：<https://core.telegram.org/bots/api#setstickermaskposition>。
    pub fn mask_position(mut self, value: impl Into<MaskPosition>) -> Self {
        self.mask_position = Some(Box::new(value.into()));
        self
    }
}

impl Request for SetStickerMaskPosition {
    type Response = bool;
    const METHOD: Method = Method::SetStickerMaskPosition;
}

/// 设置贴纸位置内设置请求。
/// 官方文档：<https://core.telegram.org/bots/api#setstickerpositioninset>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SetStickerPositionInSet {
    /// 贴纸。
    sticker: String,
    /// 位置。
    position: i64,
}

impl std::fmt::Debug for SetStickerPositionInSet {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetStickerPositionInSet")
            .finish_non_exhaustive()
    }
}

impl SetStickerPositionInSet {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setstickerpositioninset>。
    pub fn new(sticker: impl Into<String>, position: i64) -> Self {
        Self {
            sticker: sticker.into(),
            position,
        }
    }
}

impl Request for SetStickerPositionInSet {
    type Response = bool;
    const METHOD: Method = Method::SetStickerPositionInSet;
}

/// 设置贴纸集缩略图请求。
/// 官方文档：<https://core.telegram.org/bots/api#setstickersetthumbnail>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SetStickerSetThumbnail {
    /// 名称。
    name: String,
    /// 用户标识符。
    user_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 待上传的缩略图。
    thumbnail: Option<InputFile>,
    /// 格式。
    format: String,
}

impl std::fmt::Debug for SetStickerSetThumbnail {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetStickerSetThumbnail")
            .finish_non_exhaustive()
    }
}

impl SetStickerSetThumbnail {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setstickersetthumbnail>。
    pub fn new(name: impl Into<String>, user_id: i64, format: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            user_id,
            thumbnail: None,
            format: format.into(),
        }
    }

    /// 设置待上传的缩略图。
    /// 官方文档：<https://core.telegram.org/bots/api#setstickersetthumbnail>。
    pub fn thumbnail(mut self, value: impl Into<InputFile>) -> Self {
        self.thumbnail = Some(value.into());
        self
    }
}

impl Request for SetStickerSetThumbnail {
    type Response = bool;
    const METHOD: Method = Method::SetStickerSetThumbnail;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.thumbnail.collect("/thumbnail", &mut attachments);
        attachments
    }
}

/// 设置贴纸集标题请求。
/// 官方文档：<https://core.telegram.org/bots/api#setstickersettitle>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SetStickerSetTitle {
    /// 名称。
    name: String,
    /// 标题。
    title: String,
}

impl std::fmt::Debug for SetStickerSetTitle {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetStickerSetTitle")
            .finish_non_exhaustive()
    }
}

impl SetStickerSetTitle {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setstickersettitle>。
    pub fn new(name: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            title: title.into(),
        }
    }
}

impl Request for SetStickerSetTitle {
    type Response = bool;
    const METHOD: Method = Method::SetStickerSetTitle;
}

/// 上传贴纸文件请求。
/// 官方文档：<https://core.telegram.org/bots/api#uploadstickerfile>。
#[derive(Clone, Serialize, Deserialize)]
pub struct UploadStickerFile {
    /// 用户标识符。
    user_id: i64,
    /// 贴纸。
    sticker: InputFile,
    /// 贴纸格式。
    sticker_format: String,
}

impl std::fmt::Debug for UploadStickerFile {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("UploadStickerFile")
            .finish_non_exhaustive()
    }
}

impl UploadStickerFile {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#uploadstickerfile>。
    pub fn new(
        user_id: i64,
        sticker: impl Into<InputFile>,
        sticker_format: impl Into<String>,
    ) -> Self {
        Self {
            user_id,
            sticker: sticker.into(),
            sticker_format: sticker_format.into(),
        }
    }
}

impl Request for UploadStickerFile {
    type Response = File;
    const METHOD: Method = Method::UploadStickerFile;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.sticker.collect("/sticker", &mut attachments);
        attachments
    }
}

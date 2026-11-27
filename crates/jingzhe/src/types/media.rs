use super::tags::{
    InputMediaAnimationType, InputMediaAudioType, InputMediaDocumentType, InputMediaLinkType,
    InputMediaLivePhotoType, InputMediaLocationType, InputMediaPhotoType, InputMediaStickerType,
    InputMediaVenueType, InputMediaVideoType, InputMediaVoiceNoteType, InputPaidMediaLivePhotoType,
    InputPaidMediaPhotoType, InputPaidMediaVideoType, InputProfilePhotoAnimatedType,
    InputProfilePhotoStaticType, PaidMediaLivePhotoType, PaidMediaPhotoType, PaidMediaPreviewType,
    PaidMediaVideoType,
};
use crate::ParseMode;
use crate::files::CollectAttachments;
use crate::{
    Attachment, Chat, InputFile, Link, MaybeInaccessibleMessage, MessageEntity, Sticker, User,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// 图片或缩略图的一种尺寸。
/// 官方文档：<https://core.telegram.org/bots/api#photosize>。
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct PhotoSize {
    /// 可复用的文件 ID。
    pub file_id: String,
    /// 稳定文件标识，不能用于下载。
    pub file_unique_id: String,
    /// 像素宽度。
    pub width: u32,
    /// 像素高度。
    pub height: u32,
    /// 可选字节大小。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_size: Option<u64>,
    /// 未来新增字段。
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// 文档文件元数据。
/// 官方文档：<https://core.telegram.org/bots/api#document>。
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Document {
    /// 可复用的文件 ID。
    pub file_id: String,
    /// 稳定文件标识。
    pub file_unique_id: String,
    /// 可选缩略图。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<PhotoSize>,
    /// 原始文件名。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    /// MIME 类型。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    /// 字节大小。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_size: Option<u64>,
    /// 未来新增字段。
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// GIF 或无声 MP4 动画元数据。
/// 官方文档：<https://core.telegram.org/bots/api#animation>。
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
pub struct Animation {
    /// 可复用的文件 ID。
    pub file_id: String,
    /// 稳定文件标识。
    pub file_unique_id: String,
    /// 像素宽度。
    pub width: u32,
    /// 像素高度。
    pub height: u32,
    /// 时长秒数。
    pub duration: u32,
    /// 可选缩略图。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<PhotoSize>,
    /// 原始文件名。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_name: Option<String>,
    /// MIME 类型。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    /// 字节大小。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub file_size: Option<u64>,
    /// 未来新增字段。
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

impl Document {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#document>。
    pub fn new(file_id: impl Into<String>, file_unique_id: impl Into<String>) -> Self {
        Self {
            file_id: file_id.into(),
            file_unique_id: file_unique_id.into(),
            thumbnail: None,
            file_name: None,
            mime_type: None,
            file_size: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置待上传的缩略图。
    /// 官方文档：<https://core.telegram.org/bots/api#document>。
    pub fn thumbnail(mut self, value: impl Into<PhotoSize>) -> Self {
        self.thumbnail = Some(value.into());
        self
    }

    /// 设置文件名称。
    /// 官方文档：<https://core.telegram.org/bots/api#document>。
    pub fn file_name(mut self, value: impl Into<String>) -> Self {
        self.file_name = Some(value.into());
        self
    }

    /// 设置MIME类型。
    /// 官方文档：<https://core.telegram.org/bots/api#document>。
    pub fn mime_type(mut self, value: impl Into<String>) -> Self {
        self.mime_type = Some(value.into());
        self
    }

    /// 设置文件大小（字节）。
    /// 官方文档：<https://core.telegram.org/bots/api#document>。
    pub fn file_size(mut self, value: u64) -> Self {
        self.file_size = Some(value);
        self
    }
}

impl PhotoSize {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#photosize>。
    pub fn new(
        file_id: impl Into<String>,
        file_unique_id: impl Into<String>,
        width: u32,
        height: u32,
    ) -> Self {
        Self {
            file_id: file_id.into(),
            file_unique_id: file_unique_id.into(),
            width,
            height,
            file_size: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置文件大小（字节）。
    /// 官方文档：<https://core.telegram.org/bots/api#photosize>。
    pub fn file_size(mut self, value: u64) -> Self {
        self.file_size = Some(value);
        self
    }
}

impl Animation {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#animation>。
    pub fn new(
        file_id: impl Into<String>,
        file_unique_id: impl Into<String>,
        width: u32,
        height: u32,
        duration: u32,
    ) -> Self {
        Self {
            file_id: file_id.into(),
            file_unique_id: file_unique_id.into(),
            width,
            height,
            duration,
            thumbnail: None,
            file_name: None,
            mime_type: None,
            file_size: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置待上传的缩略图。
    /// 官方文档：<https://core.telegram.org/bots/api#animation>。
    pub fn thumbnail(mut self, value: impl Into<PhotoSize>) -> Self {
        self.thumbnail = Some(value.into());
        self
    }

    /// 设置文件名称。
    /// 官方文档：<https://core.telegram.org/bots/api#animation>。
    pub fn file_name(mut self, value: impl Into<String>) -> Self {
        self.file_name = Some(value.into());
        self
    }

    /// 设置MIME类型。
    /// 官方文档：<https://core.telegram.org/bots/api#animation>。
    pub fn mime_type(mut self, value: impl Into<String>) -> Self {
        self.mime_type = Some(value.into());
        self
    }

    /// 设置文件大小（字节）。
    /// 官方文档：<https://core.telegram.org/bots/api#animation>。
    pub fn file_size(mut self, value: u64) -> Self {
        self.file_size = Some(value);
        self
    }
}

/// 音频。
/// 官方文档：<https://core.telegram.org/bots/api#audio>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Audio {
    /// 可复用的文件标识符。
    pub file_id: String,
    /// 稳定文件标识符，不能用于下载或复用。
    pub file_unique_id: String,
    /// 时长（秒）。
    pub duration: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 表演者。
    pub performer: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 标题。
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文件名称。
    pub file_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// MIME类型。
    pub mime_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文件大小（字节）。
    pub file_size: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 待上传的缩略图。
    pub thumbnail: Option<Box<PhotoSize>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl Audio {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#audio>。
    pub fn new(
        file_id: impl Into<String>,
        file_unique_id: impl Into<String>,
        duration: i64,
    ) -> Self {
        Self {
            file_id: file_id.into(),
            file_unique_id: file_unique_id.into(),
            duration,
            performer: None,
            title: None,
            file_name: None,
            mime_type: None,
            file_size: None,
            thumbnail: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置表演者。
    /// 官方文档：<https://core.telegram.org/bots/api#audio>。
    pub fn performer(mut self, value: impl Into<String>) -> Self {
        self.performer = Some(value.into());
        self
    }

    /// 设置标题。
    /// 官方文档：<https://core.telegram.org/bots/api#audio>。
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// 设置文件名称。
    /// 官方文档：<https://core.telegram.org/bots/api#audio>。
    pub fn file_name(mut self, value: impl Into<String>) -> Self {
        self.file_name = Some(value.into());
        self
    }

    /// 设置MIME类型。
    /// 官方文档：<https://core.telegram.org/bots/api#audio>。
    pub fn mime_type(mut self, value: impl Into<String>) -> Self {
        self.mime_type = Some(value.into());
        self
    }

    /// 设置文件大小（字节）。
    /// 官方文档：<https://core.telegram.org/bots/api#audio>。
    pub fn file_size(mut self, value: i64) -> Self {
        self.file_size = Some(value);
        self
    }

    /// 设置待上传的缩略图。
    /// 官方文档：<https://core.telegram.org/bots/api#audio>。
    pub fn thumbnail(mut self, value: impl Into<PhotoSize>) -> Self {
        self.thumbnail = Some(Box::new(value.into()));
        self
    }
}

/// 实时图片。
/// 官方文档：<https://core.telegram.org/bots/api#livephoto>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LivePhoto {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 图片。
    pub photo: Option<Vec<PhotoSize>>,
    /// 可复用的文件标识符。
    pub file_id: String,
    /// 稳定文件标识符，不能用于下载或复用。
    pub file_unique_id: String,
    /// 宽度（像素）。
    pub width: i64,
    /// 高度（像素）。
    pub height: i64,
    /// 时长（秒）。
    pub duration: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// MIME类型。
    pub mime_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文件大小（字节）。
    pub file_size: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl LivePhoto {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#livephoto>。
    pub fn new(
        file_id: impl Into<String>,
        file_unique_id: impl Into<String>,
        width: i64,
        height: i64,
        duration: i64,
    ) -> Self {
        Self {
            photo: None,
            file_id: file_id.into(),
            file_unique_id: file_unique_id.into(),
            width,
            height,
            duration,
            mime_type: None,
            file_size: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置图片。
    /// 官方文档：<https://core.telegram.org/bots/api#livephoto>。
    pub fn photo(mut self, value: impl Into<Vec<PhotoSize>>) -> Self {
        self.photo = Some(value.into());
        self
    }

    /// 设置MIME类型。
    /// 官方文档：<https://core.telegram.org/bots/api#livephoto>。
    pub fn mime_type(mut self, value: impl Into<String>) -> Self {
        self.mime_type = Some(value.into());
        self
    }

    /// 设置文件大小（字节）。
    /// 官方文档：<https://core.telegram.org/bots/api#livephoto>。
    pub fn file_size(mut self, value: i64) -> Self {
        self.file_size = Some(value);
        self
    }
}

/// 视频画质。
/// 官方文档：<https://core.telegram.org/bots/api#videoquality>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VideoQuality {
    /// 可复用的文件标识符。
    pub file_id: String,
    /// 稳定文件标识符，不能用于下载或复用。
    pub file_unique_id: String,
    /// 宽度（像素）。
    pub width: i64,
    /// 高度（像素）。
    pub height: i64,
    /// 编解码器。
    pub codec: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文件大小（字节）。
    pub file_size: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl VideoQuality {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#videoquality>。
    pub fn new(
        file_id: impl Into<String>,
        file_unique_id: impl Into<String>,
        width: i64,
        height: i64,
        codec: impl Into<String>,
    ) -> Self {
        Self {
            file_id: file_id.into(),
            file_unique_id: file_unique_id.into(),
            width,
            height,
            codec: codec.into(),
            file_size: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置文件大小（字节）。
    /// 官方文档：<https://core.telegram.org/bots/api#videoquality>。
    pub fn file_size(mut self, value: i64) -> Self {
        self.file_size = Some(value);
        self
    }
}

/// 视频。
/// 官方文档：<https://core.telegram.org/bots/api#video>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Video {
    /// 可复用的文件标识符。
    pub file_id: String,
    /// 稳定文件标识符，不能用于下载或复用。
    pub file_unique_id: String,
    /// 宽度（像素）。
    pub width: i64,
    /// 高度（像素）。
    pub height: i64,
    /// 时长（秒）。
    pub duration: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 待上传的缩略图。
    pub thumbnail: Option<Box<PhotoSize>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 封面。
    pub cover: Option<Vec<PhotoSize>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 开始时间戳。
    pub start_timestamp: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 画质。
    pub qualities: Option<Vec<VideoQuality>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文件名称。
    pub file_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// MIME类型。
    pub mime_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文件大小（字节）。
    pub file_size: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl Video {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#video>。
    pub fn new(
        file_id: impl Into<String>,
        file_unique_id: impl Into<String>,
        width: i64,
        height: i64,
        duration: i64,
    ) -> Self {
        Self {
            file_id: file_id.into(),
            file_unique_id: file_unique_id.into(),
            width,
            height,
            duration,
            thumbnail: None,
            cover: None,
            start_timestamp: None,
            qualities: None,
            file_name: None,
            mime_type: None,
            file_size: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置待上传的缩略图。
    /// 官方文档：<https://core.telegram.org/bots/api#video>。
    pub fn thumbnail(mut self, value: impl Into<PhotoSize>) -> Self {
        self.thumbnail = Some(Box::new(value.into()));
        self
    }

    /// 设置封面。
    /// 官方文档：<https://core.telegram.org/bots/api#video>。
    pub fn cover(mut self, value: impl Into<Vec<PhotoSize>>) -> Self {
        self.cover = Some(value.into());
        self
    }

    /// 设置开始时间戳。
    /// 官方文档：<https://core.telegram.org/bots/api#video>。
    pub fn start_timestamp(mut self, value: i64) -> Self {
        self.start_timestamp = Some(value);
        self
    }

    /// 设置画质。
    /// 官方文档：<https://core.telegram.org/bots/api#video>。
    pub fn qualities(mut self, value: impl Into<Vec<VideoQuality>>) -> Self {
        self.qualities = Some(value.into());
        self
    }

    /// 设置文件名称。
    /// 官方文档：<https://core.telegram.org/bots/api#video>。
    pub fn file_name(mut self, value: impl Into<String>) -> Self {
        self.file_name = Some(value.into());
        self
    }

    /// 设置MIME类型。
    /// 官方文档：<https://core.telegram.org/bots/api#video>。
    pub fn mime_type(mut self, value: impl Into<String>) -> Self {
        self.mime_type = Some(value.into());
        self
    }

    /// 设置文件大小（字节）。
    /// 官方文档：<https://core.telegram.org/bots/api#video>。
    pub fn file_size(mut self, value: i64) -> Self {
        self.file_size = Some(value);
        self
    }
}

/// 视频短消息。
/// 官方文档：<https://core.telegram.org/bots/api#videonote>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VideoNote {
    /// 可复用的文件标识符。
    pub file_id: String,
    /// 稳定文件标识符，不能用于下载或复用。
    pub file_unique_id: String,
    /// 长度。
    pub length: i64,
    /// 时长（秒）。
    pub duration: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 待上传的缩略图。
    pub thumbnail: Option<Box<PhotoSize>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文件大小（字节）。
    pub file_size: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl VideoNote {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#videonote>。
    pub fn new(
        file_id: impl Into<String>,
        file_unique_id: impl Into<String>,
        length: i64,
        duration: i64,
    ) -> Self {
        Self {
            file_id: file_id.into(),
            file_unique_id: file_unique_id.into(),
            length,
            duration,
            thumbnail: None,
            file_size: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置待上传的缩略图。
    /// 官方文档：<https://core.telegram.org/bots/api#videonote>。
    pub fn thumbnail(mut self, value: impl Into<PhotoSize>) -> Self {
        self.thumbnail = Some(Box::new(value.into()));
        self
    }

    /// 设置文件大小（字节）。
    /// 官方文档：<https://core.telegram.org/bots/api#videonote>。
    pub fn file_size(mut self, value: i64) -> Self {
        self.file_size = Some(value);
        self
    }
}

/// 语音。
/// 官方文档：<https://core.telegram.org/bots/api#voice>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Voice {
    /// 可复用的文件标识符。
    pub file_id: String,
    /// 稳定文件标识符，不能用于下载或复用。
    pub file_unique_id: String,
    /// 时长（秒）。
    pub duration: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// MIME类型。
    pub mime_type: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文件大小（字节）。
    pub file_size: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl Voice {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#voice>。
    pub fn new(
        file_id: impl Into<String>,
        file_unique_id: impl Into<String>,
        duration: i64,
    ) -> Self {
        Self {
            file_id: file_id.into(),
            file_unique_id: file_unique_id.into(),
            duration,
            mime_type: None,
            file_size: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置MIME类型。
    /// 官方文档：<https://core.telegram.org/bots/api#voice>。
    pub fn mime_type(mut self, value: impl Into<String>) -> Self {
        self.mime_type = Some(value.into());
        self
    }

    /// 设置文件大小（字节）。
    /// 官方文档：<https://core.telegram.org/bots/api#voice>。
    pub fn file_size(mut self, value: i64) -> Self {
        self.file_size = Some(value);
        self
    }
}

/// 已支付媒体信息。
/// 官方文档：<https://core.telegram.org/bots/api#paidmediainfo>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PaidMediaInfo {
    /// Stars数量。
    pub star_count: i64,
    /// 已支付媒体。
    pub paid_media: Vec<PaidMedia>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl PaidMediaInfo {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#paidmediainfo>。
    pub fn new(star_count: i64, paid_media: impl Into<Vec<PaidMedia>>) -> Self {
        Self {
            star_count,
            paid_media: paid_media.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 已支付媒体。
/// 官方文档：<https://core.telegram.org/bots/api#paidmedia>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PaidMedia {
    /// 实时图片。
    LivePhoto(Box<PaidMediaLivePhoto>),
    /// 图片。
    Photo(Box<PaidMediaPhoto>),
    /// 预览。
    Preview(Box<PaidMediaPreview>),
    /// 视频。
    Video(Box<PaidMediaVideo>),
}

impl From<PaidMediaLivePhoto> for PaidMedia {
    fn from(value: PaidMediaLivePhoto) -> Self {
        Self::LivePhoto(Box::new(value))
    }
}

impl From<PaidMediaPhoto> for PaidMedia {
    fn from(value: PaidMediaPhoto) -> Self {
        Self::Photo(Box::new(value))
    }
}

impl From<PaidMediaPreview> for PaidMedia {
    fn from(value: PaidMediaPreview) -> Self {
        Self::Preview(Box::new(value))
    }
}

impl From<PaidMediaVideo> for PaidMedia {
    fn from(value: PaidMediaVideo) -> Self {
        Self::Video(Box::new(value))
    }
}

/// 已支付媒体实时图片。
/// 官方文档：<https://core.telegram.org/bots/api#paidmedialivephoto>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PaidMediaLivePhoto {
    r#type: PaidMediaLivePhotoType,
    /// 实时图片。
    pub live_photo: Box<LivePhoto>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl PaidMediaLivePhoto {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#paidmedialivephoto>。
    pub fn new(live_photo: impl Into<LivePhoto>) -> Self {
        Self {
            r#type: Default::default(),
            live_photo: Box::new(live_photo.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 已支付媒体图片。
/// 官方文档：<https://core.telegram.org/bots/api#paidmediaphoto>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PaidMediaPhoto {
    r#type: PaidMediaPhotoType,
    /// 图片。
    pub photo: Vec<PhotoSize>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl PaidMediaPhoto {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#paidmediaphoto>。
    pub fn new(photo: impl Into<Vec<PhotoSize>>) -> Self {
        Self {
            r#type: Default::default(),
            photo: photo.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 已支付媒体预览。
/// 官方文档：<https://core.telegram.org/bots/api#paidmediapreview>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct PaidMediaPreview {
    r#type: PaidMediaPreviewType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 宽度（像素）。
    pub width: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 高度（像素）。
    pub height: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 时长（秒）。
    pub duration: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl PaidMediaPreview {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#paidmediapreview>。
    pub fn new() -> Self {
        Self {
            r#type: Default::default(),
            width: None,
            height: None,
            duration: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置宽度（像素）。
    /// 官方文档：<https://core.telegram.org/bots/api#paidmediapreview>。
    pub fn width(mut self, value: i64) -> Self {
        self.width = Some(value);
        self
    }

    /// 设置高度（像素）。
    /// 官方文档：<https://core.telegram.org/bots/api#paidmediapreview>。
    pub fn height(mut self, value: i64) -> Self {
        self.height = Some(value);
        self
    }

    /// 设置时长（秒）。
    /// 官方文档：<https://core.telegram.org/bots/api#paidmediapreview>。
    pub fn duration(mut self, value: i64) -> Self {
        self.duration = Some(value);
        self
    }
}

/// 已支付媒体视频。
/// 官方文档：<https://core.telegram.org/bots/api#paidmediavideo>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PaidMediaVideo {
    r#type: PaidMediaVideoType,
    /// 视频。
    pub video: Box<Video>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl PaidMediaVideo {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#paidmediavideo>。
    pub fn new(video: impl Into<Video>) -> Self {
        Self {
            r#type: Default::default(),
            video: Box::new(video.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 联系人。
/// 官方文档：<https://core.telegram.org/bots/api#contact>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Contact {
    /// 电话号码。
    pub phone_number: String,
    /// 名字。
    pub first_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 姓氏。
    pub last_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 用户标识符。
    pub user_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// vCard。
    pub vcard: Option<String>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl Contact {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#contact>。
    pub fn new(phone_number: impl Into<String>, first_name: impl Into<String>) -> Self {
        Self {
            phone_number: phone_number.into(),
            first_name: first_name.into(),
            last_name: None,
            user_id: None,
            vcard: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置姓氏。
    /// 官方文档：<https://core.telegram.org/bots/api#contact>。
    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.last_name = Some(value.into());
        self
    }

    /// 设置用户标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#contact>。
    pub fn user_id(mut self, value: i64) -> Self {
        self.user_id = Some(value);
        self
    }

    /// 设置vCard。
    /// 官方文档：<https://core.telegram.org/bots/api#contact>。
    pub fn vcard(mut self, value: impl Into<String>) -> Self {
        self.vcard = Some(value.into());
        self
    }
}

/// 骰子。
/// 官方文档：<https://core.telegram.org/bots/api#dice>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Dice {
    /// 表情。
    pub emoji: String,
    /// 值。
    pub value: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl Dice {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#dice>。
    pub fn new(emoji: impl Into<String>, value: i64) -> Self {
        Self {
            emoji: emoji.into(),
            value,
            extra: BTreeMap::new(),
        }
    }
}

/// 投票媒体。
/// 官方文档：<https://core.telegram.org/bots/api#pollmedia>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct PollMedia {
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
    /// 链接。
    pub link: Option<Box<Link>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 实时图片。
    pub live_photo: Option<Box<LivePhoto>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 位置。
    pub location: Option<Box<Location>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 图片。
    pub photo: Option<Vec<PhotoSize>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 贴纸。
    pub sticker: Option<Box<Sticker>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 场所。
    pub venue: Option<Box<Venue>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 视频。
    pub video: Option<Box<Video>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl PollMedia {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#pollmedia>。
    pub fn new() -> Self {
        Self {
            animation: None,
            audio: None,
            document: None,
            link: None,
            live_photo: None,
            location: None,
            photo: None,
            sticker: None,
            venue: None,
            video: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置动画。
    /// 官方文档：<https://core.telegram.org/bots/api#pollmedia>。
    pub fn animation(mut self, value: impl Into<Animation>) -> Self {
        self.animation = Some(Box::new(value.into()));
        self
    }

    /// 设置音频。
    /// 官方文档：<https://core.telegram.org/bots/api#pollmedia>。
    pub fn audio(mut self, value: impl Into<Audio>) -> Self {
        self.audio = Some(Box::new(value.into()));
        self
    }

    /// 设置文档。
    /// 官方文档：<https://core.telegram.org/bots/api#pollmedia>。
    pub fn document(mut self, value: impl Into<Document>) -> Self {
        self.document = Some(Box::new(value.into()));
        self
    }

    /// 设置链接。
    /// 官方文档：<https://core.telegram.org/bots/api#pollmedia>。
    pub fn link(mut self, value: impl Into<Link>) -> Self {
        self.link = Some(Box::new(value.into()));
        self
    }

    /// 设置实时图片。
    /// 官方文档：<https://core.telegram.org/bots/api#pollmedia>。
    pub fn live_photo(mut self, value: impl Into<LivePhoto>) -> Self {
        self.live_photo = Some(Box::new(value.into()));
        self
    }

    /// 设置位置。
    /// 官方文档：<https://core.telegram.org/bots/api#pollmedia>。
    pub fn location(mut self, value: impl Into<Location>) -> Self {
        self.location = Some(Box::new(value.into()));
        self
    }

    /// 设置图片。
    /// 官方文档：<https://core.telegram.org/bots/api#pollmedia>。
    pub fn photo(mut self, value: impl Into<Vec<PhotoSize>>) -> Self {
        self.photo = Some(value.into());
        self
    }

    /// 设置贴纸。
    /// 官方文档：<https://core.telegram.org/bots/api#pollmedia>。
    pub fn sticker(mut self, value: impl Into<Sticker>) -> Self {
        self.sticker = Some(Box::new(value.into()));
        self
    }

    /// 设置场所。
    /// 官方文档：<https://core.telegram.org/bots/api#pollmedia>。
    pub fn venue(mut self, value: impl Into<Venue>) -> Self {
        self.venue = Some(Box::new(value.into()));
        self
    }

    /// 设置视频。
    /// 官方文档：<https://core.telegram.org/bots/api#pollmedia>。
    pub fn video(mut self, value: impl Into<Video>) -> Self {
        self.video = Some(Box::new(value.into()));
        self
    }
}

/// 输入投票媒体。
/// 官方文档：<https://core.telegram.org/bots/api#inputpollmedia>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum InputPollMedia {
    /// 输入媒体动画。
    InputMediaAnimation(Box<InputMediaAnimation>),
    /// 输入媒体音频。
    InputMediaAudio(Box<InputMediaAudio>),
    /// 输入媒体文档。
    InputMediaDocument(Box<InputMediaDocument>),
    /// 输入媒体实时图片。
    InputMediaLivePhoto(Box<InputMediaLivePhoto>),
    /// 输入媒体位置。
    InputMediaLocation(Box<InputMediaLocation>),
    /// 输入媒体图片。
    InputMediaPhoto(Box<InputMediaPhoto>),
    /// 输入媒体场所。
    InputMediaVenue(Box<InputMediaVenue>),
    /// 输入媒体视频。
    InputMediaVideo(Box<InputMediaVideo>),
}

impl From<InputMediaAnimation> for InputPollMedia {
    fn from(value: InputMediaAnimation) -> Self {
        Self::InputMediaAnimation(Box::new(value))
    }
}

impl From<InputMediaAudio> for InputPollMedia {
    fn from(value: InputMediaAudio) -> Self {
        Self::InputMediaAudio(Box::new(value))
    }
}

impl From<InputMediaDocument> for InputPollMedia {
    fn from(value: InputMediaDocument) -> Self {
        Self::InputMediaDocument(Box::new(value))
    }
}

impl From<InputMediaLivePhoto> for InputPollMedia {
    fn from(value: InputMediaLivePhoto) -> Self {
        Self::InputMediaLivePhoto(Box::new(value))
    }
}

impl From<InputMediaLocation> for InputPollMedia {
    fn from(value: InputMediaLocation) -> Self {
        Self::InputMediaLocation(Box::new(value))
    }
}

impl From<InputMediaPhoto> for InputPollMedia {
    fn from(value: InputMediaPhoto) -> Self {
        Self::InputMediaPhoto(Box::new(value))
    }
}

impl From<InputMediaVenue> for InputPollMedia {
    fn from(value: InputMediaVenue) -> Self {
        Self::InputMediaVenue(Box::new(value))
    }
}

impl From<InputMediaVideo> for InputPollMedia {
    fn from(value: InputMediaVideo) -> Self {
        Self::InputMediaVideo(Box::new(value))
    }
}

impl CollectAttachments for InputPollMedia {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        match self {
            Self::InputMediaAnimation(value) => value.collect(pointer, attachments),
            Self::InputMediaAudio(value) => value.collect(pointer, attachments),
            Self::InputMediaDocument(value) => value.collect(pointer, attachments),
            Self::InputMediaLivePhoto(value) => value.collect(pointer, attachments),
            Self::InputMediaLocation(_) => {}
            Self::InputMediaPhoto(value) => value.collect(pointer, attachments),
            Self::InputMediaVenue(_) => {}
            Self::InputMediaVideo(value) => value.collect(pointer, attachments),
        }
    }
}

/// 输入投票选项媒体。
/// 官方文档：<https://core.telegram.org/bots/api#inputpolloptionmedia>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum InputPollOptionMedia {
    /// 输入媒体动画。
    InputMediaAnimation(Box<InputMediaAnimation>),
    /// 输入媒体链接。
    InputMediaLink(Box<InputMediaLink>),
    /// 输入媒体实时图片。
    InputMediaLivePhoto(Box<InputMediaLivePhoto>),
    /// 输入媒体位置。
    InputMediaLocation(Box<InputMediaLocation>),
    /// 输入媒体图片。
    InputMediaPhoto(Box<InputMediaPhoto>),
    /// 输入媒体贴纸。
    InputMediaSticker(Box<InputMediaSticker>),
    /// 输入媒体场所。
    InputMediaVenue(Box<InputMediaVenue>),
    /// 输入媒体视频。
    InputMediaVideo(Box<InputMediaVideo>),
}

impl From<InputMediaAnimation> for InputPollOptionMedia {
    fn from(value: InputMediaAnimation) -> Self {
        Self::InputMediaAnimation(Box::new(value))
    }
}

impl From<InputMediaLink> for InputPollOptionMedia {
    fn from(value: InputMediaLink) -> Self {
        Self::InputMediaLink(Box::new(value))
    }
}

impl From<InputMediaLivePhoto> for InputPollOptionMedia {
    fn from(value: InputMediaLivePhoto) -> Self {
        Self::InputMediaLivePhoto(Box::new(value))
    }
}

impl From<InputMediaLocation> for InputPollOptionMedia {
    fn from(value: InputMediaLocation) -> Self {
        Self::InputMediaLocation(Box::new(value))
    }
}

impl From<InputMediaPhoto> for InputPollOptionMedia {
    fn from(value: InputMediaPhoto) -> Self {
        Self::InputMediaPhoto(Box::new(value))
    }
}

impl From<InputMediaSticker> for InputPollOptionMedia {
    fn from(value: InputMediaSticker) -> Self {
        Self::InputMediaSticker(Box::new(value))
    }
}

impl From<InputMediaVenue> for InputPollOptionMedia {
    fn from(value: InputMediaVenue) -> Self {
        Self::InputMediaVenue(Box::new(value))
    }
}

impl From<InputMediaVideo> for InputPollOptionMedia {
    fn from(value: InputMediaVideo) -> Self {
        Self::InputMediaVideo(Box::new(value))
    }
}

impl CollectAttachments for InputPollOptionMedia {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        match self {
            Self::InputMediaAnimation(value) => value.collect(pointer, attachments),
            Self::InputMediaLink(_) => {}
            Self::InputMediaLivePhoto(value) => value.collect(pointer, attachments),
            Self::InputMediaLocation(_) => {}
            Self::InputMediaPhoto(value) => value.collect(pointer, attachments),
            Self::InputMediaSticker(value) => value.collect(pointer, attachments),
            Self::InputMediaVenue(_) => {}
            Self::InputMediaVideo(value) => value.collect(pointer, attachments),
        }
    }
}

/// 投票选项。
/// 官方文档：<https://core.telegram.org/bots/api#polloption>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PollOption {
    /// 持久标识符。
    pub persistent_id: String,
    /// 文本内容。
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本entities。
    pub text_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体内容或待上传文件。
    pub media: Option<Box<PollMedia>>,
    /// 投票者数量。
    pub voter_count: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 已添加由用户。
    pub added_by_user: Option<Box<User>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 已添加由聊天。
    pub added_by_chat: Option<Box<Chat>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 添加日期。
    pub addition_date: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl PollOption {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#polloption>。
    pub fn new(
        persistent_id: impl Into<String>,
        text: impl Into<String>,
        voter_count: i64,
    ) -> Self {
        Self {
            persistent_id: persistent_id.into(),
            text: text.into(),
            text_entities: None,
            media: None,
            voter_count,
            added_by_user: None,
            added_by_chat: None,
            addition_date: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置文本entities。
    /// 官方文档：<https://core.telegram.org/bots/api#polloption>。
    pub fn text_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.text_entities = Some(value.into());
        self
    }

    /// 设置媒体内容或待上传文件。
    /// 官方文档：<https://core.telegram.org/bots/api#polloption>。
    pub fn media(mut self, value: impl Into<PollMedia>) -> Self {
        self.media = Some(Box::new(value.into()));
        self
    }

    /// 设置已添加由用户。
    /// 官方文档：<https://core.telegram.org/bots/api#polloption>。
    pub fn added_by_user(mut self, value: impl Into<User>) -> Self {
        self.added_by_user = Some(Box::new(value.into()));
        self
    }

    /// 设置已添加由聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#polloption>。
    pub fn added_by_chat(mut self, value: impl Into<Chat>) -> Self {
        self.added_by_chat = Some(Box::new(value.into()));
        self
    }

    /// 设置添加日期。
    /// 官方文档：<https://core.telegram.org/bots/api#polloption>。
    pub fn addition_date(mut self, value: i64) -> Self {
        self.addition_date = Some(value);
        self
    }
}

/// 输入投票选项。
/// 官方文档：<https://core.telegram.org/bots/api#inputpolloption>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputPollOption {
    /// 文本内容。
    pub text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本解析模式。
    pub text_parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本entities。
    pub text_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体内容或待上传文件。
    pub media: Option<Box<InputPollOptionMedia>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputPollOption {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputpolloption>。
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            text_parse_mode: None,
            text_entities: None,
            media: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置文本解析模式。
    /// 官方文档：<https://core.telegram.org/bots/api#inputpolloption>。
    pub fn text_parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.text_parse_mode = Some(value.into());
        self
    }

    /// 设置文本entities。
    /// 官方文档：<https://core.telegram.org/bots/api#inputpolloption>。
    pub fn text_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.text_entities = Some(value.into());
        self
    }

    /// 设置媒体内容或待上传文件。
    /// 官方文档：<https://core.telegram.org/bots/api#inputpolloption>。
    pub fn media(mut self, value: impl Into<InputPollOptionMedia>) -> Self {
        self.media = Some(Box::new(value.into()));
        self
    }
}

impl CollectAttachments for InputPollOption {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.media.collect(&format!("{pointer}/media"), attachments);
    }
}

/// 投票回答。
/// 官方文档：<https://core.telegram.org/bots/api#pollanswer>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PollAnswer {
    /// 投票标识符。
    pub poll_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 投票者聊天。
    pub voter_chat: Option<Box<Chat>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 用户。
    pub user: Option<Box<User>>,
    /// 选项标识符列表。
    pub option_ids: Vec<i64>,
    /// 选项持久标识符列表。
    pub option_persistent_ids: Vec<String>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl PollAnswer {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#pollanswer>。
    pub fn new(
        poll_id: impl Into<String>,
        option_ids: impl Into<Vec<i64>>,
        option_persistent_ids: impl Into<Vec<String>>,
    ) -> Self {
        Self {
            poll_id: poll_id.into(),
            voter_chat: None,
            user: None,
            option_ids: option_ids.into(),
            option_persistent_ids: option_persistent_ids.into(),
            extra: BTreeMap::new(),
        }
    }

    /// 设置投票者聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#pollanswer>。
    pub fn voter_chat(mut self, value: impl Into<Chat>) -> Self {
        self.voter_chat = Some(Box::new(value.into()));
        self
    }

    /// 设置用户。
    /// 官方文档：<https://core.telegram.org/bots/api#pollanswer>。
    pub fn user(mut self, value: impl Into<User>) -> Self {
        self.user = Some(Box::new(value.into()));
        self
    }
}

/// 投票。
/// 官方文档：<https://core.telegram.org/bots/api#poll>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Poll {
    /// 唯一标识符。
    pub id: String,
    /// 问题。
    pub question: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 问题entities。
    pub question_entities: Option<Vec<MessageEntity>>,
    /// 选项。
    pub options: Vec<PollOption>,
    /// 总投票者数量。
    pub total_voter_count: i64,
    /// 是否已关闭。
    pub is_closed: bool,
    /// 是否匿名。
    pub is_anonymous: bool,
    /// 对象类型。
    pub r#type: String,
    /// 允许多个答案。
    pub allows_multiple_answers: bool,
    /// 允许重新投票。
    pub allows_revoting: bool,
    /// 成员仅。
    pub members_only: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 国家代码列表。
    pub country_codes: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 正确选项标识符列表。
    pub correct_option_ids: Option<Vec<i64>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 解释。
    pub explanation: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 解释entities。
    pub explanation_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 解释媒体。
    pub explanation_media: Option<Box<PollMedia>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 开放周期。
    pub open_period: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 关闭日期。
    pub close_date: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 说明。
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 描述entities。
    pub description_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体内容或待上传文件。
    pub media: Option<Box<PollMedia>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl Poll {
    #[allow(clippy::too_many_arguments)]
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#poll>。
    pub fn new(
        id: impl Into<String>,
        question: impl Into<String>,
        options: impl Into<Vec<PollOption>>,
        total_voter_count: i64,
        is_closed: bool,
        is_anonymous: bool,
        r#type: impl Into<String>,
        allows_multiple_answers: bool,
        allows_revoting: bool,
        members_only: bool,
    ) -> Self {
        Self {
            id: id.into(),
            question: question.into(),
            question_entities: None,
            options: options.into(),
            total_voter_count,
            is_closed,
            is_anonymous,
            r#type: r#type.into(),
            allows_multiple_answers,
            allows_revoting,
            members_only,
            country_codes: None,
            correct_option_ids: None,
            explanation: None,
            explanation_entities: None,
            explanation_media: None,
            open_period: None,
            close_date: None,
            description: None,
            description_entities: None,
            media: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置问题entities。
    /// 官方文档：<https://core.telegram.org/bots/api#poll>。
    pub fn question_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.question_entities = Some(value.into());
        self
    }

    /// 设置国家代码列表。
    /// 官方文档：<https://core.telegram.org/bots/api#poll>。
    pub fn country_codes(mut self, value: impl Into<Vec<String>>) -> Self {
        self.country_codes = Some(value.into());
        self
    }

    /// 设置正确选项标识符列表。
    /// 官方文档：<https://core.telegram.org/bots/api#poll>。
    pub fn correct_option_ids(mut self, value: impl Into<Vec<i64>>) -> Self {
        self.correct_option_ids = Some(value.into());
        self
    }

    /// 设置解释。
    /// 官方文档：<https://core.telegram.org/bots/api#poll>。
    pub fn explanation(mut self, value: impl Into<String>) -> Self {
        self.explanation = Some(value.into());
        self
    }

    /// 设置解释entities。
    /// 官方文档：<https://core.telegram.org/bots/api#poll>。
    pub fn explanation_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.explanation_entities = Some(value.into());
        self
    }

    /// 设置解释媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#poll>。
    pub fn explanation_media(mut self, value: impl Into<PollMedia>) -> Self {
        self.explanation_media = Some(Box::new(value.into()));
        self
    }

    /// 设置开放周期。
    /// 官方文档：<https://core.telegram.org/bots/api#poll>。
    pub fn open_period(mut self, value: i64) -> Self {
        self.open_period = Some(value);
        self
    }

    /// 设置关闭日期。
    /// 官方文档：<https://core.telegram.org/bots/api#poll>。
    pub fn close_date(mut self, value: i64) -> Self {
        self.close_date = Some(value);
        self
    }

    /// 设置说明。
    /// 官方文档：<https://core.telegram.org/bots/api#poll>。
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// 设置描述entities。
    /// 官方文档：<https://core.telegram.org/bots/api#poll>。
    pub fn description_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.description_entities = Some(value.into());
        self
    }

    /// 设置媒体内容或待上传文件。
    /// 官方文档：<https://core.telegram.org/bots/api#poll>。
    pub fn media(mut self, value: impl Into<PollMedia>) -> Self {
        self.media = Some(Box::new(value.into()));
        self
    }
}

/// 位置。
/// 官方文档：<https://core.telegram.org/bots/api#location>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Location {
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

impl Location {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#location>。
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
    /// 官方文档：<https://core.telegram.org/bots/api#location>。
    pub fn horizontal_accuracy(mut self, value: f64) -> Self {
        self.horizontal_accuracy = Some(value);
        self
    }

    /// 设置实时周期。
    /// 官方文档：<https://core.telegram.org/bots/api#location>。
    pub fn live_period(mut self, value: i64) -> Self {
        self.live_period = Some(value);
        self
    }

    /// 设置标题。
    /// 官方文档：<https://core.telegram.org/bots/api#location>。
    pub fn heading(mut self, value: i64) -> Self {
        self.heading = Some(value);
        self
    }

    /// 设置接近提醒半径。
    /// 官方文档：<https://core.telegram.org/bots/api#location>。
    pub fn proximity_alert_radius(mut self, value: i64) -> Self {
        self.proximity_alert_radius = Some(value);
        self
    }
}

/// 场所。
/// 官方文档：<https://core.telegram.org/bots/api#venue>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Venue {
    /// 位置。
    pub location: Box<Location>,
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

impl Venue {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#venue>。
    pub fn new(
        location: impl Into<Location>,
        title: impl Into<String>,
        address: impl Into<String>,
    ) -> Self {
        Self {
            location: Box::new(location.into()),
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
    /// 官方文档：<https://core.telegram.org/bots/api#venue>。
    pub fn foursquare_id(mut self, value: impl Into<String>) -> Self {
        self.foursquare_id = Some(value.into());
        self
    }

    /// 设置Foursquare类型。
    /// 官方文档：<https://core.telegram.org/bots/api#venue>。
    pub fn foursquare_type(mut self, value: impl Into<String>) -> Self {
        self.foursquare_type = Some(value.into());
        self
    }

    /// 设置Google地点标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#venue>。
    pub fn google_place_id(mut self, value: impl Into<String>) -> Self {
        self.google_place_id = Some(value.into());
        self
    }

    /// 设置Google地点类型。
    /// 官方文档：<https://core.telegram.org/bots/api#venue>。
    pub fn google_place_type(mut self, value: impl Into<String>) -> Self {
        self.google_place_type = Some(value.into());
        self
    }
}

/// 投票选项已添加。
/// 官方文档：<https://core.telegram.org/bots/api#polloptionadded>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PollOptionAdded {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 投票消息。
    pub poll_message: Option<Box<MaybeInaccessibleMessage>>,
    /// 选项持久标识符。
    pub option_persistent_id: String,
    /// 选项文本。
    pub option_text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 选项文本entities。
    pub option_text_entities: Option<Vec<MessageEntity>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl PollOptionAdded {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#polloptionadded>。
    pub fn new(option_persistent_id: impl Into<String>, option_text: impl Into<String>) -> Self {
        Self {
            poll_message: None,
            option_persistent_id: option_persistent_id.into(),
            option_text: option_text.into(),
            option_text_entities: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置投票消息。
    /// 官方文档：<https://core.telegram.org/bots/api#polloptionadded>。
    pub fn poll_message(mut self, value: impl Into<MaybeInaccessibleMessage>) -> Self {
        self.poll_message = Some(Box::new(value.into()));
        self
    }

    /// 设置选项文本entities。
    /// 官方文档：<https://core.telegram.org/bots/api#polloptionadded>。
    pub fn option_text_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.option_text_entities = Some(value.into());
        self
    }
}

/// 投票选项已删除。
/// 官方文档：<https://core.telegram.org/bots/api#polloptiondeleted>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PollOptionDeleted {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 投票消息。
    pub poll_message: Option<Box<MaybeInaccessibleMessage>>,
    /// 选项持久标识符。
    pub option_persistent_id: String,
    /// 选项文本。
    pub option_text: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 选项文本entities。
    pub option_text_entities: Option<Vec<MessageEntity>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl PollOptionDeleted {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#polloptiondeleted>。
    pub fn new(option_persistent_id: impl Into<String>, option_text: impl Into<String>) -> Self {
        Self {
            poll_message: None,
            option_persistent_id: option_persistent_id.into(),
            option_text: option_text.into(),
            option_text_entities: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置投票消息。
    /// 官方文档：<https://core.telegram.org/bots/api#polloptiondeleted>。
    pub fn poll_message(mut self, value: impl Into<MaybeInaccessibleMessage>) -> Self {
        self.poll_message = Some(Box::new(value.into()));
        self
    }

    /// 设置选项文本entities。
    /// 官方文档：<https://core.telegram.org/bots/api#polloptiondeleted>。
    pub fn option_text_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.option_text_entities = Some(value.into());
        self
    }
}

/// 视频聊天已预约。
/// 官方文档：<https://core.telegram.org/bots/api#videochatscheduled>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VideoChatScheduled {
    /// 开始日期。
    pub start_date: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl VideoChatScheduled {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#videochatscheduled>。
    pub fn new(start_date: i64) -> Self {
        Self {
            start_date,
            extra: BTreeMap::new(),
        }
    }
}

/// 视频聊天已开始。
/// 官方文档：<https://core.telegram.org/bots/api#videochatstarted>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct VideoChatStarted {
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl VideoChatStarted {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#videochatstarted>。
    pub fn new() -> Self {
        Self {
            extra: BTreeMap::new(),
        }
    }
}

/// 视频聊天已结束。
/// 官方文档：<https://core.telegram.org/bots/api#videochatended>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VideoChatEnded {
    /// 时长（秒）。
    pub duration: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl VideoChatEnded {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#videochatended>。
    pub fn new(duration: i64) -> Self {
        Self {
            duration,
            extra: BTreeMap::new(),
        }
    }
}

/// 视频聊天参与者已邀请。
/// 官方文档：<https://core.telegram.org/bots/api#videochatparticipantsinvited>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct VideoChatParticipantsInvited {
    /// 用户。
    pub users: Vec<User>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl VideoChatParticipantsInvited {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#videochatparticipantsinvited>。
    pub fn new(users: impl Into<Vec<User>>) -> Self {
        Self {
            users: users.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 用户资料图片。
/// 官方文档：<https://core.telegram.org/bots/api#userprofilephotos>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UserProfilePhotos {
    /// 总数量。
    pub total_count: i64,
    /// 图片。
    pub photos: Vec<Vec<PhotoSize>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl UserProfilePhotos {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#userprofilephotos>。
    pub fn new(total_count: i64, photos: impl Into<Vec<Vec<PhotoSize>>>) -> Self {
        Self {
            total_count,
            photos: photos.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 用户资料音频。
/// 官方文档：<https://core.telegram.org/bots/api#userprofileaudios>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UserProfileAudios {
    /// 总数量。
    pub total_count: i64,
    /// 音频。
    pub audios: Vec<Audio>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl UserProfileAudios {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#userprofileaudios>。
    pub fn new(total_count: i64, audios: impl Into<Vec<Audio>>) -> Self {
        Self {
            total_count,
            audios: audios.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 位置地址。
/// 官方文档：<https://core.telegram.org/bots/api#locationaddress>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LocationAddress {
    /// 国家代码。
    pub country_code: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 状态。
    pub state: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 城市。
    pub city: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 街道。
    pub street: Option<String>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl LocationAddress {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#locationaddress>。
    pub fn new(country_code: impl Into<String>) -> Self {
        Self {
            country_code: country_code.into(),
            state: None,
            city: None,
            street: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置状态。
    /// 官方文档：<https://core.telegram.org/bots/api#locationaddress>。
    pub fn state(mut self, value: impl Into<String>) -> Self {
        self.state = Some(value.into());
        self
    }

    /// 设置城市。
    /// 官方文档：<https://core.telegram.org/bots/api#locationaddress>。
    pub fn city(mut self, value: impl Into<String>) -> Self {
        self.city = Some(value.into());
        self
    }

    /// 设置街道。
    /// 官方文档：<https://core.telegram.org/bots/api#locationaddress>。
    pub fn street(mut self, value: impl Into<String>) -> Self {
        self.street = Some(value.into());
        self
    }
}

/// 输入媒体。
/// 官方文档：<https://core.telegram.org/bots/api#inputmedia>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum InputMedia {
    /// 动画。
    Animation(Box<InputMediaAnimation>),
    /// 音频。
    Audio(Box<InputMediaAudio>),
    /// 文档。
    Document(Box<InputMediaDocument>),
    /// 实时图片。
    LivePhoto(Box<InputMediaLivePhoto>),
    /// 图片。
    Photo(Box<InputMediaPhoto>),
    /// 视频。
    Video(Box<InputMediaVideo>),
}

impl From<InputMediaAnimation> for InputMedia {
    fn from(value: InputMediaAnimation) -> Self {
        Self::Animation(Box::new(value))
    }
}

impl From<InputMediaAudio> for InputMedia {
    fn from(value: InputMediaAudio) -> Self {
        Self::Audio(Box::new(value))
    }
}

impl From<InputMediaDocument> for InputMedia {
    fn from(value: InputMediaDocument) -> Self {
        Self::Document(Box::new(value))
    }
}

impl From<InputMediaLivePhoto> for InputMedia {
    fn from(value: InputMediaLivePhoto) -> Self {
        Self::LivePhoto(Box::new(value))
    }
}

impl From<InputMediaPhoto> for InputMedia {
    fn from(value: InputMediaPhoto) -> Self {
        Self::Photo(Box::new(value))
    }
}

impl From<InputMediaVideo> for InputMedia {
    fn from(value: InputMediaVideo) -> Self {
        Self::Video(Box::new(value))
    }
}

impl CollectAttachments for InputMedia {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        match self {
            Self::Animation(value) => value.collect(pointer, attachments),
            Self::Audio(value) => value.collect(pointer, attachments),
            Self::Document(value) => value.collect(pointer, attachments),
            Self::LivePhoto(value) => value.collect(pointer, attachments),
            Self::Photo(value) => value.collect(pointer, attachments),
            Self::Video(value) => value.collect(pointer, attachments),
        }
    }
}

/// 输入媒体动画。
/// 官方文档：<https://core.telegram.org/bots/api#inputmediaanimation>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputMediaAnimation {
    r#type: InputMediaAnimationType,
    /// 媒体内容或待上传文件。
    pub media: InputFile,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 待上传的缩略图。
    pub thumbnail: Option<InputFile>,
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
    /// 宽度（像素）。
    pub width: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 高度（像素）。
    pub height: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 时长（秒）。
    pub duration: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 有剧透。
    pub has_spoiler: Option<bool>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputMediaAnimation {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediaanimation>。
    pub fn new(media: impl Into<InputFile>) -> Self {
        Self {
            r#type: Default::default(),
            media: media.into(),
            thumbnail: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            width: None,
            height: None,
            duration: None,
            has_spoiler: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置待上传的缩略图。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediaanimation>。
    pub fn thumbnail(mut self, value: impl Into<InputFile>) -> Self {
        self.thumbnail = Some(value.into());
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediaanimation>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediaanimation>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediaanimation>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置展示媒体说明上方媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediaanimation>。
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// 设置宽度（像素）。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediaanimation>。
    pub fn width(mut self, value: i64) -> Self {
        self.width = Some(value);
        self
    }

    /// 设置高度（像素）。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediaanimation>。
    pub fn height(mut self, value: i64) -> Self {
        self.height = Some(value);
        self
    }

    /// 设置时长（秒）。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediaanimation>。
    pub fn duration(mut self, value: i64) -> Self {
        self.duration = Some(value);
        self
    }

    /// 设置有剧透。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediaanimation>。
    pub fn has_spoiler(mut self, value: bool) -> Self {
        self.has_spoiler = Some(value);
        self
    }
}

impl CollectAttachments for InputMediaAnimation {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.media.collect(&format!("{pointer}/media"), attachments);
        self.thumbnail
            .collect(&format!("{pointer}/thumbnail"), attachments);
    }
}

/// 输入媒体音频。
/// 官方文档：<https://core.telegram.org/bots/api#inputmediaaudio>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputMediaAudio {
    r#type: InputMediaAudioType,
    /// 媒体内容或待上传文件。
    pub media: InputFile,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 待上传的缩略图。
    pub thumbnail: Option<InputFile>,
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
    /// 时长（秒）。
    pub duration: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 表演者。
    pub performer: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 标题。
    pub title: Option<String>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputMediaAudio {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediaaudio>。
    pub fn new(media: impl Into<InputFile>) -> Self {
        Self {
            r#type: Default::default(),
            media: media.into(),
            thumbnail: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            duration: None,
            performer: None,
            title: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置待上传的缩略图。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediaaudio>。
    pub fn thumbnail(mut self, value: impl Into<InputFile>) -> Self {
        self.thumbnail = Some(value.into());
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediaaudio>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediaaudio>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediaaudio>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置时长（秒）。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediaaudio>。
    pub fn duration(mut self, value: i64) -> Self {
        self.duration = Some(value);
        self
    }

    /// 设置表演者。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediaaudio>。
    pub fn performer(mut self, value: impl Into<String>) -> Self {
        self.performer = Some(value.into());
        self
    }

    /// 设置标题。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediaaudio>。
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }
}

impl CollectAttachments for InputMediaAudio {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.media.collect(&format!("{pointer}/media"), attachments);
        self.thumbnail
            .collect(&format!("{pointer}/thumbnail"), attachments);
    }
}

/// 输入媒体文档。
/// 官方文档：<https://core.telegram.org/bots/api#inputmediadocument>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputMediaDocument {
    r#type: InputMediaDocumentType,
    /// 媒体内容或待上传文件。
    pub media: InputFile,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 待上传的缩略图。
    pub thumbnail: Option<InputFile>,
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
    /// 禁用内容类型检测。
    pub disable_content_type_detection: Option<bool>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputMediaDocument {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediadocument>。
    pub fn new(media: impl Into<InputFile>) -> Self {
        Self {
            r#type: Default::default(),
            media: media.into(),
            thumbnail: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            disable_content_type_detection: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置待上传的缩略图。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediadocument>。
    pub fn thumbnail(mut self, value: impl Into<InputFile>) -> Self {
        self.thumbnail = Some(value.into());
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediadocument>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediadocument>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediadocument>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置禁用内容类型检测。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediadocument>。
    pub fn disable_content_type_detection(mut self, value: bool) -> Self {
        self.disable_content_type_detection = Some(value);
        self
    }
}

impl CollectAttachments for InputMediaDocument {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.media.collect(&format!("{pointer}/media"), attachments);
        self.thumbnail
            .collect(&format!("{pointer}/thumbnail"), attachments);
    }
}

/// 输入媒体链接。
/// 官方文档：<https://core.telegram.org/bots/api#inputmedialink>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputMediaLink {
    r#type: InputMediaLinkType,
    /// 访问地址。
    pub url: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputMediaLink {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmedialink>。
    pub fn new(url: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            url: url.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 输入媒体实时图片。
/// 官方文档：<https://core.telegram.org/bots/api#inputmedialivephoto>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputMediaLivePhoto {
    r#type: InputMediaLivePhotoType,
    /// 媒体内容或待上传文件。
    pub media: InputFile,
    /// 图片。
    pub photo: InputFile,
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
    /// 有剧透。
    pub has_spoiler: Option<bool>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputMediaLivePhoto {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmedialivephoto>。
    pub fn new(media: impl Into<InputFile>, photo: impl Into<InputFile>) -> Self {
        Self {
            r#type: Default::default(),
            media: media.into(),
            photo: photo.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            has_spoiler: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmedialivephoto>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmedialivephoto>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmedialivephoto>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置展示媒体说明上方媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmedialivephoto>。
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// 设置有剧透。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmedialivephoto>。
    pub fn has_spoiler(mut self, value: bool) -> Self {
        self.has_spoiler = Some(value);
        self
    }
}

impl CollectAttachments for InputMediaLivePhoto {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.media.collect(&format!("{pointer}/media"), attachments);
        self.photo.collect(&format!("{pointer}/photo"), attachments);
    }
}

/// 输入媒体位置。
/// 官方文档：<https://core.telegram.org/bots/api#inputmedialocation>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputMediaLocation {
    r#type: InputMediaLocationType,
    /// 纬度。
    pub latitude: f64,
    /// 经度。
    pub longitude: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 水平精度。
    pub horizontal_accuracy: Option<f64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputMediaLocation {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmedialocation>。
    pub fn new(latitude: f64, longitude: f64) -> Self {
        Self {
            r#type: Default::default(),
            latitude,
            longitude,
            horizontal_accuracy: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置水平精度。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmedialocation>。
    pub fn horizontal_accuracy(mut self, value: f64) -> Self {
        self.horizontal_accuracy = Some(value);
        self
    }
}

/// 输入媒体图片。
/// 官方文档：<https://core.telegram.org/bots/api#inputmediaphoto>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputMediaPhoto {
    r#type: InputMediaPhotoType,
    /// 媒体内容或待上传文件。
    pub media: InputFile,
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
    /// 有剧透。
    pub has_spoiler: Option<bool>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputMediaPhoto {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediaphoto>。
    pub fn new(media: impl Into<InputFile>) -> Self {
        Self {
            r#type: Default::default(),
            media: media.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            has_spoiler: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediaphoto>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediaphoto>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediaphoto>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置展示媒体说明上方媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediaphoto>。
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// 设置有剧透。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediaphoto>。
    pub fn has_spoiler(mut self, value: bool) -> Self {
        self.has_spoiler = Some(value);
        self
    }
}

impl CollectAttachments for InputMediaPhoto {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.media.collect(&format!("{pointer}/media"), attachments);
    }
}

/// 输入媒体贴纸。
/// 官方文档：<https://core.telegram.org/bots/api#inputmediasticker>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputMediaSticker {
    r#type: InputMediaStickerType,
    /// 媒体内容或待上传文件。
    pub media: InputFile,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 表情。
    pub emoji: Option<String>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputMediaSticker {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediasticker>。
    pub fn new(media: impl Into<InputFile>) -> Self {
        Self {
            r#type: Default::default(),
            media: media.into(),
            emoji: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置表情。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediasticker>。
    pub fn emoji(mut self, value: impl Into<String>) -> Self {
        self.emoji = Some(value.into());
        self
    }
}

impl CollectAttachments for InputMediaSticker {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.media.collect(&format!("{pointer}/media"), attachments);
    }
}

/// 输入媒体场所。
/// 官方文档：<https://core.telegram.org/bots/api#inputmediavenue>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputMediaVenue {
    r#type: InputMediaVenueType,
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

impl InputMediaVenue {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediavenue>。
    pub fn new(
        latitude: f64,
        longitude: f64,
        title: impl Into<String>,
        address: impl Into<String>,
    ) -> Self {
        Self {
            r#type: Default::default(),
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
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediavenue>。
    pub fn foursquare_id(mut self, value: impl Into<String>) -> Self {
        self.foursquare_id = Some(value.into());
        self
    }

    /// 设置Foursquare类型。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediavenue>。
    pub fn foursquare_type(mut self, value: impl Into<String>) -> Self {
        self.foursquare_type = Some(value.into());
        self
    }

    /// 设置Google地点标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediavenue>。
    pub fn google_place_id(mut self, value: impl Into<String>) -> Self {
        self.google_place_id = Some(value.into());
        self
    }

    /// 设置Google地点类型。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediavenue>。
    pub fn google_place_type(mut self, value: impl Into<String>) -> Self {
        self.google_place_type = Some(value.into());
        self
    }
}

/// 输入媒体视频。
/// 官方文档：<https://core.telegram.org/bots/api#inputmediavideo>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputMediaVideo {
    r#type: InputMediaVideoType,
    /// 媒体内容或待上传文件。
    pub media: InputFile,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 待上传的缩略图。
    pub thumbnail: Option<InputFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 封面。
    pub cover: Option<InputFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 开始时间戳。
    pub start_timestamp: Option<i64>,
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
    /// 宽度（像素）。
    pub width: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 高度（像素）。
    pub height: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 时长（秒）。
    pub duration: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 支持流式播放。
    pub supports_streaming: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 有剧透。
    pub has_spoiler: Option<bool>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputMediaVideo {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediavideo>。
    pub fn new(media: impl Into<InputFile>) -> Self {
        Self {
            r#type: Default::default(),
            media: media.into(),
            thumbnail: None,
            cover: None,
            start_timestamp: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            width: None,
            height: None,
            duration: None,
            supports_streaming: None,
            has_spoiler: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置待上传的缩略图。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediavideo>。
    pub fn thumbnail(mut self, value: impl Into<InputFile>) -> Self {
        self.thumbnail = Some(value.into());
        self
    }

    /// 设置封面。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediavideo>。
    pub fn cover(mut self, value: impl Into<InputFile>) -> Self {
        self.cover = Some(value.into());
        self
    }

    /// 设置开始时间戳。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediavideo>。
    pub fn start_timestamp(mut self, value: i64) -> Self {
        self.start_timestamp = Some(value);
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediavideo>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediavideo>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediavideo>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置展示媒体说明上方媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediavideo>。
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// 设置宽度（像素）。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediavideo>。
    pub fn width(mut self, value: i64) -> Self {
        self.width = Some(value);
        self
    }

    /// 设置高度（像素）。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediavideo>。
    pub fn height(mut self, value: i64) -> Self {
        self.height = Some(value);
        self
    }

    /// 设置时长（秒）。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediavideo>。
    pub fn duration(mut self, value: i64) -> Self {
        self.duration = Some(value);
        self
    }

    /// 设置支持流式播放。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediavideo>。
    pub fn supports_streaming(mut self, value: bool) -> Self {
        self.supports_streaming = Some(value);
        self
    }

    /// 设置有剧透。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediavideo>。
    pub fn has_spoiler(mut self, value: bool) -> Self {
        self.has_spoiler = Some(value);
        self
    }
}

impl CollectAttachments for InputMediaVideo {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.media.collect(&format!("{pointer}/media"), attachments);
        self.thumbnail
            .collect(&format!("{pointer}/thumbnail"), attachments);
        self.cover.collect(&format!("{pointer}/cover"), attachments);
    }
}

/// 输入媒体语音短消息。
/// 官方文档：<https://core.telegram.org/bots/api#inputmediavoicenote>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputMediaVoiceNote {
    r#type: InputMediaVoiceNoteType,
    /// 媒体内容或待上传文件。
    pub media: InputFile,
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
    /// 时长（秒）。
    pub duration: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputMediaVoiceNote {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediavoicenote>。
    pub fn new(media: impl Into<InputFile>) -> Self {
        Self {
            r#type: Default::default(),
            media: media.into(),
            caption: None,
            parse_mode: None,
            caption_entities: None,
            duration: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediavoicenote>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediavoicenote>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediavoicenote>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置时长（秒）。
    /// 官方文档：<https://core.telegram.org/bots/api#inputmediavoicenote>。
    pub fn duration(mut self, value: i64) -> Self {
        self.duration = Some(value);
        self
    }
}

impl CollectAttachments for InputMediaVoiceNote {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.media.collect(&format!("{pointer}/media"), attachments);
    }
}

/// 输入已支付媒体。
/// 官方文档：<https://core.telegram.org/bots/api#inputpaidmedia>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum InputPaidMedia {
    /// 实时图片。
    LivePhoto(Box<InputPaidMediaLivePhoto>),
    /// 图片。
    Photo(Box<InputPaidMediaPhoto>),
    /// 视频。
    Video(Box<InputPaidMediaVideo>),
}

impl From<InputPaidMediaLivePhoto> for InputPaidMedia {
    fn from(value: InputPaidMediaLivePhoto) -> Self {
        Self::LivePhoto(Box::new(value))
    }
}

impl From<InputPaidMediaPhoto> for InputPaidMedia {
    fn from(value: InputPaidMediaPhoto) -> Self {
        Self::Photo(Box::new(value))
    }
}

impl From<InputPaidMediaVideo> for InputPaidMedia {
    fn from(value: InputPaidMediaVideo) -> Self {
        Self::Video(Box::new(value))
    }
}

impl CollectAttachments for InputPaidMedia {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        match self {
            Self::LivePhoto(value) => value.collect(pointer, attachments),
            Self::Photo(value) => value.collect(pointer, attachments),
            Self::Video(value) => value.collect(pointer, attachments),
        }
    }
}

/// 输入已支付媒体实时图片。
/// 官方文档：<https://core.telegram.org/bots/api#inputpaidmedialivephoto>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputPaidMediaLivePhoto {
    r#type: InputPaidMediaLivePhotoType,
    /// 媒体内容或待上传文件。
    pub media: InputFile,
    /// 图片。
    pub photo: InputFile,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputPaidMediaLivePhoto {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputpaidmedialivephoto>。
    pub fn new(media: impl Into<InputFile>, photo: impl Into<InputFile>) -> Self {
        Self {
            r#type: Default::default(),
            media: media.into(),
            photo: photo.into(),
            extra: BTreeMap::new(),
        }
    }
}

impl CollectAttachments for InputPaidMediaLivePhoto {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.media.collect(&format!("{pointer}/media"), attachments);
        self.photo.collect(&format!("{pointer}/photo"), attachments);
    }
}

/// 输入已支付媒体图片。
/// 官方文档：<https://core.telegram.org/bots/api#inputpaidmediaphoto>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputPaidMediaPhoto {
    r#type: InputPaidMediaPhotoType,
    /// 媒体内容或待上传文件。
    pub media: InputFile,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputPaidMediaPhoto {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputpaidmediaphoto>。
    pub fn new(media: impl Into<InputFile>) -> Self {
        Self {
            r#type: Default::default(),
            media: media.into(),
            extra: BTreeMap::new(),
        }
    }
}

impl CollectAttachments for InputPaidMediaPhoto {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.media.collect(&format!("{pointer}/media"), attachments);
    }
}

/// 输入已支付媒体视频。
/// 官方文档：<https://core.telegram.org/bots/api#inputpaidmediavideo>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputPaidMediaVideo {
    r#type: InputPaidMediaVideoType,
    /// 媒体内容或待上传文件。
    pub media: InputFile,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 待上传的缩略图。
    pub thumbnail: Option<InputFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 封面。
    pub cover: Option<InputFile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 开始时间戳。
    pub start_timestamp: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 宽度（像素）。
    pub width: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 高度（像素）。
    pub height: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 时长（秒）。
    pub duration: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 支持流式播放。
    pub supports_streaming: Option<bool>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputPaidMediaVideo {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputpaidmediavideo>。
    pub fn new(media: impl Into<InputFile>) -> Self {
        Self {
            r#type: Default::default(),
            media: media.into(),
            thumbnail: None,
            cover: None,
            start_timestamp: None,
            width: None,
            height: None,
            duration: None,
            supports_streaming: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置待上传的缩略图。
    /// 官方文档：<https://core.telegram.org/bots/api#inputpaidmediavideo>。
    pub fn thumbnail(mut self, value: impl Into<InputFile>) -> Self {
        self.thumbnail = Some(value.into());
        self
    }

    /// 设置封面。
    /// 官方文档：<https://core.telegram.org/bots/api#inputpaidmediavideo>。
    pub fn cover(mut self, value: impl Into<InputFile>) -> Self {
        self.cover = Some(value.into());
        self
    }

    /// 设置开始时间戳。
    /// 官方文档：<https://core.telegram.org/bots/api#inputpaidmediavideo>。
    pub fn start_timestamp(mut self, value: i64) -> Self {
        self.start_timestamp = Some(value);
        self
    }

    /// 设置宽度（像素）。
    /// 官方文档：<https://core.telegram.org/bots/api#inputpaidmediavideo>。
    pub fn width(mut self, value: i64) -> Self {
        self.width = Some(value);
        self
    }

    /// 设置高度（像素）。
    /// 官方文档：<https://core.telegram.org/bots/api#inputpaidmediavideo>。
    pub fn height(mut self, value: i64) -> Self {
        self.height = Some(value);
        self
    }

    /// 设置时长（秒）。
    /// 官方文档：<https://core.telegram.org/bots/api#inputpaidmediavideo>。
    pub fn duration(mut self, value: i64) -> Self {
        self.duration = Some(value);
        self
    }

    /// 设置支持流式播放。
    /// 官方文档：<https://core.telegram.org/bots/api#inputpaidmediavideo>。
    pub fn supports_streaming(mut self, value: bool) -> Self {
        self.supports_streaming = Some(value);
        self
    }
}

impl CollectAttachments for InputPaidMediaVideo {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.media.collect(&format!("{pointer}/media"), attachments);
        self.thumbnail
            .collect(&format!("{pointer}/thumbnail"), attachments);
        self.cover.collect(&format!("{pointer}/cover"), attachments);
    }
}

/// 输入资料图片。
/// 官方文档：<https://core.telegram.org/bots/api#inputprofilephoto>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum InputProfilePhoto {
    /// 静态。
    Static(Box<InputProfilePhotoStatic>),
    /// 动态。
    Animated(Box<InputProfilePhotoAnimated>),
}

impl From<InputProfilePhotoStatic> for InputProfilePhoto {
    fn from(value: InputProfilePhotoStatic) -> Self {
        Self::Static(Box::new(value))
    }
}

impl From<InputProfilePhotoAnimated> for InputProfilePhoto {
    fn from(value: InputProfilePhotoAnimated) -> Self {
        Self::Animated(Box::new(value))
    }
}

impl CollectAttachments for InputProfilePhoto {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        match self {
            Self::Static(value) => value.collect(pointer, attachments),
            Self::Animated(value) => value.collect(pointer, attachments),
        }
    }
}

/// 输入资料图片静态。
/// 官方文档：<https://core.telegram.org/bots/api#inputprofilephotostatic>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputProfilePhotoStatic {
    r#type: InputProfilePhotoStaticType,
    /// 图片。
    pub photo: InputFile,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputProfilePhotoStatic {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputprofilephotostatic>。
    pub fn new(photo: impl Into<InputFile>) -> Self {
        Self {
            r#type: Default::default(),
            photo: photo.into(),
            extra: BTreeMap::new(),
        }
    }
}

impl CollectAttachments for InputProfilePhotoStatic {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.photo.collect(&format!("{pointer}/photo"), attachments);
    }
}

/// 输入资料图片动态。
/// 官方文档：<https://core.telegram.org/bots/api#inputprofilephotoanimated>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputProfilePhotoAnimated {
    r#type: InputProfilePhotoAnimatedType,
    /// 动画。
    pub animation: InputFile,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 主帧时间戳。
    pub main_frame_timestamp: Option<f64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputProfilePhotoAnimated {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputprofilephotoanimated>。
    pub fn new(animation: impl Into<InputFile>) -> Self {
        Self {
            r#type: Default::default(),
            animation: animation.into(),
            main_frame_timestamp: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置主帧时间戳。
    /// 官方文档：<https://core.telegram.org/bots/api#inputprofilephotoanimated>。
    pub fn main_frame_timestamp(mut self, value: f64) -> Self {
        self.main_frame_timestamp = Some(value);
        self
    }
}

impl CollectAttachments for InputProfilePhotoAnimated {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.animation
            .collect(&format!("{pointer}/animation"), attachments);
    }
}

/// 富文本消息媒体。
/// 官方文档：<https://core.telegram.org/bots/api#inputrichmessagemedia>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RichMessageMedia {
    /// 输入媒体动画。
    InputMediaAnimation(Box<InputMediaAnimation>),
    /// 输入媒体音频。
    InputMediaAudio(Box<InputMediaAudio>),
    /// 输入媒体文档。
    InputMediaDocument(Box<InputMediaDocument>),
    /// 输入媒体图片。
    InputMediaPhoto(Box<InputMediaPhoto>),
    /// 输入媒体视频。
    InputMediaVideo(Box<InputMediaVideo>),
    /// 输入媒体语音短消息。
    InputMediaVoiceNote(Box<InputMediaVoiceNote>),
}

impl From<InputMediaAnimation> for RichMessageMedia {
    fn from(value: InputMediaAnimation) -> Self {
        Self::InputMediaAnimation(Box::new(value))
    }
}

impl From<InputMediaAudio> for RichMessageMedia {
    fn from(value: InputMediaAudio) -> Self {
        Self::InputMediaAudio(Box::new(value))
    }
}

impl From<InputMediaDocument> for RichMessageMedia {
    fn from(value: InputMediaDocument) -> Self {
        Self::InputMediaDocument(Box::new(value))
    }
}

impl From<InputMediaPhoto> for RichMessageMedia {
    fn from(value: InputMediaPhoto) -> Self {
        Self::InputMediaPhoto(Box::new(value))
    }
}

impl From<InputMediaVideo> for RichMessageMedia {
    fn from(value: InputMediaVideo) -> Self {
        Self::InputMediaVideo(Box::new(value))
    }
}

impl From<InputMediaVoiceNote> for RichMessageMedia {
    fn from(value: InputMediaVoiceNote) -> Self {
        Self::InputMediaVoiceNote(Box::new(value))
    }
}

impl CollectAttachments for RichMessageMedia {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        match self {
            Self::InputMediaAnimation(value) => value.collect(pointer, attachments),
            Self::InputMediaAudio(value) => value.collect(pointer, attachments),
            Self::InputMediaDocument(value) => value.collect(pointer, attachments),
            Self::InputMediaPhoto(value) => value.collect(pointer, attachments),
            Self::InputMediaVideo(value) => value.collect(pointer, attachments),
            Self::InputMediaVoiceNote(value) => value.collect(pointer, attachments),
        }
    }
}

/// Album媒体。
/// 官方文档：<https://core.telegram.org/bots/api#sendmediagroup>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum AlbumMedia {
    /// 输入媒体音频。
    InputMediaAudio(Box<InputMediaAudio>),
    /// 输入媒体文档。
    InputMediaDocument(Box<InputMediaDocument>),
    /// 输入媒体实时图片。
    InputMediaLivePhoto(Box<InputMediaLivePhoto>),
    /// 输入媒体图片。
    InputMediaPhoto(Box<InputMediaPhoto>),
    /// 输入媒体视频。
    InputMediaVideo(Box<InputMediaVideo>),
}

impl From<InputMediaAudio> for AlbumMedia {
    fn from(value: InputMediaAudio) -> Self {
        Self::InputMediaAudio(Box::new(value))
    }
}

impl From<InputMediaDocument> for AlbumMedia {
    fn from(value: InputMediaDocument) -> Self {
        Self::InputMediaDocument(Box::new(value))
    }
}

impl From<InputMediaLivePhoto> for AlbumMedia {
    fn from(value: InputMediaLivePhoto) -> Self {
        Self::InputMediaLivePhoto(Box::new(value))
    }
}

impl From<InputMediaPhoto> for AlbumMedia {
    fn from(value: InputMediaPhoto) -> Self {
        Self::InputMediaPhoto(Box::new(value))
    }
}

impl From<InputMediaVideo> for AlbumMedia {
    fn from(value: InputMediaVideo) -> Self {
        Self::InputMediaVideo(Box::new(value))
    }
}

impl CollectAttachments for AlbumMedia {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        match self {
            Self::InputMediaAudio(value) => value.collect(pointer, attachments),
            Self::InputMediaDocument(value) => value.collect(pointer, attachments),
            Self::InputMediaLivePhoto(value) => value.collect(pointer, attachments),
            Self::InputMediaPhoto(value) => value.collect(pointer, attachments),
            Self::InputMediaVideo(value) => value.collect(pointer, attachments),
        }
    }
}

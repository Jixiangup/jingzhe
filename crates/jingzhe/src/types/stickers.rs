use crate::files::CollectAttachments;
use crate::{Attachment, File, InputFile, PhotoSize};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// 贴纸。
/// 官方文档：<https://core.telegram.org/bots/api#sticker>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Sticker {
    /// 可复用的文件标识符。
    pub file_id: String,
    /// 稳定文件标识符，不能用于下载或复用。
    pub file_unique_id: String,
    /// 对象类型。
    pub r#type: String,
    /// 宽度（像素）。
    pub width: i64,
    /// 高度（像素）。
    pub height: i64,
    /// 是否动态。
    pub is_animated: bool,
    /// 是否视频。
    pub is_video: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 待上传的缩略图。
    pub thumbnail: Option<Box<PhotoSize>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 表情。
    pub emoji: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 设置名称。
    pub set_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Premium动画。
    pub premium_animation: Option<Box<File>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 蒙版位置。
    pub mask_position: Option<Box<MaskPosition>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 自定义表情标识符。
    pub custom_emoji_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 需要重绘。
    pub needs_repainting: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文件大小（字节）。
    pub file_size: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl Sticker {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#sticker>。
    pub fn new(
        file_id: impl Into<String>,
        file_unique_id: impl Into<String>,
        r#type: impl Into<String>,
        width: i64,
        height: i64,
        is_animated: bool,
        is_video: bool,
    ) -> Self {
        Self {
            file_id: file_id.into(),
            file_unique_id: file_unique_id.into(),
            r#type: r#type.into(),
            width,
            height,
            is_animated,
            is_video,
            thumbnail: None,
            emoji: None,
            set_name: None,
            premium_animation: None,
            mask_position: None,
            custom_emoji_id: None,
            needs_repainting: None,
            file_size: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置待上传的缩略图。
    /// 官方文档：<https://core.telegram.org/bots/api#sticker>。
    pub fn thumbnail(mut self, value: impl Into<PhotoSize>) -> Self {
        self.thumbnail = Some(Box::new(value.into()));
        self
    }

    /// 设置表情。
    /// 官方文档：<https://core.telegram.org/bots/api#sticker>。
    pub fn emoji(mut self, value: impl Into<String>) -> Self {
        self.emoji = Some(value.into());
        self
    }

    /// 设置设置名称。
    /// 官方文档：<https://core.telegram.org/bots/api#sticker>。
    pub fn set_name(mut self, value: impl Into<String>) -> Self {
        self.set_name = Some(value.into());
        self
    }

    /// 设置Premium动画。
    /// 官方文档：<https://core.telegram.org/bots/api#sticker>。
    pub fn premium_animation(mut self, value: impl Into<File>) -> Self {
        self.premium_animation = Some(Box::new(value.into()));
        self
    }

    /// 设置蒙版位置。
    /// 官方文档：<https://core.telegram.org/bots/api#sticker>。
    pub fn mask_position(mut self, value: impl Into<MaskPosition>) -> Self {
        self.mask_position = Some(Box::new(value.into()));
        self
    }

    /// 设置自定义表情标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sticker>。
    pub fn custom_emoji_id(mut self, value: impl Into<String>) -> Self {
        self.custom_emoji_id = Some(value.into());
        self
    }

    /// 设置需要重绘。
    /// 官方文档：<https://core.telegram.org/bots/api#sticker>。
    pub fn needs_repainting(mut self, value: bool) -> Self {
        self.needs_repainting = Some(value);
        self
    }

    /// 设置文件大小（字节）。
    /// 官方文档：<https://core.telegram.org/bots/api#sticker>。
    pub fn file_size(mut self, value: i64) -> Self {
        self.file_size = Some(value);
        self
    }
}

/// 贴纸集。
/// 官方文档：<https://core.telegram.org/bots/api#stickerset>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StickerSet {
    /// 名称。
    pub name: String,
    /// 标题。
    pub title: String,
    /// 贴纸类型。
    pub sticker_type: String,
    /// 贴纸。
    pub stickers: Vec<Sticker>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 待上传的缩略图。
    pub thumbnail: Option<Box<PhotoSize>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl StickerSet {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#stickerset>。
    pub fn new(
        name: impl Into<String>,
        title: impl Into<String>,
        sticker_type: impl Into<String>,
        stickers: impl Into<Vec<Sticker>>,
    ) -> Self {
        Self {
            name: name.into(),
            title: title.into(),
            sticker_type: sticker_type.into(),
            stickers: stickers.into(),
            thumbnail: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置待上传的缩略图。
    /// 官方文档：<https://core.telegram.org/bots/api#stickerset>。
    pub fn thumbnail(mut self, value: impl Into<PhotoSize>) -> Self {
        self.thumbnail = Some(Box::new(value.into()));
        self
    }
}

/// 蒙版位置。
/// 官方文档：<https://core.telegram.org/bots/api#maskposition>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MaskPosition {
    /// 点。
    pub point: String,
    /// 横向偏移。
    pub x_shift: f64,
    /// 纵向偏移。
    pub y_shift: f64,
    /// 缩放。
    pub scale: f64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl MaskPosition {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#maskposition>。
    pub fn new(point: impl Into<String>, x_shift: f64, y_shift: f64, scale: f64) -> Self {
        Self {
            point: point.into(),
            x_shift,
            y_shift,
            scale,
            extra: BTreeMap::new(),
        }
    }
}

/// 输入贴纸。
/// 官方文档：<https://core.telegram.org/bots/api#inputsticker>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputSticker {
    /// 贴纸。
    pub sticker: InputFile,
    /// 格式。
    pub format: String,
    /// 表情列表。
    pub emoji_list: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 蒙版位置。
    pub mask_position: Option<Box<MaskPosition>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 关键词。
    pub keywords: Option<Vec<String>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputSticker {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputsticker>。
    pub fn new(
        sticker: impl Into<InputFile>,
        format: impl Into<String>,
        emoji_list: impl Into<Vec<String>>,
    ) -> Self {
        Self {
            sticker: sticker.into(),
            format: format.into(),
            emoji_list: emoji_list.into(),
            mask_position: None,
            keywords: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置蒙版位置。
    /// 官方文档：<https://core.telegram.org/bots/api#inputsticker>。
    pub fn mask_position(mut self, value: impl Into<MaskPosition>) -> Self {
        self.mask_position = Some(Box::new(value.into()));
        self
    }

    /// 设置关键词。
    /// 官方文档：<https://core.telegram.org/bots/api#inputsticker>。
    pub fn keywords(mut self, value: impl Into<Vec<String>>) -> Self {
        self.keywords = Some(value.into());
        self
    }
}

impl CollectAttachments for InputSticker {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.sticker
            .collect(&format!("{pointer}/sticker"), attachments);
    }
}

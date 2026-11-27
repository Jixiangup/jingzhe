use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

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
    pub thumbnail: Option<PhotoSize>,
    /// 原始文件名。
    pub file_name: Option<String>,
    /// MIME 类型。
    pub mime_type: Option<String>,
    /// 字节大小。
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
    pub thumbnail: Option<PhotoSize>,
    /// 原始文件名。
    pub file_name: Option<String>,
    /// MIME 类型。
    pub mime_type: Option<String>,
    /// 字节大小。
    pub file_size: Option<u64>,
    /// 未来新增字段。
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

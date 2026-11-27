use std::{fmt, path::PathBuf, sync::Arc};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Download metadata shared by the ergonomic and complete protocol models.
pub trait DownloadFile {
    /// The relative path returned by getFile, if available.
    fn download_path(&self) -> Option<&str>;

    /// The advertised file size, if available.
    fn download_size(&self) -> Option<u64>;
}

impl DownloadFile for crate::File {
    fn download_path(&self) -> Option<&str> {
        self.file_path.as_deref()
    }
    fn download_size(&self) -> Option<u64> {
        self.file_size
    }
}

impl DownloadFile for crate::api::File {
    fn download_path(&self) -> Option<&str> {
        self.file_path.as_deref()
    }
    fn download_size(&self) -> Option<u64> {
        self.file_size.and_then(|size| u64::try_from(size).ok())
    }
}

/// Telegram 文件来源，构造时不会读取磁盘或访问网络。
/// 官方文档：<https://core.telegram.org/bots/api#sending-files>。
#[derive(Clone, PartialEq)]
pub enum InputFile {
    /// 复用 Telegram 文件 ID。
    FileId(String),
    /// 由 Telegram 下载的 HTTP/HTTPS 地址。
    Url(String),
    /// 在显式异步请求时上传内存中的文件。
    Bytes {
        /// 文件名。
        filename: String,
        /// 文件内容，多次使用时共享内存。
        data: Arc<Vec<u8>>,
    },
    /// 在显式异步请求时有界读取并上传本地文件。
    Path(PathBuf),
}

/// A local file attached at a JSON pointer in a multipart request.
///
/// Custom requests can return these from [`crate::Request::attachments`].
/// The pointer identifies the string that will become an `attach://` reference.
#[derive(Debug)]
pub struct Attachment<'a> {
    pub(crate) pointer: Option<String>,
    pub(crate) file: &'a InputFile,
}

impl<'a> Attachment<'a> {
    /// Attach a local file at an RFC 6901 JSON pointer, for example `/media/0/media`.
    pub fn at(pointer: impl Into<String>, file: &'a InputFile) -> Self {
        Self {
            pointer: Some(pointer.into()),
            file,
        }
    }

    pub(crate) fn legacy(file: &'a InputFile) -> Self {
        Self {
            pointer: None,
            file,
        }
    }
}

impl<'de> Deserialize<'de> for InputFile {
    fn deserialize<DeserializerType: Deserializer<'de>>(
        deserializer: DeserializerType,
    ) -> Result<Self, DeserializerType::Error> {
        let value = String::deserialize(deserializer)?;
        if value.starts_with("https://") || value.starts_with("http://") {
            Ok(Self::Url(value))
        } else {
            Ok(Self::FileId(value))
        }
    }
}

impl InputFile {
    /// 使用已有文件 ID。
    /// 官方文档：<https://core.telegram.org/bots/api#sending-files>。
    pub fn file_id(value: impl Into<String>) -> Self {
        Self::FileId(value.into())
    }

    /// 指定由 Telegram 下载的 URL。
    /// 官方文档：<https://core.telegram.org/bots/api#sending-files>。
    pub fn url(value: impl Into<String>) -> Self {
        Self::Url(value.into())
    }

    /// 保存待上传字节；文件大小在请求前校验。
    /// 官方文档：<https://core.telegram.org/bots/api#sending-files>。
    pub fn bytes(filename: impl Into<String>, data: impl Into<Vec<u8>>) -> Self {
        Self::Bytes {
            filename: filename.into(),
            data: Arc::new(data.into()),
        }
    }

    /// 保存本地路径；文件直到显式请求时才读取。
    /// 官方文档：<https://core.telegram.org/bots/api#sending-files>。
    pub fn path(path: impl Into<PathBuf>) -> Self {
        Self::Path(path.into())
    }

    pub(crate) fn is_upload(&self) -> bool {
        matches!(self, Self::Bytes { .. } | Self::Path(_))
    }
}

impl From<String> for InputFile {
    fn from(value: String) -> Self {
        Self::FileId(value)
    }
}

impl From<&str> for InputFile {
    fn from(value: &str) -> Self {
        Self::FileId(value.into())
    }
}

impl Serialize for InputFile {
    fn serialize<SerializerType: Serializer>(
        &self,
        serializer: SerializerType,
    ) -> Result<SerializerType::Ok, SerializerType::Error> {
        match self {
            Self::FileId(value) | Self::Url(value) => serializer.serialize_str(value),
            Self::Bytes { .. } | Self::Path(_) => serializer.serialize_str("attach://file"),
        }
    }
}

impl fmt::Debug for InputFile {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::FileId(_) => formatter.write_str("InputFile::FileId(..)"),
            Self::Url(_) => formatter.write_str("InputFile::Url(..)"),
            Self::Path(_) => formatter.write_str("InputFile::Path(..)"),
            Self::Bytes { data, .. } => formatter
                .debug_struct("InputFile::Bytes")
                .field("size", &data.len())
                .finish_non_exhaustive(),
        }
    }
}

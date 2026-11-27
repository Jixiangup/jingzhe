use super::tags::{
    PassportElementErrorDataFieldSource, PassportElementErrorFileSource,
    PassportElementErrorFilesSource, PassportElementErrorFrontSideSource,
    PassportElementErrorReverseSideSource, PassportElementErrorSelfieSource,
    PassportElementErrorTranslationFileSource, PassportElementErrorTranslationFilesSource,
    PassportElementErrorUnspecifiedSource,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// Passport数据。
/// 官方文档：<https://core.telegram.org/bots/api#passportdata>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PassportData {
    /// 业务数据。
    pub data: Vec<EncryptedPassportElement>,
    /// 凭据。
    pub credentials: Box<EncryptedCredentials>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl PassportData {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#passportdata>。
    pub fn new(
        data: impl Into<Vec<EncryptedPassportElement>>,
        credentials: impl Into<EncryptedCredentials>,
    ) -> Self {
        Self {
            data: data.into(),
            credentials: Box::new(credentials.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// Passport文件。
/// 官方文档：<https://core.telegram.org/bots/api#passportfile>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PassportFile {
    /// 可复用的文件标识符。
    pub file_id: String,
    /// 稳定文件标识符，不能用于下载或复用。
    pub file_unique_id: String,
    /// 文件大小（字节）。
    pub file_size: i64,
    /// 文件日期。
    pub file_date: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl PassportFile {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#passportfile>。
    pub fn new(
        file_id: impl Into<String>,
        file_unique_id: impl Into<String>,
        file_size: i64,
        file_date: i64,
    ) -> Self {
        Self {
            file_id: file_id.into(),
            file_unique_id: file_unique_id.into(),
            file_size,
            file_date,
            extra: BTreeMap::new(),
        }
    }
}

/// 加密Passport元素。
/// 官方文档：<https://core.telegram.org/bots/api#encryptedpassportelement>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EncryptedPassportElement {
    /// 对象类型。
    pub r#type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 业务数据。
    pub data: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 电话号码。
    pub phone_number: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 邮箱。
    pub email: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文件。
    pub files: Option<Vec<PassportFile>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 正面侧面。
    pub front_side: Option<Box<PassportFile>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 背面侧面。
    pub reverse_side: Option<Box<PassportFile>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 自拍。
    pub selfie: Option<Box<PassportFile>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 翻译。
    pub translation: Option<Vec<PassportFile>>,
    /// 哈希。
    pub hash: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl EncryptedPassportElement {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#encryptedpassportelement>。
    pub fn new(r#type: impl Into<String>, hash: impl Into<String>) -> Self {
        Self {
            r#type: r#type.into(),
            data: None,
            phone_number: None,
            email: None,
            files: None,
            front_side: None,
            reverse_side: None,
            selfie: None,
            translation: None,
            hash: hash.into(),
            extra: BTreeMap::new(),
        }
    }

    /// 设置业务数据。
    /// 官方文档：<https://core.telegram.org/bots/api#encryptedpassportelement>。
    pub fn data(mut self, value: impl Into<String>) -> Self {
        self.data = Some(value.into());
        self
    }

    /// 设置电话号码。
    /// 官方文档：<https://core.telegram.org/bots/api#encryptedpassportelement>。
    pub fn phone_number(mut self, value: impl Into<String>) -> Self {
        self.phone_number = Some(value.into());
        self
    }

    /// 设置邮箱。
    /// 官方文档：<https://core.telegram.org/bots/api#encryptedpassportelement>。
    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    /// 设置文件。
    /// 官方文档：<https://core.telegram.org/bots/api#encryptedpassportelement>。
    pub fn files(mut self, value: impl Into<Vec<PassportFile>>) -> Self {
        self.files = Some(value.into());
        self
    }

    /// 设置正面侧面。
    /// 官方文档：<https://core.telegram.org/bots/api#encryptedpassportelement>。
    pub fn front_side(mut self, value: impl Into<PassportFile>) -> Self {
        self.front_side = Some(Box::new(value.into()));
        self
    }

    /// 设置背面侧面。
    /// 官方文档：<https://core.telegram.org/bots/api#encryptedpassportelement>。
    pub fn reverse_side(mut self, value: impl Into<PassportFile>) -> Self {
        self.reverse_side = Some(Box::new(value.into()));
        self
    }

    /// 设置自拍。
    /// 官方文档：<https://core.telegram.org/bots/api#encryptedpassportelement>。
    pub fn selfie(mut self, value: impl Into<PassportFile>) -> Self {
        self.selfie = Some(Box::new(value.into()));
        self
    }

    /// 设置翻译。
    /// 官方文档：<https://core.telegram.org/bots/api#encryptedpassportelement>。
    pub fn translation(mut self, value: impl Into<Vec<PassportFile>>) -> Self {
        self.translation = Some(value.into());
        self
    }
}

/// 加密凭据。
/// 官方文档：<https://core.telegram.org/bots/api#encryptedcredentials>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EncryptedCredentials {
    /// 业务数据。
    pub data: String,
    /// 哈希。
    pub hash: String,
    /// 密钥。
    pub secret: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl EncryptedCredentials {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#encryptedcredentials>。
    pub fn new(
        data: impl Into<String>,
        hash: impl Into<String>,
        secret: impl Into<String>,
    ) -> Self {
        Self {
            data: data.into(),
            hash: hash.into(),
            secret: secret.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// Passport元素错误。
/// 官方文档：<https://core.telegram.org/bots/api#passportelementerror>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum PassportElementError {
    /// 数据字段。
    DataField(Box<PassportElementErrorDataField>),
    /// 正面侧面。
    FrontSide(Box<PassportElementErrorFrontSide>),
    /// 背面侧面。
    ReverseSide(Box<PassportElementErrorReverseSide>),
    /// 自拍。
    Selfie(Box<PassportElementErrorSelfie>),
    /// 文件。
    File(Box<PassportElementErrorFile>),
    /// 文件。
    Files(Box<PassportElementErrorFiles>),
    /// 翻译文件。
    TranslationFile(Box<PassportElementErrorTranslationFile>),
    /// 翻译文件。
    TranslationFiles(Box<PassportElementErrorTranslationFiles>),
    /// 未指定。
    Unspecified(Box<PassportElementErrorUnspecified>),
}

impl From<PassportElementErrorDataField> for PassportElementError {
    fn from(value: PassportElementErrorDataField) -> Self {
        Self::DataField(Box::new(value))
    }
}

impl From<PassportElementErrorFrontSide> for PassportElementError {
    fn from(value: PassportElementErrorFrontSide) -> Self {
        Self::FrontSide(Box::new(value))
    }
}

impl From<PassportElementErrorReverseSide> for PassportElementError {
    fn from(value: PassportElementErrorReverseSide) -> Self {
        Self::ReverseSide(Box::new(value))
    }
}

impl From<PassportElementErrorSelfie> for PassportElementError {
    fn from(value: PassportElementErrorSelfie) -> Self {
        Self::Selfie(Box::new(value))
    }
}

impl From<PassportElementErrorFile> for PassportElementError {
    fn from(value: PassportElementErrorFile) -> Self {
        Self::File(Box::new(value))
    }
}

impl From<PassportElementErrorFiles> for PassportElementError {
    fn from(value: PassportElementErrorFiles) -> Self {
        Self::Files(Box::new(value))
    }
}

impl From<PassportElementErrorTranslationFile> for PassportElementError {
    fn from(value: PassportElementErrorTranslationFile) -> Self {
        Self::TranslationFile(Box::new(value))
    }
}

impl From<PassportElementErrorTranslationFiles> for PassportElementError {
    fn from(value: PassportElementErrorTranslationFiles) -> Self {
        Self::TranslationFiles(Box::new(value))
    }
}

impl From<PassportElementErrorUnspecified> for PassportElementError {
    fn from(value: PassportElementErrorUnspecified) -> Self {
        Self::Unspecified(Box::new(value))
    }
}

/// Passport元素错误数据字段。
/// 官方文档：<https://core.telegram.org/bots/api#passportelementerrordatafield>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PassportElementErrorDataField {
    source: PassportElementErrorDataFieldSource,
    /// 对象类型。
    pub r#type: String,
    /// 字段名称。
    pub field_name: String,
    /// 数据哈希。
    pub data_hash: String,
    /// 消息。
    pub message: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl PassportElementErrorDataField {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#passportelementerrordatafield>。
    pub fn new(
        r#type: impl Into<String>,
        field_name: impl Into<String>,
        data_hash: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            source: Default::default(),
            r#type: r#type.into(),
            field_name: field_name.into(),
            data_hash: data_hash.into(),
            message: message.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// Passport元素错误正面侧面。
/// 官方文档：<https://core.telegram.org/bots/api#passportelementerrorfrontside>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PassportElementErrorFrontSide {
    source: PassportElementErrorFrontSideSource,
    /// 对象类型。
    pub r#type: String,
    /// 文件哈希。
    pub file_hash: String,
    /// 消息。
    pub message: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl PassportElementErrorFrontSide {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#passportelementerrorfrontside>。
    pub fn new(
        r#type: impl Into<String>,
        file_hash: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            source: Default::default(),
            r#type: r#type.into(),
            file_hash: file_hash.into(),
            message: message.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// Passport元素错误背面侧面。
/// 官方文档：<https://core.telegram.org/bots/api#passportelementerrorreverseside>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PassportElementErrorReverseSide {
    source: PassportElementErrorReverseSideSource,
    /// 对象类型。
    pub r#type: String,
    /// 文件哈希。
    pub file_hash: String,
    /// 消息。
    pub message: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl PassportElementErrorReverseSide {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#passportelementerrorreverseside>。
    pub fn new(
        r#type: impl Into<String>,
        file_hash: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            source: Default::default(),
            r#type: r#type.into(),
            file_hash: file_hash.into(),
            message: message.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// Passport元素错误自拍。
/// 官方文档：<https://core.telegram.org/bots/api#passportelementerrorselfie>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PassportElementErrorSelfie {
    source: PassportElementErrorSelfieSource,
    /// 对象类型。
    pub r#type: String,
    /// 文件哈希。
    pub file_hash: String,
    /// 消息。
    pub message: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl PassportElementErrorSelfie {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#passportelementerrorselfie>。
    pub fn new(
        r#type: impl Into<String>,
        file_hash: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            source: Default::default(),
            r#type: r#type.into(),
            file_hash: file_hash.into(),
            message: message.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// Passport元素错误文件。
/// 官方文档：<https://core.telegram.org/bots/api#passportelementerrorfile>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PassportElementErrorFile {
    source: PassportElementErrorFileSource,
    /// 对象类型。
    pub r#type: String,
    /// 文件哈希。
    pub file_hash: String,
    /// 消息。
    pub message: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl PassportElementErrorFile {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#passportelementerrorfile>。
    pub fn new(
        r#type: impl Into<String>,
        file_hash: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            source: Default::default(),
            r#type: r#type.into(),
            file_hash: file_hash.into(),
            message: message.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// Passport元素错误文件。
/// 官方文档：<https://core.telegram.org/bots/api#passportelementerrorfiles>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PassportElementErrorFiles {
    source: PassportElementErrorFilesSource,
    /// 对象类型。
    pub r#type: String,
    /// 文件哈希列表。
    pub file_hashes: Vec<String>,
    /// 消息。
    pub message: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl PassportElementErrorFiles {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#passportelementerrorfiles>。
    pub fn new(
        r#type: impl Into<String>,
        file_hashes: impl Into<Vec<String>>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            source: Default::default(),
            r#type: r#type.into(),
            file_hashes: file_hashes.into(),
            message: message.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// Passport元素错误翻译文件。
/// 官方文档：<https://core.telegram.org/bots/api#passportelementerrortranslationfile>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PassportElementErrorTranslationFile {
    source: PassportElementErrorTranslationFileSource,
    /// 对象类型。
    pub r#type: String,
    /// 文件哈希。
    pub file_hash: String,
    /// 消息。
    pub message: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl PassportElementErrorTranslationFile {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#passportelementerrortranslationfile>。
    pub fn new(
        r#type: impl Into<String>,
        file_hash: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            source: Default::default(),
            r#type: r#type.into(),
            file_hash: file_hash.into(),
            message: message.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// Passport元素错误翻译文件。
/// 官方文档：<https://core.telegram.org/bots/api#passportelementerrortranslationfiles>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PassportElementErrorTranslationFiles {
    source: PassportElementErrorTranslationFilesSource,
    /// 对象类型。
    pub r#type: String,
    /// 文件哈希列表。
    pub file_hashes: Vec<String>,
    /// 消息。
    pub message: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl PassportElementErrorTranslationFiles {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#passportelementerrortranslationfiles>。
    pub fn new(
        r#type: impl Into<String>,
        file_hashes: impl Into<Vec<String>>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            source: Default::default(),
            r#type: r#type.into(),
            file_hashes: file_hashes.into(),
            message: message.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// Passport元素错误未指定。
/// 官方文档：<https://core.telegram.org/bots/api#passportelementerrorunspecified>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PassportElementErrorUnspecified {
    source: PassportElementErrorUnspecifiedSource,
    /// 对象类型。
    pub r#type: String,
    /// 元素哈希。
    pub element_hash: String,
    /// 消息。
    pub message: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl PassportElementErrorUnspecified {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#passportelementerrorunspecified>。
    pub fn new(
        r#type: impl Into<String>,
        element_hash: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            source: Default::default(),
            r#type: r#type.into(),
            element_hash: element_hash.into(),
            message: message.into(),
            extra: BTreeMap::new(),
        }
    }
}

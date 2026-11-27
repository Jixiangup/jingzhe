use crate::{Method, PassportElementError, Request};
use serde::{Deserialize, Serialize};

/// 设置Passport数据错误请求。
/// 官方文档：<https://core.telegram.org/bots/api#setpassportdataerrors>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SetPassportDataErrors {
    /// 用户标识符。
    user_id: i64,
    /// 错误。
    errors: Vec<PassportElementError>,
}

impl std::fmt::Debug for SetPassportDataErrors {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetPassportDataErrors")
            .finish_non_exhaustive()
    }
}

impl SetPassportDataErrors {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setpassportdataerrors>。
    pub fn new(user_id: i64, errors: impl Into<Vec<PassportElementError>>) -> Self {
        Self {
            user_id,
            errors: errors.into(),
        }
    }
}

impl Request for SetPassportDataErrors {
    type Response = bool;
    const METHOD: Method = Method::SetPassportDataErrors;
}

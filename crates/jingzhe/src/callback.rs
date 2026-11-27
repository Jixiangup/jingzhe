use std::sync::Arc;

use serde::Serialize;

use crate::{AnswerCallbackQuery, ApiClient, CallbackQuery, Error, Result};

/// 类型化回调数据的编码和匹配约定。
///
/// 派生宏默认使用 `类型名:1:变体名:JSON元组`；无字段变体的载荷为 `null`。
/// 可用 `callback_data(namespace = "pages", version = 2)` 固定协议并升级版本。
/// 修改类型名、变体名或字段顺序会改变线协议，应增加版本使已有按钮明确失效。
/// 官方限制：<https://core.telegram.org/bots/api#inlinekeyboardbutton>。
pub trait CallbackData: Sized + Send + Sync + 'static {
    /// 回调命名空间；派生宏默认使用枚举名，可用 callback_data 属性固定。
    fn namespace() -> &'static str {
        std::any::type_name::<Self>()
    }

    /// 编码版本，用于区分结构升级前后的按钮。
    fn version() -> u16 {
        1
    }

    /// 编码并检查 1–64 字节限制；不产生网络请求。
    fn encode(&self) -> Result<String>;

    /// 解码匹配的数据；其他命名空间返回 `None`，损坏或过期数据返回错误。
    fn decode(data: &str) -> Result<Option<Self>>;
}

/// 可以传给内联按钮的原始或类型化数据。
pub trait IntoCallbackData {
    /// 编码并校验数据；错误会由后续请求返回。
    fn into_callback_data(self) -> Result<String>;
}

impl<Data: CallbackData> IntoCallbackData for Data {
    fn into_callback_data(self) -> Result<String> {
        self.encode()
    }
}

impl IntoCallbackData for String {
    fn into_callback_data(self) -> Result<String> {
        validate_callback(self)
    }
}

impl IntoCallbackData for &str {
    fn into_callback_data(self) -> Result<String> {
        validate_callback(self.into())
    }
}

/// 回调专属提取器，包含类型化数据及回答回调的能力。
pub struct Callback<Data> {
    pub(crate) data: Data,
    pub(crate) query: Arc<CallbackQuery>,
    pub(crate) client: Arc<ApiClient>,
}

impl<Data> Callback<Data> {
    /// 返回解码后的回调数据。
    pub fn data(&self) -> &Data {
        &self.data
    }

    /// 返回原始回调查询。
    pub fn query(&self) -> &CallbackQuery {
        &self.query
    }

    /// 结束按钮加载状态并显示提示；不会向聊天发送新消息。
    /// 官方文档：<https://core.telegram.org/bots/api#answercallbackquery>。
    ///
    /// # 错误
    /// 返回参数、网络、超时或 Telegram API 错误。
    pub async fn answer(&self, text: impl Into<String>) -> Result<bool> {
        self.client
            .request(AnswerCallbackQuery::new(&self.query.id).text(text))
            .await
    }

    /// 使用自定义参数回答当前回调，查询 ID 会被固定为当前事件。
    /// 官方文档：<https://core.telegram.org/bots/api#answercallbackquery>。
    ///
    /// # 错误
    /// 返回参数、网络、超时或 Telegram API 错误。
    pub async fn answer_with(&self, mut request: AnswerCallbackQuery) -> Result<bool> {
        request.callback_query_id = self.query.id.clone();
        self.client.request(request).await
    }
}

pub(crate) fn validate_callback(value: String) -> Result<String> {
    if !(1..=64).contains(&value.len()) {
        return Err(Error::CallbackData {
            message: "编码后的数据必须为 1–64 字节，请减少参数或使用服务端状态标识",
        });
    }

    Ok(value)
}

/// 过程宏使用的编码实现，不属于稳定业务入口。
#[doc(hidden)]
pub fn encode_callback(
    namespace: &str,
    version: u16,
    variant: &str,
    data: impl Serialize,
) -> Result<String> {
    let payload = serde_json::to_string(&data).map_err(|_| Error::CallbackData {
        message: "回调字段无法编码为 JSON",
    })?;
    validate_callback(format!("{namespace}:{version}:{variant}:{payload}"))
}

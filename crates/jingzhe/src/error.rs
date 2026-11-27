use thiserror::Error;

use crate::ResponseParameters;

/// 惊蛰操作的结果，错误使用 [`enum@Error`] 表达。
pub type Result<Value> = std::result::Result<Value, Error>;

/// Telegram 返回的 API 错误，保留官方错误码、描述和恢复参数。
///
/// 描述中的当前 Bot Token 会被替换为 `[REDACTED]`。
/// 官方文档：<https://core.telegram.org/bots/api#making-requests>。
#[derive(Debug, Error)]
#[error("Telegram API 错误 {error_code}：{description}")]
pub struct ApiError {
    /// Telegram 返回的错误码，不应假设它永远等于 HTTP 状态码。
    pub error_code: i64,

    /// 官方错误描述，已对当前 Bot Token 脱敏。
    pub description: String,

    /// 限流等待时间或群组迁移信息；没有恢复参数时为 `None`。
    pub parameters: Option<ResponseParameters>,
}

/// 参数、传输和协议错误；所有请求失败都会返回给调用方。
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum Error {
    /// 本地参数不符合约定，尚未发送请求。
    #[error("参数无效：{message}")]
    InvalidParameter {
        /// 不包含参数原始值的校验说明。
        message: &'static str,
    },

    /// HTTP 客户端构建、连接或响应读取失败。
    #[error("网络错误：{message}")]
    Network {
        /// 移除请求 URL 并对 Token 脱敏后的错误信息。
        message: String,
    },

    /// 连接或完整请求超过配置的超时时间。
    #[error("Telegram API 请求超时")]
    Timeout,

    /// 请求参数不能序列化为 JSON。
    #[error("请求编码失败：{message}")]
    Encode {
        /// 已对当前 Bot Token 脱敏的编码错误信息。
        message: String,
    },

    /// 成功 HTTP 响应不能解析为预期的 JSON 或结果类型。
    #[error("响应解析失败：{message}")]
    Decode {
        /// 已对当前 Bot Token 脱敏的解析错误信息。
        message: String,
    },

    /// 服务返回非成功 HTTP 状态，且没有有效的 Telegram API 错误。
    #[error("HTTP 请求失败，状态码为 {status}")]
    Http {
        /// 服务返回的 HTTP 状态码。
        status: u16,
    },

    /// Telegram 明确拒绝了请求；包含限流等官方恢复参数。
    #[error(transparent)]
    Telegram(#[from] ApiError),

    /// JSON 可以解析，但缺少 Telegram 响应协议要求的字段。
    #[error("Telegram 响应格式无效：{message}")]
    InvalidResponse {
        /// 不包含响应原文的协议错误说明。
        message: &'static str,
    },

    /// 响应超过库的内存读取上限。
    #[error("Telegram 响应超过 {limit} 字节的读取上限")]
    ResponseTooLarge {
        /// 允许读取的响应体最大字节数。
        limit: usize,
    },

    /// 本地上传文件超过允许大小，尚未发送请求。
    #[error("上传文件超过 {limit} 字节的大小上限，请减小文件大小")]
    FileTooLarge {
        /// 当前文件类型允许的最大字节数。
        limit: usize,
    },

    /// 回调数据无法编码、过期或超出 Telegram 的 1–64 字节范围。
    #[error("回调数据无效：{message}")]
    CallbackData {
        /// 不包含原始载荷的原因说明。
        message: &'static str,
    },

    /// 文件读取或运行器操作失败。
    #[error("{operation}失败：{message}")]
    Operation {
        /// 失败操作的名称。
        operation: &'static str,
        /// 已去除凭据的错误说明。
        message: String,
    },
}

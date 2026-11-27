use std::time::Duration;

use serde::{Serialize, de::DeserializeOwned};

use crate::{Attachment, BotFullInfo, InputFile, Result};

macro_rules! setters {
    ($link:literal; $($field:ident: $kind:ty => $description:literal),* $(,)?) => {
        $(
            #[doc = concat!($description, "\n\n官方文档：<", $link, ">。")]
            pub fn $field(mut self, value: $kind) -> Self {
                self.$field = Some(value);
                self
            }
        )*
    };
}

macro_rules! string_setters {
    ($link:literal; $($field:ident => $description:literal),* $(,)?) => {
        $(
            #[doc = concat!($description, "\n\n官方文档：<", $link, ">。")]
            pub fn $field(mut self, value: impl Into<String>) -> Self {
                self.$field = Some(value.into());
                self
            }
        )*
    };
}

mod media;
mod messages;
pub(crate) mod updates;

pub use media::*;
pub use messages::*;
pub use updates::*;

pub use crate::api::Method;

/// 可由 [`crate::Bot::request`] 执行的 JSON Bot API 请求。
///
/// 构造和序列化请求不应发起网络操作。自定义请求可以实现此 trait，
/// 复用超时、响应大小限制、错误传播和日志处理；多文件上传可通过 `attachments` 扩展。
/// 官方协议：<https://core.telegram.org/bots/api#making-requests>。
pub trait Request: Serialize + Send + Sync {
    /// 成功响应的 `result` 字段所对应的 Rust 类型。
    type Response: DeserializeOwned;

    /// 请求对应的方法标识；内置请求使用明确的枚举变体。
    const METHOD: Method;

    /// 请求前的本地参数校验，不允许产生网络请求。
    ///
    /// # 错误
    /// 参数不符合协议时返回包含原因的错误。
    fn validate(&self) -> Result<()> {
        Ok(())
    }

    /// 返回需要上传的单个文件；JSON 中应使用 `attach://file` 引用它。
    fn upload(&self) -> Option<&InputFile> {
        None
    }

    /// Return local files and their locations, including nested media and thumbnails.
    /// The default preserves the original single-file upload extension.
    fn attachments(&self) -> Vec<Attachment<'_>> {
        self.upload().map(Attachment::legacy).into_iter().collect()
    }

    /// 长轮询等请求所需的最短总超时，包含等待时间及网络余量。
    fn timeout_hint(&self) -> Option<Duration> {
        None
    }
}

/// 无参数的 `getMe` 请求，用于验证 Token 并读取机器人完整信息。
///
/// Bot API 10.5 返回 [`BotFullInfo`]。构造请求不会联网。
/// 官方文档：<https://core.telegram.org/bots/api#getme>。
#[derive(Clone, Copy, Debug, Default, Serialize)]
pub struct GetMe {}

impl GetMe {
    /// 创建无参数请求；调用 [`crate::Bot::request`] 后才会联网。
    ///
    /// 官方文档：<https://core.telegram.org/bots/api#getme>。
    pub const fn new() -> Self {
        Self {}
    }
}

impl Request for GetMe {
    type Response = BotFullInfo;
    const METHOD: Method = Method::GetMe;
}

//! 惊蛰（Jingzhe）：声明式、异步、类型安全的 Telegram Bot API 库。
//!
//! 统一通过 [`Bot`] 请求 API、注册命令、共享状态并接收更新。
//! 提供 [`Context`]、类型化 [`Callback`]、长轮询及可选 `webhook` feature。
//! [`api`] 完整建模 2026 年 11 月 27 日核对的 Bot API 10.5：194 个方法、997 个参数和 426 个类型。
//! 根命名空间保留原有 18 个便捷请求及常用模型；完整协议字段使用 `api` 命名空间。
//! 日志通过 `tracing` 发出，由调用方配置 subscriber 与过滤等级。
//!
//! Telegram Bot API 官方文档：<https://core.telegram.org/bots/api>。

pub mod api;
mod bot;
mod callback;
mod client;
mod context;
mod error;
mod files;
mod keyboard;
mod requests;
mod router;
mod runtime;
mod types;

pub use bot::Bot;
pub use callback::{Callback, CallbackData, IntoCallbackData};
pub use client::ApiClient;
pub use context::Context;
pub use error::{ApiError, Error, Result};
pub use files::{Attachment, DownloadFile, InputFile};
pub use jingzhe_macros::{CallbackData, command};
pub use keyboard::{
    ForceReply, InlineButton, InlineKeyboard, KeyboardButton, KeyboardButtonPollType,
    KeyboardButtonRequestChat, KeyboardButtonRequestManagedBot, KeyboardButtonRequestUsers,
    KeyboardButtonStyle, ReplyKeyboardMarkup, ReplyKeyboardRemove, ReplyMarkup, escape_html,
    escape_markdown_v2,
};
pub use requests::*;
pub use router::{CallbackHandler, CommandDefinition, HandlerError, HandlerFailure};
#[cfg(feature = "webhook")]
pub use runtime::WebhookConfig;
pub use runtime::{PollingConfig, RunError};
pub use types::*;

#[doc(hidden)]
pub mod __private {
    pub use crate::callback::encode_callback;
    pub use serde_json;
}

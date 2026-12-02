//! 惊蛰（Jingzhe）：声明式、异步、类型安全的 Telegram Bot API 库。
//!
//! 统一通过 [`Bot`] 请求 API、注册命令和类型化事件、共享状态并接收更新。
//! 提供 [`Context`]、类型化 [`Callback`]、长轮询及可选 `webhook` feature。
//! 请求与模型按领域维护，统一从 crate 根命名空间导出。
//! 协议基于 Bot API 10.5，字段含义及服务端限制以各类型链接的官方文档为准。
//! 日志通过 `tracing` 发出，由调用方配置 subscriber 与过滤等级。
//!
//! Telegram Bot API 官方文档：<https://core.telegram.org/bots/api>。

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

pub use bot::{Bot, BotConfig, CommandMenuPolicy};
pub use callback::{Callback, CallbackData, IntoCallbackData};
pub use client::ApiClient;
pub use context::Context;
pub use error::{ApiError, Error, Result};
pub use files::{Attachment, DownloadFile, InputFile};
pub use jingzhe_http::HttpBackend;
pub use jingzhe_macros::{CallbackData, command, event};
pub use keyboard::{
    ForceReply, InlineButton, InlineKeyboard, KeyboardButton, KeyboardButtonPollType,
    KeyboardButtonRequestChat, KeyboardButtonRequestManagedBot, KeyboardButtonRequestUsers,
    KeyboardButtonStyle, ReplyKeyboardMarkup, ReplyKeyboardRemove, ReplyMarkup, escape_html,
    escape_markdown_v2,
};
pub use requests::*;
pub use router::{
    CallbackHandler, CommandDefinition, EventDefinition, HandlerError, HandlerFailure,
};
#[cfg(feature = "webhook")]
pub use runtime::WebhookConfig;
pub use runtime::{PollingConfig, RunError};
pub use types::*;

#[doc(hidden)]
pub mod __private {
    pub use crate::callback::encode_callback;
    pub use serde_json;
}

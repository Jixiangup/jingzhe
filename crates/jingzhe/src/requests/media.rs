use serde::Serialize;

use super::{Method, Request};
use crate::{
    ChatId, Error, File, InputFile, Message, ParseMode, ReplyMarkup, ReplyParameters, Result,
};

macro_rules! media_request {
    ($name:ident, $method:ident, $field:ident, $link:literal, $description:literal) => {
        #[doc = concat!($description, "\n\n官方文档：<", $link, ">。")]
        #[derive(Debug, Serialize)]
        pub struct $name {
            chat_id: ChatId,
            $field: InputFile,
            #[serde(skip_serializing_if = "Option::is_none")]
            caption: Option<String>,
            #[serde(skip_serializing_if = "Option::is_none")]
            parse_mode: Option<ParseMode>,
            #[serde(skip_serializing_if = "Option::is_none")]
            reply_markup: Option<ReplyMarkup>,
            #[serde(skip_serializing_if = "Option::is_none")]
            reply_parameters: Option<ReplyParameters>,
        }

        impl $name {
            #[doc = concat!("指定聊天和文件来源，构造时不读取文件或联网。\n\n官方文档：<", $link, ">。")]
            pub fn new(chat_id: impl Into<ChatId>, file: impl Into<InputFile>) -> Self {
                Self { chat_id: chat_id.into(), $field: file.into(), caption: None, parse_mode: None, reply_markup: None, reply_parameters: None }
            }

            string_setters! { $link; caption => "设置媒体说明。" }
            setters! { $link;
                parse_mode: ParseMode => "显式设置说明文字格式。",
                reply_parameters: ReplyParameters => "指定回复引用。"
            }

            #[doc = concat!("设置内联键盘、回复键盘、移除键盘或强制回复提示。\n\n官方文档：<", $link, ">。")]
            pub fn reply_markup(mut self, markup: impl Into<ReplyMarkup>) -> Self {
                self.reply_markup = Some(markup.into());
                self
            }
        }

        impl Request for $name {
            type Response = Message;
            const METHOD: Method = Method::$method;

            fn validate(&self) -> Result<()> {
                if self.parse_mode.is_none() && self.caption.as_ref().is_some_and(|caption| caption.chars().count() > 1024) {
                    return Err(Error::InvalidParameter { message: "媒体说明文字不能超过 1024 个字符" });
                }
                match &self.$field {
                    InputFile::FileId(value) if value.is_empty() => return Err(Error::InvalidParameter { message: "媒体 file_id 不能为空" }),
                    InputFile::Url(value) => {
                        let url = reqwest::Url::parse(value).map_err(|_| Error::InvalidParameter { message: "远程媒体地址不是有效的 HTTP/HTTPS URL" })?;
                        if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() { return Err(Error::InvalidParameter { message: "远程媒体地址必须使用 HTTP 或 HTTPS" }); }
                    }
                    _ => {},
                }
                Ok(())
            }

            fn upload(&self) -> Option<&InputFile> {
                self.$field.is_upload().then_some(&self.$field)
            }
        }
    };
}

media_request!(
    SendPhoto,
    SendPhoto,
    photo,
    "https://core.telegram.org/bots/api#sendphoto",
    "发送图片，支持上传、URL 和 file_id 复用。"
);
media_request!(
    SendDocument,
    SendDocument,
    document,
    "https://core.telegram.org/bots/api#senddocument",
    "发送文件，支持上传、URL 和 file_id 复用。"
);
media_request!(
    SendAnimation,
    SendAnimation,
    animation,
    "https://core.telegram.org/bots/api#sendanimation",
    "发送动画，支持上传、URL 和 file_id 复用。"
);

/// 获取文件下载元数据，后续可调用 `Bot::download` 下载。
/// 官方文档：<https://core.telegram.org/bots/api#getfile>。
#[derive(Clone, Debug, Serialize)]
pub struct GetFile {
    file_id: String,
}

impl GetFile {
    /// 指定 Telegram 文件 ID。
    /// 官方文档：<https://core.telegram.org/bots/api#getfile>。
    pub fn new(file_id: impl Into<String>) -> Self {
        Self {
            file_id: file_id.into(),
        }
    }
}

impl Request for GetFile {
    type Response = File;
    const METHOD: Method = Method::GetFile;
}

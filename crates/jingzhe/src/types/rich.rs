use super::tags::{
    InputRichBlockAnchorType, InputRichBlockAnimationType, InputRichBlockAudioType,
    InputRichBlockBlockQuotationType, InputRichBlockButtonsType, InputRichBlockCollageType,
    InputRichBlockDetailsType, InputRichBlockDividerType, InputRichBlockDocumentType,
    InputRichBlockExpandableBlockQuotationType, InputRichBlockFooterType, InputRichBlockListType,
    InputRichBlockMapType, InputRichBlockMathematicalExpressionType, InputRichBlockParagraphType,
    InputRichBlockPhotoType, InputRichBlockPreformattedType, InputRichBlockPullQuotationType,
    InputRichBlockSectionHeadingType, InputRichBlockSlideshowType, InputRichBlockTableType,
    InputRichBlockThinkingType, InputRichBlockVideoType, InputRichBlockVoiceNoteType,
    RichBlockAnchorType, RichBlockAnimationType, RichBlockAudioType, RichBlockBlockQuotationType,
    RichBlockButtonsType, RichBlockCollageType, RichBlockDetailsType, RichBlockDividerType,
    RichBlockDocumentType, RichBlockExpandableBlockQuotationType, RichBlockFooterType,
    RichBlockListType, RichBlockMapType, RichBlockMathematicalExpressionType,
    RichBlockParagraphType, RichBlockPhotoType, RichBlockPreformattedType,
    RichBlockPullQuotationType, RichBlockSectionHeadingType, RichBlockSlideshowType,
    RichBlockTableType, RichBlockThinkingType, RichBlockVideoType, RichBlockVoiceNoteType,
    RichTextAnchorLinkType, RichTextAnchorType, RichTextBankCardNumberType, RichTextBoldType,
    RichTextBotCommandType, RichTextButtonType, RichTextCashtagType, RichTextCodeType,
    RichTextCustomEmojiType, RichTextDateTimeType, RichTextEmailAddressType, RichTextHashtagType,
    RichTextItalicType, RichTextMarkedType, RichTextMathematicalExpressionType,
    RichTextMentionType, RichTextPhoneNumberType, RichTextReferenceLinkType, RichTextReferenceType,
    RichTextSpoilerType, RichTextStrikethroughType, RichTextSubscriptType, RichTextSuperscriptType,
    RichTextTextMentionType, RichTextTonAddressType, RichTextUnderlineType, RichTextUrlType,
};
use crate::files::CollectAttachments;
use crate::{
    Animation, Attachment, Audio, CopyTextButton, DisabledButton, Document, InputMediaAnimation,
    InputMediaAudio, InputMediaDocument, InputMediaPhoto, InputMediaVideo, InputMediaVoiceNote,
    Location, LoginUrl, PhotoSize, RichMessageMedia, SwitchInlineQueryChosenChat, User, Video,
    Voice, WebAppInfo,
};
use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

impl From<&str> for RichText {
    fn from(value: &str) -> Self {
        Self::Text(value.to_owned())
    }
}

/// 富文本消息。
/// 官方文档：<https://core.telegram.org/bots/api#richmessage>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichMessage {
    /// 块。
    pub blocks: Vec<RichBlock>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否从右向左。
    pub is_rtl: Option<bool>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichMessage {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richmessage>。
    pub fn new(blocks: impl Into<Vec<RichBlock>>) -> Self {
        Self {
            blocks: blocks.into(),
            is_rtl: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置是否从右向左。
    /// 官方文档：<https://core.telegram.org/bots/api#richmessage>。
    pub fn is_rtl(mut self, value: bool) -> Self {
        self.is_rtl = Some(value);
        self
    }
}

/// 输入富文本消息。
/// 官方文档：<https://core.telegram.org/bots/api#inputrichmessage>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct InputRichMessage {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 块。
    pub blocks: Option<Vec<InputRichBlock>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// HTML 内容。
    pub html: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Markdown 内容。
    pub markdown: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体内容或待上传文件。
    pub media: Option<Vec<InputRichMessageMedia>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否从右向左。
    pub is_rtl: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 跳过实体检测。
    pub skip_entity_detection: Option<bool>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputRichMessage {
    pub(crate) fn validate(&self) -> Result<()> {
        let formats = usize::from(self.blocks.is_some())
            + usize::from(self.html.is_some())
            + usize::from(self.markdown.is_some());
        if formats != 1 {
            return Err(Error::InvalidParameter {
                message: "富消息需要且只能指定 blocks、html 或 markdown 中的一种内容格式",
            });
        }
        Ok(())
    }

    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichmessage>。
    pub fn new() -> Self {
        Self {
            blocks: None,
            html: None,
            markdown: None,
            media: None,
            is_rtl: None,
            skip_entity_detection: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置块。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichmessage>。
    pub fn blocks(mut self, value: impl Into<Vec<InputRichBlock>>) -> Self {
        self.html = None;
        self.markdown = None;
        self.blocks = Some(value.into());
        self
    }

    /// 设置HTML 内容。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichmessage>。
    pub fn html(mut self, value: impl Into<String>) -> Self {
        self.blocks = None;
        self.markdown = None;
        self.html = Some(value.into());
        self
    }

    /// 设置Markdown 内容。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichmessage>。
    pub fn markdown(mut self, value: impl Into<String>) -> Self {
        self.blocks = None;
        self.html = None;
        self.markdown = Some(value.into());
        self
    }

    /// 设置媒体内容或待上传文件。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichmessage>。
    pub fn media(mut self, value: impl Into<Vec<InputRichMessageMedia>>) -> Self {
        self.media = Some(value.into());
        self
    }

    /// 设置是否从右向左。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichmessage>。
    pub fn is_rtl(mut self, value: bool) -> Self {
        self.is_rtl = Some(value);
        self
    }

    /// 设置跳过实体检测。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichmessage>。
    pub fn skip_entity_detection(mut self, value: bool) -> Self {
        self.skip_entity_detection = Some(value);
        self
    }
}

impl CollectAttachments for InputRichMessage {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.blocks
            .collect(&format!("{pointer}/blocks"), attachments);
        self.media.collect(&format!("{pointer}/media"), attachments);
    }
}

/// 输入富文本消息媒体。
/// 官方文档：<https://core.telegram.org/bots/api#inputrichmessagemedia>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichMessageMedia {
    /// 唯一标识符。
    pub id: String,
    /// 媒体内容或待上传文件。
    pub media: Box<RichMessageMedia>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputRichMessageMedia {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichmessagemedia>。
    pub fn new(id: impl Into<String>, media: impl Into<RichMessageMedia>) -> Self {
        Self {
            id: id.into(),
            media: Box::new(media.into()),
            extra: BTreeMap::new(),
        }
    }
}

impl CollectAttachments for InputRichMessageMedia {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.media.collect(&format!("{pointer}/media"), attachments);
    }
}

/// 富文本消息按钮。
/// 官方文档：<https://core.telegram.org/bots/api#richmessagebutton>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichMessageButton {
    /// 文本内容。
    pub text: Box<RichText>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 样式。
    pub style: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 访问地址。
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 按钮回调数据，编码后为 1–64 字节。
    pub callback_data: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Web应用。
    pub web_app: Option<Box<WebAppInfo>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 登录URL。
    pub login_url: Option<Box<LoginUrl>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 切换内联查询。
    pub switch_inline_query: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 切换内联查询当前聊天。
    pub switch_inline_query_current_chat: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 切换内联查询已选聊天。
    pub switch_inline_query_chosen_chat: Option<Box<SwitchInlineQueryChosenChat>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 复制文本。
    pub copy_text: Option<Box<CopyTextButton>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 禁用。
    pub disabled: Option<Box<DisabledButton>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichMessageButton {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richmessagebutton>。
    pub fn new(text: impl Into<RichText>) -> Self {
        Self {
            text: Box::new(text.into()),
            style: None,
            url: None,
            callback_data: None,
            web_app: None,
            login_url: None,
            switch_inline_query: None,
            switch_inline_query_current_chat: None,
            switch_inline_query_chosen_chat: None,
            copy_text: None,
            disabled: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置样式。
    /// 官方文档：<https://core.telegram.org/bots/api#richmessagebutton>。
    pub fn style(mut self, value: impl Into<String>) -> Self {
        self.style = Some(value.into());
        self
    }

    /// 设置访问地址。
    /// 官方文档：<https://core.telegram.org/bots/api#richmessagebutton>。
    pub fn url(mut self, value: impl Into<String>) -> Self {
        self.url = Some(value.into());
        self
    }

    /// 设置按钮回调数据，编码后为 1–64 字节。
    /// 官方文档：<https://core.telegram.org/bots/api#richmessagebutton>。
    pub fn callback_data(mut self, value: impl Into<String>) -> Self {
        self.callback_data = Some(value.into());
        self
    }

    /// 设置Web应用。
    /// 官方文档：<https://core.telegram.org/bots/api#richmessagebutton>。
    pub fn web_app(mut self, value: impl Into<WebAppInfo>) -> Self {
        self.web_app = Some(Box::new(value.into()));
        self
    }

    /// 设置登录URL。
    /// 官方文档：<https://core.telegram.org/bots/api#richmessagebutton>。
    pub fn login_url(mut self, value: impl Into<LoginUrl>) -> Self {
        self.login_url = Some(Box::new(value.into()));
        self
    }

    /// 设置切换内联查询。
    /// 官方文档：<https://core.telegram.org/bots/api#richmessagebutton>。
    pub fn switch_inline_query(mut self, value: impl Into<String>) -> Self {
        self.switch_inline_query = Some(value.into());
        self
    }

    /// 设置切换内联查询当前聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#richmessagebutton>。
    pub fn switch_inline_query_current_chat(mut self, value: impl Into<String>) -> Self {
        self.switch_inline_query_current_chat = Some(value.into());
        self
    }

    /// 设置切换内联查询已选聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#richmessagebutton>。
    pub fn switch_inline_query_chosen_chat(
        mut self,
        value: impl Into<SwitchInlineQueryChosenChat>,
    ) -> Self {
        self.switch_inline_query_chosen_chat = Some(Box::new(value.into()));
        self
    }

    /// 设置复制文本。
    /// 官方文档：<https://core.telegram.org/bots/api#richmessagebutton>。
    pub fn copy_text(mut self, value: impl Into<CopyTextButton>) -> Self {
        self.copy_text = Some(Box::new(value.into()));
        self
    }

    /// 设置禁用。
    /// 官方文档：<https://core.telegram.org/bots/api#richmessagebutton>。
    pub fn disabled(mut self, value: impl Into<DisabledButton>) -> Self {
        self.disabled = Some(Box::new(value.into()));
        self
    }
}

/// 富文本文本。
/// 官方文档：<https://core.telegram.org/bots/api#richtext>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RichText {
    /// 文本。
    Text(String),
    /// Array。
    Array(Vec<RichText>),
    /// 粗体。
    Bold(Box<RichTextBold>),
    /// 斜体。
    Italic(Box<RichTextItalic>),
    /// 下划线。
    Underline(Box<RichTextUnderline>),
    /// 删除线。
    Strikethrough(Box<RichTextStrikethrough>),
    /// 剧透。
    Spoiler(Box<RichTextSpoiler>),
    /// 日期时间。
    DateTime(Box<RichTextDateTime>),
    /// 文本提及。
    TextMention(Box<RichTextTextMention>),
    /// 下标。
    Subscript(Box<RichTextSubscript>),
    /// 上标。
    Superscript(Box<RichTextSuperscript>),
    /// 标记。
    Marked(Box<RichTextMarked>),
    /// 代码。
    Code(Box<RichTextCode>),
    /// 自定义表情。
    CustomEmoji(Box<RichTextCustomEmoji>),
    /// 数学表达式。
    MathematicalExpression(Box<RichTextMathematicalExpression>),
    /// URL。
    Url(Box<RichTextUrl>),
    /// 邮箱地址。
    EmailAddress(Box<RichTextEmailAddress>),
    /// 电话号码。
    PhoneNumber(Box<RichTextPhoneNumber>),
    /// 银行卡片号码。
    BankCardNumber(Box<RichTextBankCardNumber>),
    /// TON地址。
    TonAddress(Box<RichTextTonAddress>),
    /// 提及。
    Mention(Box<RichTextMention>),
    /// 话题标签。
    Hashtag(Box<RichTextHashtag>),
    /// 交易标签。
    Cashtag(Box<RichTextCashtag>),
    /// 机器人命令。
    BotCommand(Box<RichTextBotCommand>),
    /// 按钮。
    Button(Box<RichTextButton>),
    /// 锚点。
    Anchor(Box<RichTextAnchor>),
    /// 锚点链接。
    AnchorLink(Box<RichTextAnchorLink>),
    /// 引用。
    Reference(Box<RichTextReference>),
    /// 引用链接。
    ReferenceLink(Box<RichTextReferenceLink>),
}

impl From<String> for RichText {
    fn from(value: String) -> Self {
        Self::Text(value)
    }
}

impl From<Vec<RichText>> for RichText {
    fn from(value: Vec<RichText>) -> Self {
        Self::Array(value)
    }
}

impl From<RichTextBold> for RichText {
    fn from(value: RichTextBold) -> Self {
        Self::Bold(Box::new(value))
    }
}

impl From<RichTextItalic> for RichText {
    fn from(value: RichTextItalic) -> Self {
        Self::Italic(Box::new(value))
    }
}

impl From<RichTextUnderline> for RichText {
    fn from(value: RichTextUnderline) -> Self {
        Self::Underline(Box::new(value))
    }
}

impl From<RichTextStrikethrough> for RichText {
    fn from(value: RichTextStrikethrough) -> Self {
        Self::Strikethrough(Box::new(value))
    }
}

impl From<RichTextSpoiler> for RichText {
    fn from(value: RichTextSpoiler) -> Self {
        Self::Spoiler(Box::new(value))
    }
}

impl From<RichTextDateTime> for RichText {
    fn from(value: RichTextDateTime) -> Self {
        Self::DateTime(Box::new(value))
    }
}

impl From<RichTextTextMention> for RichText {
    fn from(value: RichTextTextMention) -> Self {
        Self::TextMention(Box::new(value))
    }
}

impl From<RichTextSubscript> for RichText {
    fn from(value: RichTextSubscript) -> Self {
        Self::Subscript(Box::new(value))
    }
}

impl From<RichTextSuperscript> for RichText {
    fn from(value: RichTextSuperscript) -> Self {
        Self::Superscript(Box::new(value))
    }
}

impl From<RichTextMarked> for RichText {
    fn from(value: RichTextMarked) -> Self {
        Self::Marked(Box::new(value))
    }
}

impl From<RichTextCode> for RichText {
    fn from(value: RichTextCode) -> Self {
        Self::Code(Box::new(value))
    }
}

impl From<RichTextCustomEmoji> for RichText {
    fn from(value: RichTextCustomEmoji) -> Self {
        Self::CustomEmoji(Box::new(value))
    }
}

impl From<RichTextMathematicalExpression> for RichText {
    fn from(value: RichTextMathematicalExpression) -> Self {
        Self::MathematicalExpression(Box::new(value))
    }
}

impl From<RichTextUrl> for RichText {
    fn from(value: RichTextUrl) -> Self {
        Self::Url(Box::new(value))
    }
}

impl From<RichTextEmailAddress> for RichText {
    fn from(value: RichTextEmailAddress) -> Self {
        Self::EmailAddress(Box::new(value))
    }
}

impl From<RichTextPhoneNumber> for RichText {
    fn from(value: RichTextPhoneNumber) -> Self {
        Self::PhoneNumber(Box::new(value))
    }
}

impl From<RichTextBankCardNumber> for RichText {
    fn from(value: RichTextBankCardNumber) -> Self {
        Self::BankCardNumber(Box::new(value))
    }
}

impl From<RichTextTonAddress> for RichText {
    fn from(value: RichTextTonAddress) -> Self {
        Self::TonAddress(Box::new(value))
    }
}

impl From<RichTextMention> for RichText {
    fn from(value: RichTextMention) -> Self {
        Self::Mention(Box::new(value))
    }
}

impl From<RichTextHashtag> for RichText {
    fn from(value: RichTextHashtag) -> Self {
        Self::Hashtag(Box::new(value))
    }
}

impl From<RichTextCashtag> for RichText {
    fn from(value: RichTextCashtag) -> Self {
        Self::Cashtag(Box::new(value))
    }
}

impl From<RichTextBotCommand> for RichText {
    fn from(value: RichTextBotCommand) -> Self {
        Self::BotCommand(Box::new(value))
    }
}

impl From<RichTextButton> for RichText {
    fn from(value: RichTextButton) -> Self {
        Self::Button(Box::new(value))
    }
}

impl From<RichTextAnchor> for RichText {
    fn from(value: RichTextAnchor) -> Self {
        Self::Anchor(Box::new(value))
    }
}

impl From<RichTextAnchorLink> for RichText {
    fn from(value: RichTextAnchorLink) -> Self {
        Self::AnchorLink(Box::new(value))
    }
}

impl From<RichTextReference> for RichText {
    fn from(value: RichTextReference) -> Self {
        Self::Reference(Box::new(value))
    }
}

impl From<RichTextReferenceLink> for RichText {
    fn from(value: RichTextReferenceLink) -> Self {
        Self::ReferenceLink(Box::new(value))
    }
}

/// 富文本文本粗体。
/// 官方文档：<https://core.telegram.org/bots/api#richtextbold>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextBold {
    r#type: RichTextBoldType,
    /// 文本内容。
    pub text: Box<RichText>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichTextBold {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richtextbold>。
    pub fn new(text: impl Into<RichText>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本文本斜体。
/// 官方文档：<https://core.telegram.org/bots/api#richtextitalic>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextItalic {
    r#type: RichTextItalicType,
    /// 文本内容。
    pub text: Box<RichText>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichTextItalic {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richtextitalic>。
    pub fn new(text: impl Into<RichText>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本文本下划线。
/// 官方文档：<https://core.telegram.org/bots/api#richtextunderline>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextUnderline {
    r#type: RichTextUnderlineType,
    /// 文本内容。
    pub text: Box<RichText>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichTextUnderline {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richtextunderline>。
    pub fn new(text: impl Into<RichText>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本文本删除线。
/// 官方文档：<https://core.telegram.org/bots/api#richtextstrikethrough>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextStrikethrough {
    r#type: RichTextStrikethroughType,
    /// 文本内容。
    pub text: Box<RichText>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichTextStrikethrough {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richtextstrikethrough>。
    pub fn new(text: impl Into<RichText>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本文本剧透。
/// 官方文档：<https://core.telegram.org/bots/api#richtextspoiler>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextSpoiler {
    r#type: RichTextSpoilerType,
    /// 文本内容。
    pub text: Box<RichText>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichTextSpoiler {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richtextspoiler>。
    pub fn new(text: impl Into<RichText>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本文本日期时间。
/// 官方文档：<https://core.telegram.org/bots/api#richtextdatetime>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextDateTime {
    r#type: RichTextDateTimeType,
    /// 文本内容。
    pub text: Box<RichText>,
    /// Unix时间。
    pub unix_time: i64,
    /// 日期时间格式。
    pub date_time_format: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichTextDateTime {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richtextdatetime>。
    pub fn new(
        text: impl Into<RichText>,
        unix_time: i64,
        date_time_format: impl Into<String>,
    ) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            unix_time,
            date_time_format: date_time_format.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本文本文本提及。
/// 官方文档：<https://core.telegram.org/bots/api#richtexttextmention>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextTextMention {
    r#type: RichTextTextMentionType,
    /// 文本内容。
    pub text: Box<RichText>,
    /// 用户。
    pub user: Box<User>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichTextTextMention {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richtexttextmention>。
    pub fn new(text: impl Into<RichText>, user: impl Into<User>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            user: Box::new(user.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本文本下标。
/// 官方文档：<https://core.telegram.org/bots/api#richtextsubscript>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextSubscript {
    r#type: RichTextSubscriptType,
    /// 文本内容。
    pub text: Box<RichText>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichTextSubscript {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richtextsubscript>。
    pub fn new(text: impl Into<RichText>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本文本上标。
/// 官方文档：<https://core.telegram.org/bots/api#richtextsuperscript>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextSuperscript {
    r#type: RichTextSuperscriptType,
    /// 文本内容。
    pub text: Box<RichText>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichTextSuperscript {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richtextsuperscript>。
    pub fn new(text: impl Into<RichText>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本文本标记。
/// 官方文档：<https://core.telegram.org/bots/api#richtextmarked>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextMarked {
    r#type: RichTextMarkedType,
    /// 文本内容。
    pub text: Box<RichText>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichTextMarked {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richtextmarked>。
    pub fn new(text: impl Into<RichText>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本文本代码。
/// 官方文档：<https://core.telegram.org/bots/api#richtextcode>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextCode {
    r#type: RichTextCodeType,
    /// 文本内容。
    pub text: Box<RichText>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichTextCode {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richtextcode>。
    pub fn new(text: impl Into<RichText>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本文本自定义表情。
/// 官方文档：<https://core.telegram.org/bots/api#richtextcustomemoji>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextCustomEmoji {
    r#type: RichTextCustomEmojiType,
    /// 自定义表情标识符。
    pub custom_emoji_id: String,
    /// 替代文本。
    pub alternative_text: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichTextCustomEmoji {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richtextcustomemoji>。
    pub fn new(custom_emoji_id: impl Into<String>, alternative_text: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            custom_emoji_id: custom_emoji_id.into(),
            alternative_text: alternative_text.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本文本数学表达式。
/// 官方文档：<https://core.telegram.org/bots/api#richtextmathematicalexpression>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextMathematicalExpression {
    r#type: RichTextMathematicalExpressionType,
    /// 表达式。
    pub expression: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichTextMathematicalExpression {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richtextmathematicalexpression>。
    pub fn new(expression: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            expression: expression.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本文本URL。
/// 官方文档：<https://core.telegram.org/bots/api#richtexturl>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextUrl {
    r#type: RichTextUrlType,
    /// 文本内容。
    pub text: Box<RichText>,
    /// 访问地址。
    pub url: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichTextUrl {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richtexturl>。
    pub fn new(text: impl Into<RichText>, url: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            url: url.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本文本邮箱地址。
/// 官方文档：<https://core.telegram.org/bots/api#richtextemailaddress>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextEmailAddress {
    r#type: RichTextEmailAddressType,
    /// 文本内容。
    pub text: Box<RichText>,
    /// 邮箱地址。
    pub email_address: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichTextEmailAddress {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richtextemailaddress>。
    pub fn new(text: impl Into<RichText>, email_address: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            email_address: email_address.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本文本电话号码。
/// 官方文档：<https://core.telegram.org/bots/api#richtextphonenumber>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextPhoneNumber {
    r#type: RichTextPhoneNumberType,
    /// 文本内容。
    pub text: Box<RichText>,
    /// 电话号码。
    pub phone_number: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichTextPhoneNumber {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richtextphonenumber>。
    pub fn new(text: impl Into<RichText>, phone_number: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            phone_number: phone_number.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本文本银行卡片号码。
/// 官方文档：<https://core.telegram.org/bots/api#richtextbankcardnumber>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextBankCardNumber {
    r#type: RichTextBankCardNumberType,
    /// 文本内容。
    pub text: Box<RichText>,
    /// 银行卡片号码。
    pub bank_card_number: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichTextBankCardNumber {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richtextbankcardnumber>。
    pub fn new(text: impl Into<RichText>, bank_card_number: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            bank_card_number: bank_card_number.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本文本TON地址。
/// 官方文档：<https://core.telegram.org/bots/api#richtexttonaddress>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextTonAddress {
    r#type: RichTextTonAddressType,
    /// 文本内容。
    pub text: Box<RichText>,
    /// 地址。
    pub address: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichTextTonAddress {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richtexttonaddress>。
    pub fn new(text: impl Into<RichText>, address: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            address: address.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本文本提及。
/// 官方文档：<https://core.telegram.org/bots/api#richtextmention>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextMention {
    r#type: RichTextMentionType,
    /// 文本内容。
    pub text: Box<RichText>,
    /// 用户名。
    pub username: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichTextMention {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richtextmention>。
    pub fn new(text: impl Into<RichText>, username: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            username: username.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本文本话题标签。
/// 官方文档：<https://core.telegram.org/bots/api#richtexthashtag>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextHashtag {
    r#type: RichTextHashtagType,
    /// 文本内容。
    pub text: Box<RichText>,
    /// 话题标签。
    pub hashtag: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichTextHashtag {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richtexthashtag>。
    pub fn new(text: impl Into<RichText>, hashtag: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            hashtag: hashtag.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本文本交易标签。
/// 官方文档：<https://core.telegram.org/bots/api#richtextcashtag>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextCashtag {
    r#type: RichTextCashtagType,
    /// 文本内容。
    pub text: Box<RichText>,
    /// 交易标签。
    pub cashtag: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichTextCashtag {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richtextcashtag>。
    pub fn new(text: impl Into<RichText>, cashtag: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            cashtag: cashtag.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本文本机器人命令。
/// 官方文档：<https://core.telegram.org/bots/api#richtextbotcommand>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextBotCommand {
    r#type: RichTextBotCommandType,
    /// 文本内容。
    pub text: Box<RichText>,
    /// 机器人命令。
    pub bot_command: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichTextBotCommand {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richtextbotcommand>。
    pub fn new(text: impl Into<RichText>, bot_command: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            bot_command: bot_command.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本文本按钮。
/// 官方文档：<https://core.telegram.org/bots/api#richtextbutton>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextButton {
    r#type: RichTextButtonType,
    /// 按钮。
    pub button: Box<RichMessageButton>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichTextButton {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richtextbutton>。
    pub fn new(button: impl Into<RichMessageButton>) -> Self {
        Self {
            r#type: Default::default(),
            button: Box::new(button.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本文本锚点。
/// 官方文档：<https://core.telegram.org/bots/api#richtextanchor>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextAnchor {
    r#type: RichTextAnchorType,
    /// 名称。
    pub name: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichTextAnchor {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richtextanchor>。
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            name: name.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本文本锚点链接。
/// 官方文档：<https://core.telegram.org/bots/api#richtextanchorlink>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextAnchorLink {
    r#type: RichTextAnchorLinkType,
    /// 文本内容。
    pub text: Box<RichText>,
    /// 锚点名称。
    pub anchor_name: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichTextAnchorLink {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richtextanchorlink>。
    pub fn new(text: impl Into<RichText>, anchor_name: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            anchor_name: anchor_name.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本文本引用。
/// 官方文档：<https://core.telegram.org/bots/api#richtextreference>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextReference {
    r#type: RichTextReferenceType,
    /// 文本内容。
    pub text: Box<RichText>,
    /// 名称。
    pub name: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichTextReference {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richtextreference>。
    pub fn new(text: impl Into<RichText>, name: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            name: name.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本文本引用链接。
/// 官方文档：<https://core.telegram.org/bots/api#richtextreferencelink>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichTextReferenceLink {
    r#type: RichTextReferenceLinkType,
    /// 文本内容。
    pub text: Box<RichText>,
    /// 引用名称。
    pub reference_name: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichTextReferenceLink {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richtextreferencelink>。
    pub fn new(text: impl Into<RichText>, reference_name: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            reference_name: reference_name.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本块媒体说明。
/// 官方文档：<https://core.telegram.org/bots/api#richblockcaption>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockCaption {
    /// 文本内容。
    pub text: Box<RichText>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 贷记。
    pub credit: Option<Box<RichText>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichBlockCaption {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockcaption>。
    pub fn new(text: impl Into<RichText>) -> Self {
        Self {
            text: Box::new(text.into()),
            credit: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置贷记。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockcaption>。
    pub fn credit(mut self, value: impl Into<RichText>) -> Self {
        self.credit = Some(Box::new(value.into()));
        self
    }
}

/// 富文本块表格单元格。
/// 官方文档：<https://core.telegram.org/bots/api#richblocktablecell>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockTableCell {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本内容。
    pub text: Option<Box<RichText>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否表头。
    pub is_header: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 跨列数。
    pub colspan: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 跨行数。
    pub rowspan: Option<i64>,
    /// 对齐。
    pub align: String,
    /// 垂直对齐。
    pub valign: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichBlockTableCell {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richblocktablecell>。
    pub fn new(align: impl Into<String>, valign: impl Into<String>) -> Self {
        Self {
            text: None,
            is_header: None,
            colspan: None,
            rowspan: None,
            align: align.into(),
            valign: valign.into(),
            extra: BTreeMap::new(),
        }
    }

    /// 设置文本内容。
    /// 官方文档：<https://core.telegram.org/bots/api#richblocktablecell>。
    pub fn text(mut self, value: impl Into<RichText>) -> Self {
        self.text = Some(Box::new(value.into()));
        self
    }

    /// 设置是否表头。
    /// 官方文档：<https://core.telegram.org/bots/api#richblocktablecell>。
    pub fn is_header(mut self, value: bool) -> Self {
        self.is_header = Some(value);
        self
    }

    /// 设置跨列数。
    /// 官方文档：<https://core.telegram.org/bots/api#richblocktablecell>。
    pub fn colspan(mut self, value: i64) -> Self {
        self.colspan = Some(value);
        self
    }

    /// 设置跨行数。
    /// 官方文档：<https://core.telegram.org/bots/api#richblocktablecell>。
    pub fn rowspan(mut self, value: i64) -> Self {
        self.rowspan = Some(value);
        self
    }
}

/// 富文本块列表项目。
/// 官方文档：<https://core.telegram.org/bots/api#richblocklistitem>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockListItem {
    /// 标签。
    pub label: String,
    /// 块。
    pub blocks: Vec<RichBlock>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 有复选框。
    pub has_checkbox: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否已选中。
    pub is_checked: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 值。
    pub value: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 对象类型。
    pub r#type: Option<String>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichBlockListItem {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richblocklistitem>。
    pub fn new(label: impl Into<String>, blocks: impl Into<Vec<RichBlock>>) -> Self {
        Self {
            label: label.into(),
            blocks: blocks.into(),
            has_checkbox: None,
            is_checked: None,
            value: None,
            r#type: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置有复选框。
    /// 官方文档：<https://core.telegram.org/bots/api#richblocklistitem>。
    pub fn has_checkbox(mut self, value: bool) -> Self {
        self.has_checkbox = Some(value);
        self
    }

    /// 设置是否已选中。
    /// 官方文档：<https://core.telegram.org/bots/api#richblocklistitem>。
    pub fn is_checked(mut self, value: bool) -> Self {
        self.is_checked = Some(value);
        self
    }

    /// 设置值。
    /// 官方文档：<https://core.telegram.org/bots/api#richblocklistitem>。
    pub fn value(mut self, value: i64) -> Self {
        self.value = Some(value);
        self
    }

    /// 设置对象类型。
    /// 官方文档：<https://core.telegram.org/bots/api#richblocklistitem>。
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }
}

/// 富文本块。
/// 官方文档：<https://core.telegram.org/bots/api#richblock>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RichBlock {
    /// 段落。
    Paragraph(Box<RichBlockParagraph>),
    /// 章节标题。
    SectionHeading(Box<RichBlockSectionHeading>),
    /// 预格式。
    Preformatted(Box<RichBlockPreformatted>),
    /// 页脚。
    Footer(Box<RichBlockFooter>),
    /// 分隔线。
    Divider(Box<RichBlockDivider>),
    /// 数学表达式。
    MathematicalExpression(Box<RichBlockMathematicalExpression>),
    /// 锚点。
    Anchor(Box<RichBlockAnchor>),
    /// 列表。
    List(Box<RichBlockList>),
    /// 块引用。
    BlockQuotation(Box<RichBlockBlockQuotation>),
    /// 可展开块引用。
    ExpandableBlockQuotation(Box<RichBlockExpandableBlockQuotation>),
    /// 引述引用。
    PullQuotation(Box<RichBlockPullQuotation>),
    /// 拼贴。
    Collage(Box<RichBlockCollage>),
    /// 幻灯片。
    Slideshow(Box<RichBlockSlideshow>),
    /// 表格。
    Table(Box<RichBlockTable>),
    /// 详情。
    Details(Box<RichBlockDetails>),
    /// 地图。
    Map(Box<RichBlockMap>),
    /// 按钮。
    Buttons(Box<RichBlockButtons>),
    /// 动画。
    Animation(Box<RichBlockAnimation>),
    /// 音频。
    Audio(Box<RichBlockAudio>),
    /// 文档。
    Document(Box<RichBlockDocument>),
    /// 图片。
    Photo(Box<RichBlockPhoto>),
    /// 视频。
    Video(Box<RichBlockVideo>),
    /// 语音短消息。
    VoiceNote(Box<RichBlockVoiceNote>),
    /// 思考。
    Thinking(Box<RichBlockThinking>),
}

impl From<RichBlockParagraph> for RichBlock {
    fn from(value: RichBlockParagraph) -> Self {
        Self::Paragraph(Box::new(value))
    }
}

impl From<RichBlockSectionHeading> for RichBlock {
    fn from(value: RichBlockSectionHeading) -> Self {
        Self::SectionHeading(Box::new(value))
    }
}

impl From<RichBlockPreformatted> for RichBlock {
    fn from(value: RichBlockPreformatted) -> Self {
        Self::Preformatted(Box::new(value))
    }
}

impl From<RichBlockFooter> for RichBlock {
    fn from(value: RichBlockFooter) -> Self {
        Self::Footer(Box::new(value))
    }
}

impl From<RichBlockDivider> for RichBlock {
    fn from(value: RichBlockDivider) -> Self {
        Self::Divider(Box::new(value))
    }
}

impl From<RichBlockMathematicalExpression> for RichBlock {
    fn from(value: RichBlockMathematicalExpression) -> Self {
        Self::MathematicalExpression(Box::new(value))
    }
}

impl From<RichBlockAnchor> for RichBlock {
    fn from(value: RichBlockAnchor) -> Self {
        Self::Anchor(Box::new(value))
    }
}

impl From<RichBlockList> for RichBlock {
    fn from(value: RichBlockList) -> Self {
        Self::List(Box::new(value))
    }
}

impl From<RichBlockBlockQuotation> for RichBlock {
    fn from(value: RichBlockBlockQuotation) -> Self {
        Self::BlockQuotation(Box::new(value))
    }
}

impl From<RichBlockExpandableBlockQuotation> for RichBlock {
    fn from(value: RichBlockExpandableBlockQuotation) -> Self {
        Self::ExpandableBlockQuotation(Box::new(value))
    }
}

impl From<RichBlockPullQuotation> for RichBlock {
    fn from(value: RichBlockPullQuotation) -> Self {
        Self::PullQuotation(Box::new(value))
    }
}

impl From<RichBlockCollage> for RichBlock {
    fn from(value: RichBlockCollage) -> Self {
        Self::Collage(Box::new(value))
    }
}

impl From<RichBlockSlideshow> for RichBlock {
    fn from(value: RichBlockSlideshow) -> Self {
        Self::Slideshow(Box::new(value))
    }
}

impl From<RichBlockTable> for RichBlock {
    fn from(value: RichBlockTable) -> Self {
        Self::Table(Box::new(value))
    }
}

impl From<RichBlockDetails> for RichBlock {
    fn from(value: RichBlockDetails) -> Self {
        Self::Details(Box::new(value))
    }
}

impl From<RichBlockMap> for RichBlock {
    fn from(value: RichBlockMap) -> Self {
        Self::Map(Box::new(value))
    }
}

impl From<RichBlockButtons> for RichBlock {
    fn from(value: RichBlockButtons) -> Self {
        Self::Buttons(Box::new(value))
    }
}

impl From<RichBlockAnimation> for RichBlock {
    fn from(value: RichBlockAnimation) -> Self {
        Self::Animation(Box::new(value))
    }
}

impl From<RichBlockAudio> for RichBlock {
    fn from(value: RichBlockAudio) -> Self {
        Self::Audio(Box::new(value))
    }
}

impl From<RichBlockDocument> for RichBlock {
    fn from(value: RichBlockDocument) -> Self {
        Self::Document(Box::new(value))
    }
}

impl From<RichBlockPhoto> for RichBlock {
    fn from(value: RichBlockPhoto) -> Self {
        Self::Photo(Box::new(value))
    }
}

impl From<RichBlockVideo> for RichBlock {
    fn from(value: RichBlockVideo) -> Self {
        Self::Video(Box::new(value))
    }
}

impl From<RichBlockVoiceNote> for RichBlock {
    fn from(value: RichBlockVoiceNote) -> Self {
        Self::VoiceNote(Box::new(value))
    }
}

impl From<RichBlockThinking> for RichBlock {
    fn from(value: RichBlockThinking) -> Self {
        Self::Thinking(Box::new(value))
    }
}

/// 富文本块段落。
/// 官方文档：<https://core.telegram.org/bots/api#richblockparagraph>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockParagraph {
    r#type: RichBlockParagraphType,
    /// 文本内容。
    pub text: Box<RichText>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichBlockParagraph {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockparagraph>。
    pub fn new(text: impl Into<RichText>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本块章节标题。
/// 官方文档：<https://core.telegram.org/bots/api#richblocksectionheading>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockSectionHeading {
    r#type: RichBlockSectionHeadingType,
    /// 文本内容。
    pub text: Box<RichText>,
    /// 大小。
    pub size: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichBlockSectionHeading {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richblocksectionheading>。
    pub fn new(text: impl Into<RichText>, size: i64) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            size,
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本块预格式。
/// 官方文档：<https://core.telegram.org/bots/api#richblockpreformatted>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockPreformatted {
    r#type: RichBlockPreformattedType,
    /// 文本内容。
    pub text: Box<RichText>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 语言。
    pub language: Option<String>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichBlockPreformatted {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockpreformatted>。
    pub fn new(text: impl Into<RichText>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            language: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置语言。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockpreformatted>。
    pub fn language(mut self, value: impl Into<String>) -> Self {
        self.language = Some(value.into());
        self
    }
}

/// 富文本块页脚。
/// 官方文档：<https://core.telegram.org/bots/api#richblockfooter>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockFooter {
    r#type: RichBlockFooterType,
    /// 文本内容。
    pub text: Box<RichText>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichBlockFooter {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockfooter>。
    pub fn new(text: impl Into<RichText>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本块分隔线。
/// 官方文档：<https://core.telegram.org/bots/api#richblockdivider>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct RichBlockDivider {
    r#type: RichBlockDividerType,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichBlockDivider {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockdivider>。
    pub fn new() -> Self {
        Self {
            r#type: Default::default(),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本块数学表达式。
/// 官方文档：<https://core.telegram.org/bots/api#richblockmathematicalexpression>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockMathematicalExpression {
    r#type: RichBlockMathematicalExpressionType,
    /// 表达式。
    pub expression: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichBlockMathematicalExpression {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockmathematicalexpression>。
    pub fn new(expression: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            expression: expression.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本块锚点。
/// 官方文档：<https://core.telegram.org/bots/api#richblockanchor>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockAnchor {
    r#type: RichBlockAnchorType,
    /// 名称。
    pub name: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichBlockAnchor {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockanchor>。
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            name: name.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本块列表。
/// 官方文档：<https://core.telegram.org/bots/api#richblocklist>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockList {
    r#type: RichBlockListType,
    /// 项目。
    pub items: Vec<RichBlockListItem>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichBlockList {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richblocklist>。
    pub fn new(items: impl Into<Vec<RichBlockListItem>>) -> Self {
        Self {
            r#type: Default::default(),
            items: items.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 富文本块块引用。
/// 官方文档：<https://core.telegram.org/bots/api#richblockblockquotation>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockBlockQuotation {
    r#type: RichBlockBlockQuotationType,
    /// 块。
    pub blocks: Vec<RichBlock>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 贷记。
    pub credit: Option<Box<RichText>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichBlockBlockQuotation {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockblockquotation>。
    pub fn new(blocks: impl Into<Vec<RichBlock>>) -> Self {
        Self {
            r#type: Default::default(),
            blocks: blocks.into(),
            credit: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置贷记。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockblockquotation>。
    pub fn credit(mut self, value: impl Into<RichText>) -> Self {
        self.credit = Some(Box::new(value.into()));
        self
    }
}

/// 富文本块可展开块引用。
/// 官方文档：<https://core.telegram.org/bots/api#richblockexpandableblockquotation>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockExpandableBlockQuotation {
    r#type: RichBlockExpandableBlockQuotationType,
    /// 块。
    pub blocks: Vec<RichBlock>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 贷记。
    pub credit: Option<Box<RichText>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichBlockExpandableBlockQuotation {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockexpandableblockquotation>。
    pub fn new(blocks: impl Into<Vec<RichBlock>>) -> Self {
        Self {
            r#type: Default::default(),
            blocks: blocks.into(),
            credit: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置贷记。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockexpandableblockquotation>。
    pub fn credit(mut self, value: impl Into<RichText>) -> Self {
        self.credit = Some(Box::new(value.into()));
        self
    }
}

/// 富文本块引述引用。
/// 官方文档：<https://core.telegram.org/bots/api#richblockpullquotation>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockPullQuotation {
    r#type: RichBlockPullQuotationType,
    /// 文本内容。
    pub text: Box<RichText>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 贷记。
    pub credit: Option<Box<RichText>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichBlockPullQuotation {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockpullquotation>。
    pub fn new(text: impl Into<RichText>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            credit: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置贷记。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockpullquotation>。
    pub fn credit(mut self, value: impl Into<RichText>) -> Self {
        self.credit = Some(Box::new(value.into()));
        self
    }
}

/// 富文本块拼贴。
/// 官方文档：<https://core.telegram.org/bots/api#richblockcollage>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockCollage {
    r#type: RichBlockCollageType,
    /// 块。
    pub blocks: Vec<RichBlock>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<Box<RichBlockCaption>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichBlockCollage {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockcollage>。
    pub fn new(blocks: impl Into<Vec<RichBlock>>) -> Self {
        Self {
            r#type: Default::default(),
            blocks: blocks.into(),
            caption: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockcollage>。
    pub fn caption(mut self, value: impl Into<RichBlockCaption>) -> Self {
        self.caption = Some(Box::new(value.into()));
        self
    }
}

/// 富文本块幻灯片。
/// 官方文档：<https://core.telegram.org/bots/api#richblockslideshow>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockSlideshow {
    r#type: RichBlockSlideshowType,
    /// 块。
    pub blocks: Vec<RichBlock>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<Box<RichBlockCaption>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichBlockSlideshow {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockslideshow>。
    pub fn new(blocks: impl Into<Vec<RichBlock>>) -> Self {
        Self {
            r#type: Default::default(),
            blocks: blocks.into(),
            caption: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockslideshow>。
    pub fn caption(mut self, value: impl Into<RichBlockCaption>) -> Self {
        self.caption = Some(Box::new(value.into()));
        self
    }
}

/// 富文本块表格。
/// 官方文档：<https://core.telegram.org/bots/api#richblocktable>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockTable {
    r#type: RichBlockTableType,
    /// 单元格。
    pub cells: Vec<Vec<RichBlockTableCell>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否带边框。
    pub is_bordered: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否条纹。
    pub is_striped: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否紧凑。
    pub is_compact: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<Box<RichText>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichBlockTable {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richblocktable>。
    pub fn new(cells: impl Into<Vec<Vec<RichBlockTableCell>>>) -> Self {
        Self {
            r#type: Default::default(),
            cells: cells.into(),
            is_bordered: None,
            is_striped: None,
            is_compact: None,
            caption: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置是否带边框。
    /// 官方文档：<https://core.telegram.org/bots/api#richblocktable>。
    pub fn is_bordered(mut self, value: bool) -> Self {
        self.is_bordered = Some(value);
        self
    }

    /// 设置是否条纹。
    /// 官方文档：<https://core.telegram.org/bots/api#richblocktable>。
    pub fn is_striped(mut self, value: bool) -> Self {
        self.is_striped = Some(value);
        self
    }

    /// 设置是否紧凑。
    /// 官方文档：<https://core.telegram.org/bots/api#richblocktable>。
    pub fn is_compact(mut self, value: bool) -> Self {
        self.is_compact = Some(value);
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#richblocktable>。
    pub fn caption(mut self, value: impl Into<RichText>) -> Self {
        self.caption = Some(Box::new(value.into()));
        self
    }
}

/// 富文本块详情。
/// 官方文档：<https://core.telegram.org/bots/api#richblockdetails>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockDetails {
    r#type: RichBlockDetailsType,
    /// 摘要。
    pub summary: Box<RichText>,
    /// 块。
    pub blocks: Vec<RichBlock>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否开放。
    pub is_open: Option<bool>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichBlockDetails {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockdetails>。
    pub fn new(summary: impl Into<RichText>, blocks: impl Into<Vec<RichBlock>>) -> Self {
        Self {
            r#type: Default::default(),
            summary: Box::new(summary.into()),
            blocks: blocks.into(),
            is_open: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置是否开放。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockdetails>。
    pub fn is_open(mut self, value: bool) -> Self {
        self.is_open = Some(value);
        self
    }
}

/// 富文本块地图。
/// 官方文档：<https://core.telegram.org/bots/api#richblockmap>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockMap {
    r#type: RichBlockMapType,
    /// 位置。
    pub location: Box<Location>,
    /// 缩放。
    pub zoom: i64,
    /// 宽度（像素）。
    pub width: i64,
    /// 高度（像素）。
    pub height: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<Box<RichBlockCaption>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichBlockMap {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockmap>。
    pub fn new(location: impl Into<Location>, zoom: i64, width: i64, height: i64) -> Self {
        Self {
            r#type: Default::default(),
            location: Box::new(location.into()),
            zoom,
            width,
            height,
            caption: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockmap>。
    pub fn caption(mut self, value: impl Into<RichBlockCaption>) -> Self {
        self.caption = Some(Box::new(value.into()));
        self
    }
}

/// 富文本块按钮。
/// 官方文档：<https://core.telegram.org/bots/api#richblockbuttons>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockButtons {
    r#type: RichBlockButtonsType,
    /// 按钮。
    pub buttons: Vec<RichMessageButton>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 对齐。
    pub align: Option<String>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichBlockButtons {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockbuttons>。
    pub fn new(buttons: impl Into<Vec<RichMessageButton>>) -> Self {
        Self {
            r#type: Default::default(),
            buttons: buttons.into(),
            align: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置对齐。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockbuttons>。
    pub fn align(mut self, value: impl Into<String>) -> Self {
        self.align = Some(value.into());
        self
    }
}

/// 富文本块动画。
/// 官方文档：<https://core.telegram.org/bots/api#richblockanimation>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockAnimation {
    r#type: RichBlockAnimationType,
    /// 动画。
    pub animation: Box<Animation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 有剧透。
    pub has_spoiler: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<Box<RichBlockCaption>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichBlockAnimation {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockanimation>。
    pub fn new(animation: impl Into<Animation>) -> Self {
        Self {
            r#type: Default::default(),
            animation: Box::new(animation.into()),
            has_spoiler: None,
            caption: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置有剧透。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockanimation>。
    pub fn has_spoiler(mut self, value: bool) -> Self {
        self.has_spoiler = Some(value);
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockanimation>。
    pub fn caption(mut self, value: impl Into<RichBlockCaption>) -> Self {
        self.caption = Some(Box::new(value.into()));
        self
    }
}

/// 富文本块音频。
/// 官方文档：<https://core.telegram.org/bots/api#richblockaudio>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockAudio {
    r#type: RichBlockAudioType,
    /// 音频。
    pub audio: Box<Audio>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<Box<RichBlockCaption>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichBlockAudio {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockaudio>。
    pub fn new(audio: impl Into<Audio>) -> Self {
        Self {
            r#type: Default::default(),
            audio: Box::new(audio.into()),
            caption: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockaudio>。
    pub fn caption(mut self, value: impl Into<RichBlockCaption>) -> Self {
        self.caption = Some(Box::new(value.into()));
        self
    }
}

/// 富文本块文档。
/// 官方文档：<https://core.telegram.org/bots/api#richblockdocument>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockDocument {
    r#type: RichBlockDocumentType,
    /// 文档。
    pub document: Box<Document>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<Box<RichBlockCaption>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichBlockDocument {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockdocument>。
    pub fn new(document: impl Into<Document>) -> Self {
        Self {
            r#type: Default::default(),
            document: Box::new(document.into()),
            caption: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockdocument>。
    pub fn caption(mut self, value: impl Into<RichBlockCaption>) -> Self {
        self.caption = Some(Box::new(value.into()));
        self
    }
}

/// 富文本块图片。
/// 官方文档：<https://core.telegram.org/bots/api#richblockphoto>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockPhoto {
    r#type: RichBlockPhotoType,
    /// 图片。
    pub photo: Vec<PhotoSize>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 有剧透。
    pub has_spoiler: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<Box<RichBlockCaption>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichBlockPhoto {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockphoto>。
    pub fn new(photo: impl Into<Vec<PhotoSize>>) -> Self {
        Self {
            r#type: Default::default(),
            photo: photo.into(),
            has_spoiler: None,
            caption: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置有剧透。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockphoto>。
    pub fn has_spoiler(mut self, value: bool) -> Self {
        self.has_spoiler = Some(value);
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockphoto>。
    pub fn caption(mut self, value: impl Into<RichBlockCaption>) -> Self {
        self.caption = Some(Box::new(value.into()));
        self
    }
}

/// 富文本块视频。
/// 官方文档：<https://core.telegram.org/bots/api#richblockvideo>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockVideo {
    r#type: RichBlockVideoType,
    /// 视频。
    pub video: Box<Video>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 有剧透。
    pub has_spoiler: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<Box<RichBlockCaption>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichBlockVideo {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockvideo>。
    pub fn new(video: impl Into<Video>) -> Self {
        Self {
            r#type: Default::default(),
            video: Box::new(video.into()),
            has_spoiler: None,
            caption: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置有剧透。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockvideo>。
    pub fn has_spoiler(mut self, value: bool) -> Self {
        self.has_spoiler = Some(value);
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockvideo>。
    pub fn caption(mut self, value: impl Into<RichBlockCaption>) -> Self {
        self.caption = Some(Box::new(value.into()));
        self
    }
}

/// 富文本块语音短消息。
/// 官方文档：<https://core.telegram.org/bots/api#richblockvoicenote>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockVoiceNote {
    r#type: RichBlockVoiceNoteType,
    /// 语音短消息。
    pub voice_note: Box<Voice>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<Box<RichBlockCaption>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichBlockVoiceNote {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockvoicenote>。
    pub fn new(voice_note: impl Into<Voice>) -> Self {
        Self {
            r#type: Default::default(),
            voice_note: Box::new(voice_note.into()),
            caption: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockvoicenote>。
    pub fn caption(mut self, value: impl Into<RichBlockCaption>) -> Self {
        self.caption = Some(Box::new(value.into()));
        self
    }
}

/// 富文本块思考。
/// 官方文档：<https://core.telegram.org/bots/api#richblockthinking>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RichBlockThinking {
    r#type: RichBlockThinkingType,
    /// 文本内容。
    pub text: Box<RichText>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RichBlockThinking {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#richblockthinking>。
    pub fn new(text: impl Into<RichText>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 输入富文本块列表项目。
/// 官方文档：<https://core.telegram.org/bots/api#inputrichblocklistitem>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockListItem {
    /// 块。
    pub blocks: Vec<InputRichBlock>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 有复选框。
    pub has_checkbox: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否已选中。
    pub is_checked: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 值。
    pub value: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 对象类型。
    pub r#type: Option<String>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputRichBlockListItem {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblocklistitem>。
    pub fn new(blocks: impl Into<Vec<InputRichBlock>>) -> Self {
        Self {
            blocks: blocks.into(),
            has_checkbox: None,
            is_checked: None,
            value: None,
            r#type: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置有复选框。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblocklistitem>。
    pub fn has_checkbox(mut self, value: bool) -> Self {
        self.has_checkbox = Some(value);
        self
    }

    /// 设置是否已选中。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblocklistitem>。
    pub fn is_checked(mut self, value: bool) -> Self {
        self.is_checked = Some(value);
        self
    }

    /// 设置值。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblocklistitem>。
    pub fn value(mut self, value: i64) -> Self {
        self.value = Some(value);
        self
    }

    /// 设置对象类型。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblocklistitem>。
    pub fn r#type(mut self, value: impl Into<String>) -> Self {
        self.r#type = Some(value.into());
        self
    }
}

impl CollectAttachments for InputRichBlockListItem {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.blocks
            .collect(&format!("{pointer}/blocks"), attachments);
    }
}

/// 输入富文本块。
/// 官方文档：<https://core.telegram.org/bots/api#inputrichblock>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum InputRichBlock {
    /// 段落。
    Paragraph(Box<InputRichBlockParagraph>),
    /// 章节标题。
    SectionHeading(Box<InputRichBlockSectionHeading>),
    /// 预格式。
    Preformatted(Box<InputRichBlockPreformatted>),
    /// 页脚。
    Footer(Box<InputRichBlockFooter>),
    /// 分隔线。
    Divider(Box<InputRichBlockDivider>),
    /// 数学表达式。
    MathematicalExpression(Box<InputRichBlockMathematicalExpression>),
    /// 锚点。
    Anchor(Box<InputRichBlockAnchor>),
    /// 列表。
    List(Box<InputRichBlockList>),
    /// 块引用。
    BlockQuotation(Box<InputRichBlockBlockQuotation>),
    /// 可展开块引用。
    ExpandableBlockQuotation(Box<InputRichBlockExpandableBlockQuotation>),
    /// 引述引用。
    PullQuotation(Box<InputRichBlockPullQuotation>),
    /// 拼贴。
    Collage(Box<InputRichBlockCollage>),
    /// 幻灯片。
    Slideshow(Box<InputRichBlockSlideshow>),
    /// 表格。
    Table(Box<InputRichBlockTable>),
    /// 详情。
    Details(Box<InputRichBlockDetails>),
    /// 地图。
    Map(Box<InputRichBlockMap>),
    /// 按钮。
    Buttons(Box<InputRichBlockButtons>),
    /// 动画。
    Animation(Box<InputRichBlockAnimation>),
    /// 音频。
    Audio(Box<InputRichBlockAudio>),
    /// 文档。
    Document(Box<InputRichBlockDocument>),
    /// 图片。
    Photo(Box<InputRichBlockPhoto>),
    /// 视频。
    Video(Box<InputRichBlockVideo>),
    /// 语音短消息。
    VoiceNote(Box<InputRichBlockVoiceNote>),
    /// 思考。
    Thinking(Box<InputRichBlockThinking>),
}

impl From<InputRichBlockParagraph> for InputRichBlock {
    fn from(value: InputRichBlockParagraph) -> Self {
        Self::Paragraph(Box::new(value))
    }
}

impl From<InputRichBlockSectionHeading> for InputRichBlock {
    fn from(value: InputRichBlockSectionHeading) -> Self {
        Self::SectionHeading(Box::new(value))
    }
}

impl From<InputRichBlockPreformatted> for InputRichBlock {
    fn from(value: InputRichBlockPreformatted) -> Self {
        Self::Preformatted(Box::new(value))
    }
}

impl From<InputRichBlockFooter> for InputRichBlock {
    fn from(value: InputRichBlockFooter) -> Self {
        Self::Footer(Box::new(value))
    }
}

impl From<InputRichBlockDivider> for InputRichBlock {
    fn from(value: InputRichBlockDivider) -> Self {
        Self::Divider(Box::new(value))
    }
}

impl From<InputRichBlockMathematicalExpression> for InputRichBlock {
    fn from(value: InputRichBlockMathematicalExpression) -> Self {
        Self::MathematicalExpression(Box::new(value))
    }
}

impl From<InputRichBlockAnchor> for InputRichBlock {
    fn from(value: InputRichBlockAnchor) -> Self {
        Self::Anchor(Box::new(value))
    }
}

impl From<InputRichBlockList> for InputRichBlock {
    fn from(value: InputRichBlockList) -> Self {
        Self::List(Box::new(value))
    }
}

impl From<InputRichBlockBlockQuotation> for InputRichBlock {
    fn from(value: InputRichBlockBlockQuotation) -> Self {
        Self::BlockQuotation(Box::new(value))
    }
}

impl From<InputRichBlockExpandableBlockQuotation> for InputRichBlock {
    fn from(value: InputRichBlockExpandableBlockQuotation) -> Self {
        Self::ExpandableBlockQuotation(Box::new(value))
    }
}

impl From<InputRichBlockPullQuotation> for InputRichBlock {
    fn from(value: InputRichBlockPullQuotation) -> Self {
        Self::PullQuotation(Box::new(value))
    }
}

impl From<InputRichBlockCollage> for InputRichBlock {
    fn from(value: InputRichBlockCollage) -> Self {
        Self::Collage(Box::new(value))
    }
}

impl From<InputRichBlockSlideshow> for InputRichBlock {
    fn from(value: InputRichBlockSlideshow) -> Self {
        Self::Slideshow(Box::new(value))
    }
}

impl From<InputRichBlockTable> for InputRichBlock {
    fn from(value: InputRichBlockTable) -> Self {
        Self::Table(Box::new(value))
    }
}

impl From<InputRichBlockDetails> for InputRichBlock {
    fn from(value: InputRichBlockDetails) -> Self {
        Self::Details(Box::new(value))
    }
}

impl From<InputRichBlockMap> for InputRichBlock {
    fn from(value: InputRichBlockMap) -> Self {
        Self::Map(Box::new(value))
    }
}

impl From<InputRichBlockButtons> for InputRichBlock {
    fn from(value: InputRichBlockButtons) -> Self {
        Self::Buttons(Box::new(value))
    }
}

impl From<InputRichBlockAnimation> for InputRichBlock {
    fn from(value: InputRichBlockAnimation) -> Self {
        Self::Animation(Box::new(value))
    }
}

impl From<InputRichBlockAudio> for InputRichBlock {
    fn from(value: InputRichBlockAudio) -> Self {
        Self::Audio(Box::new(value))
    }
}

impl From<InputRichBlockDocument> for InputRichBlock {
    fn from(value: InputRichBlockDocument) -> Self {
        Self::Document(Box::new(value))
    }
}

impl From<InputRichBlockPhoto> for InputRichBlock {
    fn from(value: InputRichBlockPhoto) -> Self {
        Self::Photo(Box::new(value))
    }
}

impl From<InputRichBlockVideo> for InputRichBlock {
    fn from(value: InputRichBlockVideo) -> Self {
        Self::Video(Box::new(value))
    }
}

impl From<InputRichBlockVoiceNote> for InputRichBlock {
    fn from(value: InputRichBlockVoiceNote) -> Self {
        Self::VoiceNote(Box::new(value))
    }
}

impl From<InputRichBlockThinking> for InputRichBlock {
    fn from(value: InputRichBlockThinking) -> Self {
        Self::Thinking(Box::new(value))
    }
}

impl CollectAttachments for InputRichBlock {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        match self {
            Self::Paragraph(_) => {}
            Self::SectionHeading(_) => {}
            Self::Preformatted(_) => {}
            Self::Footer(_) => {}
            Self::Divider(_) => {}
            Self::MathematicalExpression(_) => {}
            Self::Anchor(_) => {}
            Self::List(value) => value.collect(pointer, attachments),
            Self::BlockQuotation(value) => value.collect(pointer, attachments),
            Self::ExpandableBlockQuotation(value) => value.collect(pointer, attachments),
            Self::PullQuotation(_) => {}
            Self::Collage(value) => value.collect(pointer, attachments),
            Self::Slideshow(value) => value.collect(pointer, attachments),
            Self::Table(_) => {}
            Self::Details(value) => value.collect(pointer, attachments),
            Self::Map(_) => {}
            Self::Buttons(_) => {}
            Self::Animation(value) => value.collect(pointer, attachments),
            Self::Audio(value) => value.collect(pointer, attachments),
            Self::Document(value) => value.collect(pointer, attachments),
            Self::Photo(value) => value.collect(pointer, attachments),
            Self::Video(value) => value.collect(pointer, attachments),
            Self::VoiceNote(value) => value.collect(pointer, attachments),
            Self::Thinking(_) => {}
        }
    }
}

/// 输入富文本块段落。
/// 官方文档：<https://core.telegram.org/bots/api#inputrichblockparagraph>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockParagraph {
    r#type: InputRichBlockParagraphType,
    /// 文本内容。
    pub text: Box<RichText>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputRichBlockParagraph {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockparagraph>。
    pub fn new(text: impl Into<RichText>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 输入富文本块章节标题。
/// 官方文档：<https://core.telegram.org/bots/api#inputrichblocksectionheading>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockSectionHeading {
    r#type: InputRichBlockSectionHeadingType,
    /// 文本内容。
    pub text: Box<RichText>,
    /// 大小。
    pub size: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputRichBlockSectionHeading {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblocksectionheading>。
    pub fn new(text: impl Into<RichText>, size: i64) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            size,
            extra: BTreeMap::new(),
        }
    }
}

/// 输入富文本块预格式。
/// 官方文档：<https://core.telegram.org/bots/api#inputrichblockpreformatted>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockPreformatted {
    r#type: InputRichBlockPreformattedType,
    /// 文本内容。
    pub text: Box<RichText>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 语言。
    pub language: Option<String>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputRichBlockPreformatted {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockpreformatted>。
    pub fn new(text: impl Into<RichText>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            language: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置语言。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockpreformatted>。
    pub fn language(mut self, value: impl Into<String>) -> Self {
        self.language = Some(value.into());
        self
    }
}

/// 输入富文本块页脚。
/// 官方文档：<https://core.telegram.org/bots/api#inputrichblockfooter>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockFooter {
    r#type: InputRichBlockFooterType,
    /// 文本内容。
    pub text: Box<RichText>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputRichBlockFooter {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockfooter>。
    pub fn new(text: impl Into<RichText>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 输入富文本块分隔线。
/// 官方文档：<https://core.telegram.org/bots/api#inputrichblockdivider>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct InputRichBlockDivider {
    r#type: InputRichBlockDividerType,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputRichBlockDivider {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockdivider>。
    pub fn new() -> Self {
        Self {
            r#type: Default::default(),
            extra: BTreeMap::new(),
        }
    }
}

/// 输入富文本块数学表达式。
/// 官方文档：<https://core.telegram.org/bots/api#inputrichblockmathematicalexpression>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockMathematicalExpression {
    r#type: InputRichBlockMathematicalExpressionType,
    /// 表达式。
    pub expression: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputRichBlockMathematicalExpression {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockmathematicalexpression>。
    pub fn new(expression: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            expression: expression.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 输入富文本块锚点。
/// 官方文档：<https://core.telegram.org/bots/api#inputrichblockanchor>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockAnchor {
    r#type: InputRichBlockAnchorType,
    /// 名称。
    pub name: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputRichBlockAnchor {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockanchor>。
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            name: name.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 输入富文本块列表。
/// 官方文档：<https://core.telegram.org/bots/api#inputrichblocklist>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockList {
    r#type: InputRichBlockListType,
    /// 项目。
    pub items: Vec<InputRichBlockListItem>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputRichBlockList {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblocklist>。
    pub fn new(items: impl Into<Vec<InputRichBlockListItem>>) -> Self {
        Self {
            r#type: Default::default(),
            items: items.into(),
            extra: BTreeMap::new(),
        }
    }
}

impl CollectAttachments for InputRichBlockList {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.items.collect(&format!("{pointer}/items"), attachments);
    }
}

/// 输入富文本块块引用。
/// 官方文档：<https://core.telegram.org/bots/api#inputrichblockblockquotation>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockBlockQuotation {
    r#type: InputRichBlockBlockQuotationType,
    /// 块。
    pub blocks: Vec<InputRichBlock>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 贷记。
    pub credit: Option<Box<RichText>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputRichBlockBlockQuotation {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockblockquotation>。
    pub fn new(blocks: impl Into<Vec<InputRichBlock>>) -> Self {
        Self {
            r#type: Default::default(),
            blocks: blocks.into(),
            credit: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置贷记。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockblockquotation>。
    pub fn credit(mut self, value: impl Into<RichText>) -> Self {
        self.credit = Some(Box::new(value.into()));
        self
    }
}

impl CollectAttachments for InputRichBlockBlockQuotation {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.blocks
            .collect(&format!("{pointer}/blocks"), attachments);
    }
}

/// 输入富文本块可展开块引用。
/// 官方文档：<https://core.telegram.org/bots/api#inputrichblockexpandableblockquotation>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockExpandableBlockQuotation {
    r#type: InputRichBlockExpandableBlockQuotationType,
    /// 块。
    pub blocks: Vec<InputRichBlock>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 贷记。
    pub credit: Option<Box<RichText>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputRichBlockExpandableBlockQuotation {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockexpandableblockquotation>。
    pub fn new(blocks: impl Into<Vec<InputRichBlock>>) -> Self {
        Self {
            r#type: Default::default(),
            blocks: blocks.into(),
            credit: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置贷记。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockexpandableblockquotation>。
    pub fn credit(mut self, value: impl Into<RichText>) -> Self {
        self.credit = Some(Box::new(value.into()));
        self
    }
}

impl CollectAttachments for InputRichBlockExpandableBlockQuotation {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.blocks
            .collect(&format!("{pointer}/blocks"), attachments);
    }
}

/// 输入富文本块引述引用。
/// 官方文档：<https://core.telegram.org/bots/api#inputrichblockpullquotation>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockPullQuotation {
    r#type: InputRichBlockPullQuotationType,
    /// 文本内容。
    pub text: Box<RichText>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 贷记。
    pub credit: Option<Box<RichText>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputRichBlockPullQuotation {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockpullquotation>。
    pub fn new(text: impl Into<RichText>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            credit: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置贷记。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockpullquotation>。
    pub fn credit(mut self, value: impl Into<RichText>) -> Self {
        self.credit = Some(Box::new(value.into()));
        self
    }
}

/// 输入富文本块拼贴。
/// 官方文档：<https://core.telegram.org/bots/api#inputrichblockcollage>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockCollage {
    r#type: InputRichBlockCollageType,
    /// 块。
    pub blocks: Vec<InputRichBlock>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<Box<RichBlockCaption>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputRichBlockCollage {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockcollage>。
    pub fn new(blocks: impl Into<Vec<InputRichBlock>>) -> Self {
        Self {
            r#type: Default::default(),
            blocks: blocks.into(),
            caption: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockcollage>。
    pub fn caption(mut self, value: impl Into<RichBlockCaption>) -> Self {
        self.caption = Some(Box::new(value.into()));
        self
    }
}

impl CollectAttachments for InputRichBlockCollage {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.blocks
            .collect(&format!("{pointer}/blocks"), attachments);
    }
}

/// 输入富文本块幻灯片。
/// 官方文档：<https://core.telegram.org/bots/api#inputrichblockslideshow>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockSlideshow {
    r#type: InputRichBlockSlideshowType,
    /// 块。
    pub blocks: Vec<InputRichBlock>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<Box<RichBlockCaption>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputRichBlockSlideshow {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockslideshow>。
    pub fn new(blocks: impl Into<Vec<InputRichBlock>>) -> Self {
        Self {
            r#type: Default::default(),
            blocks: blocks.into(),
            caption: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockslideshow>。
    pub fn caption(mut self, value: impl Into<RichBlockCaption>) -> Self {
        self.caption = Some(Box::new(value.into()));
        self
    }
}

impl CollectAttachments for InputRichBlockSlideshow {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.blocks
            .collect(&format!("{pointer}/blocks"), attachments);
    }
}

/// 输入富文本块表格。
/// 官方文档：<https://core.telegram.org/bots/api#inputrichblocktable>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockTable {
    r#type: InputRichBlockTableType,
    /// 单元格。
    pub cells: Vec<Vec<RichBlockTableCell>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否带边框。
    pub is_bordered: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否条纹。
    pub is_striped: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否紧凑。
    pub is_compact: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<Box<RichText>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputRichBlockTable {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblocktable>。
    pub fn new(cells: impl Into<Vec<Vec<RichBlockTableCell>>>) -> Self {
        Self {
            r#type: Default::default(),
            cells: cells.into(),
            is_bordered: None,
            is_striped: None,
            is_compact: None,
            caption: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置是否带边框。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblocktable>。
    pub fn is_bordered(mut self, value: bool) -> Self {
        self.is_bordered = Some(value);
        self
    }

    /// 设置是否条纹。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblocktable>。
    pub fn is_striped(mut self, value: bool) -> Self {
        self.is_striped = Some(value);
        self
    }

    /// 设置是否紧凑。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblocktable>。
    pub fn is_compact(mut self, value: bool) -> Self {
        self.is_compact = Some(value);
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblocktable>。
    pub fn caption(mut self, value: impl Into<RichText>) -> Self {
        self.caption = Some(Box::new(value.into()));
        self
    }
}

/// 输入富文本块详情。
/// 官方文档：<https://core.telegram.org/bots/api#inputrichblockdetails>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockDetails {
    r#type: InputRichBlockDetailsType,
    /// 摘要。
    pub summary: Box<RichText>,
    /// 块。
    pub blocks: Vec<InputRichBlock>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否开放。
    pub is_open: Option<bool>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputRichBlockDetails {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockdetails>。
    pub fn new(summary: impl Into<RichText>, blocks: impl Into<Vec<InputRichBlock>>) -> Self {
        Self {
            r#type: Default::default(),
            summary: Box::new(summary.into()),
            blocks: blocks.into(),
            is_open: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置是否开放。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockdetails>。
    pub fn is_open(mut self, value: bool) -> Self {
        self.is_open = Some(value);
        self
    }
}

impl CollectAttachments for InputRichBlockDetails {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.blocks
            .collect(&format!("{pointer}/blocks"), attachments);
    }
}

/// 输入富文本块地图。
/// 官方文档：<https://core.telegram.org/bots/api#inputrichblockmap>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockMap {
    r#type: InputRichBlockMapType,
    /// 位置。
    pub location: Box<Location>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 缩放。
    pub zoom: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 宽度（像素）。
    pub width: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 高度（像素）。
    pub height: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<Box<RichBlockCaption>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputRichBlockMap {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockmap>。
    pub fn new(location: impl Into<Location>) -> Self {
        Self {
            r#type: Default::default(),
            location: Box::new(location.into()),
            zoom: None,
            width: None,
            height: None,
            caption: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置缩放。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockmap>。
    pub fn zoom(mut self, value: i64) -> Self {
        self.zoom = Some(value);
        self
    }

    /// 设置宽度（像素）。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockmap>。
    pub fn width(mut self, value: i64) -> Self {
        self.width = Some(value);
        self
    }

    /// 设置高度（像素）。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockmap>。
    pub fn height(mut self, value: i64) -> Self {
        self.height = Some(value);
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockmap>。
    pub fn caption(mut self, value: impl Into<RichBlockCaption>) -> Self {
        self.caption = Some(Box::new(value.into()));
        self
    }
}

/// 输入富文本块按钮。
/// 官方文档：<https://core.telegram.org/bots/api#inputrichblockbuttons>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockButtons {
    r#type: InputRichBlockButtonsType,
    /// 按钮。
    pub buttons: Vec<RichMessageButton>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 对齐。
    pub align: Option<String>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputRichBlockButtons {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockbuttons>。
    pub fn new(buttons: impl Into<Vec<RichMessageButton>>) -> Self {
        Self {
            r#type: Default::default(),
            buttons: buttons.into(),
            align: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置对齐。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockbuttons>。
    pub fn align(mut self, value: impl Into<String>) -> Self {
        self.align = Some(value.into());
        self
    }
}

/// 输入富文本块动画。
/// 官方文档：<https://core.telegram.org/bots/api#inputrichblockanimation>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockAnimation {
    r#type: InputRichBlockAnimationType,
    /// 动画。
    pub animation: Box<InputMediaAnimation>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<Box<RichBlockCaption>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputRichBlockAnimation {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockanimation>。
    pub fn new(animation: impl Into<InputMediaAnimation>) -> Self {
        Self {
            r#type: Default::default(),
            animation: Box::new(animation.into()),
            caption: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockanimation>。
    pub fn caption(mut self, value: impl Into<RichBlockCaption>) -> Self {
        self.caption = Some(Box::new(value.into()));
        self
    }
}

impl CollectAttachments for InputRichBlockAnimation {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.animation
            .collect(&format!("{pointer}/animation"), attachments);
    }
}

/// 输入富文本块音频。
/// 官方文档：<https://core.telegram.org/bots/api#inputrichblockaudio>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockAudio {
    r#type: InputRichBlockAudioType,
    /// 音频。
    pub audio: Box<InputMediaAudio>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<Box<RichBlockCaption>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputRichBlockAudio {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockaudio>。
    pub fn new(audio: impl Into<InputMediaAudio>) -> Self {
        Self {
            r#type: Default::default(),
            audio: Box::new(audio.into()),
            caption: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockaudio>。
    pub fn caption(mut self, value: impl Into<RichBlockCaption>) -> Self {
        self.caption = Some(Box::new(value.into()));
        self
    }
}

impl CollectAttachments for InputRichBlockAudio {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.audio.collect(&format!("{pointer}/audio"), attachments);
    }
}

/// 输入富文本块文档。
/// 官方文档：<https://core.telegram.org/bots/api#inputrichblockdocument>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockDocument {
    r#type: InputRichBlockDocumentType,
    /// 文档。
    pub document: Box<InputMediaDocument>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<Box<RichBlockCaption>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputRichBlockDocument {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockdocument>。
    pub fn new(document: impl Into<InputMediaDocument>) -> Self {
        Self {
            r#type: Default::default(),
            document: Box::new(document.into()),
            caption: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockdocument>。
    pub fn caption(mut self, value: impl Into<RichBlockCaption>) -> Self {
        self.caption = Some(Box::new(value.into()));
        self
    }
}

impl CollectAttachments for InputRichBlockDocument {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.document
            .collect(&format!("{pointer}/document"), attachments);
    }
}

/// 输入富文本块图片。
/// 官方文档：<https://core.telegram.org/bots/api#inputrichblockphoto>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockPhoto {
    r#type: InputRichBlockPhotoType,
    /// 图片。
    pub photo: Box<InputMediaPhoto>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<Box<RichBlockCaption>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputRichBlockPhoto {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockphoto>。
    pub fn new(photo: impl Into<InputMediaPhoto>) -> Self {
        Self {
            r#type: Default::default(),
            photo: Box::new(photo.into()),
            caption: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockphoto>。
    pub fn caption(mut self, value: impl Into<RichBlockCaption>) -> Self {
        self.caption = Some(Box::new(value.into()));
        self
    }
}

impl CollectAttachments for InputRichBlockPhoto {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.photo.collect(&format!("{pointer}/photo"), attachments);
    }
}

/// 输入富文本块视频。
/// 官方文档：<https://core.telegram.org/bots/api#inputrichblockvideo>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockVideo {
    r#type: InputRichBlockVideoType,
    /// 视频。
    pub video: Box<InputMediaVideo>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<Box<RichBlockCaption>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputRichBlockVideo {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockvideo>。
    pub fn new(video: impl Into<InputMediaVideo>) -> Self {
        Self {
            r#type: Default::default(),
            video: Box::new(video.into()),
            caption: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockvideo>。
    pub fn caption(mut self, value: impl Into<RichBlockCaption>) -> Self {
        self.caption = Some(Box::new(value.into()));
        self
    }
}

impl CollectAttachments for InputRichBlockVideo {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.video.collect(&format!("{pointer}/video"), attachments);
    }
}

/// 输入富文本块语音短消息。
/// 官方文档：<https://core.telegram.org/bots/api#inputrichblockvoicenote>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockVoiceNote {
    r#type: InputRichBlockVoiceNoteType,
    /// 语音短消息。
    pub voice_note: Box<InputMediaVoiceNote>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<Box<RichBlockCaption>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputRichBlockVoiceNote {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockvoicenote>。
    pub fn new(voice_note: impl Into<InputMediaVoiceNote>) -> Self {
        Self {
            r#type: Default::default(),
            voice_note: Box::new(voice_note.into()),
            caption: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockvoicenote>。
    pub fn caption(mut self, value: impl Into<RichBlockCaption>) -> Self {
        self.caption = Some(Box::new(value.into()));
        self
    }
}

impl CollectAttachments for InputRichBlockVoiceNote {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.voice_note
            .collect(&format!("{pointer}/voice_note"), attachments);
    }
}

/// 输入富文本块思考。
/// 官方文档：<https://core.telegram.org/bots/api#inputrichblockthinking>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichBlockThinking {
    r#type: InputRichBlockThinkingType,
    /// 文本内容。
    pub text: Box<RichText>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputRichBlockThinking {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichblockthinking>。
    pub fn new(text: impl Into<RichText>) -> Self {
        Self {
            r#type: Default::default(),
            text: Box::new(text.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 输入富文本消息内容。
/// 官方文档：<https://core.telegram.org/bots/api#inputrichmessagecontent>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputRichMessageContent {
    /// 富文本消息。
    pub rich_message: Box<InputRichMessage>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputRichMessageContent {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputrichmessagecontent>。
    pub fn new(rich_message: impl Into<InputRichMessage>) -> Self {
        Self {
            rich_message: Box::new(rich_message.into()),
            extra: BTreeMap::new(),
        }
    }
}

impl CollectAttachments for InputRichMessageContent {
    fn collect<'a>(&'a self, pointer: &str, attachments: &mut Vec<Attachment<'a>>) {
        self.rich_message
            .collect(&format!("{pointer}/rich_message"), attachments);
    }
}

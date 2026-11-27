use super::tags::{
    WidgetQueryTypeDataType, WidgetQueryTypeSentTransactionType, WidgetQueryTypeSignDataType,
};
use crate::ParseMode;
use crate::{Chat, MessageEntity, TonWalletCard, User};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// Widget。
/// 官方文档：<https://core.telegram.org/bots/api#widget>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Widget {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 唯一标识符。
    pub id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 宽度（像素）。
    pub width: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 高度（像素）。
    pub height: Option<i64>,
    /// HTML 内容。
    pub html: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 公开数据。
    pub public_data: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 聊天数据。
    pub chat_data: Option<String>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl Widget {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#widget>。
    pub fn new(html: impl Into<String>) -> Self {
        Self {
            id: None,
            width: None,
            height: None,
            html: html.into(),
            public_data: None,
            chat_data: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置唯一标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#widget>。
    pub fn id(mut self, value: impl Into<String>) -> Self {
        self.id = Some(value.into());
        self
    }

    /// 设置宽度（像素）。
    /// 官方文档：<https://core.telegram.org/bots/api#widget>。
    pub fn width(mut self, value: i64) -> Self {
        self.width = Some(value);
        self
    }

    /// 设置高度（像素）。
    /// 官方文档：<https://core.telegram.org/bots/api#widget>。
    pub fn height(mut self, value: i64) -> Self {
        self.height = Some(value);
        self
    }

    /// 设置公开数据。
    /// 官方文档：<https://core.telegram.org/bots/api#widget>。
    pub fn public_data(mut self, value: impl Into<String>) -> Self {
        self.public_data = Some(value.into());
        self
    }

    /// 设置聊天数据。
    /// 官方文档：<https://core.telegram.org/bots/api#widget>。
    pub fn chat_data(mut self, value: impl Into<String>) -> Self {
        self.chat_data = Some(value.into());
        self
    }
}

/// Widget查询类型。
/// 官方文档：<https://core.telegram.org/bots/api#widgetquerytype>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum WidgetQueryType {
    /// 数据。
    Data(Box<WidgetQueryTypeData>),
    /// 签名数据。
    SignData(Box<WidgetQueryTypeSignData>),
    /// 已发送交易。
    SentTransaction(Box<WidgetQueryTypeSentTransaction>),
}

impl From<WidgetQueryTypeData> for WidgetQueryType {
    fn from(value: WidgetQueryTypeData) -> Self {
        Self::Data(Box::new(value))
    }
}

impl From<WidgetQueryTypeSignData> for WidgetQueryType {
    fn from(value: WidgetQueryTypeSignData) -> Self {
        Self::SignData(Box::new(value))
    }
}

impl From<WidgetQueryTypeSentTransaction> for WidgetQueryType {
    fn from(value: WidgetQueryTypeSentTransaction) -> Self {
        Self::SentTransaction(Box::new(value))
    }
}

/// Widget查询类型数据。
/// 官方文档：<https://core.telegram.org/bots/api#widgetquerytypedata>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct WidgetQueryTypeData {
    r#type: WidgetQueryTypeDataType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 钱包卡片。
    pub wallet_card: Option<Box<TonWalletCard>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl WidgetQueryTypeData {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#widgetquerytypedata>。
    pub fn new() -> Self {
        Self {
            r#type: Default::default(),
            wallet_card: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置钱包卡片。
    /// 官方文档：<https://core.telegram.org/bots/api#widgetquerytypedata>。
    pub fn wallet_card(mut self, value: impl Into<TonWalletCard>) -> Self {
        self.wallet_card = Some(Box::new(value.into()));
        self
    }
}

/// Widget查询类型签名数据。
/// 官方文档：<https://core.telegram.org/bots/api#widgetquerytypesigndata>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WidgetQueryTypeSignData {
    r#type: WidgetQueryTypeSignDataType,
    /// 钱包。
    pub wallet: Box<WidgetQueryWallet>,
    /// 签名数据。
    pub sign_data: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl WidgetQueryTypeSignData {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#widgetquerytypesigndata>。
    pub fn new(wallet: impl Into<WidgetQueryWallet>, sign_data: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            wallet: Box::new(wallet.into()),
            sign_data: sign_data.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// Widget查询类型已发送交易。
/// 官方文档：<https://core.telegram.org/bots/api#widgetquerytypesenttransaction>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WidgetQueryTypeSentTransaction {
    r#type: WidgetQueryTypeSentTransactionType,
    /// 钱包。
    pub wallet: Box<WidgetQueryWallet>,
    /// 消息哈希。
    pub msg_hash: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl WidgetQueryTypeSentTransaction {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#widgetquerytypesenttransaction>。
    pub fn new(wallet: impl Into<WidgetQueryWallet>, msg_hash: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            wallet: Box::new(wallet.into()),
            msg_hash: msg_hash.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// Widget查询钱包。
/// 官方文档：<https://core.telegram.org/bots/api#widgetquerywallet>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WidgetQueryWallet {
    /// 地址。
    pub address: String,
    /// 以货币最小单位计的金额。
    pub amount: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 公开公钥。
    pub public_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 状态初始化。
    pub state_init: Option<String>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl WidgetQueryWallet {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#widgetquerywallet>。
    pub fn new(address: impl Into<String>, amount: impl Into<String>) -> Self {
        Self {
            address: address.into(),
            amount: amount.into(),
            public_key: None,
            state_init: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置公开公钥。
    /// 官方文档：<https://core.telegram.org/bots/api#widgetquerywallet>。
    pub fn public_key(mut self, value: impl Into<String>) -> Self {
        self.public_key = Some(value.into());
        self
    }

    /// 设置状态初始化。
    /// 官方文档：<https://core.telegram.org/bots/api#widgetquerywallet>。
    pub fn state_init(mut self, value: impl Into<String>) -> Self {
        self.state_init = Some(value.into());
        self
    }
}

/// Widget查询。
/// 官方文档：<https://core.telegram.org/bots/api#widgetquery>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WidgetQuery {
    /// 唯一标识符。
    pub id: String,
    /// 发起用户。
    pub from: Box<User>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 聊天。
    pub chat: Option<Box<Chat>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 消息标识符。
    pub message_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 内联消息标识符。
    pub inline_message_id: Option<String>,
    /// 聊天实例。
    pub chat_instance: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 聊天类型。
    pub chat_type: Option<String>,
    /// 对象类型。
    pub r#type: Box<WidgetQueryType>,
    /// 业务数据。
    pub data: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Widget标识符。
    pub widget_id: Option<String>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl WidgetQuery {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#widgetquery>。
    pub fn new(
        id: impl Into<String>,
        from: impl Into<User>,
        chat_instance: impl Into<String>,
        r#type: impl Into<WidgetQueryType>,
        data: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            from: Box::new(from.into()),
            chat: None,
            message_id: None,
            inline_message_id: None,
            chat_instance: chat_instance.into(),
            chat_type: None,
            r#type: Box::new(r#type.into()),
            data: data.into(),
            widget_id: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#widgetquery>。
    pub fn chat(mut self, value: impl Into<Chat>) -> Self {
        self.chat = Some(Box::new(value.into()));
        self
    }

    /// 设置消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#widgetquery>。
    pub fn message_id(mut self, value: i64) -> Self {
        self.message_id = Some(value);
        self
    }

    /// 设置内联消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#widgetquery>。
    pub fn inline_message_id(mut self, value: impl Into<String>) -> Self {
        self.inline_message_id = Some(value.into());
        self
    }

    /// 设置聊天类型。
    /// 官方文档：<https://core.telegram.org/bots/api#widgetquery>。
    pub fn chat_type(mut self, value: impl Into<String>) -> Self {
        self.chat_type = Some(value.into());
        self
    }

    /// 设置Widget标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#widgetquery>。
    pub fn widget_id(mut self, value: impl Into<String>) -> Self {
        self.widget_id = Some(value.into());
        self
    }
}

/// 已分享Widget查询。
/// 官方文档：<https://core.telegram.org/bots/api#sharedwidgetquery>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SharedWidgetQuery {
    /// 唯一标识符。
    pub id: String,
    /// 发起用户。
    pub from: Box<User>,
    /// 对象类型。
    pub r#type: Box<WidgetQueryType>,
    /// 业务数据。
    pub data: String,
    /// Widget标识符。
    pub widget_id: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl SharedWidgetQuery {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#sharedwidgetquery>。
    pub fn new(
        id: impl Into<String>,
        from: impl Into<User>,
        r#type: impl Into<WidgetQueryType>,
        data: impl Into<String>,
        widget_id: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            from: Box::new(from.into()),
            r#type: Box::new(r#type.into()),
            data: data.into(),
            widget_id: widget_id.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 输入Widget消息内容。
/// 官方文档：<https://core.telegram.org/bots/api#inputwidgetmessagecontent>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputWidgetMessageContent {
    /// HTML 内容。
    pub html: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 宽度（像素）。
    pub width: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 高度（像素）。
    pub height: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 公开数据。
    pub public_data: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 聊天数据。
    pub chat_data: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本格式，支持 HTML 或 MarkdownV2。
    pub parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明中的文本实体。
    pub caption_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 展示媒体说明上方媒体。
    pub show_caption_above_media: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 允许查询。
    pub allow_queries: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否已分享。
    pub is_shared: Option<bool>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputWidgetMessageContent {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputwidgetmessagecontent>。
    pub fn new(html: impl Into<String>) -> Self {
        Self {
            html: html.into(),
            width: None,
            height: None,
            public_data: None,
            chat_data: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            allow_queries: None,
            is_shared: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置宽度（像素）。
    /// 官方文档：<https://core.telegram.org/bots/api#inputwidgetmessagecontent>。
    pub fn width(mut self, value: i64) -> Self {
        self.width = Some(value);
        self
    }

    /// 设置高度（像素）。
    /// 官方文档：<https://core.telegram.org/bots/api#inputwidgetmessagecontent>。
    pub fn height(mut self, value: i64) -> Self {
        self.height = Some(value);
        self
    }

    /// 设置公开数据。
    /// 官方文档：<https://core.telegram.org/bots/api#inputwidgetmessagecontent>。
    pub fn public_data(mut self, value: impl Into<String>) -> Self {
        self.public_data = Some(value.into());
        self
    }

    /// 设置聊天数据。
    /// 官方文档：<https://core.telegram.org/bots/api#inputwidgetmessagecontent>。
    pub fn chat_data(mut self, value: impl Into<String>) -> Self {
        self.chat_data = Some(value.into());
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inputwidgetmessagecontent>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#inputwidgetmessagecontent>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#inputwidgetmessagecontent>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置展示媒体说明上方媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#inputwidgetmessagecontent>。
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }

    /// 设置允许查询。
    /// 官方文档：<https://core.telegram.org/bots/api#inputwidgetmessagecontent>。
    pub fn allow_queries(mut self, value: bool) -> Self {
        self.allow_queries = Some(value);
        self
    }

    /// 设置是否已分享。
    /// 官方文档：<https://core.telegram.org/bots/api#inputwidgetmessagecontent>。
    pub fn is_shared(mut self, value: bool) -> Self {
        self.is_shared = Some(value);
        self
    }
}

/// 输入已分享Widget消息内容。
/// 官方文档：<https://core.telegram.org/bots/api#inputsharedwidgetmessagecontent>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct InputSharedWidgetMessageContent {
    /// Widget标识符。
    pub widget_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 聊天数据。
    pub chat_data: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明。
    pub caption: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本格式，支持 HTML 或 MarkdownV2。
    pub parse_mode: Option<ParseMode>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 媒体说明中的文本实体。
    pub caption_entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 展示媒体说明上方媒体。
    pub show_caption_above_media: Option<bool>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl InputSharedWidgetMessageContent {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#inputsharedwidgetmessagecontent>。
    pub fn new(widget_id: impl Into<String>) -> Self {
        Self {
            widget_id: widget_id.into(),
            chat_data: None,
            caption: None,
            parse_mode: None,
            caption_entities: None,
            show_caption_above_media: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置聊天数据。
    /// 官方文档：<https://core.telegram.org/bots/api#inputsharedwidgetmessagecontent>。
    pub fn chat_data(mut self, value: impl Into<String>) -> Self {
        self.chat_data = Some(value.into());
        self
    }

    /// 设置媒体说明。
    /// 官方文档：<https://core.telegram.org/bots/api#inputsharedwidgetmessagecontent>。
    pub fn caption(mut self, value: impl Into<String>) -> Self {
        self.caption = Some(value.into());
        self
    }

    /// 设置文本格式，支持 HTML 或 MarkdownV2。
    /// 官方文档：<https://core.telegram.org/bots/api#inputsharedwidgetmessagecontent>。
    pub fn parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.parse_mode = Some(value.into());
        self
    }

    /// 设置媒体说明中的文本实体。
    /// 官方文档：<https://core.telegram.org/bots/api#inputsharedwidgetmessagecontent>。
    pub fn caption_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.caption_entities = Some(value.into());
        self
    }

    /// 设置展示媒体说明上方媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#inputsharedwidgetmessagecontent>。
    pub fn show_caption_above_media(mut self, value: bool) -> Self {
        self.show_caption_above_media = Some(value);
        self
    }
}

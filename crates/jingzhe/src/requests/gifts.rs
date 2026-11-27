use crate::ParseMode;
use crate::{
    AcceptedGiftTypes, ChatId, Gifts, MessageEntity, Method, OwnedGifts, Request, UniqueGift,
};
use serde::{Deserialize, Serialize};

/// 转换礼物目标Stars请求。
/// 官方文档：<https://core.telegram.org/bots/api#convertgifttostars>。
#[derive(Clone, Serialize, Deserialize)]
pub struct ConvertGiftToStars {
    /// 商业账户连接标识符。
    business_connection_id: String,
    /// 已拥有礼物标识符。
    owned_gift_id: String,
}

impl std::fmt::Debug for ConvertGiftToStars {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ConvertGiftToStars")
            .finish_non_exhaustive()
    }
}

impl ConvertGiftToStars {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#convertgifttostars>。
    pub fn new(
        business_connection_id: impl Into<String>,
        owned_gift_id: impl Into<String>,
    ) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            owned_gift_id: owned_gift_id.into(),
        }
    }
}

impl Request for ConvertGiftToStars {
    type Response = bool;
    const METHOD: Method = Method::ConvertGiftToStars;
}

/// 删除商业账户礼物请求。
/// 官方文档：<https://core.telegram.org/bots/api#deletebusinessaccountgift>。
#[derive(Clone, Serialize, Deserialize)]
pub struct DeleteBusinessAccountGift {
    /// 商业账户连接标识符。
    business_connection_id: String,
    /// 已拥有礼物标识符。
    owned_gift_id: String,
}

impl std::fmt::Debug for DeleteBusinessAccountGift {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DeleteBusinessAccountGift")
            .finish_non_exhaustive()
    }
}

impl DeleteBusinessAccountGift {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#deletebusinessaccountgift>。
    pub fn new(
        business_connection_id: impl Into<String>,
        owned_gift_id: impl Into<String>,
    ) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            owned_gift_id: owned_gift_id.into(),
        }
    }
}

impl Request for DeleteBusinessAccountGift {
    type Response = bool;
    const METHOD: Method = Method::DeleteBusinessAccountGift;
}

/// 获取可用礼物请求。
/// 官方文档：<https://core.telegram.org/bots/api#getavailablegifts>。
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct GetAvailableGifts {}

impl std::fmt::Debug for GetAvailableGifts {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GetAvailableGifts")
            .finish_non_exhaustive()
    }
}

impl GetAvailableGifts {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getavailablegifts>。
    pub fn new() -> Self {
        Self {}
    }
}

impl Request for GetAvailableGifts {
    type Response = Gifts;
    const METHOD: Method = Method::GetAvailableGifts;
}

/// 获取商业账户礼物请求。
/// 官方文档：<https://core.telegram.org/bots/api#getbusinessaccountgifts>。
#[derive(Clone, Serialize, Deserialize)]
pub struct GetBusinessAccountGifts {
    /// 商业账户连接标识符。
    business_connection_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 排除未保存。
    exclude_unsaved: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 排除已保存。
    exclude_saved: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 排除不限量。
    exclude_unlimited: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 排除限量可升级。
    exclude_limited_upgradable: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 排除限量非可升级。
    exclude_limited_non_upgradable: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 排除唯一。
    exclude_unique: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 排除来源区块链。
    exclude_from_blockchain: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 排序由价格。
    sort_by_price: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 偏移量。
    offset: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 返回数量上限。
    limit: Option<i64>,
}

impl std::fmt::Debug for GetBusinessAccountGifts {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GetBusinessAccountGifts")
            .finish_non_exhaustive()
    }
}

impl GetBusinessAccountGifts {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getbusinessaccountgifts>。
    pub fn new(business_connection_id: impl Into<String>) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            exclude_unsaved: None,
            exclude_saved: None,
            exclude_unlimited: None,
            exclude_limited_upgradable: None,
            exclude_limited_non_upgradable: None,
            exclude_unique: None,
            exclude_from_blockchain: None,
            sort_by_price: None,
            offset: None,
            limit: None,
        }
    }

    /// 设置排除未保存。
    /// 官方文档：<https://core.telegram.org/bots/api#getbusinessaccountgifts>。
    pub fn exclude_unsaved(mut self, value: bool) -> Self {
        self.exclude_unsaved = Some(value);
        self
    }

    /// 设置排除已保存。
    /// 官方文档：<https://core.telegram.org/bots/api#getbusinessaccountgifts>。
    pub fn exclude_saved(mut self, value: bool) -> Self {
        self.exclude_saved = Some(value);
        self
    }

    /// 设置排除不限量。
    /// 官方文档：<https://core.telegram.org/bots/api#getbusinessaccountgifts>。
    pub fn exclude_unlimited(mut self, value: bool) -> Self {
        self.exclude_unlimited = Some(value);
        self
    }

    /// 设置排除限量可升级。
    /// 官方文档：<https://core.telegram.org/bots/api#getbusinessaccountgifts>。
    pub fn exclude_limited_upgradable(mut self, value: bool) -> Self {
        self.exclude_limited_upgradable = Some(value);
        self
    }

    /// 设置排除限量非可升级。
    /// 官方文档：<https://core.telegram.org/bots/api#getbusinessaccountgifts>。
    pub fn exclude_limited_non_upgradable(mut self, value: bool) -> Self {
        self.exclude_limited_non_upgradable = Some(value);
        self
    }

    /// 设置排除唯一。
    /// 官方文档：<https://core.telegram.org/bots/api#getbusinessaccountgifts>。
    pub fn exclude_unique(mut self, value: bool) -> Self {
        self.exclude_unique = Some(value);
        self
    }

    /// 设置排除来源区块链。
    /// 官方文档：<https://core.telegram.org/bots/api#getbusinessaccountgifts>。
    pub fn exclude_from_blockchain(mut self, value: bool) -> Self {
        self.exclude_from_blockchain = Some(value);
        self
    }

    /// 设置排序由价格。
    /// 官方文档：<https://core.telegram.org/bots/api#getbusinessaccountgifts>。
    pub fn sort_by_price(mut self, value: bool) -> Self {
        self.sort_by_price = Some(value);
        self
    }

    /// 设置偏移量。
    /// 官方文档：<https://core.telegram.org/bots/api#getbusinessaccountgifts>。
    pub fn offset(mut self, value: impl Into<String>) -> Self {
        self.offset = Some(value.into());
        self
    }

    /// 设置返回数量上限。
    /// 官方文档：<https://core.telegram.org/bots/api#getbusinessaccountgifts>。
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }
}

impl Request for GetBusinessAccountGifts {
    type Response = OwnedGifts;
    const METHOD: Method = Method::GetBusinessAccountGifts;
}

/// 获取聊天礼物请求。
/// 官方文档：<https://core.telegram.org/bots/api#getchatgifts>。
#[derive(Clone, Serialize, Deserialize)]
pub struct GetChatGifts {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 排除未保存。
    exclude_unsaved: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 排除已保存。
    exclude_saved: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 排除不限量。
    exclude_unlimited: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 排除限量可升级。
    exclude_limited_upgradable: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 排除限量非可升级。
    exclude_limited_non_upgradable: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 排除来源区块链。
    exclude_from_blockchain: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 排除唯一。
    exclude_unique: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 排序由价格。
    sort_by_price: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 偏移量。
    offset: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 返回数量上限。
    limit: Option<i64>,
}

impl std::fmt::Debug for GetChatGifts {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GetChatGifts")
            .finish_non_exhaustive()
    }
}

impl GetChatGifts {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getchatgifts>。
    pub fn new(chat_id: impl Into<ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
            exclude_unsaved: None,
            exclude_saved: None,
            exclude_unlimited: None,
            exclude_limited_upgradable: None,
            exclude_limited_non_upgradable: None,
            exclude_from_blockchain: None,
            exclude_unique: None,
            sort_by_price: None,
            offset: None,
            limit: None,
        }
    }

    /// 设置排除未保存。
    /// 官方文档：<https://core.telegram.org/bots/api#getchatgifts>。
    pub fn exclude_unsaved(mut self, value: bool) -> Self {
        self.exclude_unsaved = Some(value);
        self
    }

    /// 设置排除已保存。
    /// 官方文档：<https://core.telegram.org/bots/api#getchatgifts>。
    pub fn exclude_saved(mut self, value: bool) -> Self {
        self.exclude_saved = Some(value);
        self
    }

    /// 设置排除不限量。
    /// 官方文档：<https://core.telegram.org/bots/api#getchatgifts>。
    pub fn exclude_unlimited(mut self, value: bool) -> Self {
        self.exclude_unlimited = Some(value);
        self
    }

    /// 设置排除限量可升级。
    /// 官方文档：<https://core.telegram.org/bots/api#getchatgifts>。
    pub fn exclude_limited_upgradable(mut self, value: bool) -> Self {
        self.exclude_limited_upgradable = Some(value);
        self
    }

    /// 设置排除限量非可升级。
    /// 官方文档：<https://core.telegram.org/bots/api#getchatgifts>。
    pub fn exclude_limited_non_upgradable(mut self, value: bool) -> Self {
        self.exclude_limited_non_upgradable = Some(value);
        self
    }

    /// 设置排除来源区块链。
    /// 官方文档：<https://core.telegram.org/bots/api#getchatgifts>。
    pub fn exclude_from_blockchain(mut self, value: bool) -> Self {
        self.exclude_from_blockchain = Some(value);
        self
    }

    /// 设置排除唯一。
    /// 官方文档：<https://core.telegram.org/bots/api#getchatgifts>。
    pub fn exclude_unique(mut self, value: bool) -> Self {
        self.exclude_unique = Some(value);
        self
    }

    /// 设置排序由价格。
    /// 官方文档：<https://core.telegram.org/bots/api#getchatgifts>。
    pub fn sort_by_price(mut self, value: bool) -> Self {
        self.sort_by_price = Some(value);
        self
    }

    /// 设置偏移量。
    /// 官方文档：<https://core.telegram.org/bots/api#getchatgifts>。
    pub fn offset(mut self, value: impl Into<String>) -> Self {
        self.offset = Some(value.into());
        self
    }

    /// 设置返回数量上限。
    /// 官方文档：<https://core.telegram.org/bots/api#getchatgifts>。
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }
}

impl Request for GetChatGifts {
    type Response = OwnedGifts;
    const METHOD: Method = Method::GetChatGifts;
}

/// 获取唯一礼物请求。
/// 官方文档：<https://core.telegram.org/bots/api#getuniquegift>。
#[derive(Clone, Serialize, Deserialize)]
pub struct GetUniqueGift {
    /// 名称。
    name: String,
}

impl std::fmt::Debug for GetUniqueGift {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GetUniqueGift")
            .finish_non_exhaustive()
    }
}

impl GetUniqueGift {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getuniquegift>。
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}

impl Request for GetUniqueGift {
    type Response = UniqueGift;
    const METHOD: Method = Method::GetUniqueGift;
}

/// 获取用户礼物请求。
/// 官方文档：<https://core.telegram.org/bots/api#getusergifts>。
#[derive(Clone, Serialize, Deserialize)]
pub struct GetUserGifts {
    /// 用户标识符。
    user_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 排除不限量。
    exclude_unlimited: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 排除限量可升级。
    exclude_limited_upgradable: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 排除限量非可升级。
    exclude_limited_non_upgradable: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 排除来源区块链。
    exclude_from_blockchain: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 排除唯一。
    exclude_unique: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 排序由价格。
    sort_by_price: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 偏移量。
    offset: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 返回数量上限。
    limit: Option<i64>,
}

impl std::fmt::Debug for GetUserGifts {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GetUserGifts")
            .finish_non_exhaustive()
    }
}

impl GetUserGifts {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getusergifts>。
    pub fn new(user_id: i64) -> Self {
        Self {
            user_id,
            exclude_unlimited: None,
            exclude_limited_upgradable: None,
            exclude_limited_non_upgradable: None,
            exclude_from_blockchain: None,
            exclude_unique: None,
            sort_by_price: None,
            offset: None,
            limit: None,
        }
    }

    /// 设置排除不限量。
    /// 官方文档：<https://core.telegram.org/bots/api#getusergifts>。
    pub fn exclude_unlimited(mut self, value: bool) -> Self {
        self.exclude_unlimited = Some(value);
        self
    }

    /// 设置排除限量可升级。
    /// 官方文档：<https://core.telegram.org/bots/api#getusergifts>。
    pub fn exclude_limited_upgradable(mut self, value: bool) -> Self {
        self.exclude_limited_upgradable = Some(value);
        self
    }

    /// 设置排除限量非可升级。
    /// 官方文档：<https://core.telegram.org/bots/api#getusergifts>。
    pub fn exclude_limited_non_upgradable(mut self, value: bool) -> Self {
        self.exclude_limited_non_upgradable = Some(value);
        self
    }

    /// 设置排除来源区块链。
    /// 官方文档：<https://core.telegram.org/bots/api#getusergifts>。
    pub fn exclude_from_blockchain(mut self, value: bool) -> Self {
        self.exclude_from_blockchain = Some(value);
        self
    }

    /// 设置排除唯一。
    /// 官方文档：<https://core.telegram.org/bots/api#getusergifts>。
    pub fn exclude_unique(mut self, value: bool) -> Self {
        self.exclude_unique = Some(value);
        self
    }

    /// 设置排序由价格。
    /// 官方文档：<https://core.telegram.org/bots/api#getusergifts>。
    pub fn sort_by_price(mut self, value: bool) -> Self {
        self.sort_by_price = Some(value);
        self
    }

    /// 设置偏移量。
    /// 官方文档：<https://core.telegram.org/bots/api#getusergifts>。
    pub fn offset(mut self, value: impl Into<String>) -> Self {
        self.offset = Some(value.into());
        self
    }

    /// 设置返回数量上限。
    /// 官方文档：<https://core.telegram.org/bots/api#getusergifts>。
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }
}

impl Request for GetUserGifts {
    type Response = OwnedGifts;
    const METHOD: Method = Method::GetUserGifts;
}

/// 礼物Premium订阅请求。
/// 官方文档：<https://core.telegram.org/bots/api#giftpremiumsubscription>。
#[derive(Clone, Serialize, Deserialize)]
pub struct GiftPremiumSubscription {
    /// 用户标识符。
    user_id: i64,
    /// 月数量。
    month_count: i64,
    /// Stars数量。
    star_count: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 文本内容。
    text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 文本解析模式。
    text_parse_mode: Option<ParseMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 文本entities。
    text_entities: Option<Vec<MessageEntity>>,
}

impl std::fmt::Debug for GiftPremiumSubscription {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GiftPremiumSubscription")
            .finish_non_exhaustive()
    }
}

impl GiftPremiumSubscription {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#giftpremiumsubscription>。
    pub fn new(user_id: i64, month_count: i64, star_count: i64) -> Self {
        Self {
            user_id,
            month_count,
            star_count,
            text: None,
            text_parse_mode: None,
            text_entities: None,
        }
    }

    /// 设置文本内容。
    /// 官方文档：<https://core.telegram.org/bots/api#giftpremiumsubscription>。
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    /// 设置文本解析模式。
    /// 官方文档：<https://core.telegram.org/bots/api#giftpremiumsubscription>。
    pub fn text_parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.text_parse_mode = Some(value.into());
        self
    }

    /// 设置文本entities。
    /// 官方文档：<https://core.telegram.org/bots/api#giftpremiumsubscription>。
    pub fn text_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.text_entities = Some(value.into());
        self
    }
}

impl Request for GiftPremiumSubscription {
    type Response = bool;
    const METHOD: Method = Method::GiftPremiumSubscription;
}

/// 发送礼物请求。
/// 官方文档：<https://core.telegram.org/bots/api#sendgift>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SendGift {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 用户标识符。
    user_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 聊天标识符或公开用户名。
    chat_id: Option<ChatId>,
    /// 礼物标识符。
    gift_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 支付适用升级。
    pay_for_upgrade: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 文本内容。
    text: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 文本解析模式。
    text_parse_mode: Option<ParseMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 文本entities。
    text_entities: Option<Vec<MessageEntity>>,
}

impl std::fmt::Debug for SendGift {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("SendGift").finish_non_exhaustive()
    }
}

impl SendGift {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#sendgift>。
    pub fn new(chat_id: impl Into<ChatId>, gift_id: impl Into<String>) -> Self {
        Self {
            user_id: None,
            chat_id: Some(chat_id.into()),
            gift_id: gift_id.into(),
            pay_for_upgrade: None,
            text: None,
            text_parse_mode: None,
            text_entities: None,
        }
    }

    /// 设置用户标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendgift>。
    pub fn user_id(mut self, value: i64) -> Self {
        self.user_id = Some(value);
        self
    }

    /// 设置聊天标识符或公开用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#sendgift>。
    pub fn chat_id(mut self, value: impl Into<ChatId>) -> Self {
        self.chat_id = Some(value.into());
        self
    }

    /// 设置支付适用升级。
    /// 官方文档：<https://core.telegram.org/bots/api#sendgift>。
    pub fn pay_for_upgrade(mut self, value: bool) -> Self {
        self.pay_for_upgrade = Some(value);
        self
    }

    /// 设置文本内容。
    /// 官方文档：<https://core.telegram.org/bots/api#sendgift>。
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    /// 设置文本解析模式。
    /// 官方文档：<https://core.telegram.org/bots/api#sendgift>。
    pub fn text_parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.text_parse_mode = Some(value.into());
        self
    }

    /// 设置文本entities。
    /// 官方文档：<https://core.telegram.org/bots/api#sendgift>。
    pub fn text_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.text_entities = Some(value.into());
        self
    }
}

impl Request for SendGift {
    type Response = bool;
    const METHOD: Method = Method::SendGift;
}

/// 设置商业账户礼物设置请求。
/// 官方文档：<https://core.telegram.org/bots/api#setbusinessaccountgiftsettings>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SetBusinessAccountGiftSettings {
    /// 商业账户连接标识符。
    business_connection_id: String,
    /// 展示礼物按钮。
    show_gift_button: bool,
    /// 已接受礼物类型。
    accepted_gift_types: Box<AcceptedGiftTypes>,
}

impl std::fmt::Debug for SetBusinessAccountGiftSettings {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetBusinessAccountGiftSettings")
            .finish_non_exhaustive()
    }
}

impl SetBusinessAccountGiftSettings {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setbusinessaccountgiftsettings>。
    pub fn new(
        business_connection_id: impl Into<String>,
        show_gift_button: bool,
        accepted_gift_types: impl Into<AcceptedGiftTypes>,
    ) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            show_gift_button,
            accepted_gift_types: Box::new(accepted_gift_types.into()),
        }
    }
}

impl Request for SetBusinessAccountGiftSettings {
    type Response = bool;
    const METHOD: Method = Method::SetBusinessAccountGiftSettings;
}

/// 转移礼物请求。
/// 官方文档：<https://core.telegram.org/bots/api#transfergift>。
#[derive(Clone, Serialize, Deserialize)]
pub struct TransferGift {
    /// 商业账户连接标识符。
    business_connection_id: String,
    /// 已拥有礼物标识符。
    owned_gift_id: String,
    /// 新所有者聊天标识符。
    new_owner_chat_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// Stars数量。
    star_count: Option<i64>,
}

impl std::fmt::Debug for TransferGift {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TransferGift")
            .finish_non_exhaustive()
    }
}

impl TransferGift {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#transfergift>。
    pub fn new(
        business_connection_id: impl Into<String>,
        owned_gift_id: impl Into<String>,
        new_owner_chat_id: i64,
    ) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            owned_gift_id: owned_gift_id.into(),
            new_owner_chat_id,
            star_count: None,
        }
    }

    /// 设置Stars数量。
    /// 官方文档：<https://core.telegram.org/bots/api#transfergift>。
    pub fn star_count(mut self, value: i64) -> Self {
        self.star_count = Some(value);
        self
    }
}

impl Request for TransferGift {
    type Response = bool;
    const METHOD: Method = Method::TransferGift;
}

/// 升级礼物请求。
/// 官方文档：<https://core.telegram.org/bots/api#upgradegift>。
#[derive(Clone, Serialize, Deserialize)]
pub struct UpgradeGift {
    /// 商业账户连接标识符。
    business_connection_id: String,
    /// 已拥有礼物标识符。
    owned_gift_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 保留原始详情。
    keep_original_details: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// Stars数量。
    star_count: Option<i64>,
}

impl std::fmt::Debug for UpgradeGift {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("UpgradeGift")
            .finish_non_exhaustive()
    }
}

impl UpgradeGift {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#upgradegift>。
    pub fn new(
        business_connection_id: impl Into<String>,
        owned_gift_id: impl Into<String>,
    ) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            owned_gift_id: owned_gift_id.into(),
            keep_original_details: None,
            star_count: None,
        }
    }

    /// 设置保留原始详情。
    /// 官方文档：<https://core.telegram.org/bots/api#upgradegift>。
    pub fn keep_original_details(mut self, value: bool) -> Self {
        self.keep_original_details = Some(value);
        self
    }

    /// 设置Stars数量。
    /// 官方文档：<https://core.telegram.org/bots/api#upgradegift>。
    pub fn star_count(mut self, value: i64) -> Self {
        self.star_count = Some(value);
        self
    }
}

impl Request for UpgradeGift {
    type Response = bool;
    const METHOD: Method = Method::UpgradeGift;
}

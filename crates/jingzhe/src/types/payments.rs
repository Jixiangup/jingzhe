use super::tags::{
    RevenueWithdrawalStateFailedType, RevenueWithdrawalStatePendingType,
    RevenueWithdrawalStateSucceededType, TransactionPartnerAffiliateProgramType,
    TransactionPartnerChatType, TransactionPartnerFragmentType, TransactionPartnerOtherType,
    TransactionPartnerTelegramAdsType, TransactionPartnerTelegramApiType,
    TransactionPartnerUserType,
};
use crate::{Chat, Gift, PaidMedia, User};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// 已支付消息已豁免。
/// 官方文档：<https://core.telegram.org/bots/api#paidmessageswaived>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct PaidMessagesWaived {
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl PaidMessagesWaived {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#paidmessageswaived>。
    pub fn new() -> Self {
        Self {
            extra: BTreeMap::new(),
        }
    }
}

/// Stars金额。
/// 官方文档：<https://core.telegram.org/bots/api#staramount>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StarAmount {
    /// 以货币最小单位计的金额。
    pub amount: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 纳星金额。
    pub nanostar_amount: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl StarAmount {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#staramount>。
    pub fn new(amount: i64) -> Self {
        Self {
            amount,
            nanostar_amount: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置纳星金额。
    /// 官方文档：<https://core.telegram.org/bots/api#staramount>。
    pub fn nanostar_amount(mut self, value: i64) -> Self {
        self.nanostar_amount = Some(value);
        self
    }
}

/// 标记价格。
/// 官方文档：<https://core.telegram.org/bots/api#labeledprice>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LabeledPrice {
    /// 标签。
    pub label: String,
    /// 以货币最小单位计的金额。
    pub amount: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl LabeledPrice {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#labeledprice>。
    pub fn new(label: impl Into<String>, amount: i64) -> Self {
        Self {
            label: label.into(),
            amount,
            extra: BTreeMap::new(),
        }
    }
}

/// 发票。
/// 官方文档：<https://core.telegram.org/bots/api#invoice>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Invoice {
    /// 标题。
    pub title: String,
    /// 说明。
    pub description: String,
    /// 开始参数。
    pub start_parameter: String,
    /// 货币代码；Stars 使用 XTR。
    pub currency: String,
    /// 总金额。
    pub total_amount: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl Invoice {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#invoice>。
    pub fn new(
        title: impl Into<String>,
        description: impl Into<String>,
        start_parameter: impl Into<String>,
        currency: impl Into<String>,
        total_amount: i64,
    ) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            start_parameter: start_parameter.into(),
            currency: currency.into(),
            total_amount,
            extra: BTreeMap::new(),
        }
    }
}

/// 配送地址。
/// 官方文档：<https://core.telegram.org/bots/api#shippingaddress>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShippingAddress {
    /// 国家代码。
    pub country_code: String,
    /// 状态。
    pub state: String,
    /// 城市。
    pub city: String,
    /// 街道地址第一行。
    pub street_line1: String,
    /// 街道地址第二行。
    pub street_line2: String,
    /// 邮政编码。
    pub post_code: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ShippingAddress {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#shippingaddress>。
    pub fn new(
        country_code: impl Into<String>,
        state: impl Into<String>,
        city: impl Into<String>,
        street_line1: impl Into<String>,
        street_line2: impl Into<String>,
        post_code: impl Into<String>,
    ) -> Self {
        Self {
            country_code: country_code.into(),
            state: state.into(),
            city: city.into(),
            street_line1: street_line1.into(),
            street_line2: street_line2.into(),
            post_code: post_code.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 订单信息。
/// 官方文档：<https://core.telegram.org/bots/api#orderinfo>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct OrderInfo {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 名称。
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 电话号码。
    pub phone_number: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 邮箱。
    pub email: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 配送地址。
    pub shipping_address: Option<Box<ShippingAddress>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl OrderInfo {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#orderinfo>。
    pub fn new() -> Self {
        Self {
            name: None,
            phone_number: None,
            email: None,
            shipping_address: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置名称。
    /// 官方文档：<https://core.telegram.org/bots/api#orderinfo>。
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// 设置电话号码。
    /// 官方文档：<https://core.telegram.org/bots/api#orderinfo>。
    pub fn phone_number(mut self, value: impl Into<String>) -> Self {
        self.phone_number = Some(value.into());
        self
    }

    /// 设置邮箱。
    /// 官方文档：<https://core.telegram.org/bots/api#orderinfo>。
    pub fn email(mut self, value: impl Into<String>) -> Self {
        self.email = Some(value.into());
        self
    }

    /// 设置配送地址。
    /// 官方文档：<https://core.telegram.org/bots/api#orderinfo>。
    pub fn shipping_address(mut self, value: impl Into<ShippingAddress>) -> Self {
        self.shipping_address = Some(Box::new(value.into()));
        self
    }
}

/// 配送选项。
/// 官方文档：<https://core.telegram.org/bots/api#shippingoption>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShippingOption {
    /// 唯一标识符。
    pub id: String,
    /// 标题。
    pub title: String,
    /// 价格组成列表。
    pub prices: Vec<LabeledPrice>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ShippingOption {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#shippingoption>。
    pub fn new(
        id: impl Into<String>,
        title: impl Into<String>,
        prices: impl Into<Vec<LabeledPrice>>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            prices: prices.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 成功支付。
/// 官方文档：<https://core.telegram.org/bots/api#successfulpayment>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SuccessfulPayment {
    /// 货币代码；Stars 使用 XTR。
    pub currency: String,
    /// 总金额。
    pub total_amount: i64,
    /// 发票载荷。
    pub invoice_payload: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 订阅过期日期。
    pub subscription_expiration_date: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否续期。
    pub is_recurring: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否首次续期。
    pub is_first_recurring: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 配送选项标识符。
    pub shipping_option_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 订单信息。
    pub order_info: Option<Box<OrderInfo>>,
    /// Telegram 支付流水标识符。
    pub telegram_payment_charge_id: String,
    /// 支付服务商流水标识符。
    pub provider_payment_charge_id: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl SuccessfulPayment {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#successfulpayment>。
    pub fn new(
        currency: impl Into<String>,
        total_amount: i64,
        invoice_payload: impl Into<String>,
        telegram_payment_charge_id: impl Into<String>,
        provider_payment_charge_id: impl Into<String>,
    ) -> Self {
        Self {
            currency: currency.into(),
            total_amount,
            invoice_payload: invoice_payload.into(),
            subscription_expiration_date: None,
            is_recurring: None,
            is_first_recurring: None,
            shipping_option_id: None,
            order_info: None,
            telegram_payment_charge_id: telegram_payment_charge_id.into(),
            provider_payment_charge_id: provider_payment_charge_id.into(),
            extra: BTreeMap::new(),
        }
    }

    /// 设置订阅过期日期。
    /// 官方文档：<https://core.telegram.org/bots/api#successfulpayment>。
    pub fn subscription_expiration_date(mut self, value: i64) -> Self {
        self.subscription_expiration_date = Some(value);
        self
    }

    /// 设置是否续期。
    /// 官方文档：<https://core.telegram.org/bots/api#successfulpayment>。
    pub fn is_recurring(mut self, value: bool) -> Self {
        self.is_recurring = Some(value);
        self
    }

    /// 设置是否首次续期。
    /// 官方文档：<https://core.telegram.org/bots/api#successfulpayment>。
    pub fn is_first_recurring(mut self, value: bool) -> Self {
        self.is_first_recurring = Some(value);
        self
    }

    /// 设置配送选项标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#successfulpayment>。
    pub fn shipping_option_id(mut self, value: impl Into<String>) -> Self {
        self.shipping_option_id = Some(value.into());
        self
    }

    /// 设置订单信息。
    /// 官方文档：<https://core.telegram.org/bots/api#successfulpayment>。
    pub fn order_info(mut self, value: impl Into<OrderInfo>) -> Self {
        self.order_info = Some(Box::new(value.into()));
        self
    }
}

/// 退款支付。
/// 官方文档：<https://core.telegram.org/bots/api#refundedpayment>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RefundedPayment {
    /// 货币代码；Stars 使用 XTR。
    pub currency: String,
    /// 总金额。
    pub total_amount: i64,
    /// 发票载荷。
    pub invoice_payload: String,
    /// Telegram 支付流水标识符。
    pub telegram_payment_charge_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 支付服务商流水标识符。
    pub provider_payment_charge_id: Option<String>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RefundedPayment {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#refundedpayment>。
    pub fn new(
        currency: impl Into<String>,
        total_amount: i64,
        invoice_payload: impl Into<String>,
        telegram_payment_charge_id: impl Into<String>,
    ) -> Self {
        Self {
            currency: currency.into(),
            total_amount,
            invoice_payload: invoice_payload.into(),
            telegram_payment_charge_id: telegram_payment_charge_id.into(),
            provider_payment_charge_id: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置支付服务商流水标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#refundedpayment>。
    pub fn provider_payment_charge_id(mut self, value: impl Into<String>) -> Self {
        self.provider_payment_charge_id = Some(value.into());
        self
    }
}

/// 配送查询。
/// 官方文档：<https://core.telegram.org/bots/api#shippingquery>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ShippingQuery {
    /// 唯一标识符。
    pub id: String,
    /// 发起用户。
    pub from: Box<User>,
    /// 发票载荷。
    pub invoice_payload: String,
    /// 配送地址。
    pub shipping_address: Box<ShippingAddress>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ShippingQuery {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#shippingquery>。
    pub fn new(
        id: impl Into<String>,
        from: impl Into<User>,
        invoice_payload: impl Into<String>,
        shipping_address: impl Into<ShippingAddress>,
    ) -> Self {
        Self {
            id: id.into(),
            from: Box::new(from.into()),
            invoice_payload: invoice_payload.into(),
            shipping_address: Box::new(shipping_address.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 预结账查询。
/// 官方文档：<https://core.telegram.org/bots/api#precheckoutquery>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PreCheckoutQuery {
    /// 唯一标识符。
    pub id: String,
    /// 发起用户。
    pub from: Box<User>,
    /// 货币代码；Stars 使用 XTR。
    pub currency: String,
    /// 总金额。
    pub total_amount: i64,
    /// 发票载荷。
    pub invoice_payload: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 配送选项标识符。
    pub shipping_option_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 订单信息。
    pub order_info: Option<Box<OrderInfo>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl PreCheckoutQuery {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#precheckoutquery>。
    pub fn new(
        id: impl Into<String>,
        from: impl Into<User>,
        currency: impl Into<String>,
        total_amount: i64,
        invoice_payload: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            from: Box::new(from.into()),
            currency: currency.into(),
            total_amount,
            invoice_payload: invoice_payload.into(),
            shipping_option_id: None,
            order_info: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置配送选项标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#precheckoutquery>。
    pub fn shipping_option_id(mut self, value: impl Into<String>) -> Self {
        self.shipping_option_id = Some(value.into());
        self
    }

    /// 设置订单信息。
    /// 官方文档：<https://core.telegram.org/bots/api#precheckoutquery>。
    pub fn order_info(mut self, value: impl Into<OrderInfo>) -> Self {
        self.order_info = Some(Box::new(value.into()));
        self
    }
}

/// 已支付媒体已购买。
/// 官方文档：<https://core.telegram.org/bots/api#paidmediapurchased>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PaidMediaPurchased {
    /// 发起用户。
    pub from: Box<User>,
    /// 已支付媒体载荷。
    pub paid_media_payload: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl PaidMediaPurchased {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#paidmediapurchased>。
    pub fn new(from: impl Into<User>, paid_media_payload: impl Into<String>) -> Self {
        Self {
            from: Box::new(from.into()),
            paid_media_payload: paid_media_payload.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 收益提现状态。
/// 官方文档：<https://core.telegram.org/bots/api#revenuewithdrawalstate>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RevenueWithdrawalState {
    /// 待处理。
    Pending(Box<RevenueWithdrawalStatePending>),
    /// 成功。
    Succeeded(Box<RevenueWithdrawalStateSucceeded>),
    /// 失败。
    Failed(Box<RevenueWithdrawalStateFailed>),
}

impl From<RevenueWithdrawalStatePending> for RevenueWithdrawalState {
    fn from(value: RevenueWithdrawalStatePending) -> Self {
        Self::Pending(Box::new(value))
    }
}

impl From<RevenueWithdrawalStateSucceeded> for RevenueWithdrawalState {
    fn from(value: RevenueWithdrawalStateSucceeded) -> Self {
        Self::Succeeded(Box::new(value))
    }
}

impl From<RevenueWithdrawalStateFailed> for RevenueWithdrawalState {
    fn from(value: RevenueWithdrawalStateFailed) -> Self {
        Self::Failed(Box::new(value))
    }
}

/// 收益提现状态待处理。
/// 官方文档：<https://core.telegram.org/bots/api#revenuewithdrawalstatepending>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct RevenueWithdrawalStatePending {
    r#type: RevenueWithdrawalStatePendingType,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RevenueWithdrawalStatePending {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#revenuewithdrawalstatepending>。
    pub fn new() -> Self {
        Self {
            r#type: Default::default(),
            extra: BTreeMap::new(),
        }
    }
}

/// 收益提现状态成功。
/// 官方文档：<https://core.telegram.org/bots/api#revenuewithdrawalstatesucceeded>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RevenueWithdrawalStateSucceeded {
    r#type: RevenueWithdrawalStateSucceededType,
    /// Unix 时间戳（秒）。
    pub date: i64,
    /// 访问地址。
    pub url: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RevenueWithdrawalStateSucceeded {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#revenuewithdrawalstatesucceeded>。
    pub fn new(date: i64, url: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            date,
            url: url.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 收益提现状态失败。
/// 官方文档：<https://core.telegram.org/bots/api#revenuewithdrawalstatefailed>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct RevenueWithdrawalStateFailed {
    r#type: RevenueWithdrawalStateFailedType,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl RevenueWithdrawalStateFailed {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#revenuewithdrawalstatefailed>。
    pub fn new() -> Self {
        Self {
            r#type: Default::default(),
            extra: BTreeMap::new(),
        }
    }
}

/// 推广信息。
/// 官方文档：<https://core.telegram.org/bots/api#affiliateinfo>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AffiliateInfo {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 推广用户。
    pub affiliate_user: Option<Box<User>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 推广聊天。
    pub affiliate_chat: Option<Box<Chat>>,
    /// 佣金每千分比。
    pub commission_per_mille: i64,
    /// 以货币最小单位计的金额。
    pub amount: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 纳星金额。
    pub nanostar_amount: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl AffiliateInfo {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#affiliateinfo>。
    pub fn new(commission_per_mille: i64, amount: i64) -> Self {
        Self {
            affiliate_user: None,
            affiliate_chat: None,
            commission_per_mille,
            amount,
            nanostar_amount: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置推广用户。
    /// 官方文档：<https://core.telegram.org/bots/api#affiliateinfo>。
    pub fn affiliate_user(mut self, value: impl Into<User>) -> Self {
        self.affiliate_user = Some(Box::new(value.into()));
        self
    }

    /// 设置推广聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#affiliateinfo>。
    pub fn affiliate_chat(mut self, value: impl Into<Chat>) -> Self {
        self.affiliate_chat = Some(Box::new(value.into()));
        self
    }

    /// 设置纳星金额。
    /// 官方文档：<https://core.telegram.org/bots/api#affiliateinfo>。
    pub fn nanostar_amount(mut self, value: i64) -> Self {
        self.nanostar_amount = Some(value);
        self
    }
}

/// 交易交易对方。
/// 官方文档：<https://core.telegram.org/bots/api#transactionpartner>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum TransactionPartner {
    /// 用户。
    User(Box<TransactionPartnerUser>),
    /// 聊天。
    Chat(Box<TransactionPartnerChat>),
    /// 推广计划。
    AffiliateProgram(Box<TransactionPartnerAffiliateProgram>),
    /// Fragment。
    Fragment(Box<TransactionPartnerFragment>),
    /// Telegram广告。
    TelegramAds(Box<TransactionPartnerTelegramAds>),
    /// TelegramAPI。
    TelegramApi(Box<TransactionPartnerTelegramApi>),
    /// 其他。
    Other(Box<TransactionPartnerOther>),
}

impl From<TransactionPartnerUser> for TransactionPartner {
    fn from(value: TransactionPartnerUser) -> Self {
        Self::User(Box::new(value))
    }
}

impl From<TransactionPartnerChat> for TransactionPartner {
    fn from(value: TransactionPartnerChat) -> Self {
        Self::Chat(Box::new(value))
    }
}

impl From<TransactionPartnerAffiliateProgram> for TransactionPartner {
    fn from(value: TransactionPartnerAffiliateProgram) -> Self {
        Self::AffiliateProgram(Box::new(value))
    }
}

impl From<TransactionPartnerFragment> for TransactionPartner {
    fn from(value: TransactionPartnerFragment) -> Self {
        Self::Fragment(Box::new(value))
    }
}

impl From<TransactionPartnerTelegramAds> for TransactionPartner {
    fn from(value: TransactionPartnerTelegramAds) -> Self {
        Self::TelegramAds(Box::new(value))
    }
}

impl From<TransactionPartnerTelegramApi> for TransactionPartner {
    fn from(value: TransactionPartnerTelegramApi) -> Self {
        Self::TelegramApi(Box::new(value))
    }
}

impl From<TransactionPartnerOther> for TransactionPartner {
    fn from(value: TransactionPartnerOther) -> Self {
        Self::Other(Box::new(value))
    }
}

/// 交易交易对方用户。
/// 官方文档：<https://core.telegram.org/bots/api#transactionpartneruser>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TransactionPartnerUser {
    r#type: TransactionPartnerUserType,
    /// 交易类型。
    pub transaction_type: String,
    /// 用户。
    pub user: Box<User>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 推广。
    pub affiliate: Option<Box<AffiliateInfo>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 发票载荷。
    pub invoice_payload: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 订阅周期（秒）。
    pub subscription_period: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 已支付媒体。
    pub paid_media: Option<Vec<PaidMedia>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 已支付媒体载荷。
    pub paid_media_payload: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 礼物。
    pub gift: Option<Box<Gift>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Premium订阅时长。
    pub premium_subscription_duration: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl TransactionPartnerUser {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#transactionpartneruser>。
    pub fn new(transaction_type: impl Into<String>, user: impl Into<User>) -> Self {
        Self {
            r#type: Default::default(),
            transaction_type: transaction_type.into(),
            user: Box::new(user.into()),
            affiliate: None,
            invoice_payload: None,
            subscription_period: None,
            paid_media: None,
            paid_media_payload: None,
            gift: None,
            premium_subscription_duration: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置推广。
    /// 官方文档：<https://core.telegram.org/bots/api#transactionpartneruser>。
    pub fn affiliate(mut self, value: impl Into<AffiliateInfo>) -> Self {
        self.affiliate = Some(Box::new(value.into()));
        self
    }

    /// 设置发票载荷。
    /// 官方文档：<https://core.telegram.org/bots/api#transactionpartneruser>。
    pub fn invoice_payload(mut self, value: impl Into<String>) -> Self {
        self.invoice_payload = Some(value.into());
        self
    }

    /// 设置订阅周期（秒）。
    /// 官方文档：<https://core.telegram.org/bots/api#transactionpartneruser>。
    pub fn subscription_period(mut self, value: i64) -> Self {
        self.subscription_period = Some(value);
        self
    }

    /// 设置已支付媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#transactionpartneruser>。
    pub fn paid_media(mut self, value: impl Into<Vec<PaidMedia>>) -> Self {
        self.paid_media = Some(value.into());
        self
    }

    /// 设置已支付媒体载荷。
    /// 官方文档：<https://core.telegram.org/bots/api#transactionpartneruser>。
    pub fn paid_media_payload(mut self, value: impl Into<String>) -> Self {
        self.paid_media_payload = Some(value.into());
        self
    }

    /// 设置礼物。
    /// 官方文档：<https://core.telegram.org/bots/api#transactionpartneruser>。
    pub fn gift(mut self, value: impl Into<Gift>) -> Self {
        self.gift = Some(Box::new(value.into()));
        self
    }

    /// 设置Premium订阅时长。
    /// 官方文档：<https://core.telegram.org/bots/api#transactionpartneruser>。
    pub fn premium_subscription_duration(mut self, value: i64) -> Self {
        self.premium_subscription_duration = Some(value);
        self
    }
}

/// 交易交易对方聊天。
/// 官方文档：<https://core.telegram.org/bots/api#transactionpartnerchat>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TransactionPartnerChat {
    r#type: TransactionPartnerChatType,
    /// 聊天。
    pub chat: Box<Chat>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 礼物。
    pub gift: Option<Box<Gift>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl TransactionPartnerChat {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#transactionpartnerchat>。
    pub fn new(chat: impl Into<Chat>) -> Self {
        Self {
            r#type: Default::default(),
            chat: Box::new(chat.into()),
            gift: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置礼物。
    /// 官方文档：<https://core.telegram.org/bots/api#transactionpartnerchat>。
    pub fn gift(mut self, value: impl Into<Gift>) -> Self {
        self.gift = Some(Box::new(value.into()));
        self
    }
}

/// 交易交易对方推广计划。
/// 官方文档：<https://core.telegram.org/bots/api#transactionpartneraffiliateprogram>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TransactionPartnerAffiliateProgram {
    r#type: TransactionPartnerAffiliateProgramType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 赞助者用户。
    pub sponsor_user: Option<Box<User>>,
    /// 佣金每千分比。
    pub commission_per_mille: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl TransactionPartnerAffiliateProgram {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#transactionpartneraffiliateprogram>。
    pub fn new(commission_per_mille: i64) -> Self {
        Self {
            r#type: Default::default(),
            sponsor_user: None,
            commission_per_mille,
            extra: BTreeMap::new(),
        }
    }

    /// 设置赞助者用户。
    /// 官方文档：<https://core.telegram.org/bots/api#transactionpartneraffiliateprogram>。
    pub fn sponsor_user(mut self, value: impl Into<User>) -> Self {
        self.sponsor_user = Some(Box::new(value.into()));
        self
    }
}

/// 交易交易对方Fragment。
/// 官方文档：<https://core.telegram.org/bots/api#transactionpartnerfragment>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct TransactionPartnerFragment {
    r#type: TransactionPartnerFragmentType,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 提现状态。
    pub withdrawal_state: Option<Box<RevenueWithdrawalState>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl TransactionPartnerFragment {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#transactionpartnerfragment>。
    pub fn new() -> Self {
        Self {
            r#type: Default::default(),
            withdrawal_state: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置提现状态。
    /// 官方文档：<https://core.telegram.org/bots/api#transactionpartnerfragment>。
    pub fn withdrawal_state(mut self, value: impl Into<RevenueWithdrawalState>) -> Self {
        self.withdrawal_state = Some(Box::new(value.into()));
        self
    }
}

/// 交易交易对方Telegram广告。
/// 官方文档：<https://core.telegram.org/bots/api#transactionpartnertelegramads>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct TransactionPartnerTelegramAds {
    r#type: TransactionPartnerTelegramAdsType,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl TransactionPartnerTelegramAds {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#transactionpartnertelegramads>。
    pub fn new() -> Self {
        Self {
            r#type: Default::default(),
            extra: BTreeMap::new(),
        }
    }
}

/// 交易交易对方TelegramAPI。
/// 官方文档：<https://core.telegram.org/bots/api#transactionpartnertelegramapi>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TransactionPartnerTelegramApi {
    r#type: TransactionPartnerTelegramApiType,
    /// 请求数量。
    pub request_count: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl TransactionPartnerTelegramApi {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#transactionpartnertelegramapi>。
    pub fn new(request_count: i64) -> Self {
        Self {
            r#type: Default::default(),
            request_count,
            extra: BTreeMap::new(),
        }
    }
}

/// 交易交易对方其他。
/// 官方文档：<https://core.telegram.org/bots/api#transactionpartnerother>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct TransactionPartnerOther {
    r#type: TransactionPartnerOtherType,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl TransactionPartnerOther {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#transactionpartnerother>。
    pub fn new() -> Self {
        Self {
            r#type: Default::default(),
            extra: BTreeMap::new(),
        }
    }
}

/// Stars交易。
/// 官方文档：<https://core.telegram.org/bots/api#startransaction>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StarTransaction {
    /// 唯一标识符。
    pub id: String,
    /// 以货币最小单位计的金额。
    pub amount: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 纳星金额。
    pub nanostar_amount: Option<i64>,
    /// Unix 时间戳（秒）。
    pub date: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 来源。
    pub source: Option<Box<TransactionPartner>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 接收者。
    pub receiver: Option<Box<TransactionPartner>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl StarTransaction {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#startransaction>。
    pub fn new(id: impl Into<String>, amount: i64, date: i64) -> Self {
        Self {
            id: id.into(),
            amount,
            nanostar_amount: None,
            date,
            source: None,
            receiver: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置纳星金额。
    /// 官方文档：<https://core.telegram.org/bots/api#startransaction>。
    pub fn nanostar_amount(mut self, value: i64) -> Self {
        self.nanostar_amount = Some(value);
        self
    }

    /// 设置来源。
    /// 官方文档：<https://core.telegram.org/bots/api#startransaction>。
    pub fn source(mut self, value: impl Into<TransactionPartner>) -> Self {
        self.source = Some(Box::new(value.into()));
        self
    }

    /// 设置接收者。
    /// 官方文档：<https://core.telegram.org/bots/api#startransaction>。
    pub fn receiver(mut self, value: impl Into<TransactionPartner>) -> Self {
        self.receiver = Some(Box::new(value.into()));
        self
    }
}

/// Stars交易。
/// 官方文档：<https://core.telegram.org/bots/api#startransactions>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StarTransactions {
    /// 交易。
    pub transactions: Vec<StarTransaction>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl StarTransactions {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#startransactions>。
    pub fn new(transactions: impl Into<Vec<StarTransaction>>) -> Self {
        Self {
            transactions: transactions.into(),
            extra: BTreeMap::new(),
        }
    }
}

use crate::{
    ChatId, ChatInviteLink, InlineKeyboard, LabeledPrice, Message, Method, ReplyParameters,
    Request, ShippingOption, StarAmount, StarTransactions, SuggestedPostParameters,
};
use serde::{Deserialize, Serialize};

/// 回答预结账查询请求。
/// 官方文档：<https://core.telegram.org/bots/api#answerprecheckoutquery>。
#[derive(Clone, Serialize, Deserialize)]
pub struct AnswerPreCheckoutQuery {
    /// 预结账查询标识符。
    pre_checkout_query_id: String,
    /// 是否成功。
    ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 错误消息。
    error_message: Option<String>,
}

impl std::fmt::Debug for AnswerPreCheckoutQuery {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AnswerPreCheckoutQuery")
            .finish_non_exhaustive()
    }
}

impl AnswerPreCheckoutQuery {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#answerprecheckoutquery>。
    pub fn new(pre_checkout_query_id: impl Into<String>, ok: bool) -> Self {
        Self {
            pre_checkout_query_id: pre_checkout_query_id.into(),
            ok,
            error_message: None,
        }
    }

    /// 设置错误消息。
    /// 官方文档：<https://core.telegram.org/bots/api#answerprecheckoutquery>。
    pub fn error_message(mut self, value: impl Into<String>) -> Self {
        self.error_message = Some(value.into());
        self
    }
}

impl Request for AnswerPreCheckoutQuery {
    type Response = bool;
    const METHOD: Method = Method::AnswerPreCheckoutQuery;
}

/// 回答配送查询请求。
/// 官方文档：<https://core.telegram.org/bots/api#answershippingquery>。
#[derive(Clone, Serialize, Deserialize)]
pub struct AnswerShippingQuery {
    /// 配送查询标识符。
    shipping_query_id: String,
    /// 是否成功。
    ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 配送选项。
    shipping_options: Option<Vec<ShippingOption>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 错误消息。
    error_message: Option<String>,
}

impl std::fmt::Debug for AnswerShippingQuery {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AnswerShippingQuery")
            .finish_non_exhaustive()
    }
}

impl AnswerShippingQuery {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#answershippingquery>。
    pub fn new(shipping_query_id: impl Into<String>, ok: bool) -> Self {
        Self {
            shipping_query_id: shipping_query_id.into(),
            ok,
            shipping_options: None,
            error_message: None,
        }
    }

    /// 设置配送选项。
    /// 官方文档：<https://core.telegram.org/bots/api#answershippingquery>。
    pub fn shipping_options(mut self, value: impl Into<Vec<ShippingOption>>) -> Self {
        self.shipping_options = Some(value.into());
        self
    }

    /// 设置错误消息。
    /// 官方文档：<https://core.telegram.org/bots/api#answershippingquery>。
    pub fn error_message(mut self, value: impl Into<String>) -> Self {
        self.error_message = Some(value.into());
        self
    }
}

impl Request for AnswerShippingQuery {
    type Response = bool;
    const METHOD: Method = Method::AnswerShippingQuery;
}

/// 创建聊天订阅邀请链接请求。
/// 官方文档：<https://core.telegram.org/bots/api#createchatsubscriptioninvitelink>。
#[derive(Clone, Serialize, Deserialize)]
pub struct CreateChatSubscriptionInviteLink {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 名称。
    name: Option<String>,
    /// 订阅周期（秒）。
    subscription_period: i64,
    /// 订阅价格。
    subscription_price: i64,
}

impl std::fmt::Debug for CreateChatSubscriptionInviteLink {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CreateChatSubscriptionInviteLink")
            .finish_non_exhaustive()
    }
}

impl CreateChatSubscriptionInviteLink {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#createchatsubscriptioninvitelink>。
    pub fn new(
        chat_id: impl Into<ChatId>,
        subscription_period: i64,
        subscription_price: i64,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            name: None,
            subscription_period,
            subscription_price,
        }
    }

    /// 设置名称。
    /// 官方文档：<https://core.telegram.org/bots/api#createchatsubscriptioninvitelink>。
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }
}

impl Request for CreateChatSubscriptionInviteLink {
    type Response = ChatInviteLink;
    const METHOD: Method = Method::CreateChatSubscriptionInviteLink;
}

/// 创建发票链接请求。
/// 官方文档：<https://core.telegram.org/bots/api#createinvoicelink>。
#[derive(Clone, Serialize, Deserialize)]
pub struct CreateInvoiceLink {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 商业账户连接标识符。
    business_connection_id: Option<String>,
    /// 标题。
    title: String,
    /// 说明。
    description: String,
    /// 由业务定义的原始载荷。
    payload: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 提供方令牌。
    provider_token: Option<String>,
    /// 货币代码；Stars 使用 XTR。
    currency: String,
    /// 价格组成列表。
    prices: Vec<LabeledPrice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 订阅周期（秒）。
    subscription_period: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 最大小费金额。
    max_tip_amount: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 建议小费金额列表。
    suggested_tip_amounts: Option<Vec<i64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 提供方数据。
    provider_data: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 图片URL。
    photo_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 图片大小。
    photo_size: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 图片宽度。
    photo_width: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 图片高度。
    photo_height: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 需要名称。
    need_name: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 需要电话号码。
    need_phone_number: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 需要邮箱。
    need_email: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 需要配送地址。
    need_shipping_address: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 发送电话号码目标提供方。
    send_phone_number_to_provider: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 发送邮箱目标提供方。
    send_email_to_provider: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 是否灵活。
    is_flexible: Option<bool>,
}

impl std::fmt::Debug for CreateInvoiceLink {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CreateInvoiceLink")
            .finish_non_exhaustive()
    }
}

impl CreateInvoiceLink {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#createinvoicelink>。
    pub fn new(
        title: impl Into<String>,
        description: impl Into<String>,
        payload: impl Into<String>,
        currency: impl Into<String>,
        prices: impl Into<Vec<LabeledPrice>>,
    ) -> Self {
        Self {
            business_connection_id: None,
            title: title.into(),
            description: description.into(),
            payload: payload.into(),
            provider_token: None,
            currency: currency.into(),
            prices: prices.into(),
            subscription_period: None,
            max_tip_amount: None,
            suggested_tip_amounts: None,
            provider_data: None,
            photo_url: None,
            photo_size: None,
            photo_width: None,
            photo_height: None,
            need_name: None,
            need_phone_number: None,
            need_email: None,
            need_shipping_address: None,
            send_phone_number_to_provider: None,
            send_email_to_provider: None,
            is_flexible: None,
        }
    }

    /// 设置商业账户连接标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#createinvoicelink>。
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// 设置提供方令牌。
    /// 官方文档：<https://core.telegram.org/bots/api#createinvoicelink>。
    pub fn provider_token(mut self, value: impl Into<String>) -> Self {
        self.provider_token = Some(value.into());
        self
    }

    /// 设置订阅周期（秒）。
    /// 官方文档：<https://core.telegram.org/bots/api#createinvoicelink>。
    pub fn subscription_period(mut self, value: i64) -> Self {
        self.subscription_period = Some(value);
        self
    }

    /// 设置最大小费金额。
    /// 官方文档：<https://core.telegram.org/bots/api#createinvoicelink>。
    pub fn max_tip_amount(mut self, value: i64) -> Self {
        self.max_tip_amount = Some(value);
        self
    }

    /// 设置建议小费金额列表。
    /// 官方文档：<https://core.telegram.org/bots/api#createinvoicelink>。
    pub fn suggested_tip_amounts(mut self, value: impl Into<Vec<i64>>) -> Self {
        self.suggested_tip_amounts = Some(value.into());
        self
    }

    /// 设置提供方数据。
    /// 官方文档：<https://core.telegram.org/bots/api#createinvoicelink>。
    pub fn provider_data(mut self, value: impl Into<String>) -> Self {
        self.provider_data = Some(value.into());
        self
    }

    /// 设置图片URL。
    /// 官方文档：<https://core.telegram.org/bots/api#createinvoicelink>。
    pub fn photo_url(mut self, value: impl Into<String>) -> Self {
        self.photo_url = Some(value.into());
        self
    }

    /// 设置图片大小。
    /// 官方文档：<https://core.telegram.org/bots/api#createinvoicelink>。
    pub fn photo_size(mut self, value: i64) -> Self {
        self.photo_size = Some(value);
        self
    }

    /// 设置图片宽度。
    /// 官方文档：<https://core.telegram.org/bots/api#createinvoicelink>。
    pub fn photo_width(mut self, value: i64) -> Self {
        self.photo_width = Some(value);
        self
    }

    /// 设置图片高度。
    /// 官方文档：<https://core.telegram.org/bots/api#createinvoicelink>。
    pub fn photo_height(mut self, value: i64) -> Self {
        self.photo_height = Some(value);
        self
    }

    /// 设置需要名称。
    /// 官方文档：<https://core.telegram.org/bots/api#createinvoicelink>。
    pub fn need_name(mut self, value: bool) -> Self {
        self.need_name = Some(value);
        self
    }

    /// 设置需要电话号码。
    /// 官方文档：<https://core.telegram.org/bots/api#createinvoicelink>。
    pub fn need_phone_number(mut self, value: bool) -> Self {
        self.need_phone_number = Some(value);
        self
    }

    /// 设置需要邮箱。
    /// 官方文档：<https://core.telegram.org/bots/api#createinvoicelink>。
    pub fn need_email(mut self, value: bool) -> Self {
        self.need_email = Some(value);
        self
    }

    /// 设置需要配送地址。
    /// 官方文档：<https://core.telegram.org/bots/api#createinvoicelink>。
    pub fn need_shipping_address(mut self, value: bool) -> Self {
        self.need_shipping_address = Some(value);
        self
    }

    /// 设置发送电话号码目标提供方。
    /// 官方文档：<https://core.telegram.org/bots/api#createinvoicelink>。
    pub fn send_phone_number_to_provider(mut self, value: bool) -> Self {
        self.send_phone_number_to_provider = Some(value);
        self
    }

    /// 设置发送邮箱目标提供方。
    /// 官方文档：<https://core.telegram.org/bots/api#createinvoicelink>。
    pub fn send_email_to_provider(mut self, value: bool) -> Self {
        self.send_email_to_provider = Some(value);
        self
    }

    /// 设置是否灵活。
    /// 官方文档：<https://core.telegram.org/bots/api#createinvoicelink>。
    pub fn is_flexible(mut self, value: bool) -> Self {
        self.is_flexible = Some(value);
        self
    }
}

impl Request for CreateInvoiceLink {
    type Response = String;
    const METHOD: Method = Method::CreateInvoiceLink;
}

/// 编辑聊天订阅邀请链接请求。
/// 官方文档：<https://core.telegram.org/bots/api#editchatsubscriptioninvitelink>。
#[derive(Clone, Serialize, Deserialize)]
pub struct EditChatSubscriptionInviteLink {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 邀请链接。
    invite_link: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 名称。
    name: Option<String>,
}

impl std::fmt::Debug for EditChatSubscriptionInviteLink {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EditChatSubscriptionInviteLink")
            .finish_non_exhaustive()
    }
}

impl EditChatSubscriptionInviteLink {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#editchatsubscriptioninvitelink>。
    pub fn new(chat_id: impl Into<ChatId>, invite_link: impl Into<String>) -> Self {
        Self {
            chat_id: chat_id.into(),
            invite_link: invite_link.into(),
            name: None,
        }
    }

    /// 设置名称。
    /// 官方文档：<https://core.telegram.org/bots/api#editchatsubscriptioninvitelink>。
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }
}

impl Request for EditChatSubscriptionInviteLink {
    type Response = ChatInviteLink;
    const METHOD: Method = Method::EditChatSubscriptionInviteLink;
}

/// 编辑用户Stars订阅请求。
/// 官方文档：<https://core.telegram.org/bots/api#edituserstarsubscription>。
#[derive(Clone, Serialize, Deserialize)]
pub struct EditUserStarSubscription {
    /// 用户标识符。
    user_id: i64,
    /// Telegram 支付流水标识符。
    telegram_payment_charge_id: String,
    /// 是否已取消。
    is_canceled: bool,
}

impl std::fmt::Debug for EditUserStarSubscription {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EditUserStarSubscription")
            .finish_non_exhaustive()
    }
}

impl EditUserStarSubscription {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#edituserstarsubscription>。
    pub fn new(
        user_id: i64,
        telegram_payment_charge_id: impl Into<String>,
        is_canceled: bool,
    ) -> Self {
        Self {
            user_id,
            telegram_payment_charge_id: telegram_payment_charge_id.into(),
            is_canceled,
        }
    }
}

impl Request for EditUserStarSubscription {
    type Response = bool;
    const METHOD: Method = Method::EditUserStarSubscription;
}

/// 获取机器人Stars余额请求。
/// 官方文档：<https://core.telegram.org/bots/api#getmystarbalance>。
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct GetMyStarBalance {}

impl std::fmt::Debug for GetMyStarBalance {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GetMyStarBalance")
            .finish_non_exhaustive()
    }
}

impl GetMyStarBalance {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getmystarbalance>。
    pub fn new() -> Self {
        Self {}
    }
}

impl Request for GetMyStarBalance {
    type Response = StarAmount;
    const METHOD: Method = Method::GetMyStarBalance;
}

/// 获取Stars交易请求。
/// 官方文档：<https://core.telegram.org/bots/api#getstartransactions>。
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct GetStarTransactions {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 偏移量。
    offset: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 返回数量上限。
    limit: Option<i64>,
}

impl std::fmt::Debug for GetStarTransactions {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GetStarTransactions")
            .finish_non_exhaustive()
    }
}

impl GetStarTransactions {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getstartransactions>。
    pub fn new() -> Self {
        Self {
            offset: None,
            limit: None,
        }
    }

    /// 设置偏移量。
    /// 官方文档：<https://core.telegram.org/bots/api#getstartransactions>。
    pub fn offset(mut self, value: i64) -> Self {
        self.offset = Some(value);
        self
    }

    /// 设置返回数量上限。
    /// 官方文档：<https://core.telegram.org/bots/api#getstartransactions>。
    pub fn limit(mut self, value: i64) -> Self {
        self.limit = Some(value);
        self
    }
}

impl Request for GetStarTransactions {
    type Response = StarTransactions;
    const METHOD: Method = Method::GetStarTransactions;
}

/// 退款Stars支付请求。
/// 官方文档：<https://core.telegram.org/bots/api#refundstarpayment>。
#[derive(Clone, Serialize, Deserialize)]
pub struct RefundStarPayment {
    /// 用户标识符。
    user_id: i64,
    /// Telegram 支付流水标识符。
    telegram_payment_charge_id: String,
}

impl std::fmt::Debug for RefundStarPayment {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RefundStarPayment")
            .finish_non_exhaustive()
    }
}

impl RefundStarPayment {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#refundstarpayment>。
    pub fn new(user_id: i64, telegram_payment_charge_id: impl Into<String>) -> Self {
        Self {
            user_id,
            telegram_payment_charge_id: telegram_payment_charge_id.into(),
        }
    }
}

impl Request for RefundStarPayment {
    type Response = bool;
    const METHOD: Method = Method::RefundStarPayment;
}

/// 发送发票请求。
/// 官方文档：<https://core.telegram.org/bots/api#sendinvoice>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SendInvoice {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 消息所属的话题标识符。
    message_thread_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 频道私信话题标识符。
    direct_messages_topic_id: Option<i64>,
    /// 标题。
    title: String,
    /// 说明。
    description: String,
    /// 由业务定义的原始载荷。
    payload: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 提供方令牌。
    provider_token: Option<String>,
    /// 货币代码；Stars 使用 XTR。
    currency: String,
    /// 价格组成列表。
    prices: Vec<LabeledPrice>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 最大小费金额。
    max_tip_amount: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 建议小费金额列表。
    suggested_tip_amounts: Option<Vec<i64>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 开始参数。
    start_parameter: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 提供方数据。
    provider_data: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 图片URL。
    photo_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 图片大小。
    photo_size: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 图片宽度。
    photo_width: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 图片高度。
    photo_height: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 需要名称。
    need_name: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 需要电话号码。
    need_phone_number: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 需要邮箱。
    need_email: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 需要配送地址。
    need_shipping_address: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 发送电话号码目标提供方。
    send_phone_number_to_provider: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 发送邮箱目标提供方。
    send_email_to_provider: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 是否灵活。
    is_flexible: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 是否静默发送。
    disable_notification: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 是否保护消息内容。
    protect_content: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 是否允许付费广播，启用后可能扣除 Stars。
    allow_paid_broadcast: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 消息效果标识符。
    message_effect_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 建议帖子参数。
    suggested_post_parameters: Option<Box<SuggestedPostParameters>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 被回复消息及引用参数。
    reply_parameters: Option<Box<ReplyParameters>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 键盘或回复界面。
    reply_markup: Option<Box<InlineKeyboard>>,
}

impl std::fmt::Debug for SendInvoice {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SendInvoice")
            .finish_non_exhaustive()
    }
}

impl SendInvoice {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#sendinvoice>。
    pub fn new(
        chat_id: impl Into<ChatId>,
        title: impl Into<String>,
        description: impl Into<String>,
        payload: impl Into<String>,
        currency: impl Into<String>,
        prices: impl Into<Vec<LabeledPrice>>,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_thread_id: None,
            direct_messages_topic_id: None,
            title: title.into(),
            description: description.into(),
            payload: payload.into(),
            provider_token: None,
            currency: currency.into(),
            prices: prices.into(),
            max_tip_amount: None,
            suggested_tip_amounts: None,
            start_parameter: None,
            provider_data: None,
            photo_url: None,
            photo_size: None,
            photo_width: None,
            photo_height: None,
            need_name: None,
            need_phone_number: None,
            need_email: None,
            need_shipping_address: None,
            send_phone_number_to_provider: None,
            send_email_to_provider: None,
            is_flexible: None,
            disable_notification: None,
            protect_content: None,
            allow_paid_broadcast: None,
            message_effect_id: None,
            suggested_post_parameters: None,
            reply_parameters: None,
            reply_markup: None,
        }
    }

    /// 设置消息所属的话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendinvoice>。
    pub fn message_thread_id(mut self, value: i64) -> Self {
        self.message_thread_id = Some(value);
        self
    }

    /// 设置频道私信话题标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendinvoice>。
    pub fn direct_messages_topic_id(mut self, value: i64) -> Self {
        self.direct_messages_topic_id = Some(value);
        self
    }

    /// 设置提供方令牌。
    /// 官方文档：<https://core.telegram.org/bots/api#sendinvoice>。
    pub fn provider_token(mut self, value: impl Into<String>) -> Self {
        self.provider_token = Some(value.into());
        self
    }

    /// 设置最大小费金额。
    /// 官方文档：<https://core.telegram.org/bots/api#sendinvoice>。
    pub fn max_tip_amount(mut self, value: i64) -> Self {
        self.max_tip_amount = Some(value);
        self
    }

    /// 设置建议小费金额列表。
    /// 官方文档：<https://core.telegram.org/bots/api#sendinvoice>。
    pub fn suggested_tip_amounts(mut self, value: impl Into<Vec<i64>>) -> Self {
        self.suggested_tip_amounts = Some(value.into());
        self
    }

    /// 设置开始参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendinvoice>。
    pub fn start_parameter(mut self, value: impl Into<String>) -> Self {
        self.start_parameter = Some(value.into());
        self
    }

    /// 设置提供方数据。
    /// 官方文档：<https://core.telegram.org/bots/api#sendinvoice>。
    pub fn provider_data(mut self, value: impl Into<String>) -> Self {
        self.provider_data = Some(value.into());
        self
    }

    /// 设置图片URL。
    /// 官方文档：<https://core.telegram.org/bots/api#sendinvoice>。
    pub fn photo_url(mut self, value: impl Into<String>) -> Self {
        self.photo_url = Some(value.into());
        self
    }

    /// 设置图片大小。
    /// 官方文档：<https://core.telegram.org/bots/api#sendinvoice>。
    pub fn photo_size(mut self, value: i64) -> Self {
        self.photo_size = Some(value);
        self
    }

    /// 设置图片宽度。
    /// 官方文档：<https://core.telegram.org/bots/api#sendinvoice>。
    pub fn photo_width(mut self, value: i64) -> Self {
        self.photo_width = Some(value);
        self
    }

    /// 设置图片高度。
    /// 官方文档：<https://core.telegram.org/bots/api#sendinvoice>。
    pub fn photo_height(mut self, value: i64) -> Self {
        self.photo_height = Some(value);
        self
    }

    /// 设置需要名称。
    /// 官方文档：<https://core.telegram.org/bots/api#sendinvoice>。
    pub fn need_name(mut self, value: bool) -> Self {
        self.need_name = Some(value);
        self
    }

    /// 设置需要电话号码。
    /// 官方文档：<https://core.telegram.org/bots/api#sendinvoice>。
    pub fn need_phone_number(mut self, value: bool) -> Self {
        self.need_phone_number = Some(value);
        self
    }

    /// 设置需要邮箱。
    /// 官方文档：<https://core.telegram.org/bots/api#sendinvoice>。
    pub fn need_email(mut self, value: bool) -> Self {
        self.need_email = Some(value);
        self
    }

    /// 设置需要配送地址。
    /// 官方文档：<https://core.telegram.org/bots/api#sendinvoice>。
    pub fn need_shipping_address(mut self, value: bool) -> Self {
        self.need_shipping_address = Some(value);
        self
    }

    /// 设置发送电话号码目标提供方。
    /// 官方文档：<https://core.telegram.org/bots/api#sendinvoice>。
    pub fn send_phone_number_to_provider(mut self, value: bool) -> Self {
        self.send_phone_number_to_provider = Some(value);
        self
    }

    /// 设置发送邮箱目标提供方。
    /// 官方文档：<https://core.telegram.org/bots/api#sendinvoice>。
    pub fn send_email_to_provider(mut self, value: bool) -> Self {
        self.send_email_to_provider = Some(value);
        self
    }

    /// 设置是否灵活。
    /// 官方文档：<https://core.telegram.org/bots/api#sendinvoice>。
    pub fn is_flexible(mut self, value: bool) -> Self {
        self.is_flexible = Some(value);
        self
    }

    /// 设置是否静默发送。
    /// 官方文档：<https://core.telegram.org/bots/api#sendinvoice>。
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }

    /// 设置是否保护消息内容。
    /// 官方文档：<https://core.telegram.org/bots/api#sendinvoice>。
    pub fn protect_content(mut self, value: bool) -> Self {
        self.protect_content = Some(value);
        self
    }

    /// 设置是否允许付费广播，启用后可能扣除 Stars。
    /// 官方文档：<https://core.telegram.org/bots/api#sendinvoice>。
    pub fn allow_paid_broadcast(mut self, value: bool) -> Self {
        self.allow_paid_broadcast = Some(value);
        self
    }

    /// 设置消息效果标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#sendinvoice>。
    pub fn message_effect_id(mut self, value: impl Into<String>) -> Self {
        self.message_effect_id = Some(value.into());
        self
    }

    /// 设置建议帖子参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendinvoice>。
    pub fn suggested_post_parameters(mut self, value: impl Into<SuggestedPostParameters>) -> Self {
        self.suggested_post_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置被回复消息及引用参数。
    /// 官方文档：<https://core.telegram.org/bots/api#sendinvoice>。
    pub fn reply_parameters(mut self, value: impl Into<ReplyParameters>) -> Self {
        self.reply_parameters = Some(Box::new(value.into()));
        self
    }

    /// 设置键盘或回复界面。
    /// 官方文档：<https://core.telegram.org/bots/api#sendinvoice>。
    pub fn reply_markup(mut self, value: impl Into<InlineKeyboard>) -> Self {
        self.reply_markup = Some(Box::new(value.into()));
        self
    }
}

impl Request for SendInvoice {
    type Response = Message;
    const METHOD: Method = Method::SendInvoice;
}

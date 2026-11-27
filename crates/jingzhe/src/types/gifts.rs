use super::tags::{
    ChatBoostSourceGiftCodeSource, ChatBoostSourceGiveawaySource, ChatShareThemeUniqueGiftType,
    OwnedGiftRegularType, OwnedGiftUniqueType, StoryAreaTypeUniqueGiftType,
};
use crate::{Chat, Message, MessageEntity, Sticker, User};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// 赠送活动已创建。
/// 官方文档：<https://core.telegram.org/bots/api#giveawaycreated>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct GiveawayCreated {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 奖励Stars数量。
    pub prize_star_count: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl GiveawayCreated {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#giveawaycreated>。
    pub fn new() -> Self {
        Self {
            prize_star_count: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置奖励Stars数量。
    /// 官方文档：<https://core.telegram.org/bots/api#giveawaycreated>。
    pub fn prize_star_count(mut self, value: i64) -> Self {
        self.prize_star_count = Some(value);
        self
    }
}

/// 赠送活动。
/// 官方文档：<https://core.telegram.org/bots/api#giveaway>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Giveaway {
    /// 聊天。
    pub chats: Vec<Chat>,
    /// 获奖者选择日期。
    pub winners_selection_date: i64,
    /// 获奖者数量。
    pub winner_count: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 仅新成员。
    pub only_new_members: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 有公开获奖者。
    pub has_public_winners: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 奖励描述。
    pub prize_description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 国家代码列表。
    pub country_codes: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 奖励Stars数量。
    pub prize_star_count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Premium订阅月数量。
    pub premium_subscription_month_count: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl Giveaway {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#giveaway>。
    pub fn new(
        chats: impl Into<Vec<Chat>>,
        winners_selection_date: i64,
        winner_count: i64,
    ) -> Self {
        Self {
            chats: chats.into(),
            winners_selection_date,
            winner_count,
            only_new_members: None,
            has_public_winners: None,
            prize_description: None,
            country_codes: None,
            prize_star_count: None,
            premium_subscription_month_count: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置仅新成员。
    /// 官方文档：<https://core.telegram.org/bots/api#giveaway>。
    pub fn only_new_members(mut self, value: bool) -> Self {
        self.only_new_members = Some(value);
        self
    }

    /// 设置有公开获奖者。
    /// 官方文档：<https://core.telegram.org/bots/api#giveaway>。
    pub fn has_public_winners(mut self, value: bool) -> Self {
        self.has_public_winners = Some(value);
        self
    }

    /// 设置奖励描述。
    /// 官方文档：<https://core.telegram.org/bots/api#giveaway>。
    pub fn prize_description(mut self, value: impl Into<String>) -> Self {
        self.prize_description = Some(value.into());
        self
    }

    /// 设置国家代码列表。
    /// 官方文档：<https://core.telegram.org/bots/api#giveaway>。
    pub fn country_codes(mut self, value: impl Into<Vec<String>>) -> Self {
        self.country_codes = Some(value.into());
        self
    }

    /// 设置奖励Stars数量。
    /// 官方文档：<https://core.telegram.org/bots/api#giveaway>。
    pub fn prize_star_count(mut self, value: i64) -> Self {
        self.prize_star_count = Some(value);
        self
    }

    /// 设置Premium订阅月数量。
    /// 官方文档：<https://core.telegram.org/bots/api#giveaway>。
    pub fn premium_subscription_month_count(mut self, value: i64) -> Self {
        self.premium_subscription_month_count = Some(value);
        self
    }
}

/// 赠送活动获奖者。
/// 官方文档：<https://core.telegram.org/bots/api#giveawaywinners>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GiveawayWinners {
    /// 聊天。
    pub chat: Box<Chat>,
    /// 赠送活动消息标识符。
    pub giveaway_message_id: i64,
    /// 获奖者选择日期。
    pub winners_selection_date: i64,
    /// 获奖者数量。
    pub winner_count: i64,
    /// 获奖者。
    pub winners: Vec<User>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 附加聊天数量。
    pub additional_chat_count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 奖励Stars数量。
    pub prize_star_count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// Premium订阅月数量。
    pub premium_subscription_month_count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 无人领取奖励数量。
    pub unclaimed_prize_count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 仅新成员。
    pub only_new_members: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否退款。
    pub was_refunded: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 奖励描述。
    pub prize_description: Option<String>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl GiveawayWinners {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#giveawaywinners>。
    pub fn new(
        chat: impl Into<Chat>,
        giveaway_message_id: i64,
        winners_selection_date: i64,
        winner_count: i64,
        winners: impl Into<Vec<User>>,
    ) -> Self {
        Self {
            chat: Box::new(chat.into()),
            giveaway_message_id,
            winners_selection_date,
            winner_count,
            winners: winners.into(),
            additional_chat_count: None,
            prize_star_count: None,
            premium_subscription_month_count: None,
            unclaimed_prize_count: None,
            only_new_members: None,
            was_refunded: None,
            prize_description: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置附加聊天数量。
    /// 官方文档：<https://core.telegram.org/bots/api#giveawaywinners>。
    pub fn additional_chat_count(mut self, value: i64) -> Self {
        self.additional_chat_count = Some(value);
        self
    }

    /// 设置奖励Stars数量。
    /// 官方文档：<https://core.telegram.org/bots/api#giveawaywinners>。
    pub fn prize_star_count(mut self, value: i64) -> Self {
        self.prize_star_count = Some(value);
        self
    }

    /// 设置Premium订阅月数量。
    /// 官方文档：<https://core.telegram.org/bots/api#giveawaywinners>。
    pub fn premium_subscription_month_count(mut self, value: i64) -> Self {
        self.premium_subscription_month_count = Some(value);
        self
    }

    /// 设置无人领取奖励数量。
    /// 官方文档：<https://core.telegram.org/bots/api#giveawaywinners>。
    pub fn unclaimed_prize_count(mut self, value: i64) -> Self {
        self.unclaimed_prize_count = Some(value);
        self
    }

    /// 设置仅新成员。
    /// 官方文档：<https://core.telegram.org/bots/api#giveawaywinners>。
    pub fn only_new_members(mut self, value: bool) -> Self {
        self.only_new_members = Some(value);
        self
    }

    /// 设置是否退款。
    /// 官方文档：<https://core.telegram.org/bots/api#giveawaywinners>。
    pub fn was_refunded(mut self, value: bool) -> Self {
        self.was_refunded = Some(value);
        self
    }

    /// 设置奖励描述。
    /// 官方文档：<https://core.telegram.org/bots/api#giveawaywinners>。
    pub fn prize_description(mut self, value: impl Into<String>) -> Self {
        self.prize_description = Some(value.into());
        self
    }
}

/// 赠送活动已完成。
/// 官方文档：<https://core.telegram.org/bots/api#giveawaycompleted>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GiveawayCompleted {
    /// 获奖者数量。
    pub winner_count: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 无人领取奖励数量。
    pub unclaimed_prize_count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 赠送活动消息。
    pub giveaway_message: Option<Box<Message>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否Stars赠送活动。
    pub is_star_giveaway: Option<bool>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl GiveawayCompleted {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#giveawaycompleted>。
    pub fn new(winner_count: i64) -> Self {
        Self {
            winner_count,
            unclaimed_prize_count: None,
            giveaway_message: None,
            is_star_giveaway: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置无人领取奖励数量。
    /// 官方文档：<https://core.telegram.org/bots/api#giveawaycompleted>。
    pub fn unclaimed_prize_count(mut self, value: i64) -> Self {
        self.unclaimed_prize_count = Some(value);
        self
    }

    /// 设置赠送活动消息。
    /// 官方文档：<https://core.telegram.org/bots/api#giveawaycompleted>。
    pub fn giveaway_message(mut self, value: impl Into<Message>) -> Self {
        self.giveaway_message = Some(Box::new(value.into()));
        self
    }

    /// 设置是否Stars赠送活动。
    /// 官方文档：<https://core.telegram.org/bots/api#giveawaycompleted>。
    pub fn is_star_giveaway(mut self, value: bool) -> Self {
        self.is_star_giveaway = Some(value);
        self
    }
}

/// 聊天分享主题唯一礼物。
/// 官方文档：<https://core.telegram.org/bots/api#chatsharethemeuniquegift>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatShareThemeUniqueGift {
    r#type: ChatShareThemeUniqueGiftType,
    /// 礼物。
    pub gift: Box<UniqueGift>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChatShareThemeUniqueGift {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#chatsharethemeuniquegift>。
    pub fn new(gift: impl Into<UniqueGift>) -> Self {
        Self {
            r#type: Default::default(),
            gift: Box::new(gift.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 故事区域类型唯一礼物。
/// 官方文档：<https://core.telegram.org/bots/api#storyareatypeuniquegift>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StoryAreaTypeUniqueGift {
    r#type: StoryAreaTypeUniqueGiftType,
    /// 名称。
    pub name: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl StoryAreaTypeUniqueGift {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#storyareatypeuniquegift>。
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            name: name.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 礼物背景。
/// 官方文档：<https://core.telegram.org/bots/api#giftbackground>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GiftBackground {
    /// 中心颜色。
    pub center_color: i64,
    /// 边缘颜色。
    pub edge_color: i64,
    /// 文本颜色。
    pub text_color: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl GiftBackground {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#giftbackground>。
    pub fn new(center_color: i64, edge_color: i64, text_color: i64) -> Self {
        Self {
            center_color,
            edge_color,
            text_color,
            extra: BTreeMap::new(),
        }
    }
}

/// 礼物。
/// 官方文档：<https://core.telegram.org/bots/api#gift>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Gift {
    /// 唯一标识符。
    pub id: String,
    /// 贴纸。
    pub sticker: Box<Sticker>,
    /// Stars数量。
    pub star_count: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 升级Stars数量。
    pub upgrade_star_count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否Premium。
    pub is_premium: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 有颜色。
    pub has_colors: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 总数量。
    pub total_count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 剩余数量。
    pub remaining_count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 个人总数量。
    pub personal_total_count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 个人剩余数量。
    pub personal_remaining_count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 背景。
    pub background: Option<Box<GiftBackground>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 唯一礼物变体数量。
    pub unique_gift_variant_count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 发布者聊天。
    pub publisher_chat: Option<Box<Chat>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl Gift {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#gift>。
    pub fn new(id: impl Into<String>, sticker: impl Into<Sticker>, star_count: i64) -> Self {
        Self {
            id: id.into(),
            sticker: Box::new(sticker.into()),
            star_count,
            upgrade_star_count: None,
            is_premium: None,
            has_colors: None,
            total_count: None,
            remaining_count: None,
            personal_total_count: None,
            personal_remaining_count: None,
            background: None,
            unique_gift_variant_count: None,
            publisher_chat: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置升级Stars数量。
    /// 官方文档：<https://core.telegram.org/bots/api#gift>。
    pub fn upgrade_star_count(mut self, value: i64) -> Self {
        self.upgrade_star_count = Some(value);
        self
    }

    /// 设置是否Premium。
    /// 官方文档：<https://core.telegram.org/bots/api#gift>。
    pub fn is_premium(mut self, value: bool) -> Self {
        self.is_premium = Some(value);
        self
    }

    /// 设置有颜色。
    /// 官方文档：<https://core.telegram.org/bots/api#gift>。
    pub fn has_colors(mut self, value: bool) -> Self {
        self.has_colors = Some(value);
        self
    }

    /// 设置总数量。
    /// 官方文档：<https://core.telegram.org/bots/api#gift>。
    pub fn total_count(mut self, value: i64) -> Self {
        self.total_count = Some(value);
        self
    }

    /// 设置剩余数量。
    /// 官方文档：<https://core.telegram.org/bots/api#gift>。
    pub fn remaining_count(mut self, value: i64) -> Self {
        self.remaining_count = Some(value);
        self
    }

    /// 设置个人总数量。
    /// 官方文档：<https://core.telegram.org/bots/api#gift>。
    pub fn personal_total_count(mut self, value: i64) -> Self {
        self.personal_total_count = Some(value);
        self
    }

    /// 设置个人剩余数量。
    /// 官方文档：<https://core.telegram.org/bots/api#gift>。
    pub fn personal_remaining_count(mut self, value: i64) -> Self {
        self.personal_remaining_count = Some(value);
        self
    }

    /// 设置背景。
    /// 官方文档：<https://core.telegram.org/bots/api#gift>。
    pub fn background(mut self, value: impl Into<GiftBackground>) -> Self {
        self.background = Some(Box::new(value.into()));
        self
    }

    /// 设置唯一礼物变体数量。
    /// 官方文档：<https://core.telegram.org/bots/api#gift>。
    pub fn unique_gift_variant_count(mut self, value: i64) -> Self {
        self.unique_gift_variant_count = Some(value);
        self
    }

    /// 设置发布者聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#gift>。
    pub fn publisher_chat(mut self, value: impl Into<Chat>) -> Self {
        self.publisher_chat = Some(Box::new(value.into()));
        self
    }
}

/// 礼物。
/// 官方文档：<https://core.telegram.org/bots/api#gifts>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Gifts {
    /// 礼物。
    pub gifts: Vec<Gift>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl Gifts {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#gifts>。
    pub fn new(gifts: impl Into<Vec<Gift>>) -> Self {
        Self {
            gifts: gifts.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 唯一礼物模型。
/// 官方文档：<https://core.telegram.org/bots/api#uniquegiftmodel>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UniqueGiftModel {
    /// 名称。
    pub name: String,
    /// 贴纸。
    pub sticker: Box<Sticker>,
    /// 稀有度每千分比。
    pub rarity_per_mille: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 稀有度。
    pub rarity: Option<String>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl UniqueGiftModel {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#uniquegiftmodel>。
    pub fn new(
        name: impl Into<String>,
        sticker: impl Into<Sticker>,
        rarity_per_mille: i64,
    ) -> Self {
        Self {
            name: name.into(),
            sticker: Box::new(sticker.into()),
            rarity_per_mille,
            rarity: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置稀有度。
    /// 官方文档：<https://core.telegram.org/bots/api#uniquegiftmodel>。
    pub fn rarity(mut self, value: impl Into<String>) -> Self {
        self.rarity = Some(value.into());
        self
    }
}

/// 唯一礼物符号。
/// 官方文档：<https://core.telegram.org/bots/api#uniquegiftsymbol>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UniqueGiftSymbol {
    /// 名称。
    pub name: String,
    /// 贴纸。
    pub sticker: Box<Sticker>,
    /// 稀有度每千分比。
    pub rarity_per_mille: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl UniqueGiftSymbol {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#uniquegiftsymbol>。
    pub fn new(
        name: impl Into<String>,
        sticker: impl Into<Sticker>,
        rarity_per_mille: i64,
    ) -> Self {
        Self {
            name: name.into(),
            sticker: Box::new(sticker.into()),
            rarity_per_mille,
            extra: BTreeMap::new(),
        }
    }
}

/// 唯一礼物背景颜色。
/// 官方文档：<https://core.telegram.org/bots/api#uniquegiftbackdropcolors>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UniqueGiftBackdropColors {
    /// 中心颜色。
    pub center_color: i64,
    /// 边缘颜色。
    pub edge_color: i64,
    /// 符号颜色。
    pub symbol_color: i64,
    /// 文本颜色。
    pub text_color: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl UniqueGiftBackdropColors {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#uniquegiftbackdropcolors>。
    pub fn new(center_color: i64, edge_color: i64, symbol_color: i64, text_color: i64) -> Self {
        Self {
            center_color,
            edge_color,
            symbol_color,
            text_color,
            extra: BTreeMap::new(),
        }
    }
}

/// 唯一礼物背景。
/// 官方文档：<https://core.telegram.org/bots/api#uniquegiftbackdrop>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UniqueGiftBackdrop {
    /// 名称。
    pub name: String,
    /// 颜色。
    pub colors: Box<UniqueGiftBackdropColors>,
    /// 稀有度每千分比。
    pub rarity_per_mille: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl UniqueGiftBackdrop {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#uniquegiftbackdrop>。
    pub fn new(
        name: impl Into<String>,
        colors: impl Into<UniqueGiftBackdropColors>,
        rarity_per_mille: i64,
    ) -> Self {
        Self {
            name: name.into(),
            colors: Box::new(colors.into()),
            rarity_per_mille,
            extra: BTreeMap::new(),
        }
    }
}

/// 唯一礼物颜色。
/// 官方文档：<https://core.telegram.org/bots/api#uniquegiftcolors>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UniqueGiftColors {
    /// 模型自定义表情标识符。
    pub model_custom_emoji_id: String,
    /// 符号自定义表情标识符。
    pub symbol_custom_emoji_id: String,
    /// 浅色主题主颜色。
    pub light_theme_main_color: i64,
    /// 浅色主题其他颜色。
    pub light_theme_other_colors: Vec<i64>,
    /// 深色主题主颜色。
    pub dark_theme_main_color: i64,
    /// 深色主题其他颜色。
    pub dark_theme_other_colors: Vec<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl UniqueGiftColors {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#uniquegiftcolors>。
    pub fn new(
        model_custom_emoji_id: impl Into<String>,
        symbol_custom_emoji_id: impl Into<String>,
        light_theme_main_color: i64,
        light_theme_other_colors: impl Into<Vec<i64>>,
        dark_theme_main_color: i64,
        dark_theme_other_colors: impl Into<Vec<i64>>,
    ) -> Self {
        Self {
            model_custom_emoji_id: model_custom_emoji_id.into(),
            symbol_custom_emoji_id: symbol_custom_emoji_id.into(),
            light_theme_main_color,
            light_theme_other_colors: light_theme_other_colors.into(),
            dark_theme_main_color,
            dark_theme_other_colors: dark_theme_other_colors.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 唯一礼物。
/// 官方文档：<https://core.telegram.org/bots/api#uniquegift>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UniqueGift {
    /// 礼物标识符。
    pub gift_id: String,
    /// 基础名称。
    pub base_name: String,
    /// 名称。
    pub name: String,
    /// 号码。
    pub number: i64,
    /// 模型。
    pub model: Box<UniqueGiftModel>,
    /// 符号。
    pub symbol: Box<UniqueGiftSymbol>,
    /// 背景。
    pub backdrop: Box<UniqueGiftBackdrop>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否Premium。
    pub is_premium: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否已销毁。
    pub is_burned: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否来源区块链。
    pub is_from_blockchain: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 颜色。
    pub colors: Option<Box<UniqueGiftColors>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 发布者聊天。
    pub publisher_chat: Option<Box<Chat>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl UniqueGift {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#uniquegift>。
    pub fn new(
        gift_id: impl Into<String>,
        base_name: impl Into<String>,
        name: impl Into<String>,
        number: i64,
        model: impl Into<UniqueGiftModel>,
        symbol: impl Into<UniqueGiftSymbol>,
        backdrop: impl Into<UniqueGiftBackdrop>,
    ) -> Self {
        Self {
            gift_id: gift_id.into(),
            base_name: base_name.into(),
            name: name.into(),
            number,
            model: Box::new(model.into()),
            symbol: Box::new(symbol.into()),
            backdrop: Box::new(backdrop.into()),
            is_premium: None,
            is_burned: None,
            is_from_blockchain: None,
            colors: None,
            publisher_chat: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置是否Premium。
    /// 官方文档：<https://core.telegram.org/bots/api#uniquegift>。
    pub fn is_premium(mut self, value: bool) -> Self {
        self.is_premium = Some(value);
        self
    }

    /// 设置是否已销毁。
    /// 官方文档：<https://core.telegram.org/bots/api#uniquegift>。
    pub fn is_burned(mut self, value: bool) -> Self {
        self.is_burned = Some(value);
        self
    }

    /// 设置是否来源区块链。
    /// 官方文档：<https://core.telegram.org/bots/api#uniquegift>。
    pub fn is_from_blockchain(mut self, value: bool) -> Self {
        self.is_from_blockchain = Some(value);
        self
    }

    /// 设置颜色。
    /// 官方文档：<https://core.telegram.org/bots/api#uniquegift>。
    pub fn colors(mut self, value: impl Into<UniqueGiftColors>) -> Self {
        self.colors = Some(Box::new(value.into()));
        self
    }

    /// 设置发布者聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#uniquegift>。
    pub fn publisher_chat(mut self, value: impl Into<Chat>) -> Self {
        self.publisher_chat = Some(Box::new(value.into()));
        self
    }
}

/// 礼物信息。
/// 官方文档：<https://core.telegram.org/bots/api#giftinfo>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GiftInfo {
    /// 礼物。
    pub gift: Box<Gift>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 已拥有礼物标识符。
    pub owned_gift_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 转换Stars数量。
    pub convert_star_count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 预付升级Stars数量。
    pub prepaid_upgrade_star_count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否升级分开。
    pub is_upgrade_separate: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可被已升级。
    pub can_be_upgraded: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本内容。
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本实体，偏移和长度以 UTF-16 单元计数。
    pub entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否私有。
    pub is_private: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 唯一礼物号码。
    pub unique_gift_number: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl GiftInfo {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#giftinfo>。
    pub fn new(gift: impl Into<Gift>) -> Self {
        Self {
            gift: Box::new(gift.into()),
            owned_gift_id: None,
            convert_star_count: None,
            prepaid_upgrade_star_count: None,
            is_upgrade_separate: None,
            can_be_upgraded: None,
            text: None,
            entities: None,
            is_private: None,
            unique_gift_number: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置已拥有礼物标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#giftinfo>。
    pub fn owned_gift_id(mut self, value: impl Into<String>) -> Self {
        self.owned_gift_id = Some(value.into());
        self
    }

    /// 设置转换Stars数量。
    /// 官方文档：<https://core.telegram.org/bots/api#giftinfo>。
    pub fn convert_star_count(mut self, value: i64) -> Self {
        self.convert_star_count = Some(value);
        self
    }

    /// 设置预付升级Stars数量。
    /// 官方文档：<https://core.telegram.org/bots/api#giftinfo>。
    pub fn prepaid_upgrade_star_count(mut self, value: i64) -> Self {
        self.prepaid_upgrade_star_count = Some(value);
        self
    }

    /// 设置是否升级分开。
    /// 官方文档：<https://core.telegram.org/bots/api#giftinfo>。
    pub fn is_upgrade_separate(mut self, value: bool) -> Self {
        self.is_upgrade_separate = Some(value);
        self
    }

    /// 设置可被已升级。
    /// 官方文档：<https://core.telegram.org/bots/api#giftinfo>。
    pub fn can_be_upgraded(mut self, value: bool) -> Self {
        self.can_be_upgraded = Some(value);
        self
    }

    /// 设置文本内容。
    /// 官方文档：<https://core.telegram.org/bots/api#giftinfo>。
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    /// 设置文本实体，偏移和长度以 UTF-16 单元计数。
    /// 官方文档：<https://core.telegram.org/bots/api#giftinfo>。
    pub fn entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.entities = Some(value.into());
        self
    }

    /// 设置是否私有。
    /// 官方文档：<https://core.telegram.org/bots/api#giftinfo>。
    pub fn is_private(mut self, value: bool) -> Self {
        self.is_private = Some(value);
        self
    }

    /// 设置唯一礼物号码。
    /// 官方文档：<https://core.telegram.org/bots/api#giftinfo>。
    pub fn unique_gift_number(mut self, value: i64) -> Self {
        self.unique_gift_number = Some(value);
        self
    }
}

/// 唯一礼物信息。
/// 官方文档：<https://core.telegram.org/bots/api#uniquegiftinfo>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UniqueGiftInfo {
    /// 礼物。
    pub gift: Box<UniqueGift>,
    /// 来源。
    pub origin: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本内容。
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本实体，偏移和长度以 UTF-16 单元计数。
    pub entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否私有。
    pub is_private: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 最近转售货币。
    pub last_resale_currency: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 最近转售金额。
    pub last_resale_amount: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 已拥有礼物标识符。
    pub owned_gift_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 转移Stars数量。
    pub transfer_star_count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 下一转移日期。
    pub next_transfer_date: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl UniqueGiftInfo {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#uniquegiftinfo>。
    pub fn new(gift: impl Into<UniqueGift>, origin: impl Into<String>) -> Self {
        Self {
            gift: Box::new(gift.into()),
            origin: origin.into(),
            text: None,
            entities: None,
            is_private: None,
            last_resale_currency: None,
            last_resale_amount: None,
            owned_gift_id: None,
            transfer_star_count: None,
            next_transfer_date: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置文本内容。
    /// 官方文档：<https://core.telegram.org/bots/api#uniquegiftinfo>。
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    /// 设置文本实体，偏移和长度以 UTF-16 单元计数。
    /// 官方文档：<https://core.telegram.org/bots/api#uniquegiftinfo>。
    pub fn entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.entities = Some(value.into());
        self
    }

    /// 设置是否私有。
    /// 官方文档：<https://core.telegram.org/bots/api#uniquegiftinfo>。
    pub fn is_private(mut self, value: bool) -> Self {
        self.is_private = Some(value);
        self
    }

    /// 设置最近转售货币。
    /// 官方文档：<https://core.telegram.org/bots/api#uniquegiftinfo>。
    pub fn last_resale_currency(mut self, value: impl Into<String>) -> Self {
        self.last_resale_currency = Some(value.into());
        self
    }

    /// 设置最近转售金额。
    /// 官方文档：<https://core.telegram.org/bots/api#uniquegiftinfo>。
    pub fn last_resale_amount(mut self, value: i64) -> Self {
        self.last_resale_amount = Some(value);
        self
    }

    /// 设置已拥有礼物标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#uniquegiftinfo>。
    pub fn owned_gift_id(mut self, value: impl Into<String>) -> Self {
        self.owned_gift_id = Some(value.into());
        self
    }

    /// 设置转移Stars数量。
    /// 官方文档：<https://core.telegram.org/bots/api#uniquegiftinfo>。
    pub fn transfer_star_count(mut self, value: i64) -> Self {
        self.transfer_star_count = Some(value);
        self
    }

    /// 设置下一转移日期。
    /// 官方文档：<https://core.telegram.org/bots/api#uniquegiftinfo>。
    pub fn next_transfer_date(mut self, value: i64) -> Self {
        self.next_transfer_date = Some(value);
        self
    }
}

/// 已拥有礼物。
/// 官方文档：<https://core.telegram.org/bots/api#ownedgift>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum OwnedGift {
    /// 普通。
    Regular(Box<OwnedGiftRegular>),
    /// 唯一。
    Unique(Box<OwnedGiftUnique>),
}

impl From<OwnedGiftRegular> for OwnedGift {
    fn from(value: OwnedGiftRegular) -> Self {
        Self::Regular(Box::new(value))
    }
}

impl From<OwnedGiftUnique> for OwnedGift {
    fn from(value: OwnedGiftUnique) -> Self {
        Self::Unique(Box::new(value))
    }
}

/// 已拥有礼物普通。
/// 官方文档：<https://core.telegram.org/bots/api#ownedgiftregular>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OwnedGiftRegular {
    r#type: OwnedGiftRegularType,
    /// 礼物。
    pub gift: Box<Gift>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 已拥有礼物标识符。
    pub owned_gift_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 发送者用户。
    pub sender_user: Option<Box<User>>,
    /// 发送日期。
    pub send_date: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本内容。
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 文本实体，偏移和长度以 UTF-16 单元计数。
    pub entities: Option<Vec<MessageEntity>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否私有。
    pub is_private: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否已保存。
    pub is_saved: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可被已升级。
    pub can_be_upgraded: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否退款。
    pub was_refunded: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 转换Stars数量。
    pub convert_star_count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 预付升级Stars数量。
    pub prepaid_upgrade_star_count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否升级分开。
    pub is_upgrade_separate: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 唯一礼物号码。
    pub unique_gift_number: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl OwnedGiftRegular {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#ownedgiftregular>。
    pub fn new(gift: impl Into<Gift>, send_date: i64) -> Self {
        Self {
            r#type: Default::default(),
            gift: Box::new(gift.into()),
            owned_gift_id: None,
            sender_user: None,
            send_date,
            text: None,
            entities: None,
            is_private: None,
            is_saved: None,
            can_be_upgraded: None,
            was_refunded: None,
            convert_star_count: None,
            prepaid_upgrade_star_count: None,
            is_upgrade_separate: None,
            unique_gift_number: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置已拥有礼物标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#ownedgiftregular>。
    pub fn owned_gift_id(mut self, value: impl Into<String>) -> Self {
        self.owned_gift_id = Some(value.into());
        self
    }

    /// 设置发送者用户。
    /// 官方文档：<https://core.telegram.org/bots/api#ownedgiftregular>。
    pub fn sender_user(mut self, value: impl Into<User>) -> Self {
        self.sender_user = Some(Box::new(value.into()));
        self
    }

    /// 设置文本内容。
    /// 官方文档：<https://core.telegram.org/bots/api#ownedgiftregular>。
    pub fn text(mut self, value: impl Into<String>) -> Self {
        self.text = Some(value.into());
        self
    }

    /// 设置文本实体，偏移和长度以 UTF-16 单元计数。
    /// 官方文档：<https://core.telegram.org/bots/api#ownedgiftregular>。
    pub fn entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.entities = Some(value.into());
        self
    }

    /// 设置是否私有。
    /// 官方文档：<https://core.telegram.org/bots/api#ownedgiftregular>。
    pub fn is_private(mut self, value: bool) -> Self {
        self.is_private = Some(value);
        self
    }

    /// 设置是否已保存。
    /// 官方文档：<https://core.telegram.org/bots/api#ownedgiftregular>。
    pub fn is_saved(mut self, value: bool) -> Self {
        self.is_saved = Some(value);
        self
    }

    /// 设置可被已升级。
    /// 官方文档：<https://core.telegram.org/bots/api#ownedgiftregular>。
    pub fn can_be_upgraded(mut self, value: bool) -> Self {
        self.can_be_upgraded = Some(value);
        self
    }

    /// 设置是否退款。
    /// 官方文档：<https://core.telegram.org/bots/api#ownedgiftregular>。
    pub fn was_refunded(mut self, value: bool) -> Self {
        self.was_refunded = Some(value);
        self
    }

    /// 设置转换Stars数量。
    /// 官方文档：<https://core.telegram.org/bots/api#ownedgiftregular>。
    pub fn convert_star_count(mut self, value: i64) -> Self {
        self.convert_star_count = Some(value);
        self
    }

    /// 设置预付升级Stars数量。
    /// 官方文档：<https://core.telegram.org/bots/api#ownedgiftregular>。
    pub fn prepaid_upgrade_star_count(mut self, value: i64) -> Self {
        self.prepaid_upgrade_star_count = Some(value);
        self
    }

    /// 设置是否升级分开。
    /// 官方文档：<https://core.telegram.org/bots/api#ownedgiftregular>。
    pub fn is_upgrade_separate(mut self, value: bool) -> Self {
        self.is_upgrade_separate = Some(value);
        self
    }

    /// 设置唯一礼物号码。
    /// 官方文档：<https://core.telegram.org/bots/api#ownedgiftregular>。
    pub fn unique_gift_number(mut self, value: i64) -> Self {
        self.unique_gift_number = Some(value);
        self
    }
}

/// 已拥有礼物唯一。
/// 官方文档：<https://core.telegram.org/bots/api#ownedgiftunique>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OwnedGiftUnique {
    r#type: OwnedGiftUniqueType,
    /// 礼物。
    pub gift: Box<UniqueGift>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 已拥有礼物标识符。
    pub owned_gift_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 发送者用户。
    pub sender_user: Option<Box<User>>,
    /// 发送日期。
    pub send_date: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否已保存。
    pub is_saved: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可被已转移。
    pub can_be_transferred: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 转移Stars数量。
    pub transfer_star_count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 下一转移日期。
    pub next_transfer_date: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl OwnedGiftUnique {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#ownedgiftunique>。
    pub fn new(gift: impl Into<UniqueGift>, send_date: i64) -> Self {
        Self {
            r#type: Default::default(),
            gift: Box::new(gift.into()),
            owned_gift_id: None,
            sender_user: None,
            send_date,
            is_saved: None,
            can_be_transferred: None,
            transfer_star_count: None,
            next_transfer_date: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置已拥有礼物标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#ownedgiftunique>。
    pub fn owned_gift_id(mut self, value: impl Into<String>) -> Self {
        self.owned_gift_id = Some(value.into());
        self
    }

    /// 设置发送者用户。
    /// 官方文档：<https://core.telegram.org/bots/api#ownedgiftunique>。
    pub fn sender_user(mut self, value: impl Into<User>) -> Self {
        self.sender_user = Some(Box::new(value.into()));
        self
    }

    /// 设置是否已保存。
    /// 官方文档：<https://core.telegram.org/bots/api#ownedgiftunique>。
    pub fn is_saved(mut self, value: bool) -> Self {
        self.is_saved = Some(value);
        self
    }

    /// 设置可被已转移。
    /// 官方文档：<https://core.telegram.org/bots/api#ownedgiftunique>。
    pub fn can_be_transferred(mut self, value: bool) -> Self {
        self.can_be_transferred = Some(value);
        self
    }

    /// 设置转移Stars数量。
    /// 官方文档：<https://core.telegram.org/bots/api#ownedgiftunique>。
    pub fn transfer_star_count(mut self, value: i64) -> Self {
        self.transfer_star_count = Some(value);
        self
    }

    /// 设置下一转移日期。
    /// 官方文档：<https://core.telegram.org/bots/api#ownedgiftunique>。
    pub fn next_transfer_date(mut self, value: i64) -> Self {
        self.next_transfer_date = Some(value);
        self
    }
}

/// 已拥有礼物。
/// 官方文档：<https://core.telegram.org/bots/api#ownedgifts>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OwnedGifts {
    /// 总数量。
    pub total_count: i64,
    /// 礼物。
    pub gifts: Vec<OwnedGift>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 下一offset。
    pub next_offset: Option<String>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl OwnedGifts {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#ownedgifts>。
    pub fn new(total_count: i64, gifts: impl Into<Vec<OwnedGift>>) -> Self {
        Self {
            total_count,
            gifts: gifts.into(),
            next_offset: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置下一offset。
    /// 官方文档：<https://core.telegram.org/bots/api#ownedgifts>。
    pub fn next_offset(mut self, value: impl Into<String>) -> Self {
        self.next_offset = Some(value.into());
        self
    }
}

/// 已接受礼物类型。
/// 官方文档：<https://core.telegram.org/bots/api#acceptedgifttypes>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AcceptedGiftTypes {
    /// 不限量礼物。
    pub unlimited_gifts: bool,
    /// 限量礼物。
    pub limited_gifts: bool,
    /// 唯一礼物。
    pub unique_gifts: bool,
    /// Premium订阅。
    pub premium_subscription: bool,
    /// 礼物来源频道。
    pub gifts_from_channels: bool,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl AcceptedGiftTypes {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#acceptedgifttypes>。
    pub fn new(
        unlimited_gifts: bool,
        limited_gifts: bool,
        unique_gifts: bool,
        premium_subscription: bool,
        gifts_from_channels: bool,
    ) -> Self {
        Self {
            unlimited_gifts,
            limited_gifts,
            unique_gifts,
            premium_subscription,
            gifts_from_channels,
            extra: BTreeMap::new(),
        }
    }
}

/// 聊天助推来源礼物代码。
/// 官方文档：<https://core.telegram.org/bots/api#chatboostsourcegiftcode>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatBoostSourceGiftCode {
    source: ChatBoostSourceGiftCodeSource,
    /// 用户。
    pub user: Box<User>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChatBoostSourceGiftCode {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#chatboostsourcegiftcode>。
    pub fn new(user: impl Into<User>) -> Self {
        Self {
            source: Default::default(),
            user: Box::new(user.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 聊天助推来源赠送活动。
/// 官方文档：<https://core.telegram.org/bots/api#chatboostsourcegiveaway>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatBoostSourceGiveaway {
    source: ChatBoostSourceGiveawaySource,
    /// 赠送活动消息标识符。
    pub giveaway_message_id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 用户。
    pub user: Option<Box<User>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 奖励Stars数量。
    pub prize_star_count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否无人领取。
    pub is_unclaimed: Option<bool>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChatBoostSourceGiveaway {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#chatboostsourcegiveaway>。
    pub fn new(giveaway_message_id: i64) -> Self {
        Self {
            source: Default::default(),
            giveaway_message_id,
            user: None,
            prize_star_count: None,
            is_unclaimed: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置用户。
    /// 官方文档：<https://core.telegram.org/bots/api#chatboostsourcegiveaway>。
    pub fn user(mut self, value: impl Into<User>) -> Self {
        self.user = Some(Box::new(value.into()));
        self
    }

    /// 设置奖励Stars数量。
    /// 官方文档：<https://core.telegram.org/bots/api#chatboostsourcegiveaway>。
    pub fn prize_star_count(mut self, value: i64) -> Self {
        self.prize_star_count = Some(value);
        self
    }

    /// 设置是否无人领取。
    /// 官方文档：<https://core.telegram.org/bots/api#chatboostsourcegiveaway>。
    pub fn is_unclaimed(mut self, value: bool) -> Self {
        self.is_unclaimed = Some(value);
        self
    }
}

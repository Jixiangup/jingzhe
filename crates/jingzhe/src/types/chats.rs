use super::tags::{
    BackgroundFillFreeformGradientType, BackgroundFillGradientType, BackgroundFillSolidType,
    BackgroundTypeChatThemeType, BackgroundTypeFillType, BackgroundTypePatternType,
    BackgroundTypeWallpaperType, ChatBoostSourcePremiumSource, ChatMemberAdministratorStatus,
    ChatMemberBannedStatus, ChatMemberLeftStatus, ChatMemberMemberStatus, ChatMemberOwnerStatus,
    ChatMemberRestrictedStatus,
};
use crate::{
    AcceptedGiftTypes, Audio, BusinessIntro, BusinessLocation, BusinessOpeningHours, Chat,
    ChatBoostSourceGiftCode, ChatBoostSourceGiveaway, ChatShareTheme, Document, Location, Message,
    ReactionType, TonWalletCard, UniqueGiftColors, User, UserRating,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// 聊天完整信息。
/// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatFullInfo {
    /// 唯一标识符。
    pub id: i64,
    /// 对象类型。
    pub r#type: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 标题。
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 用户名。
    pub username: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 名字。
    pub first_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 姓氏。
    pub last_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否论坛。
    pub is_forum: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否私信消息。
    pub is_direct_messages: Option<bool>,
    /// 强调色颜色标识符。
    pub accent_color_id: i64,
    /// 最大回应数量。
    pub max_reaction_count: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 图片。
    pub photo: Option<Box<ChatPhoto>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 活跃用户名。
    pub active_usernames: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 生日。
    pub birthdate: Option<Box<Birthdate>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 商业介绍。
    pub business_intro: Option<Box<BusinessIntro>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 商业位置。
    pub business_location: Option<Box<BusinessLocation>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 商业营业时段。
    pub business_opening_hours: Option<Box<BusinessOpeningHours>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 个人聊天。
    pub personal_chat: Option<Box<Chat>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 父级聊天。
    pub parent_chat: Option<Box<Chat>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可用回应。
    pub available_reactions: Option<Vec<ReactionType>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 背景自定义表情标识符。
    pub background_custom_emoji_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 资料强调色颜色标识符。
    pub profile_accent_color_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 资料背景自定义表情标识符。
    pub profile_background_custom_emoji_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 表情状态自定义表情标识符。
    pub emoji_status_custom_emoji_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 表情状态过期日期。
    pub emoji_status_expiration_date: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 简介。
    pub bio: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 有私有转发。
    pub has_private_forwards: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 有受限制语音与视频消息。
    pub has_restricted_voice_and_video_messages: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 加入目标发送消息。
    pub join_to_send_messages: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 加入由请求。
    pub join_by_request: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 说明。
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 邀请链接。
    pub invite_link: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 置顶消息。
    pub pinned_message: Option<Box<Message>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 聊天成员权限。
    pub permissions: Option<Box<ChatPermissions>>,
    /// 已接受礼物类型。
    pub accepted_gift_types: Box<AcceptedGiftTypes>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可发送已支付媒体。
    pub can_send_paid_media: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 慢速模式延迟。
    pub slow_mode_delay: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 解除限制助推数量。
    pub unrestrict_boost_count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 消息自动删除时间。
    pub message_auto_delete_time: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 有激进反垃圾消息已启用。
    pub has_aggressive_anti_spam_enabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 有隐藏成员。
    pub has_hidden_members: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 有保护内容。
    pub has_protected_content: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 有可见历史。
    pub has_visible_history: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 贴纸集名称。
    pub sticker_set_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可设置贴纸集。
    pub can_set_sticker_set: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 自定义表情贴纸集名称。
    pub custom_emoji_sticker_set_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 关联聊天标识符。
    pub linked_chat_id: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 位置。
    pub location: Option<Box<ChatLocation>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 评级。
    pub rating: Option<Box<UserRating>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 首次资料音频。
    pub first_profile_audio: Option<Box<Audio>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 唯一礼物颜色。
    pub unique_gift_colors: Option<Box<UniqueGiftColors>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 已支付消息Stars数量。
    pub paid_message_star_count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 监管机器人。
    pub guard_bot: Option<Box<User>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 社区。
    pub community: Option<Box<Community>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// TON钱包卡片。
    pub ton_wallet_card: Option<Box<TonWalletCard>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 分享主题。
    pub share_theme: Option<Box<ChatShareTheme>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChatFullInfo {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn new(
        id: i64,
        r#type: impl Into<String>,
        accent_color_id: i64,
        max_reaction_count: i64,
        accepted_gift_types: impl Into<AcceptedGiftTypes>,
    ) -> Self {
        Self {
            id,
            r#type: r#type.into(),
            title: None,
            username: None,
            first_name: None,
            last_name: None,
            is_forum: None,
            is_direct_messages: None,
            accent_color_id,
            max_reaction_count,
            photo: None,
            active_usernames: None,
            birthdate: None,
            business_intro: None,
            business_location: None,
            business_opening_hours: None,
            personal_chat: None,
            parent_chat: None,
            available_reactions: None,
            background_custom_emoji_id: None,
            profile_accent_color_id: None,
            profile_background_custom_emoji_id: None,
            emoji_status_custom_emoji_id: None,
            emoji_status_expiration_date: None,
            bio: None,
            has_private_forwards: None,
            has_restricted_voice_and_video_messages: None,
            join_to_send_messages: None,
            join_by_request: None,
            description: None,
            invite_link: None,
            pinned_message: None,
            permissions: None,
            accepted_gift_types: Box::new(accepted_gift_types.into()),
            can_send_paid_media: None,
            slow_mode_delay: None,
            unrestrict_boost_count: None,
            message_auto_delete_time: None,
            has_aggressive_anti_spam_enabled: None,
            has_hidden_members: None,
            has_protected_content: None,
            has_visible_history: None,
            sticker_set_name: None,
            can_set_sticker_set: None,
            custom_emoji_sticker_set_name: None,
            linked_chat_id: None,
            location: None,
            rating: None,
            first_profile_audio: None,
            unique_gift_colors: None,
            paid_message_star_count: None,
            guard_bot: None,
            community: None,
            ton_wallet_card: None,
            share_theme: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置标题。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// 设置用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.username = Some(value.into());
        self
    }

    /// 设置名字。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn first_name(mut self, value: impl Into<String>) -> Self {
        self.first_name = Some(value.into());
        self
    }

    /// 设置姓氏。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.last_name = Some(value.into());
        self
    }

    /// 设置是否论坛。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn is_forum(mut self, value: bool) -> Self {
        self.is_forum = Some(value);
        self
    }

    /// 设置是否私信消息。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn is_direct_messages(mut self, value: bool) -> Self {
        self.is_direct_messages = Some(value);
        self
    }

    /// 设置图片。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn photo(mut self, value: impl Into<ChatPhoto>) -> Self {
        self.photo = Some(Box::new(value.into()));
        self
    }

    /// 设置活跃用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn active_usernames(mut self, value: impl Into<Vec<String>>) -> Self {
        self.active_usernames = Some(value.into());
        self
    }

    /// 设置生日。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn birthdate(mut self, value: impl Into<Birthdate>) -> Self {
        self.birthdate = Some(Box::new(value.into()));
        self
    }

    /// 设置商业介绍。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn business_intro(mut self, value: impl Into<BusinessIntro>) -> Self {
        self.business_intro = Some(Box::new(value.into()));
        self
    }

    /// 设置商业位置。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn business_location(mut self, value: impl Into<BusinessLocation>) -> Self {
        self.business_location = Some(Box::new(value.into()));
        self
    }

    /// 设置商业营业时段。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn business_opening_hours(mut self, value: impl Into<BusinessOpeningHours>) -> Self {
        self.business_opening_hours = Some(Box::new(value.into()));
        self
    }

    /// 设置个人聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn personal_chat(mut self, value: impl Into<Chat>) -> Self {
        self.personal_chat = Some(Box::new(value.into()));
        self
    }

    /// 设置父级聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn parent_chat(mut self, value: impl Into<Chat>) -> Self {
        self.parent_chat = Some(Box::new(value.into()));
        self
    }

    /// 设置可用回应。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn available_reactions(mut self, value: impl Into<Vec<ReactionType>>) -> Self {
        self.available_reactions = Some(value.into());
        self
    }

    /// 设置背景自定义表情标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn background_custom_emoji_id(mut self, value: impl Into<String>) -> Self {
        self.background_custom_emoji_id = Some(value.into());
        self
    }

    /// 设置资料强调色颜色标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn profile_accent_color_id(mut self, value: i64) -> Self {
        self.profile_accent_color_id = Some(value);
        self
    }

    /// 设置资料背景自定义表情标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn profile_background_custom_emoji_id(mut self, value: impl Into<String>) -> Self {
        self.profile_background_custom_emoji_id = Some(value.into());
        self
    }

    /// 设置表情状态自定义表情标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn emoji_status_custom_emoji_id(mut self, value: impl Into<String>) -> Self {
        self.emoji_status_custom_emoji_id = Some(value.into());
        self
    }

    /// 设置表情状态过期日期。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn emoji_status_expiration_date(mut self, value: i64) -> Self {
        self.emoji_status_expiration_date = Some(value);
        self
    }

    /// 设置简介。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn bio(mut self, value: impl Into<String>) -> Self {
        self.bio = Some(value.into());
        self
    }

    /// 设置有私有转发。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn has_private_forwards(mut self, value: bool) -> Self {
        self.has_private_forwards = Some(value);
        self
    }

    /// 设置有受限制语音与视频消息。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn has_restricted_voice_and_video_messages(mut self, value: bool) -> Self {
        self.has_restricted_voice_and_video_messages = Some(value);
        self
    }

    /// 设置加入目标发送消息。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn join_to_send_messages(mut self, value: bool) -> Self {
        self.join_to_send_messages = Some(value);
        self
    }

    /// 设置加入由请求。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn join_by_request(mut self, value: bool) -> Self {
        self.join_by_request = Some(value);
        self
    }

    /// 设置说明。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// 设置邀请链接。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn invite_link(mut self, value: impl Into<String>) -> Self {
        self.invite_link = Some(value.into());
        self
    }

    /// 设置置顶消息。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn pinned_message(mut self, value: impl Into<Message>) -> Self {
        self.pinned_message = Some(Box::new(value.into()));
        self
    }

    /// 设置聊天成员权限。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn permissions(mut self, value: impl Into<ChatPermissions>) -> Self {
        self.permissions = Some(Box::new(value.into()));
        self
    }

    /// 设置可发送已支付媒体。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn can_send_paid_media(mut self, value: bool) -> Self {
        self.can_send_paid_media = Some(value);
        self
    }

    /// 设置慢速模式延迟。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn slow_mode_delay(mut self, value: i64) -> Self {
        self.slow_mode_delay = Some(value);
        self
    }

    /// 设置解除限制助推数量。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn unrestrict_boost_count(mut self, value: i64) -> Self {
        self.unrestrict_boost_count = Some(value);
        self
    }

    /// 设置消息自动删除时间。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn message_auto_delete_time(mut self, value: i64) -> Self {
        self.message_auto_delete_time = Some(value);
        self
    }

    /// 设置有激进反垃圾消息已启用。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn has_aggressive_anti_spam_enabled(mut self, value: bool) -> Self {
        self.has_aggressive_anti_spam_enabled = Some(value);
        self
    }

    /// 设置有隐藏成员。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn has_hidden_members(mut self, value: bool) -> Self {
        self.has_hidden_members = Some(value);
        self
    }

    /// 设置有保护内容。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn has_protected_content(mut self, value: bool) -> Self {
        self.has_protected_content = Some(value);
        self
    }

    /// 设置有可见历史。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn has_visible_history(mut self, value: bool) -> Self {
        self.has_visible_history = Some(value);
        self
    }

    /// 设置贴纸集名称。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn sticker_set_name(mut self, value: impl Into<String>) -> Self {
        self.sticker_set_name = Some(value.into());
        self
    }

    /// 设置可设置贴纸集。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn can_set_sticker_set(mut self, value: bool) -> Self {
        self.can_set_sticker_set = Some(value);
        self
    }

    /// 设置自定义表情贴纸集名称。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn custom_emoji_sticker_set_name(mut self, value: impl Into<String>) -> Self {
        self.custom_emoji_sticker_set_name = Some(value.into());
        self
    }

    /// 设置关联聊天标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn linked_chat_id(mut self, value: i64) -> Self {
        self.linked_chat_id = Some(value);
        self
    }

    /// 设置位置。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn location(mut self, value: impl Into<ChatLocation>) -> Self {
        self.location = Some(Box::new(value.into()));
        self
    }

    /// 设置评级。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn rating(mut self, value: impl Into<UserRating>) -> Self {
        self.rating = Some(Box::new(value.into()));
        self
    }

    /// 设置首次资料音频。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn first_profile_audio(mut self, value: impl Into<Audio>) -> Self {
        self.first_profile_audio = Some(Box::new(value.into()));
        self
    }

    /// 设置唯一礼物颜色。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn unique_gift_colors(mut self, value: impl Into<UniqueGiftColors>) -> Self {
        self.unique_gift_colors = Some(Box::new(value.into()));
        self
    }

    /// 设置已支付消息Stars数量。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn paid_message_star_count(mut self, value: i64) -> Self {
        self.paid_message_star_count = Some(value);
        self
    }

    /// 设置监管机器人。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn guard_bot(mut self, value: impl Into<User>) -> Self {
        self.guard_bot = Some(Box::new(value.into()));
        self
    }

    /// 设置社区。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn community(mut self, value: impl Into<Community>) -> Self {
        self.community = Some(Box::new(value.into()));
        self
    }

    /// 设置TON钱包卡片。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn ton_wallet_card(mut self, value: impl Into<TonWalletCard>) -> Self {
        self.ton_wallet_card = Some(Box::new(value.into()));
        self
    }

    /// 设置分享主题。
    /// 官方文档：<https://core.telegram.org/bots/api#chatfullinfo>。
    pub fn share_theme(mut self, value: impl Into<ChatShareTheme>) -> Self {
        self.share_theme = Some(Box::new(value.into()));
        self
    }
}

/// 聊天助推已添加。
/// 官方文档：<https://core.telegram.org/bots/api#chatboostadded>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatBoostAdded {
    /// 助推数量。
    pub boost_count: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChatBoostAdded {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#chatboostadded>。
    pub fn new(boost_count: i64) -> Self {
        Self {
            boost_count,
            extra: BTreeMap::new(),
        }
    }
}

/// 背景填充。
/// 官方文档：<https://core.telegram.org/bots/api#backgroundfill>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum BackgroundFill {
    /// 纯色。
    Solid(Box<BackgroundFillSolid>),
    /// 渐变。
    Gradient(Box<BackgroundFillGradient>),
    /// 自由渐变。
    FreeformGradient(Box<BackgroundFillFreeformGradient>),
}

impl From<BackgroundFillSolid> for BackgroundFill {
    fn from(value: BackgroundFillSolid) -> Self {
        Self::Solid(Box::new(value))
    }
}

impl From<BackgroundFillGradient> for BackgroundFill {
    fn from(value: BackgroundFillGradient) -> Self {
        Self::Gradient(Box::new(value))
    }
}

impl From<BackgroundFillFreeformGradient> for BackgroundFill {
    fn from(value: BackgroundFillFreeformGradient) -> Self {
        Self::FreeformGradient(Box::new(value))
    }
}

/// 背景填充纯色。
/// 官方文档：<https://core.telegram.org/bots/api#backgroundfillsolid>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BackgroundFillSolid {
    r#type: BackgroundFillSolidType,
    /// 颜色。
    pub color: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl BackgroundFillSolid {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#backgroundfillsolid>。
    pub fn new(color: i64) -> Self {
        Self {
            r#type: Default::default(),
            color,
            extra: BTreeMap::new(),
        }
    }
}

/// 背景填充渐变。
/// 官方文档：<https://core.telegram.org/bots/api#backgroundfillgradient>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BackgroundFillGradient {
    r#type: BackgroundFillGradientType,
    /// 顶部颜色。
    pub top_color: i64,
    /// 底部颜色。
    pub bottom_color: i64,
    /// 旋转角度。
    pub rotation_angle: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl BackgroundFillGradient {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#backgroundfillgradient>。
    pub fn new(top_color: i64, bottom_color: i64, rotation_angle: i64) -> Self {
        Self {
            r#type: Default::default(),
            top_color,
            bottom_color,
            rotation_angle,
            extra: BTreeMap::new(),
        }
    }
}

/// 背景填充自由渐变。
/// 官方文档：<https://core.telegram.org/bots/api#backgroundfillfreeformgradient>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BackgroundFillFreeformGradient {
    r#type: BackgroundFillFreeformGradientType,
    /// 颜色。
    pub colors: Vec<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl BackgroundFillFreeformGradient {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#backgroundfillfreeformgradient>。
    pub fn new(colors: impl Into<Vec<i64>>) -> Self {
        Self {
            r#type: Default::default(),
            colors: colors.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 背景类型。
/// 官方文档：<https://core.telegram.org/bots/api#backgroundtype>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum BackgroundType {
    /// 填充。
    Fill(Box<BackgroundTypeFill>),
    /// 壁纸。
    Wallpaper(Box<BackgroundTypeWallpaper>),
    /// 图案。
    Pattern(Box<BackgroundTypePattern>),
    /// 聊天主题。
    ChatTheme(Box<BackgroundTypeChatTheme>),
}

impl From<BackgroundTypeFill> for BackgroundType {
    fn from(value: BackgroundTypeFill) -> Self {
        Self::Fill(Box::new(value))
    }
}

impl From<BackgroundTypeWallpaper> for BackgroundType {
    fn from(value: BackgroundTypeWallpaper) -> Self {
        Self::Wallpaper(Box::new(value))
    }
}

impl From<BackgroundTypePattern> for BackgroundType {
    fn from(value: BackgroundTypePattern) -> Self {
        Self::Pattern(Box::new(value))
    }
}

impl From<BackgroundTypeChatTheme> for BackgroundType {
    fn from(value: BackgroundTypeChatTheme) -> Self {
        Self::ChatTheme(Box::new(value))
    }
}

/// 背景类型填充。
/// 官方文档：<https://core.telegram.org/bots/api#backgroundtypefill>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BackgroundTypeFill {
    r#type: BackgroundTypeFillType,
    /// 填充。
    pub fill: Box<BackgroundFill>,
    /// 深色主题暗度。
    pub dark_theme_dimming: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl BackgroundTypeFill {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#backgroundtypefill>。
    pub fn new(fill: impl Into<BackgroundFill>, dark_theme_dimming: i64) -> Self {
        Self {
            r#type: Default::default(),
            fill: Box::new(fill.into()),
            dark_theme_dimming,
            extra: BTreeMap::new(),
        }
    }
}

/// 背景类型壁纸。
/// 官方文档：<https://core.telegram.org/bots/api#backgroundtypewallpaper>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BackgroundTypeWallpaper {
    r#type: BackgroundTypeWallpaperType,
    /// 文档。
    pub document: Box<Document>,
    /// 深色主题暗度。
    pub dark_theme_dimming: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否模糊。
    pub is_blurred: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否移动。
    pub is_moving: Option<bool>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl BackgroundTypeWallpaper {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#backgroundtypewallpaper>。
    pub fn new(document: impl Into<Document>, dark_theme_dimming: i64) -> Self {
        Self {
            r#type: Default::default(),
            document: Box::new(document.into()),
            dark_theme_dimming,
            is_blurred: None,
            is_moving: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置是否模糊。
    /// 官方文档：<https://core.telegram.org/bots/api#backgroundtypewallpaper>。
    pub fn is_blurred(mut self, value: bool) -> Self {
        self.is_blurred = Some(value);
        self
    }

    /// 设置是否移动。
    /// 官方文档：<https://core.telegram.org/bots/api#backgroundtypewallpaper>。
    pub fn is_moving(mut self, value: bool) -> Self {
        self.is_moving = Some(value);
        self
    }
}

/// 背景类型图案。
/// 官方文档：<https://core.telegram.org/bots/api#backgroundtypepattern>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BackgroundTypePattern {
    r#type: BackgroundTypePatternType,
    /// 文档。
    pub document: Box<Document>,
    /// 填充。
    pub fill: Box<BackgroundFill>,
    /// 强度。
    pub intensity: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否反转。
    pub is_inverted: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否移动。
    pub is_moving: Option<bool>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl BackgroundTypePattern {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#backgroundtypepattern>。
    pub fn new(
        document: impl Into<Document>,
        fill: impl Into<BackgroundFill>,
        intensity: i64,
    ) -> Self {
        Self {
            r#type: Default::default(),
            document: Box::new(document.into()),
            fill: Box::new(fill.into()),
            intensity,
            is_inverted: None,
            is_moving: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置是否反转。
    /// 官方文档：<https://core.telegram.org/bots/api#backgroundtypepattern>。
    pub fn is_inverted(mut self, value: bool) -> Self {
        self.is_inverted = Some(value);
        self
    }

    /// 设置是否移动。
    /// 官方文档：<https://core.telegram.org/bots/api#backgroundtypepattern>。
    pub fn is_moving(mut self, value: bool) -> Self {
        self.is_moving = Some(value);
        self
    }
}

/// 背景类型聊天主题。
/// 官方文档：<https://core.telegram.org/bots/api#backgroundtypechattheme>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BackgroundTypeChatTheme {
    r#type: BackgroundTypeChatThemeType,
    /// 主题名称。
    pub theme_name: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl BackgroundTypeChatTheme {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#backgroundtypechattheme>。
    pub fn new(theme_name: impl Into<String>) -> Self {
        Self {
            r#type: Default::default(),
            theme_name: theme_name.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 聊天背景。
/// 官方文档：<https://core.telegram.org/bots/api#chatbackground>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatBackground {
    /// 对象类型。
    pub r#type: Box<BackgroundType>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChatBackground {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#chatbackground>。
    pub fn new(r#type: impl Into<BackgroundType>) -> Self {
        Self {
            r#type: Box::new(r#type.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 社区聊天已添加。
/// 官方文档：<https://core.telegram.org/bots/api#communitychatadded>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CommunityChatAdded {
    /// 社区。
    pub community: Box<Community>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl CommunityChatAdded {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#communitychatadded>。
    pub fn new(community: impl Into<Community>) -> Self {
        Self {
            community: Box::new(community.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 社区聊天已加入。
/// 官方文档：<https://core.telegram.org/bots/api#communitychatjoined>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CommunityChatJoined {
    /// 社区。
    pub community: Box<Community>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl CommunityChatJoined {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#communitychatjoined>。
    pub fn new(community: impl Into<Community>) -> Self {
        Self {
            community: Box::new(community.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 社区聊天已移除。
/// 官方文档：<https://core.telegram.org/bots/api#communitychatremoved>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct CommunityChatRemoved {
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl CommunityChatRemoved {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#communitychatremoved>。
    pub fn new() -> Self {
        Self {
            extra: BTreeMap::new(),
        }
    }
}

/// 论坛话题已创建。
/// 官方文档：<https://core.telegram.org/bots/api#forumtopiccreated>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ForumTopicCreated {
    /// 名称。
    pub name: String,
    /// 图标颜色。
    pub icon_color: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 图标自定义表情标识符。
    pub icon_custom_emoji_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否名称隐含。
    pub is_name_implicit: Option<bool>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ForumTopicCreated {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#forumtopiccreated>。
    pub fn new(name: impl Into<String>, icon_color: i64) -> Self {
        Self {
            name: name.into(),
            icon_color,
            icon_custom_emoji_id: None,
            is_name_implicit: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置图标自定义表情标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#forumtopiccreated>。
    pub fn icon_custom_emoji_id(mut self, value: impl Into<String>) -> Self {
        self.icon_custom_emoji_id = Some(value.into());
        self
    }

    /// 设置是否名称隐含。
    /// 官方文档：<https://core.telegram.org/bots/api#forumtopiccreated>。
    pub fn is_name_implicit(mut self, value: bool) -> Self {
        self.is_name_implicit = Some(value);
        self
    }
}

/// 论坛话题已关闭。
/// 官方文档：<https://core.telegram.org/bots/api#forumtopicclosed>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct ForumTopicClosed {
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ForumTopicClosed {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#forumtopicclosed>。
    pub fn new() -> Self {
        Self {
            extra: BTreeMap::new(),
        }
    }
}

/// 论坛话题已编辑。
/// 官方文档：<https://core.telegram.org/bots/api#forumtopicedited>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct ForumTopicEdited {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 名称。
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 图标自定义表情标识符。
    pub icon_custom_emoji_id: Option<String>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ForumTopicEdited {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#forumtopicedited>。
    pub fn new() -> Self {
        Self {
            name: None,
            icon_custom_emoji_id: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置名称。
    /// 官方文档：<https://core.telegram.org/bots/api#forumtopicedited>。
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// 设置图标自定义表情标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#forumtopicedited>。
    pub fn icon_custom_emoji_id(mut self, value: impl Into<String>) -> Self {
        self.icon_custom_emoji_id = Some(value.into());
        self
    }
}

/// 论坛话题已重开。
/// 官方文档：<https://core.telegram.org/bots/api#forumtopicreopened>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct ForumTopicReopened {
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ForumTopicReopened {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#forumtopicreopened>。
    pub fn new() -> Self {
        Self {
            extra: BTreeMap::new(),
        }
    }
}

/// 默认话题隐藏。
/// 官方文档：<https://core.telegram.org/bots/api#generalforumtopichidden>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct GeneralForumTopicHidden {
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl GeneralForumTopicHidden {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#generalforumtopichidden>。
    pub fn new() -> Self {
        Self {
            extra: BTreeMap::new(),
        }
    }
}

/// 默认话题已显示。
/// 官方文档：<https://core.telegram.org/bots/api#generalforumtopicunhidden>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct GeneralForumTopicUnhidden {
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl GeneralForumTopicUnhidden {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#generalforumtopicunhidden>。
    pub fn new() -> Self {
        Self {
            extra: BTreeMap::new(),
        }
    }
}

/// 社区。
/// 官方文档：<https://core.telegram.org/bots/api#community>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Community {
    /// 唯一标识符。
    pub id: i64,
    /// 名称。
    pub name: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl Community {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#community>。
    pub fn new(id: i64, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 聊天图片。
/// 官方文档：<https://core.telegram.org/bots/api#chatphoto>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatPhoto {
    /// 小型文件标识符。
    pub small_file_id: String,
    /// 小型文件唯一标识符。
    pub small_file_unique_id: String,
    /// 大型文件标识符。
    pub big_file_id: String,
    /// 大型文件唯一标识符。
    pub big_file_unique_id: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChatPhoto {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#chatphoto>。
    pub fn new(
        small_file_id: impl Into<String>,
        small_file_unique_id: impl Into<String>,
        big_file_id: impl Into<String>,
        big_file_unique_id: impl Into<String>,
    ) -> Self {
        Self {
            small_file_id: small_file_id.into(),
            small_file_unique_id: small_file_unique_id.into(),
            big_file_id: big_file_id.into(),
            big_file_unique_id: big_file_unique_id.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 聊天邀请链接。
/// 官方文档：<https://core.telegram.org/bots/api#chatinvitelink>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatInviteLink {
    /// 邀请链接。
    pub invite_link: String,
    /// 创建者。
    pub creator: Box<User>,
    /// 创建加入请求。
    pub creates_join_request: bool,
    /// 是否首要。
    pub is_primary: bool,
    /// 是否已撤销。
    pub is_revoked: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 名称。
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 过期日期。
    pub expire_date: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 成员上限。
    pub member_limit: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 待处理加入请求数量。
    pub pending_join_request_count: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 订阅周期（秒）。
    pub subscription_period: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 订阅价格。
    pub subscription_price: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChatInviteLink {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#chatinvitelink>。
    pub fn new(
        invite_link: impl Into<String>,
        creator: impl Into<User>,
        creates_join_request: bool,
        is_primary: bool,
        is_revoked: bool,
    ) -> Self {
        Self {
            invite_link: invite_link.into(),
            creator: Box::new(creator.into()),
            creates_join_request,
            is_primary,
            is_revoked,
            name: None,
            expire_date: None,
            member_limit: None,
            pending_join_request_count: None,
            subscription_period: None,
            subscription_price: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置名称。
    /// 官方文档：<https://core.telegram.org/bots/api#chatinvitelink>。
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// 设置过期日期。
    /// 官方文档：<https://core.telegram.org/bots/api#chatinvitelink>。
    pub fn expire_date(mut self, value: i64) -> Self {
        self.expire_date = Some(value);
        self
    }

    /// 设置成员上限。
    /// 官方文档：<https://core.telegram.org/bots/api#chatinvitelink>。
    pub fn member_limit(mut self, value: i64) -> Self {
        self.member_limit = Some(value);
        self
    }

    /// 设置待处理加入请求数量。
    /// 官方文档：<https://core.telegram.org/bots/api#chatinvitelink>。
    pub fn pending_join_request_count(mut self, value: i64) -> Self {
        self.pending_join_request_count = Some(value);
        self
    }

    /// 设置订阅周期（秒）。
    /// 官方文档：<https://core.telegram.org/bots/api#chatinvitelink>。
    pub fn subscription_period(mut self, value: i64) -> Self {
        self.subscription_period = Some(value);
        self
    }

    /// 设置订阅价格。
    /// 官方文档：<https://core.telegram.org/bots/api#chatinvitelink>。
    pub fn subscription_price(mut self, value: i64) -> Self {
        self.subscription_price = Some(value);
        self
    }
}

/// 聊天管理员权限。
/// 官方文档：<https://core.telegram.org/bots/api#chatadministratorrights>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct ChatAdministratorRights {
    /// 是否匿名。
    pub is_anonymous: bool,
    /// 可管理聊天。
    pub can_manage_chat: bool,
    /// 可删除消息。
    pub can_delete_messages: bool,
    /// 可管理视频聊天。
    pub can_manage_video_chats: bool,
    /// 可限制成员。
    pub can_restrict_members: bool,
    /// 可提升成员。
    pub can_promote_members: bool,
    /// 可修改信息。
    pub can_change_info: bool,
    /// 可邀请用户。
    pub can_invite_users: bool,
    /// 可发布故事。
    pub can_post_stories: bool,
    /// 可编辑故事。
    pub can_edit_stories: bool,
    /// 可删除故事。
    pub can_delete_stories: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可发布消息。
    pub can_post_messages: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可编辑消息。
    pub can_edit_messages: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可置顶消息。
    pub can_pin_messages: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可管理话题。
    pub can_manage_topics: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可管理私信消息。
    pub can_manage_direct_messages: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可管理标签。
    pub can_manage_tags: Option<bool>,
    /// 可发送欢迎消息。
    pub can_send_welcome_messages: bool,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChatAdministratorRights {
    #[allow(clippy::too_many_arguments)]
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#chatadministratorrights>。
    pub fn new(
        is_anonymous: bool,
        can_manage_chat: bool,
        can_delete_messages: bool,
        can_manage_video_chats: bool,
        can_restrict_members: bool,
        can_promote_members: bool,
        can_change_info: bool,
        can_invite_users: bool,
        can_post_stories: bool,
        can_edit_stories: bool,
        can_delete_stories: bool,
        can_send_welcome_messages: bool,
    ) -> Self {
        Self {
            is_anonymous,
            can_manage_chat,
            can_delete_messages,
            can_manage_video_chats,
            can_restrict_members,
            can_promote_members,
            can_change_info,
            can_invite_users,
            can_post_stories,
            can_edit_stories,
            can_delete_stories,
            can_post_messages: None,
            can_edit_messages: None,
            can_pin_messages: None,
            can_manage_topics: None,
            can_manage_direct_messages: None,
            can_manage_tags: None,
            can_send_welcome_messages,
            extra: BTreeMap::new(),
        }
    }

    /// 设置可发布消息。
    /// 官方文档：<https://core.telegram.org/bots/api#chatadministratorrights>。
    pub fn can_post_messages(mut self, value: bool) -> Self {
        self.can_post_messages = Some(value);
        self
    }

    /// 设置可编辑消息。
    /// 官方文档：<https://core.telegram.org/bots/api#chatadministratorrights>。
    pub fn can_edit_messages(mut self, value: bool) -> Self {
        self.can_edit_messages = Some(value);
        self
    }

    /// 设置可置顶消息。
    /// 官方文档：<https://core.telegram.org/bots/api#chatadministratorrights>。
    pub fn can_pin_messages(mut self, value: bool) -> Self {
        self.can_pin_messages = Some(value);
        self
    }

    /// 设置可管理话题。
    /// 官方文档：<https://core.telegram.org/bots/api#chatadministratorrights>。
    pub fn can_manage_topics(mut self, value: bool) -> Self {
        self.can_manage_topics = Some(value);
        self
    }

    /// 设置可管理私信消息。
    /// 官方文档：<https://core.telegram.org/bots/api#chatadministratorrights>。
    pub fn can_manage_direct_messages(mut self, value: bool) -> Self {
        self.can_manage_direct_messages = Some(value);
        self
    }

    /// 设置可管理标签。
    /// 官方文档：<https://core.telegram.org/bots/api#chatadministratorrights>。
    pub fn can_manage_tags(mut self, value: bool) -> Self {
        self.can_manage_tags = Some(value);
        self
    }
}

/// 聊天成员变更。
/// 官方文档：<https://core.telegram.org/bots/api#chatmemberupdated>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatMemberUpdated {
    /// 聊天。
    pub chat: Box<Chat>,
    /// 发起用户。
    pub from: Box<User>,
    /// Unix 时间戳（秒）。
    pub date: i64,
    /// 原有聊天成员。
    pub old_chat_member: Box<ChatMember>,
    /// 新聊天成员。
    pub new_chat_member: Box<ChatMember>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 邀请链接。
    pub invite_link: Option<Box<ChatInviteLink>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 通过加入请求。
    pub via_join_request: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 通过聊天文件夹邀请链接。
    pub via_chat_folder_invite_link: Option<bool>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChatMemberUpdated {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#chatmemberupdated>。
    pub fn new(
        chat: impl Into<Chat>,
        from: impl Into<User>,
        date: i64,
        old_chat_member: impl Into<ChatMember>,
        new_chat_member: impl Into<ChatMember>,
    ) -> Self {
        Self {
            chat: Box::new(chat.into()),
            from: Box::new(from.into()),
            date,
            old_chat_member: Box::new(old_chat_member.into()),
            new_chat_member: Box::new(new_chat_member.into()),
            invite_link: None,
            via_join_request: None,
            via_chat_folder_invite_link: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置邀请链接。
    /// 官方文档：<https://core.telegram.org/bots/api#chatmemberupdated>。
    pub fn invite_link(mut self, value: impl Into<ChatInviteLink>) -> Self {
        self.invite_link = Some(Box::new(value.into()));
        self
    }

    /// 设置通过加入请求。
    /// 官方文档：<https://core.telegram.org/bots/api#chatmemberupdated>。
    pub fn via_join_request(mut self, value: bool) -> Self {
        self.via_join_request = Some(value);
        self
    }

    /// 设置通过聊天文件夹邀请链接。
    /// 官方文档：<https://core.telegram.org/bots/api#chatmemberupdated>。
    pub fn via_chat_folder_invite_link(mut self, value: bool) -> Self {
        self.via_chat_folder_invite_link = Some(value);
        self
    }
}

/// 聊天成员。
/// 官方文档：<https://core.telegram.org/bots/api#chatmember>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ChatMember {
    /// 所有者。
    Owner(Box<ChatMemberOwner>),
    /// 管理员。
    Administrator(Box<ChatMemberAdministrator>),
    /// 成员。
    Member(Box<ChatMemberMember>),
    /// 受限制。
    Restricted(Box<ChatMemberRestricted>),
    /// 已离开。
    Left(Box<ChatMemberLeft>),
    /// 已封禁。
    Banned(Box<ChatMemberBanned>),
}

impl From<ChatMemberOwner> for ChatMember {
    fn from(value: ChatMemberOwner) -> Self {
        Self::Owner(Box::new(value))
    }
}

impl From<ChatMemberAdministrator> for ChatMember {
    fn from(value: ChatMemberAdministrator) -> Self {
        Self::Administrator(Box::new(value))
    }
}

impl From<ChatMemberMember> for ChatMember {
    fn from(value: ChatMemberMember) -> Self {
        Self::Member(Box::new(value))
    }
}

impl From<ChatMemberRestricted> for ChatMember {
    fn from(value: ChatMemberRestricted) -> Self {
        Self::Restricted(Box::new(value))
    }
}

impl From<ChatMemberLeft> for ChatMember {
    fn from(value: ChatMemberLeft) -> Self {
        Self::Left(Box::new(value))
    }
}

impl From<ChatMemberBanned> for ChatMember {
    fn from(value: ChatMemberBanned) -> Self {
        Self::Banned(Box::new(value))
    }
}

/// 聊天成员所有者。
/// 官方文档：<https://core.telegram.org/bots/api#chatmemberowner>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatMemberOwner {
    status: ChatMemberOwnerStatus,
    /// 用户。
    pub user: Box<User>,
    /// 是否匿名。
    pub is_anonymous: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 自定义标题。
    pub custom_title: Option<String>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChatMemberOwner {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#chatmemberowner>。
    pub fn new(user: impl Into<User>, is_anonymous: bool) -> Self {
        Self {
            status: Default::default(),
            user: Box::new(user.into()),
            is_anonymous,
            custom_title: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置自定义标题。
    /// 官方文档：<https://core.telegram.org/bots/api#chatmemberowner>。
    pub fn custom_title(mut self, value: impl Into<String>) -> Self {
        self.custom_title = Some(value.into());
        self
    }
}

/// 聊天成员管理员。
/// 官方文档：<https://core.telegram.org/bots/api#chatmemberadministrator>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatMemberAdministrator {
    status: ChatMemberAdministratorStatus,
    /// 用户。
    pub user: Box<User>,
    /// 可被已编辑。
    pub can_be_edited: bool,
    /// 是否匿名。
    pub is_anonymous: bool,
    /// 可管理聊天。
    pub can_manage_chat: bool,
    /// 可删除消息。
    pub can_delete_messages: bool,
    /// 可管理视频聊天。
    pub can_manage_video_chats: bool,
    /// 可限制成员。
    pub can_restrict_members: bool,
    /// 可提升成员。
    pub can_promote_members: bool,
    /// 可修改信息。
    pub can_change_info: bool,
    /// 可邀请用户。
    pub can_invite_users: bool,
    /// 可发布故事。
    pub can_post_stories: bool,
    /// 可编辑故事。
    pub can_edit_stories: bool,
    /// 可删除故事。
    pub can_delete_stories: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可发布消息。
    pub can_post_messages: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可编辑消息。
    pub can_edit_messages: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可置顶消息。
    pub can_pin_messages: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可管理话题。
    pub can_manage_topics: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可管理私信消息。
    pub can_manage_direct_messages: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可管理标签。
    pub can_manage_tags: Option<bool>,
    /// 可发送欢迎消息。
    pub can_send_welcome_messages: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 自定义标题。
    pub custom_title: Option<String>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChatMemberAdministrator {
    #[allow(clippy::too_many_arguments)]
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#chatmemberadministrator>。
    pub fn new(
        user: impl Into<User>,
        can_be_edited: bool,
        is_anonymous: bool,
        can_manage_chat: bool,
        can_delete_messages: bool,
        can_manage_video_chats: bool,
        can_restrict_members: bool,
        can_promote_members: bool,
        can_change_info: bool,
        can_invite_users: bool,
        can_post_stories: bool,
        can_edit_stories: bool,
        can_delete_stories: bool,
        can_send_welcome_messages: bool,
    ) -> Self {
        Self {
            status: Default::default(),
            user: Box::new(user.into()),
            can_be_edited,
            is_anonymous,
            can_manage_chat,
            can_delete_messages,
            can_manage_video_chats,
            can_restrict_members,
            can_promote_members,
            can_change_info,
            can_invite_users,
            can_post_stories,
            can_edit_stories,
            can_delete_stories,
            can_post_messages: None,
            can_edit_messages: None,
            can_pin_messages: None,
            can_manage_topics: None,
            can_manage_direct_messages: None,
            can_manage_tags: None,
            can_send_welcome_messages,
            custom_title: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置可发布消息。
    /// 官方文档：<https://core.telegram.org/bots/api#chatmemberadministrator>。
    pub fn can_post_messages(mut self, value: bool) -> Self {
        self.can_post_messages = Some(value);
        self
    }

    /// 设置可编辑消息。
    /// 官方文档：<https://core.telegram.org/bots/api#chatmemberadministrator>。
    pub fn can_edit_messages(mut self, value: bool) -> Self {
        self.can_edit_messages = Some(value);
        self
    }

    /// 设置可置顶消息。
    /// 官方文档：<https://core.telegram.org/bots/api#chatmemberadministrator>。
    pub fn can_pin_messages(mut self, value: bool) -> Self {
        self.can_pin_messages = Some(value);
        self
    }

    /// 设置可管理话题。
    /// 官方文档：<https://core.telegram.org/bots/api#chatmemberadministrator>。
    pub fn can_manage_topics(mut self, value: bool) -> Self {
        self.can_manage_topics = Some(value);
        self
    }

    /// 设置可管理私信消息。
    /// 官方文档：<https://core.telegram.org/bots/api#chatmemberadministrator>。
    pub fn can_manage_direct_messages(mut self, value: bool) -> Self {
        self.can_manage_direct_messages = Some(value);
        self
    }

    /// 设置可管理标签。
    /// 官方文档：<https://core.telegram.org/bots/api#chatmemberadministrator>。
    pub fn can_manage_tags(mut self, value: bool) -> Self {
        self.can_manage_tags = Some(value);
        self
    }

    /// 设置自定义标题。
    /// 官方文档：<https://core.telegram.org/bots/api#chatmemberadministrator>。
    pub fn custom_title(mut self, value: impl Into<String>) -> Self {
        self.custom_title = Some(value.into());
        self
    }
}

/// 聊天成员成员。
/// 官方文档：<https://core.telegram.org/bots/api#chatmembermember>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatMemberMember {
    status: ChatMemberMemberStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 标签。
    pub tag: Option<String>,
    /// 用户。
    pub user: Box<User>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 截止日期。
    pub until_date: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChatMemberMember {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#chatmembermember>。
    pub fn new(user: impl Into<User>) -> Self {
        Self {
            status: Default::default(),
            tag: None,
            user: Box::new(user.into()),
            until_date: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置标签。
    /// 官方文档：<https://core.telegram.org/bots/api#chatmembermember>。
    pub fn tag(mut self, value: impl Into<String>) -> Self {
        self.tag = Some(value.into());
        self
    }

    /// 设置截止日期。
    /// 官方文档：<https://core.telegram.org/bots/api#chatmembermember>。
    pub fn until_date(mut self, value: i64) -> Self {
        self.until_date = Some(value);
        self
    }
}

/// 聊天成员受限制。
/// 官方文档：<https://core.telegram.org/bots/api#chatmemberrestricted>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatMemberRestricted {
    status: ChatMemberRestrictedStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 标签。
    pub tag: Option<String>,
    /// 用户。
    pub user: Box<User>,
    /// 是否成员。
    pub is_member: bool,
    /// 可发送消息。
    pub can_send_messages: bool,
    /// 可发送音频。
    pub can_send_audios: bool,
    /// 可发送文档。
    pub can_send_documents: bool,
    /// 可发送图片。
    pub can_send_photos: bool,
    /// 可发送视频。
    pub can_send_videos: bool,
    /// 可发送视频圆形视频。
    pub can_send_video_notes: bool,
    /// 可发送语音圆形视频。
    pub can_send_voice_notes: bool,
    /// 可发送投票。
    pub can_send_polls: bool,
    /// 可发送其他消息。
    pub can_send_other_messages: bool,
    /// 可添加Web页面预览。
    pub can_add_web_page_previews: bool,
    /// 可回应目标消息。
    pub can_react_to_messages: bool,
    /// 可编辑标签。
    pub can_edit_tag: bool,
    /// 可修改信息。
    pub can_change_info: bool,
    /// 可邀请用户。
    pub can_invite_users: bool,
    /// 可置顶消息。
    pub can_pin_messages: bool,
    /// 可管理话题。
    pub can_manage_topics: bool,
    /// 截止日期。
    pub until_date: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChatMemberRestricted {
    #[allow(clippy::too_many_arguments)]
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#chatmemberrestricted>。
    pub fn new(
        user: impl Into<User>,
        is_member: bool,
        can_send_messages: bool,
        can_send_audios: bool,
        can_send_documents: bool,
        can_send_photos: bool,
        can_send_videos: bool,
        can_send_video_notes: bool,
        can_send_voice_notes: bool,
        can_send_polls: bool,
        can_send_other_messages: bool,
        can_add_web_page_previews: bool,
        can_react_to_messages: bool,
        can_edit_tag: bool,
        can_change_info: bool,
        can_invite_users: bool,
        can_pin_messages: bool,
        can_manage_topics: bool,
        until_date: i64,
    ) -> Self {
        Self {
            status: Default::default(),
            tag: None,
            user: Box::new(user.into()),
            is_member,
            can_send_messages,
            can_send_audios,
            can_send_documents,
            can_send_photos,
            can_send_videos,
            can_send_video_notes,
            can_send_voice_notes,
            can_send_polls,
            can_send_other_messages,
            can_add_web_page_previews,
            can_react_to_messages,
            can_edit_tag,
            can_change_info,
            can_invite_users,
            can_pin_messages,
            can_manage_topics,
            until_date,
            extra: BTreeMap::new(),
        }
    }

    /// 设置标签。
    /// 官方文档：<https://core.telegram.org/bots/api#chatmemberrestricted>。
    pub fn tag(mut self, value: impl Into<String>) -> Self {
        self.tag = Some(value.into());
        self
    }
}

/// 聊天成员已离开。
/// 官方文档：<https://core.telegram.org/bots/api#chatmemberleft>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatMemberLeft {
    status: ChatMemberLeftStatus,
    /// 用户。
    pub user: Box<User>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChatMemberLeft {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#chatmemberleft>。
    pub fn new(user: impl Into<User>) -> Self {
        Self {
            status: Default::default(),
            user: Box::new(user.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 聊天成员已封禁。
/// 官方文档：<https://core.telegram.org/bots/api#chatmemberbanned>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatMemberBanned {
    status: ChatMemberBannedStatus,
    /// 用户。
    pub user: Box<User>,
    /// 截止日期。
    pub until_date: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChatMemberBanned {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#chatmemberbanned>。
    pub fn new(user: impl Into<User>, until_date: i64) -> Self {
        Self {
            status: Default::default(),
            user: Box::new(user.into()),
            until_date,
            extra: BTreeMap::new(),
        }
    }
}

/// 聊天加入请求。
/// 官方文档：<https://core.telegram.org/bots/api#chatjoinrequest>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatJoinRequest {
    /// 聊天。
    pub chat: Box<Chat>,
    /// 发起用户。
    pub from: Box<User>,
    /// 用户聊天标识符。
    pub user_chat_id: i64,
    /// Unix 时间戳（秒）。
    pub date: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 简介。
    pub bio: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 邀请链接。
    pub invite_link: Option<Box<ChatInviteLink>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 查询标识符。
    pub query_id: Option<String>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChatJoinRequest {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#chatjoinrequest>。
    pub fn new(chat: impl Into<Chat>, from: impl Into<User>, user_chat_id: i64, date: i64) -> Self {
        Self {
            chat: Box::new(chat.into()),
            from: Box::new(from.into()),
            user_chat_id,
            date,
            bio: None,
            invite_link: None,
            query_id: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置简介。
    /// 官方文档：<https://core.telegram.org/bots/api#chatjoinrequest>。
    pub fn bio(mut self, value: impl Into<String>) -> Self {
        self.bio = Some(value.into());
        self
    }

    /// 设置邀请链接。
    /// 官方文档：<https://core.telegram.org/bots/api#chatjoinrequest>。
    pub fn invite_link(mut self, value: impl Into<ChatInviteLink>) -> Self {
        self.invite_link = Some(Box::new(value.into()));
        self
    }

    /// 设置查询标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#chatjoinrequest>。
    pub fn query_id(mut self, value: impl Into<String>) -> Self {
        self.query_id = Some(value.into());
        self
    }
}

/// 聊天权限。
/// 官方文档：<https://core.telegram.org/bots/api#chatpermissions>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct ChatPermissions {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可发送消息。
    pub can_send_messages: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可发送音频。
    pub can_send_audios: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可发送文档。
    pub can_send_documents: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可发送图片。
    pub can_send_photos: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可发送视频。
    pub can_send_videos: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可发送视频圆形视频。
    pub can_send_video_notes: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可发送语音圆形视频。
    pub can_send_voice_notes: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可发送投票。
    pub can_send_polls: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可发送其他消息。
    pub can_send_other_messages: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可添加Web页面预览。
    pub can_add_web_page_previews: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可回应目标消息。
    pub can_react_to_messages: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可编辑标签。
    pub can_edit_tag: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可修改信息。
    pub can_change_info: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可邀请用户。
    pub can_invite_users: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可置顶消息。
    pub can_pin_messages: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可管理话题。
    pub can_manage_topics: Option<bool>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChatPermissions {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#chatpermissions>。
    pub fn new() -> Self {
        Self {
            can_send_messages: None,
            can_send_audios: None,
            can_send_documents: None,
            can_send_photos: None,
            can_send_videos: None,
            can_send_video_notes: None,
            can_send_voice_notes: None,
            can_send_polls: None,
            can_send_other_messages: None,
            can_add_web_page_previews: None,
            can_react_to_messages: None,
            can_edit_tag: None,
            can_change_info: None,
            can_invite_users: None,
            can_pin_messages: None,
            can_manage_topics: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置可发送消息。
    /// 官方文档：<https://core.telegram.org/bots/api#chatpermissions>。
    pub fn can_send_messages(mut self, value: bool) -> Self {
        self.can_send_messages = Some(value);
        self
    }

    /// 设置可发送音频。
    /// 官方文档：<https://core.telegram.org/bots/api#chatpermissions>。
    pub fn can_send_audios(mut self, value: bool) -> Self {
        self.can_send_audios = Some(value);
        self
    }

    /// 设置可发送文档。
    /// 官方文档：<https://core.telegram.org/bots/api#chatpermissions>。
    pub fn can_send_documents(mut self, value: bool) -> Self {
        self.can_send_documents = Some(value);
        self
    }

    /// 设置可发送图片。
    /// 官方文档：<https://core.telegram.org/bots/api#chatpermissions>。
    pub fn can_send_photos(mut self, value: bool) -> Self {
        self.can_send_photos = Some(value);
        self
    }

    /// 设置可发送视频。
    /// 官方文档：<https://core.telegram.org/bots/api#chatpermissions>。
    pub fn can_send_videos(mut self, value: bool) -> Self {
        self.can_send_videos = Some(value);
        self
    }

    /// 设置可发送视频圆形视频。
    /// 官方文档：<https://core.telegram.org/bots/api#chatpermissions>。
    pub fn can_send_video_notes(mut self, value: bool) -> Self {
        self.can_send_video_notes = Some(value);
        self
    }

    /// 设置可发送语音圆形视频。
    /// 官方文档：<https://core.telegram.org/bots/api#chatpermissions>。
    pub fn can_send_voice_notes(mut self, value: bool) -> Self {
        self.can_send_voice_notes = Some(value);
        self
    }

    /// 设置可发送投票。
    /// 官方文档：<https://core.telegram.org/bots/api#chatpermissions>。
    pub fn can_send_polls(mut self, value: bool) -> Self {
        self.can_send_polls = Some(value);
        self
    }

    /// 设置可发送其他消息。
    /// 官方文档：<https://core.telegram.org/bots/api#chatpermissions>。
    pub fn can_send_other_messages(mut self, value: bool) -> Self {
        self.can_send_other_messages = Some(value);
        self
    }

    /// 设置可添加Web页面预览。
    /// 官方文档：<https://core.telegram.org/bots/api#chatpermissions>。
    pub fn can_add_web_page_previews(mut self, value: bool) -> Self {
        self.can_add_web_page_previews = Some(value);
        self
    }

    /// 设置可回应目标消息。
    /// 官方文档：<https://core.telegram.org/bots/api#chatpermissions>。
    pub fn can_react_to_messages(mut self, value: bool) -> Self {
        self.can_react_to_messages = Some(value);
        self
    }

    /// 设置可编辑标签。
    /// 官方文档：<https://core.telegram.org/bots/api#chatpermissions>。
    pub fn can_edit_tag(mut self, value: bool) -> Self {
        self.can_edit_tag = Some(value);
        self
    }

    /// 设置可修改信息。
    /// 官方文档：<https://core.telegram.org/bots/api#chatpermissions>。
    pub fn can_change_info(mut self, value: bool) -> Self {
        self.can_change_info = Some(value);
        self
    }

    /// 设置可邀请用户。
    /// 官方文档：<https://core.telegram.org/bots/api#chatpermissions>。
    pub fn can_invite_users(mut self, value: bool) -> Self {
        self.can_invite_users = Some(value);
        self
    }

    /// 设置可置顶消息。
    /// 官方文档：<https://core.telegram.org/bots/api#chatpermissions>。
    pub fn can_pin_messages(mut self, value: bool) -> Self {
        self.can_pin_messages = Some(value);
        self
    }

    /// 设置可管理话题。
    /// 官方文档：<https://core.telegram.org/bots/api#chatpermissions>。
    pub fn can_manage_topics(mut self, value: bool) -> Self {
        self.can_manage_topics = Some(value);
        self
    }
}

/// 生日。
/// 官方文档：<https://core.telegram.org/bots/api#birthdate>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Birthdate {
    /// 日。
    pub day: i64,
    /// 月。
    pub month: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 年。
    pub year: Option<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl Birthdate {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#birthdate>。
    pub fn new(day: i64, month: i64) -> Self {
        Self {
            day,
            month,
            year: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置年。
    /// 官方文档：<https://core.telegram.org/bots/api#birthdate>。
    pub fn year(mut self, value: i64) -> Self {
        self.year = Some(value);
        self
    }
}

/// 聊天位置。
/// 官方文档：<https://core.telegram.org/bots/api#chatlocation>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatLocation {
    /// 位置。
    pub location: Box<Location>,
    /// 地址。
    pub address: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChatLocation {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#chatlocation>。
    pub fn new(location: impl Into<Location>, address: impl Into<String>) -> Self {
        Self {
            location: Box::new(location.into()),
            address: address.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 论坛话题。
/// 官方文档：<https://core.telegram.org/bots/api#forumtopic>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ForumTopic {
    /// 消息所属的话题标识符。
    pub message_thread_id: i64,
    /// 名称。
    pub name: String,
    /// 图标颜色。
    pub icon_color: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 图标自定义表情标识符。
    pub icon_custom_emoji_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 是否名称隐含。
    pub is_name_implicit: Option<bool>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ForumTopic {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#forumtopic>。
    pub fn new(message_thread_id: i64, name: impl Into<String>, icon_color: i64) -> Self {
        Self {
            message_thread_id,
            name: name.into(),
            icon_color,
            icon_custom_emoji_id: None,
            is_name_implicit: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置图标自定义表情标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#forumtopic>。
    pub fn icon_custom_emoji_id(mut self, value: impl Into<String>) -> Self {
        self.icon_custom_emoji_id = Some(value.into());
        self
    }

    /// 设置是否名称隐含。
    /// 官方文档：<https://core.telegram.org/bots/api#forumtopic>。
    pub fn is_name_implicit(mut self, value: bool) -> Self {
        self.is_name_implicit = Some(value);
        self
    }
}

/// 聊天助推来源。
/// 官方文档：<https://core.telegram.org/bots/api#chatboostsource>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ChatBoostSource {
    /// Premium。
    Premium(Box<ChatBoostSourcePremium>),
    /// 礼物代码。
    GiftCode(Box<ChatBoostSourceGiftCode>),
    /// 赠送活动。
    Giveaway(Box<ChatBoostSourceGiveaway>),
}

impl From<ChatBoostSourcePremium> for ChatBoostSource {
    fn from(value: ChatBoostSourcePremium) -> Self {
        Self::Premium(Box::new(value))
    }
}

impl From<ChatBoostSourceGiftCode> for ChatBoostSource {
    fn from(value: ChatBoostSourceGiftCode) -> Self {
        Self::GiftCode(Box::new(value))
    }
}

impl From<ChatBoostSourceGiveaway> for ChatBoostSource {
    fn from(value: ChatBoostSourceGiveaway) -> Self {
        Self::Giveaway(Box::new(value))
    }
}

/// 聊天助推来源Premium。
/// 官方文档：<https://core.telegram.org/bots/api#chatboostsourcepremium>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatBoostSourcePremium {
    source: ChatBoostSourcePremiumSource,
    /// 用户。
    pub user: Box<User>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChatBoostSourcePremium {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#chatboostsourcepremium>。
    pub fn new(user: impl Into<User>) -> Self {
        Self {
            source: Default::default(),
            user: Box::new(user.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 聊天助推。
/// 官方文档：<https://core.telegram.org/bots/api#chatboost>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatBoost {
    /// 助推标识符。
    pub boost_id: String,
    /// 添加日期。
    pub add_date: i64,
    /// 过期日期。
    pub expiration_date: i64,
    /// 来源。
    pub source: Box<ChatBoostSource>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChatBoost {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#chatboost>。
    pub fn new(
        boost_id: impl Into<String>,
        add_date: i64,
        expiration_date: i64,
        source: impl Into<ChatBoostSource>,
    ) -> Self {
        Self {
            boost_id: boost_id.into(),
            add_date,
            expiration_date,
            source: Box::new(source.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 聊天助推变更。
/// 官方文档：<https://core.telegram.org/bots/api#chatboostupdated>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatBoostUpdated {
    /// 聊天。
    pub chat: Box<Chat>,
    /// 助推。
    pub boost: Box<ChatBoost>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChatBoostUpdated {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#chatboostupdated>。
    pub fn new(chat: impl Into<Chat>, boost: impl Into<ChatBoost>) -> Self {
        Self {
            chat: Box::new(chat.into()),
            boost: Box::new(boost.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 聊天助推已移除。
/// 官方文档：<https://core.telegram.org/bots/api#chatboostremoved>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatBoostRemoved {
    /// 聊天。
    pub chat: Box<Chat>,
    /// 助推标识符。
    pub boost_id: String,
    /// 移除日期。
    pub remove_date: i64,
    /// 来源。
    pub source: Box<ChatBoostSource>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChatBoostRemoved {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#chatboostremoved>。
    pub fn new(
        chat: impl Into<Chat>,
        boost_id: impl Into<String>,
        remove_date: i64,
        source: impl Into<ChatBoostSource>,
    ) -> Self {
        Self {
            chat: Box::new(chat.into()),
            boost_id: boost_id.into(),
            remove_date,
            source: Box::new(source.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 聊天所有者已离开。
/// 官方文档：<https://core.telegram.org/bots/api#chatownerleft>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct ChatOwnerLeft {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 新所有者。
    pub new_owner: Option<Box<User>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChatOwnerLeft {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#chatownerleft>。
    pub fn new() -> Self {
        Self {
            new_owner: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置新所有者。
    /// 官方文档：<https://core.telegram.org/bots/api#chatownerleft>。
    pub fn new_owner(mut self, value: impl Into<User>) -> Self {
        self.new_owner = Some(Box::new(value.into()));
        self
    }
}

/// 聊天所有者变更。
/// 官方文档：<https://core.telegram.org/bots/api#chatownerchanged>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChatOwnerChanged {
    /// 新所有者。
    pub new_owner: Box<User>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ChatOwnerChanged {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#chatownerchanged>。
    pub fn new(new_owner: impl Into<User>) -> Self {
        Self {
            new_owner: Box::new(new_owner.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 用户聊天助推。
/// 官方文档：<https://core.telegram.org/bots/api#userchatboosts>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UserChatBoosts {
    /// 助推。
    pub boosts: Vec<ChatBoost>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl UserChatBoosts {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#userchatboosts>。
    pub fn new(boosts: impl Into<Vec<ChatBoost>>) -> Self {
        Self {
            boosts: boosts.into(),
            extra: BTreeMap::new(),
        }
    }
}

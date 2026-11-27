use crate::{Chat, Location, Sticker, User};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// 受管理机器人已创建。
/// 官方文档：<https://core.telegram.org/bots/api#managedbotcreated>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ManagedBotCreated {
    /// 机器人。
    pub bot: Box<User>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ManagedBotCreated {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#managedbotcreated>。
    pub fn new(bot: impl Into<User>) -> Self {
        Self {
            bot: Box::new(bot.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 受管理机器人变更。
/// 官方文档：<https://core.telegram.org/bots/api#managedbotupdated>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ManagedBotUpdated {
    /// 用户。
    pub user: Box<User>,
    /// 机器人。
    pub bot: Box<User>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl ManagedBotUpdated {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#managedbotupdated>。
    pub fn new(user: impl Into<User>, bot: impl Into<User>) -> Self {
        Self {
            user: Box::new(user.into()),
            bot: Box::new(bot.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 机器人订阅变更。
/// 官方文档：<https://core.telegram.org/bots/api#botsubscriptionupdated>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BotSubscriptionUpdated {
    /// 用户。
    pub user: Box<User>,
    /// 发票载荷。
    pub invoice_payload: String,
    /// 状态。
    pub state: String,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl BotSubscriptionUpdated {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#botsubscriptionupdated>。
    pub fn new(
        user: impl Into<User>,
        invoice_payload: impl Into<String>,
        state: impl Into<String>,
    ) -> Self {
        Self {
            user: Box::new(user.into()),
            invoice_payload: invoice_payload.into(),
            state: state.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 商业介绍。
/// 官方文档：<https://core.telegram.org/bots/api#businessintro>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct BusinessIntro {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 标题。
    pub title: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 消息。
    pub message: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 贴纸。
    pub sticker: Option<Box<Sticker>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl BusinessIntro {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#businessintro>。
    pub fn new() -> Self {
        Self {
            title: None,
            message: None,
            sticker: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置标题。
    /// 官方文档：<https://core.telegram.org/bots/api#businessintro>。
    pub fn title(mut self, value: impl Into<String>) -> Self {
        self.title = Some(value.into());
        self
    }

    /// 设置消息。
    /// 官方文档：<https://core.telegram.org/bots/api#businessintro>。
    pub fn message(mut self, value: impl Into<String>) -> Self {
        self.message = Some(value.into());
        self
    }

    /// 设置贴纸。
    /// 官方文档：<https://core.telegram.org/bots/api#businessintro>。
    pub fn sticker(mut self, value: impl Into<Sticker>) -> Self {
        self.sticker = Some(Box::new(value.into()));
        self
    }
}

/// 商业位置。
/// 官方文档：<https://core.telegram.org/bots/api#businesslocation>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BusinessLocation {
    /// 地址。
    pub address: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 位置。
    pub location: Option<Box<Location>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl BusinessLocation {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#businesslocation>。
    pub fn new(address: impl Into<String>) -> Self {
        Self {
            address: address.into(),
            location: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置位置。
    /// 官方文档：<https://core.telegram.org/bots/api#businesslocation>。
    pub fn location(mut self, value: impl Into<Location>) -> Self {
        self.location = Some(Box::new(value.into()));
        self
    }
}

/// 商业营业时段区间。
/// 官方文档：<https://core.telegram.org/bots/api#businessopeninghoursinterval>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BusinessOpeningHoursInterval {
    /// 营业分钟。
    pub opening_minute: i64,
    /// 结束分钟。
    pub closing_minute: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl BusinessOpeningHoursInterval {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#businessopeninghoursinterval>。
    pub fn new(opening_minute: i64, closing_minute: i64) -> Self {
        Self {
            opening_minute,
            closing_minute,
            extra: BTreeMap::new(),
        }
    }
}

/// 商业营业时段。
/// 官方文档：<https://core.telegram.org/bots/api#businessopeninghours>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BusinessOpeningHours {
    /// 时间时区名称。
    pub time_zone_name: String,
    /// 营业时段。
    pub opening_hours: Vec<BusinessOpeningHoursInterval>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl BusinessOpeningHours {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#businessopeninghours>。
    pub fn new(
        time_zone_name: impl Into<String>,
        opening_hours: impl Into<Vec<BusinessOpeningHoursInterval>>,
    ) -> Self {
        Self {
            time_zone_name: time_zone_name.into(),
            opening_hours: opening_hours.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 机器人访问设置。
/// 官方文档：<https://core.telegram.org/bots/api#botaccesssettings>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BotAccessSettings {
    /// 是否访问受限制。
    pub is_access_restricted: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 已添加用户。
    pub added_users: Option<Vec<User>>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl BotAccessSettings {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#botaccesssettings>。
    pub fn new(is_access_restricted: bool) -> Self {
        Self {
            is_access_restricted,
            added_users: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置已添加用户。
    /// 官方文档：<https://core.telegram.org/bots/api#botaccesssettings>。
    pub fn added_users(mut self, value: impl Into<Vec<User>>) -> Self {
        self.added_users = Some(value.into());
        self
    }
}

/// 商业机器人权限。
/// 官方文档：<https://core.telegram.org/bots/api#businessbotrights>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct BusinessBotRights {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可回复。
    pub can_reply: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可读取消息。
    pub can_read_messages: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可删除已发送消息。
    pub can_delete_sent_messages: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可删除全部消息。
    pub can_delete_all_messages: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可编辑名称。
    pub can_edit_name: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可编辑简介。
    pub can_edit_bio: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可编辑资料图片。
    pub can_edit_profile_photo: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可编辑用户名。
    pub can_edit_username: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可修改礼物设置。
    pub can_change_gift_settings: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可查看礼物与Stars。
    pub can_view_gifts_and_stars: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可转换礼物目标Stars。
    pub can_convert_gifts_to_stars: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可转移与升级礼物。
    pub can_transfer_and_upgrade_gifts: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可转移Stars。
    pub can_transfer_stars: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 可管理故事。
    pub can_manage_stories: Option<bool>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl BusinessBotRights {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#businessbotrights>。
    pub fn new() -> Self {
        Self {
            can_reply: None,
            can_read_messages: None,
            can_delete_sent_messages: None,
            can_delete_all_messages: None,
            can_edit_name: None,
            can_edit_bio: None,
            can_edit_profile_photo: None,
            can_edit_username: None,
            can_change_gift_settings: None,
            can_view_gifts_and_stars: None,
            can_convert_gifts_to_stars: None,
            can_transfer_and_upgrade_gifts: None,
            can_transfer_stars: None,
            can_manage_stories: None,
            extra: BTreeMap::new(),
        }
    }

    /// 设置可回复。
    /// 官方文档：<https://core.telegram.org/bots/api#businessbotrights>。
    pub fn can_reply(mut self, value: bool) -> Self {
        self.can_reply = Some(value);
        self
    }

    /// 设置可读取消息。
    /// 官方文档：<https://core.telegram.org/bots/api#businessbotrights>。
    pub fn can_read_messages(mut self, value: bool) -> Self {
        self.can_read_messages = Some(value);
        self
    }

    /// 设置可删除已发送消息。
    /// 官方文档：<https://core.telegram.org/bots/api#businessbotrights>。
    pub fn can_delete_sent_messages(mut self, value: bool) -> Self {
        self.can_delete_sent_messages = Some(value);
        self
    }

    /// 设置可删除全部消息。
    /// 官方文档：<https://core.telegram.org/bots/api#businessbotrights>。
    pub fn can_delete_all_messages(mut self, value: bool) -> Self {
        self.can_delete_all_messages = Some(value);
        self
    }

    /// 设置可编辑名称。
    /// 官方文档：<https://core.telegram.org/bots/api#businessbotrights>。
    pub fn can_edit_name(mut self, value: bool) -> Self {
        self.can_edit_name = Some(value);
        self
    }

    /// 设置可编辑简介。
    /// 官方文档：<https://core.telegram.org/bots/api#businessbotrights>。
    pub fn can_edit_bio(mut self, value: bool) -> Self {
        self.can_edit_bio = Some(value);
        self
    }

    /// 设置可编辑资料图片。
    /// 官方文档：<https://core.telegram.org/bots/api#businessbotrights>。
    pub fn can_edit_profile_photo(mut self, value: bool) -> Self {
        self.can_edit_profile_photo = Some(value);
        self
    }

    /// 设置可编辑用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#businessbotrights>。
    pub fn can_edit_username(mut self, value: bool) -> Self {
        self.can_edit_username = Some(value);
        self
    }

    /// 设置可修改礼物设置。
    /// 官方文档：<https://core.telegram.org/bots/api#businessbotrights>。
    pub fn can_change_gift_settings(mut self, value: bool) -> Self {
        self.can_change_gift_settings = Some(value);
        self
    }

    /// 设置可查看礼物与Stars。
    /// 官方文档：<https://core.telegram.org/bots/api#businessbotrights>。
    pub fn can_view_gifts_and_stars(mut self, value: bool) -> Self {
        self.can_view_gifts_and_stars = Some(value);
        self
    }

    /// 设置可转换礼物目标Stars。
    /// 官方文档：<https://core.telegram.org/bots/api#businessbotrights>。
    pub fn can_convert_gifts_to_stars(mut self, value: bool) -> Self {
        self.can_convert_gifts_to_stars = Some(value);
        self
    }

    /// 设置可转移与升级礼物。
    /// 官方文档：<https://core.telegram.org/bots/api#businessbotrights>。
    pub fn can_transfer_and_upgrade_gifts(mut self, value: bool) -> Self {
        self.can_transfer_and_upgrade_gifts = Some(value);
        self
    }

    /// 设置可转移Stars。
    /// 官方文档：<https://core.telegram.org/bots/api#businessbotrights>。
    pub fn can_transfer_stars(mut self, value: bool) -> Self {
        self.can_transfer_stars = Some(value);
        self
    }

    /// 设置可管理故事。
    /// 官方文档：<https://core.telegram.org/bots/api#businessbotrights>。
    pub fn can_manage_stories(mut self, value: bool) -> Self {
        self.can_manage_stories = Some(value);
        self
    }
}

/// 商业连接。
/// 官方文档：<https://core.telegram.org/bots/api#businessconnection>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BusinessConnection {
    /// 唯一标识符。
    pub id: String,
    /// 用户。
    pub user: Box<User>,
    /// 用户聊天标识符。
    pub user_chat_id: i64,
    /// Unix 时间戳（秒）。
    pub date: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    /// 权限。
    pub rights: Option<Box<BusinessBotRights>>,
    /// 是否已启用。
    pub is_enabled: bool,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl BusinessConnection {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#businessconnection>。
    pub fn new(
        id: impl Into<String>,
        user: impl Into<User>,
        user_chat_id: i64,
        date: i64,
        is_enabled: bool,
    ) -> Self {
        Self {
            id: id.into(),
            user: Box::new(user.into()),
            user_chat_id,
            date,
            rights: None,
            is_enabled,
            extra: BTreeMap::new(),
        }
    }

    /// 设置权限。
    /// 官方文档：<https://core.telegram.org/bots/api#businessconnection>。
    pub fn rights(mut self, value: impl Into<BusinessBotRights>) -> Self {
        self.rights = Some(Box::new(value.into()));
        self
    }
}

/// 商业消息已删除。
/// 官方文档：<https://core.telegram.org/bots/api#businessmessagesdeleted>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BusinessMessagesDeleted {
    /// 商业账户连接标识符。
    pub business_connection_id: String,
    /// 聊天。
    pub chat: Box<Chat>,
    /// 消息标识符列表。
    pub message_ids: Vec<i64>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl BusinessMessagesDeleted {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#businessmessagesdeleted>。
    pub fn new(
        business_connection_id: impl Into<String>,
        chat: impl Into<Chat>,
        message_ids: impl Into<Vec<i64>>,
    ) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            chat: Box::new(chat.into()),
            message_ids: message_ids.into(),
            extra: BTreeMap::new(),
        }
    }
}

use super::tags::{
    BotCommandScopeAllChatAdministratorsType, BotCommandScopeAllGroupChatsType,
    BotCommandScopeAllPrivateChatsType, BotCommandScopeChatAdministratorsType,
    BotCommandScopeChatMemberType, BotCommandScopeChatType, BotCommandScopeDefaultType,
    MenuButtonCommandsType, MenuButtonDefaultType, MenuButtonWebAppType,
};
use crate::{ChatId, WebAppInfo};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

/// 禁用按钮。
/// 官方文档：<https://core.telegram.org/bots/api#disabledbutton>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct DisabledButton {
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl DisabledButton {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#disabledbutton>。
    pub fn new() -> Self {
        Self {
            extra: BTreeMap::new(),
        }
    }
}

/// 机器人命令作用域。
/// 官方文档：<https://core.telegram.org/bots/api#botcommandscope>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum BotCommandScope {
    /// 默认。
    Default(Box<BotCommandScopeDefault>),
    /// 全部私有聊天。
    AllPrivateChats(Box<BotCommandScopeAllPrivateChats>),
    /// 全部群组聊天。
    AllGroupChats(Box<BotCommandScopeAllGroupChats>),
    /// 全部聊天管理员。
    AllChatAdministrators(Box<BotCommandScopeAllChatAdministrators>),
    /// 聊天。
    Chat(Box<BotCommandScopeChat>),
    /// 聊天管理员。
    ChatAdministrators(Box<BotCommandScopeChatAdministrators>),
    /// 聊天成员。
    ChatMember(Box<BotCommandScopeChatMember>),
}

impl From<BotCommandScopeDefault> for BotCommandScope {
    fn from(value: BotCommandScopeDefault) -> Self {
        Self::Default(Box::new(value))
    }
}

impl From<BotCommandScopeAllPrivateChats> for BotCommandScope {
    fn from(value: BotCommandScopeAllPrivateChats) -> Self {
        Self::AllPrivateChats(Box::new(value))
    }
}

impl From<BotCommandScopeAllGroupChats> for BotCommandScope {
    fn from(value: BotCommandScopeAllGroupChats) -> Self {
        Self::AllGroupChats(Box::new(value))
    }
}

impl From<BotCommandScopeAllChatAdministrators> for BotCommandScope {
    fn from(value: BotCommandScopeAllChatAdministrators) -> Self {
        Self::AllChatAdministrators(Box::new(value))
    }
}

impl From<BotCommandScopeChat> for BotCommandScope {
    fn from(value: BotCommandScopeChat) -> Self {
        Self::Chat(Box::new(value))
    }
}

impl From<BotCommandScopeChatAdministrators> for BotCommandScope {
    fn from(value: BotCommandScopeChatAdministrators) -> Self {
        Self::ChatAdministrators(Box::new(value))
    }
}

impl From<BotCommandScopeChatMember> for BotCommandScope {
    fn from(value: BotCommandScopeChatMember) -> Self {
        Self::ChatMember(Box::new(value))
    }
}

/// 机器人命令作用域默认。
/// 官方文档：<https://core.telegram.org/bots/api#botcommandscopedefault>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct BotCommandScopeDefault {
    r#type: BotCommandScopeDefaultType,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl BotCommandScopeDefault {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#botcommandscopedefault>。
    pub fn new() -> Self {
        Self {
            r#type: Default::default(),
            extra: BTreeMap::new(),
        }
    }
}

/// 机器人命令作用域全部私有聊天。
/// 官方文档：<https://core.telegram.org/bots/api#botcommandscopeallprivatechats>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct BotCommandScopeAllPrivateChats {
    r#type: BotCommandScopeAllPrivateChatsType,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl BotCommandScopeAllPrivateChats {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#botcommandscopeallprivatechats>。
    pub fn new() -> Self {
        Self {
            r#type: Default::default(),
            extra: BTreeMap::new(),
        }
    }
}

/// 机器人命令作用域全部群组聊天。
/// 官方文档：<https://core.telegram.org/bots/api#botcommandscopeallgroupchats>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct BotCommandScopeAllGroupChats {
    r#type: BotCommandScopeAllGroupChatsType,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl BotCommandScopeAllGroupChats {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#botcommandscopeallgroupchats>。
    pub fn new() -> Self {
        Self {
            r#type: Default::default(),
            extra: BTreeMap::new(),
        }
    }
}

/// 机器人命令作用域全部聊天管理员。
/// 官方文档：<https://core.telegram.org/bots/api#botcommandscopeallchatadministrators>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct BotCommandScopeAllChatAdministrators {
    r#type: BotCommandScopeAllChatAdministratorsType,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl BotCommandScopeAllChatAdministrators {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#botcommandscopeallchatadministrators>。
    pub fn new() -> Self {
        Self {
            r#type: Default::default(),
            extra: BTreeMap::new(),
        }
    }
}

/// 机器人命令作用域聊天。
/// 官方文档：<https://core.telegram.org/bots/api#botcommandscopechat>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BotCommandScopeChat {
    r#type: BotCommandScopeChatType,
    /// 聊天标识符或公开用户名。
    pub chat_id: ChatId,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl BotCommandScopeChat {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#botcommandscopechat>。
    pub fn new(chat_id: impl Into<ChatId>) -> Self {
        Self {
            r#type: Default::default(),
            chat_id: chat_id.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 机器人命令作用域聊天管理员。
/// 官方文档：<https://core.telegram.org/bots/api#botcommandscopechatadministrators>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BotCommandScopeChatAdministrators {
    r#type: BotCommandScopeChatAdministratorsType,
    /// 聊天标识符或公开用户名。
    pub chat_id: ChatId,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl BotCommandScopeChatAdministrators {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#botcommandscopechatadministrators>。
    pub fn new(chat_id: impl Into<ChatId>) -> Self {
        Self {
            r#type: Default::default(),
            chat_id: chat_id.into(),
            extra: BTreeMap::new(),
        }
    }
}

/// 机器人命令作用域聊天成员。
/// 官方文档：<https://core.telegram.org/bots/api#botcommandscopechatmember>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BotCommandScopeChatMember {
    r#type: BotCommandScopeChatMemberType,
    /// 聊天标识符或公开用户名。
    pub chat_id: ChatId,
    /// 用户标识符。
    pub user_id: i64,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl BotCommandScopeChatMember {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#botcommandscopechatmember>。
    pub fn new(chat_id: impl Into<ChatId>, user_id: i64) -> Self {
        Self {
            r#type: Default::default(),
            chat_id: chat_id.into(),
            user_id,
            extra: BTreeMap::new(),
        }
    }
}

/// 菜单按钮命令。
/// 官方文档：<https://core.telegram.org/bots/api#menubuttoncommands>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct MenuButtonCommands {
    r#type: MenuButtonCommandsType,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl MenuButtonCommands {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#menubuttoncommands>。
    pub fn new() -> Self {
        Self {
            r#type: Default::default(),
            extra: BTreeMap::new(),
        }
    }
}

/// 菜单按钮Web应用。
/// 官方文档：<https://core.telegram.org/bots/api#menubuttonwebapp>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MenuButtonWebApp {
    r#type: MenuButtonWebAppType,
    /// 文本内容。
    pub text: String,
    /// Web应用。
    pub web_app: Box<WebAppInfo>,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl MenuButtonWebApp {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#menubuttonwebapp>。
    pub fn new(text: impl Into<String>, web_app: impl Into<WebAppInfo>) -> Self {
        Self {
            r#type: Default::default(),
            text: text.into(),
            web_app: Box::new(web_app.into()),
            extra: BTreeMap::new(),
        }
    }
}

/// 菜单按钮默认。
/// 官方文档：<https://core.telegram.org/bots/api#menubuttondefault>。
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct MenuButtonDefault {
    r#type: MenuButtonDefaultType,
    #[serde(default, flatten)]
    /// 尚未建模的扩展字段。
    pub extra: BTreeMap<String, Value>,
}

impl MenuButtonDefault {
    /// 创建对象，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#menubuttondefault>。
    pub fn new() -> Self {
        Self {
            r#type: Default::default(),
            extra: BTreeMap::new(),
        }
    }
}

/// 聊天菜单按钮。
/// 官方文档：<https://core.telegram.org/bots/api#menubutton>。
#[derive(Clone, Debug, Deserialize, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum MenuButton {
    /// 展示命令列表。
    Commands,
    /// 启动 Mini App。
    WebApp {
        /// 菜单文字。
        text: String,
        /// Mini App 地址。
        web_app: WebAppInfo,
    },
    /// 使用默认菜单。
    Default,
}

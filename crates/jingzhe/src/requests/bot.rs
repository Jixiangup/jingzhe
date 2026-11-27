use super::updates::valid_command_name;
use crate::ParseMode;
use crate::files::CollectAttachments;
use crate::{
    Attachment, BotCommand, BotCommandScope, BotDescription, BotFullInfo, BotName,
    BotShortDescription, ChatAdministratorRights, ChatId, InputProfilePhoto, MenuButton,
    MessageEntity, Method, Request,
};
use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// 关闭本地 Bot API 实例。
/// 官方文档：<https://core.telegram.org/bots/api#close>。
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct Close {}

impl std::fmt::Debug for Close {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Close").finish_non_exhaustive()
    }
}

impl Close {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#close>。
    pub fn new() -> Self {
        Self {}
    }
}

impl Request for Close {
    type Response = bool;
    const METHOD: Method = Method::Close;
}

/// 删除机器人命令请求。
/// 官方文档：<https://core.telegram.org/bots/api#deletemycommands>。
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct DeleteMyCommands {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 命令作用域。
    scope: Option<Box<BotCommandScope>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 语言代码。
    language_code: Option<String>,
}

impl std::fmt::Debug for DeleteMyCommands {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DeleteMyCommands")
            .finish_non_exhaustive()
    }
}

impl DeleteMyCommands {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#deletemycommands>。
    pub fn new() -> Self {
        Self {
            scope: None,
            language_code: None,
        }
    }

    /// 设置命令作用域。
    /// 官方文档：<https://core.telegram.org/bots/api#deletemycommands>。
    pub fn scope(mut self, value: impl Into<BotCommandScope>) -> Self {
        self.scope = Some(Box::new(value.into()));
        self
    }

    /// 设置语言代码。
    /// 官方文档：<https://core.telegram.org/bots/api#deletemycommands>。
    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.language_code = Some(value.into());
        self
    }
}

impl Request for DeleteMyCommands {
    type Response = bool;
    const METHOD: Method = Method::DeleteMyCommands;
}

/// 获取聊天菜单按钮请求。
/// 官方文档：<https://core.telegram.org/bots/api#getchatmenubutton>。
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct GetChatMenuButton {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 聊天标识符或公开用户名。
    chat_id: Option<i64>,
}

impl std::fmt::Debug for GetChatMenuButton {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GetChatMenuButton")
            .finish_non_exhaustive()
    }
}

impl GetChatMenuButton {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getchatmenubutton>。
    pub fn new() -> Self {
        Self { chat_id: None }
    }

    /// 设置聊天标识符或公开用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#getchatmenubutton>。
    pub fn chat_id(mut self, value: i64) -> Self {
        self.chat_id = Some(value);
        self
    }
}

impl Request for GetChatMenuButton {
    type Response = MenuButton;
    const METHOD: Method = Method::GetChatMenuButton;
}

/// 获取当前机器人的信息。
/// 官方文档：<https://core.telegram.org/bots/api#getme>。
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct GetMe {}

impl std::fmt::Debug for GetMe {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("GetMe").finish_non_exhaustive()
    }
}

impl GetMe {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getme>。
    pub fn new() -> Self {
        Self {}
    }
}

impl Request for GetMe {
    type Response = BotFullInfo;
    const METHOD: Method = Method::GetMe;
}

/// 获取机器人命令请求。
/// 官方文档：<https://core.telegram.org/bots/api#getmycommands>。
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct GetMyCommands {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 命令作用域。
    scope: Option<Box<BotCommandScope>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 语言代码。
    language_code: Option<String>,
}

impl std::fmt::Debug for GetMyCommands {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GetMyCommands")
            .finish_non_exhaustive()
    }
}

impl GetMyCommands {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getmycommands>。
    pub fn new() -> Self {
        Self {
            scope: None,
            language_code: None,
        }
    }

    /// 设置命令作用域。
    /// 官方文档：<https://core.telegram.org/bots/api#getmycommands>。
    pub fn scope(mut self, value: impl Into<BotCommandScope>) -> Self {
        self.scope = Some(Box::new(value.into()));
        self
    }

    /// 设置语言代码。
    /// 官方文档：<https://core.telegram.org/bots/api#getmycommands>。
    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.language_code = Some(value.into());
        self
    }
}

impl Request for GetMyCommands {
    type Response = Vec<BotCommand>;
    const METHOD: Method = Method::GetMyCommands;
}

/// 获取机器人默认管理员权限请求。
/// 官方文档：<https://core.telegram.org/bots/api#getmydefaultadministratorrights>。
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct GetMyDefaultAdministratorRights {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 适用频道。
    for_channels: Option<bool>,
}

impl std::fmt::Debug for GetMyDefaultAdministratorRights {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GetMyDefaultAdministratorRights")
            .finish_non_exhaustive()
    }
}

impl GetMyDefaultAdministratorRights {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getmydefaultadministratorrights>。
    pub fn new() -> Self {
        Self { for_channels: None }
    }

    /// 设置适用频道。
    /// 官方文档：<https://core.telegram.org/bots/api#getmydefaultadministratorrights>。
    pub fn for_channels(mut self, value: bool) -> Self {
        self.for_channels = Some(value);
        self
    }
}

impl Request for GetMyDefaultAdministratorRights {
    type Response = ChatAdministratorRights;
    const METHOD: Method = Method::GetMyDefaultAdministratorRights;
}

/// 获取机器人描述请求。
/// 官方文档：<https://core.telegram.org/bots/api#getmydescription>。
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct GetMyDescription {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 语言代码。
    language_code: Option<String>,
}

impl std::fmt::Debug for GetMyDescription {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GetMyDescription")
            .finish_non_exhaustive()
    }
}

impl GetMyDescription {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getmydescription>。
    pub fn new() -> Self {
        Self {
            language_code: None,
        }
    }

    /// 设置语言代码。
    /// 官方文档：<https://core.telegram.org/bots/api#getmydescription>。
    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.language_code = Some(value.into());
        self
    }
}

impl Request for GetMyDescription {
    type Response = BotDescription;
    const METHOD: Method = Method::GetMyDescription;
}

/// 获取机器人名称请求。
/// 官方文档：<https://core.telegram.org/bots/api#getmyname>。
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct GetMyName {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 语言代码。
    language_code: Option<String>,
}

impl std::fmt::Debug for GetMyName {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("GetMyName").finish_non_exhaustive()
    }
}

impl GetMyName {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getmyname>。
    pub fn new() -> Self {
        Self {
            language_code: None,
        }
    }

    /// 设置语言代码。
    /// 官方文档：<https://core.telegram.org/bots/api#getmyname>。
    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.language_code = Some(value.into());
        self
    }
}

impl Request for GetMyName {
    type Response = BotName;
    const METHOD: Method = Method::GetMyName;
}

/// 获取机器人简短描述请求。
/// 官方文档：<https://core.telegram.org/bots/api#getmyshortdescription>。
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct GetMyShortDescription {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 语言代码。
    language_code: Option<String>,
}

impl std::fmt::Debug for GetMyShortDescription {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GetMyShortDescription")
            .finish_non_exhaustive()
    }
}

impl GetMyShortDescription {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getmyshortdescription>。
    pub fn new() -> Self {
        Self {
            language_code: None,
        }
    }

    /// 设置语言代码。
    /// 官方文档：<https://core.telegram.org/bots/api#getmyshortdescription>。
    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.language_code = Some(value.into());
        self
    }
}

impl Request for GetMyShortDescription {
    type Response = BotShortDescription;
    const METHOD: Method = Method::GetMyShortDescription;
}

/// 退出云端 Bot API 会话。
/// 官方文档：<https://core.telegram.org/bots/api#logout>。
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct LogOut {}

impl std::fmt::Debug for LogOut {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("LogOut").finish_non_exhaustive()
    }
}

impl LogOut {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#logout>。
    pub fn new() -> Self {
        Self {}
    }
}

impl Request for LogOut {
    type Response = bool;
    const METHOD: Method = Method::LogOut;
}

/// 移除聊天认证请求。
/// 官方文档：<https://core.telegram.org/bots/api#removechatverification>。
#[derive(Clone, Serialize, Deserialize)]
pub struct RemoveChatVerification {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
}

impl std::fmt::Debug for RemoveChatVerification {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RemoveChatVerification")
            .finish_non_exhaustive()
    }
}

impl RemoveChatVerification {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#removechatverification>。
    pub fn new(chat_id: impl Into<ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
        }
    }
}

impl Request for RemoveChatVerification {
    type Response = bool;
    const METHOD: Method = Method::RemoveChatVerification;
}

/// 移除用户认证请求。
/// 官方文档：<https://core.telegram.org/bots/api#removeuserverification>。
#[derive(Clone, Serialize, Deserialize)]
pub struct RemoveUserVerification {
    /// 用户标识符。
    user_id: i64,
}

impl std::fmt::Debug for RemoveUserVerification {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RemoveUserVerification")
            .finish_non_exhaustive()
    }
}

impl RemoveUserVerification {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#removeuserverification>。
    pub fn new(user_id: i64) -> Self {
        Self { user_id }
    }
}

impl Request for RemoveUserVerification {
    type Response = bool;
    const METHOD: Method = Method::RemoveUserVerification;
}

/// 设置聊天菜单按钮请求。
/// 官方文档：<https://core.telegram.org/bots/api#setchatmenubutton>。
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct SetChatMenuButton {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 聊天标识符或公开用户名。
    chat_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 菜单按钮。
    menu_button: Option<Box<MenuButton>>,
}

impl std::fmt::Debug for SetChatMenuButton {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetChatMenuButton")
            .finish_non_exhaustive()
    }
}

impl SetChatMenuButton {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setchatmenubutton>。
    pub fn new(menu_button: MenuButton) -> Self {
        Self {
            chat_id: None,
            menu_button: Some(Box::new(menu_button)),
        }
    }

    /// 设置聊天标识符或公开用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#setchatmenubutton>。
    pub fn chat_id(mut self, value: i64) -> Self {
        self.chat_id = Some(value);
        self
    }

    /// 设置菜单按钮。
    /// 官方文档：<https://core.telegram.org/bots/api#setchatmenubutton>。
    pub fn menu_button(mut self, value: impl Into<MenuButton>) -> Self {
        self.menu_button = Some(Box::new(value.into()));
        self
    }
}

impl Request for SetChatMenuButton {
    fn validate(&self) -> Result<()> {
        if let Some(button) = &self.menu_button
            && let MenuButton::WebApp { web_app, .. } = button.as_ref()
        {
            let url = reqwest::Url::parse(&web_app.url).map_err(|_| Error::InvalidParameter {
                message: "Mini App 菜单 URL 无效，请提供完整 HTTPS 地址",
            })?;
            if url.scheme() != "https" || url.host_str().is_none() {
                return Err(Error::InvalidParameter {
                    message: "Mini App 菜单 URL 必须使用 HTTPS 并包含主机名",
                });
            }
        }
        Ok(())
    }

    type Response = bool;
    const METHOD: Method = Method::SetChatMenuButton;
}

/// 设置机器人命令请求。
/// 官方文档：<https://core.telegram.org/bots/api#setmycommands>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SetMyCommands {
    /// 命令菜单列表。
    commands: Vec<BotCommand>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 命令作用域。
    scope: Option<Box<BotCommandScope>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 语言代码。
    language_code: Option<String>,
}

impl std::fmt::Debug for SetMyCommands {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetMyCommands")
            .finish_non_exhaustive()
    }
}

impl SetMyCommands {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setmycommands>。
    pub fn new(commands: impl IntoIterator<Item = BotCommand>) -> Self {
        Self {
            commands: commands.into_iter().collect(),
            scope: None,
            language_code: None,
        }
    }

    /// 设置命令作用域。
    /// 官方文档：<https://core.telegram.org/bots/api#setmycommands>。
    pub fn scope(mut self, value: impl Into<BotCommandScope>) -> Self {
        self.scope = Some(Box::new(value.into()));
        self
    }

    /// 设置语言代码。
    /// 官方文档：<https://core.telegram.org/bots/api#setmycommands>。
    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.language_code = Some(value.into());
        self
    }
}

impl Request for SetMyCommands {
    fn validate(&self) -> Result<()> {
        if self.commands.len() > 100 {
            return Err(Error::InvalidParameter {
                message: "命令菜单最多 100 项，请减少命令数量",
            });
        }
        let mut names = HashSet::new();
        for command in &self.commands {
            if !valid_command_name(&command.command)
                || !(1..=256).contains(&command.description.chars().count())
                || !names.insert(&command.command)
            {
                return Err(Error::InvalidParameter {
                    message: "命令名须为 1–32 个小写字母、数字或下划线且不能重复，说明须为 1–256 个字符",
                });
            }
        }
        Ok(())
    }

    type Response = bool;
    const METHOD: Method = Method::SetMyCommands;
}

/// 设置机器人默认管理员权限请求。
/// 官方文档：<https://core.telegram.org/bots/api#setmydefaultadministratorrights>。
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct SetMyDefaultAdministratorRights {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 权限。
    rights: Option<Box<ChatAdministratorRights>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 适用频道。
    for_channels: Option<bool>,
}

impl std::fmt::Debug for SetMyDefaultAdministratorRights {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetMyDefaultAdministratorRights")
            .finish_non_exhaustive()
    }
}

impl SetMyDefaultAdministratorRights {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setmydefaultadministratorrights>。
    pub fn new() -> Self {
        Self {
            rights: None,
            for_channels: None,
        }
    }

    /// 设置权限。
    /// 官方文档：<https://core.telegram.org/bots/api#setmydefaultadministratorrights>。
    pub fn rights(mut self, value: impl Into<ChatAdministratorRights>) -> Self {
        self.rights = Some(Box::new(value.into()));
        self
    }

    /// 设置适用频道。
    /// 官方文档：<https://core.telegram.org/bots/api#setmydefaultadministratorrights>。
    pub fn for_channels(mut self, value: bool) -> Self {
        self.for_channels = Some(value);
        self
    }
}

impl Request for SetMyDefaultAdministratorRights {
    type Response = bool;
    const METHOD: Method = Method::SetMyDefaultAdministratorRights;
}

/// 设置机器人描述请求。
/// 官方文档：<https://core.telegram.org/bots/api#setmydescription>。
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct SetMyDescription {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 说明。
    description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 语言代码。
    language_code: Option<String>,
}

impl std::fmt::Debug for SetMyDescription {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetMyDescription")
            .finish_non_exhaustive()
    }
}

impl SetMyDescription {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setmydescription>。
    pub fn new() -> Self {
        Self {
            description: None,
            language_code: None,
        }
    }

    /// 设置说明。
    /// 官方文档：<https://core.telegram.org/bots/api#setmydescription>。
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }

    /// 设置语言代码。
    /// 官方文档：<https://core.telegram.org/bots/api#setmydescription>。
    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.language_code = Some(value.into());
        self
    }
}

impl Request for SetMyDescription {
    type Response = bool;
    const METHOD: Method = Method::SetMyDescription;
}

/// 设置机器人名称请求。
/// 官方文档：<https://core.telegram.org/bots/api#setmyname>。
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct SetMyName {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 名称。
    name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 语言代码。
    language_code: Option<String>,
}

impl std::fmt::Debug for SetMyName {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("SetMyName").finish_non_exhaustive()
    }
}

impl SetMyName {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setmyname>。
    pub fn new() -> Self {
        Self {
            name: None,
            language_code: None,
        }
    }

    /// 设置名称。
    /// 官方文档：<https://core.telegram.org/bots/api#setmyname>。
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// 设置语言代码。
    /// 官方文档：<https://core.telegram.org/bots/api#setmyname>。
    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.language_code = Some(value.into());
        self
    }
}

impl Request for SetMyName {
    type Response = bool;
    const METHOD: Method = Method::SetMyName;
}

/// 设置机器人资料图片请求。
/// 官方文档：<https://core.telegram.org/bots/api#setmyprofilephoto>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SetMyProfilePhoto {
    /// 图片。
    photo: Box<InputProfilePhoto>,
}

impl std::fmt::Debug for SetMyProfilePhoto {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetMyProfilePhoto")
            .finish_non_exhaustive()
    }
}

impl SetMyProfilePhoto {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setmyprofilephoto>。
    pub fn new(photo: impl Into<InputProfilePhoto>) -> Self {
        Self {
            photo: Box::new(photo.into()),
        }
    }
}

impl Request for SetMyProfilePhoto {
    type Response = bool;
    const METHOD: Method = Method::SetMyProfilePhoto;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.photo.collect("/photo", &mut attachments);
        attachments
    }
}

/// 设置机器人设置请求。
/// 官方文档：<https://core.telegram.org/bots/api#setmysettings>。
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct SetMySettings {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 支持内联查询。
    supports_inline_queries: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 内联查询占位提示。
    inline_query_placeholder: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 需要内联查询位置。
    needs_inline_query_location: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 内联反馈分享分母。
    inline_feedback_share_denominator: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 可加入群组。
    can_join_groups: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 可读取全部群组消息。
    can_read_all_group_messages: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 可连接目标商业。
    can_connect_to_business: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 可管理机器人。
    can_manage_bots: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 支持访客查询。
    supports_guest_queries: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 支持加入请求查询。
    supports_join_request_queries: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 有话题已启用。
    has_topics_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 允许用户目标创建话题。
    allows_users_to_create_topics: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 有话题侧边栏。
    has_topic_sidebar: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 可互通与机器人。
    can_communicate_with_bots: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 回调查询模式。
    callback_query_mode: Option<String>,
}

impl std::fmt::Debug for SetMySettings {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetMySettings")
            .finish_non_exhaustive()
    }
}

impl SetMySettings {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setmysettings>。
    pub fn new() -> Self {
        Self {
            supports_inline_queries: None,
            inline_query_placeholder: None,
            needs_inline_query_location: None,
            inline_feedback_share_denominator: None,
            can_join_groups: None,
            can_read_all_group_messages: None,
            can_connect_to_business: None,
            can_manage_bots: None,
            supports_guest_queries: None,
            supports_join_request_queries: None,
            has_topics_enabled: None,
            allows_users_to_create_topics: None,
            has_topic_sidebar: None,
            can_communicate_with_bots: None,
            callback_query_mode: None,
        }
    }

    /// 设置支持内联查询。
    /// 官方文档：<https://core.telegram.org/bots/api#setmysettings>。
    pub fn supports_inline_queries(mut self, value: bool) -> Self {
        self.supports_inline_queries = Some(value);
        self
    }

    /// 设置内联查询占位提示。
    /// 官方文档：<https://core.telegram.org/bots/api#setmysettings>。
    pub fn inline_query_placeholder(mut self, value: impl Into<String>) -> Self {
        self.inline_query_placeholder = Some(value.into());
        self
    }

    /// 设置需要内联查询位置。
    /// 官方文档：<https://core.telegram.org/bots/api#setmysettings>。
    pub fn needs_inline_query_location(mut self, value: bool) -> Self {
        self.needs_inline_query_location = Some(value);
        self
    }

    /// 设置内联反馈分享分母。
    /// 官方文档：<https://core.telegram.org/bots/api#setmysettings>。
    pub fn inline_feedback_share_denominator(mut self, value: i64) -> Self {
        self.inline_feedback_share_denominator = Some(value);
        self
    }

    /// 设置可加入群组。
    /// 官方文档：<https://core.telegram.org/bots/api#setmysettings>。
    pub fn can_join_groups(mut self, value: bool) -> Self {
        self.can_join_groups = Some(value);
        self
    }

    /// 设置可读取全部群组消息。
    /// 官方文档：<https://core.telegram.org/bots/api#setmysettings>。
    pub fn can_read_all_group_messages(mut self, value: bool) -> Self {
        self.can_read_all_group_messages = Some(value);
        self
    }

    /// 设置可连接目标商业。
    /// 官方文档：<https://core.telegram.org/bots/api#setmysettings>。
    pub fn can_connect_to_business(mut self, value: bool) -> Self {
        self.can_connect_to_business = Some(value);
        self
    }

    /// 设置可管理机器人。
    /// 官方文档：<https://core.telegram.org/bots/api#setmysettings>。
    pub fn can_manage_bots(mut self, value: bool) -> Self {
        self.can_manage_bots = Some(value);
        self
    }

    /// 设置支持访客查询。
    /// 官方文档：<https://core.telegram.org/bots/api#setmysettings>。
    pub fn supports_guest_queries(mut self, value: bool) -> Self {
        self.supports_guest_queries = Some(value);
        self
    }

    /// 设置支持加入请求查询。
    /// 官方文档：<https://core.telegram.org/bots/api#setmysettings>。
    pub fn supports_join_request_queries(mut self, value: bool) -> Self {
        self.supports_join_request_queries = Some(value);
        self
    }

    /// 设置有话题已启用。
    /// 官方文档：<https://core.telegram.org/bots/api#setmysettings>。
    pub fn has_topics_enabled(mut self, value: bool) -> Self {
        self.has_topics_enabled = Some(value);
        self
    }

    /// 设置允许用户目标创建话题。
    /// 官方文档：<https://core.telegram.org/bots/api#setmysettings>。
    pub fn allows_users_to_create_topics(mut self, value: bool) -> Self {
        self.allows_users_to_create_topics = Some(value);
        self
    }

    /// 设置有话题侧边栏。
    /// 官方文档：<https://core.telegram.org/bots/api#setmysettings>。
    pub fn has_topic_sidebar(mut self, value: bool) -> Self {
        self.has_topic_sidebar = Some(value);
        self
    }

    /// 设置可互通与机器人。
    /// 官方文档：<https://core.telegram.org/bots/api#setmysettings>。
    pub fn can_communicate_with_bots(mut self, value: bool) -> Self {
        self.can_communicate_with_bots = Some(value);
        self
    }

    /// 设置回调查询模式。
    /// 官方文档：<https://core.telegram.org/bots/api#setmysettings>。
    pub fn callback_query_mode(mut self, value: impl Into<String>) -> Self {
        self.callback_query_mode = Some(value.into());
        self
    }
}

impl Request for SetMySettings {
    type Response = bool;
    const METHOD: Method = Method::SetMySettings;
}

/// 设置机器人简短描述请求。
/// 官方文档：<https://core.telegram.org/bots/api#setmyshortdescription>。
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct SetMyShortDescription {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 简短描述。
    short_description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 语言代码。
    language_code: Option<String>,
}

impl std::fmt::Debug for SetMyShortDescription {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetMyShortDescription")
            .finish_non_exhaustive()
    }
}

impl SetMyShortDescription {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setmyshortdescription>。
    pub fn new() -> Self {
        Self {
            short_description: None,
            language_code: None,
        }
    }

    /// 设置简短描述。
    /// 官方文档：<https://core.telegram.org/bots/api#setmyshortdescription>。
    pub fn short_description(mut self, value: impl Into<String>) -> Self {
        self.short_description = Some(value.into());
        self
    }

    /// 设置语言代码。
    /// 官方文档：<https://core.telegram.org/bots/api#setmyshortdescription>。
    pub fn language_code(mut self, value: impl Into<String>) -> Self {
        self.language_code = Some(value.into());
        self
    }
}

impl Request for SetMyShortDescription {
    type Response = bool;
    const METHOD: Method = Method::SetMyShortDescription;
}

/// 认证聊天请求。
/// 官方文档：<https://core.telegram.org/bots/api#verifychat>。
#[derive(Clone, Serialize, Deserialize)]
pub struct VerifyChat {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 自定义描述。
    custom_description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 自定义描述解析模式。
    custom_description_parse_mode: Option<ParseMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 自定义描述entities。
    custom_description_entities: Option<Vec<MessageEntity>>,
}

impl std::fmt::Debug for VerifyChat {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("VerifyChat").finish_non_exhaustive()
    }
}

impl VerifyChat {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#verifychat>。
    pub fn new(chat_id: impl Into<ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
            custom_description: None,
            custom_description_parse_mode: None,
            custom_description_entities: None,
        }
    }

    /// 设置自定义描述。
    /// 官方文档：<https://core.telegram.org/bots/api#verifychat>。
    pub fn custom_description(mut self, value: impl Into<String>) -> Self {
        self.custom_description = Some(value.into());
        self
    }

    /// 设置自定义描述解析模式。
    /// 官方文档：<https://core.telegram.org/bots/api#verifychat>。
    pub fn custom_description_parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.custom_description_parse_mode = Some(value.into());
        self
    }

    /// 设置自定义描述entities。
    /// 官方文档：<https://core.telegram.org/bots/api#verifychat>。
    pub fn custom_description_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.custom_description_entities = Some(value.into());
        self
    }
}

impl Request for VerifyChat {
    type Response = bool;
    const METHOD: Method = Method::VerifyChat;
}

/// 认证用户请求。
/// 官方文档：<https://core.telegram.org/bots/api#verifyuser>。
#[derive(Clone, Serialize, Deserialize)]
pub struct VerifyUser {
    /// 用户标识符。
    user_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 自定义描述。
    custom_description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 自定义描述解析模式。
    custom_description_parse_mode: Option<ParseMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 自定义描述entities。
    custom_description_entities: Option<Vec<MessageEntity>>,
}

impl std::fmt::Debug for VerifyUser {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("VerifyUser").finish_non_exhaustive()
    }
}

impl VerifyUser {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#verifyuser>。
    pub fn new(user_id: i64) -> Self {
        Self {
            user_id,
            custom_description: None,
            custom_description_parse_mode: None,
            custom_description_entities: None,
        }
    }

    /// 设置自定义描述。
    /// 官方文档：<https://core.telegram.org/bots/api#verifyuser>。
    pub fn custom_description(mut self, value: impl Into<String>) -> Self {
        self.custom_description = Some(value.into());
        self
    }

    /// 设置自定义描述解析模式。
    /// 官方文档：<https://core.telegram.org/bots/api#verifyuser>。
    pub fn custom_description_parse_mode(mut self, value: impl Into<ParseMode>) -> Self {
        self.custom_description_parse_mode = Some(value.into());
        self
    }

    /// 设置自定义描述entities。
    /// 官方文档：<https://core.telegram.org/bots/api#verifyuser>。
    pub fn custom_description_entities(mut self, value: impl Into<Vec<MessageEntity>>) -> Self {
        self.custom_description_entities = Some(value.into());
        self
    }
}

impl Request for VerifyUser {
    type Response = bool;
    const METHOD: Method = Method::VerifyUser;
}

/// 设置用户表情状态请求。
/// 官方文档：<https://core.telegram.org/bots/api#setuseremojistatus>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SetUserEmojiStatus {
    /// 用户标识符。
    user_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 表情状态自定义表情标识符。
    emoji_status_custom_emoji_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 表情状态过期日期。
    emoji_status_expiration_date: Option<i64>,
}

impl std::fmt::Debug for SetUserEmojiStatus {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetUserEmojiStatus")
            .finish_non_exhaustive()
    }
}

impl SetUserEmojiStatus {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setuseremojistatus>。
    pub fn new(user_id: i64) -> Self {
        Self {
            user_id,
            emoji_status_custom_emoji_id: None,
            emoji_status_expiration_date: None,
        }
    }

    /// 设置表情状态自定义表情标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#setuseremojistatus>。
    pub fn emoji_status_custom_emoji_id(mut self, value: impl Into<String>) -> Self {
        self.emoji_status_custom_emoji_id = Some(value.into());
        self
    }

    /// 设置表情状态过期日期。
    /// 官方文档：<https://core.telegram.org/bots/api#setuseremojistatus>。
    pub fn emoji_status_expiration_date(mut self, value: i64) -> Self {
        self.emoji_status_expiration_date = Some(value);
        self
    }
}

impl Request for SetUserEmojiStatus {
    type Response = bool;
    const METHOD: Method = Method::SetUserEmojiStatus;
}

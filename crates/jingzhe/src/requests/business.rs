use crate::files::CollectAttachments;
use crate::{
    Attachment, BotAccessSettings, BusinessConnection, InputProfilePhoto, Method, Request,
    StarAmount,
};
use serde::{Deserialize, Serialize};

/// 删除商业消息请求。
/// 官方文档：<https://core.telegram.org/bots/api#deletebusinessmessages>。
#[derive(Clone, Serialize, Deserialize)]
pub struct DeleteBusinessMessages {
    /// 商业账户连接标识符。
    business_connection_id: String,
    /// 消息标识符列表。
    message_ids: Vec<i64>,
}

impl std::fmt::Debug for DeleteBusinessMessages {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DeleteBusinessMessages")
            .finish_non_exhaustive()
    }
}

impl DeleteBusinessMessages {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#deletebusinessmessages>。
    pub fn new(
        business_connection_id: impl Into<String>,
        message_ids: impl Into<Vec<i64>>,
    ) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            message_ids: message_ids.into(),
        }
    }
}

impl Request for DeleteBusinessMessages {
    type Response = bool;
    const METHOD: Method = Method::DeleteBusinessMessages;
}

/// 获取商业账户Stars余额请求。
/// 官方文档：<https://core.telegram.org/bots/api#getbusinessaccountstarbalance>。
#[derive(Clone, Serialize, Deserialize)]
pub struct GetBusinessAccountStarBalance {
    /// 商业账户连接标识符。
    business_connection_id: String,
}

impl std::fmt::Debug for GetBusinessAccountStarBalance {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GetBusinessAccountStarBalance")
            .finish_non_exhaustive()
    }
}

impl GetBusinessAccountStarBalance {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getbusinessaccountstarbalance>。
    pub fn new(business_connection_id: impl Into<String>) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
        }
    }
}

impl Request for GetBusinessAccountStarBalance {
    type Response = StarAmount;
    const METHOD: Method = Method::GetBusinessAccountStarBalance;
}

/// 获取商业连接请求。
/// 官方文档：<https://core.telegram.org/bots/api#getbusinessconnection>。
#[derive(Clone, Serialize, Deserialize)]
pub struct GetBusinessConnection {
    /// 商业账户连接标识符。
    business_connection_id: String,
}

impl std::fmt::Debug for GetBusinessConnection {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GetBusinessConnection")
            .finish_non_exhaustive()
    }
}

impl GetBusinessConnection {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getbusinessconnection>。
    pub fn new(business_connection_id: impl Into<String>) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
        }
    }
}

impl Request for GetBusinessConnection {
    type Response = BusinessConnection;
    const METHOD: Method = Method::GetBusinessConnection;
}

/// 获取受管理机器人访问设置请求。
/// 官方文档：<https://core.telegram.org/bots/api#getmanagedbotaccesssettings>。
#[derive(Clone, Serialize, Deserialize)]
pub struct GetManagedBotAccessSettings {
    /// 用户标识符。
    user_id: i64,
}

impl std::fmt::Debug for GetManagedBotAccessSettings {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GetManagedBotAccessSettings")
            .finish_non_exhaustive()
    }
}

impl GetManagedBotAccessSettings {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getmanagedbotaccesssettings>。
    pub fn new(user_id: i64) -> Self {
        Self { user_id }
    }
}

impl Request for GetManagedBotAccessSettings {
    type Response = BotAccessSettings;
    const METHOD: Method = Method::GetManagedBotAccessSettings;
}

/// 获取受管理机器人令牌请求。
/// 官方文档：<https://core.telegram.org/bots/api#getmanagedbottoken>。
#[derive(Clone, Serialize, Deserialize)]
pub struct GetManagedBotToken {
    /// 用户标识符。
    user_id: i64,
}

impl std::fmt::Debug for GetManagedBotToken {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GetManagedBotToken")
            .finish_non_exhaustive()
    }
}

impl GetManagedBotToken {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getmanagedbottoken>。
    pub fn new(user_id: i64) -> Self {
        Self { user_id }
    }
}

impl Request for GetManagedBotToken {
    type Response = String;
    const METHOD: Method = Method::GetManagedBotToken;
}

/// 读取商业消息请求。
/// 官方文档：<https://core.telegram.org/bots/api#readbusinessmessage>。
#[derive(Clone, Serialize, Deserialize)]
pub struct ReadBusinessMessage {
    /// 商业账户连接标识符。
    business_connection_id: String,
    /// 聊天标识符或公开用户名。
    chat_id: i64,
    /// 消息标识符。
    message_id: i64,
}

impl std::fmt::Debug for ReadBusinessMessage {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ReadBusinessMessage")
            .finish_non_exhaustive()
    }
}

impl ReadBusinessMessage {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#readbusinessmessage>。
    pub fn new(business_connection_id: impl Into<String>, chat_id: i64, message_id: i64) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            chat_id,
            message_id,
        }
    }
}

impl Request for ReadBusinessMessage {
    type Response = bool;
    const METHOD: Method = Method::ReadBusinessMessage;
}

/// 移除商业账户资料图片请求。
/// 官方文档：<https://core.telegram.org/bots/api#removebusinessaccountprofilephoto>。
#[derive(Clone, Serialize, Deserialize)]
pub struct RemoveBusinessAccountProfilePhoto {
    /// 商业账户连接标识符。
    business_connection_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 是否公开。
    is_public: Option<bool>,
}

impl std::fmt::Debug for RemoveBusinessAccountProfilePhoto {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RemoveBusinessAccountProfilePhoto")
            .finish_non_exhaustive()
    }
}

impl RemoveBusinessAccountProfilePhoto {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#removebusinessaccountprofilephoto>。
    pub fn new(business_connection_id: impl Into<String>) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            is_public: None,
        }
    }

    /// 设置是否公开。
    /// 官方文档：<https://core.telegram.org/bots/api#removebusinessaccountprofilephoto>。
    pub fn is_public(mut self, value: bool) -> Self {
        self.is_public = Some(value);
        self
    }
}

impl Request for RemoveBusinessAccountProfilePhoto {
    type Response = bool;
    const METHOD: Method = Method::RemoveBusinessAccountProfilePhoto;
}

/// 替换受管理机器人令牌请求。
/// 官方文档：<https://core.telegram.org/bots/api#replacemanagedbottoken>。
#[derive(Clone, Serialize, Deserialize)]
pub struct ReplaceManagedBotToken {
    /// 用户标识符。
    user_id: i64,
}

impl std::fmt::Debug for ReplaceManagedBotToken {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ReplaceManagedBotToken")
            .finish_non_exhaustive()
    }
}

impl ReplaceManagedBotToken {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#replacemanagedbottoken>。
    pub fn new(user_id: i64) -> Self {
        Self { user_id }
    }
}

impl Request for ReplaceManagedBotToken {
    type Response = String;
    const METHOD: Method = Method::ReplaceManagedBotToken;
}

/// 设置商业账户简介请求。
/// 官方文档：<https://core.telegram.org/bots/api#setbusinessaccountbio>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SetBusinessAccountBio {
    /// 商业账户连接标识符。
    business_connection_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 简介。
    bio: Option<String>,
}

impl std::fmt::Debug for SetBusinessAccountBio {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetBusinessAccountBio")
            .finish_non_exhaustive()
    }
}

impl SetBusinessAccountBio {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setbusinessaccountbio>。
    pub fn new(business_connection_id: impl Into<String>) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            bio: None,
        }
    }

    /// 设置简介。
    /// 官方文档：<https://core.telegram.org/bots/api#setbusinessaccountbio>。
    pub fn bio(mut self, value: impl Into<String>) -> Self {
        self.bio = Some(value.into());
        self
    }
}

impl Request for SetBusinessAccountBio {
    type Response = bool;
    const METHOD: Method = Method::SetBusinessAccountBio;
}

/// 设置商业账户名称请求。
/// 官方文档：<https://core.telegram.org/bots/api#setbusinessaccountname>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SetBusinessAccountName {
    /// 商业账户连接标识符。
    business_connection_id: String,
    /// 名字。
    first_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 姓氏。
    last_name: Option<String>,
}

impl std::fmt::Debug for SetBusinessAccountName {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetBusinessAccountName")
            .finish_non_exhaustive()
    }
}

impl SetBusinessAccountName {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setbusinessaccountname>。
    pub fn new(business_connection_id: impl Into<String>, first_name: impl Into<String>) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            first_name: first_name.into(),
            last_name: None,
        }
    }

    /// 设置姓氏。
    /// 官方文档：<https://core.telegram.org/bots/api#setbusinessaccountname>。
    pub fn last_name(mut self, value: impl Into<String>) -> Self {
        self.last_name = Some(value.into());
        self
    }
}

impl Request for SetBusinessAccountName {
    type Response = bool;
    const METHOD: Method = Method::SetBusinessAccountName;
}

/// 设置商业账户资料图片请求。
/// 官方文档：<https://core.telegram.org/bots/api#setbusinessaccountprofilephoto>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SetBusinessAccountProfilePhoto {
    /// 商业账户连接标识符。
    business_connection_id: String,
    /// 图片。
    photo: Box<InputProfilePhoto>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 是否公开。
    is_public: Option<bool>,
}

impl std::fmt::Debug for SetBusinessAccountProfilePhoto {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetBusinessAccountProfilePhoto")
            .finish_non_exhaustive()
    }
}

impl SetBusinessAccountProfilePhoto {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setbusinessaccountprofilephoto>。
    pub fn new(
        business_connection_id: impl Into<String>,
        photo: impl Into<InputProfilePhoto>,
    ) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            photo: Box::new(photo.into()),
            is_public: None,
        }
    }

    /// 设置是否公开。
    /// 官方文档：<https://core.telegram.org/bots/api#setbusinessaccountprofilephoto>。
    pub fn is_public(mut self, value: bool) -> Self {
        self.is_public = Some(value);
        self
    }
}

impl Request for SetBusinessAccountProfilePhoto {
    type Response = bool;
    const METHOD: Method = Method::SetBusinessAccountProfilePhoto;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.photo.collect("/photo", &mut attachments);
        attachments
    }
}

/// 设置商业账户用户名请求。
/// 官方文档：<https://core.telegram.org/bots/api#setbusinessaccountusername>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SetBusinessAccountUsername {
    /// 商业账户连接标识符。
    business_connection_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 用户名。
    username: Option<String>,
}

impl std::fmt::Debug for SetBusinessAccountUsername {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetBusinessAccountUsername")
            .finish_non_exhaustive()
    }
}

impl SetBusinessAccountUsername {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setbusinessaccountusername>。
    pub fn new(business_connection_id: impl Into<String>) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            username: None,
        }
    }

    /// 设置用户名。
    /// 官方文档：<https://core.telegram.org/bots/api#setbusinessaccountusername>。
    pub fn username(mut self, value: impl Into<String>) -> Self {
        self.username = Some(value.into());
        self
    }
}

impl Request for SetBusinessAccountUsername {
    type Response = bool;
    const METHOD: Method = Method::SetBusinessAccountUsername;
}

/// 设置受管理机器人访问设置请求。
/// 官方文档：<https://core.telegram.org/bots/api#setmanagedbotaccesssettings>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SetManagedBotAccessSettings {
    /// 用户标识符。
    user_id: i64,
    /// 是否访问受限制。
    is_access_restricted: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 已添加用户标识符列表。
    added_user_ids: Option<Vec<i64>>,
}

impl std::fmt::Debug for SetManagedBotAccessSettings {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetManagedBotAccessSettings")
            .finish_non_exhaustive()
    }
}

impl SetManagedBotAccessSettings {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setmanagedbotaccesssettings>。
    pub fn new(user_id: i64, is_access_restricted: bool) -> Self {
        Self {
            user_id,
            is_access_restricted,
            added_user_ids: None,
        }
    }

    /// 设置已添加用户标识符列表。
    /// 官方文档：<https://core.telegram.org/bots/api#setmanagedbotaccesssettings>。
    pub fn added_user_ids(mut self, value: impl Into<Vec<i64>>) -> Self {
        self.added_user_ids = Some(value.into());
        self
    }
}

impl Request for SetManagedBotAccessSettings {
    type Response = bool;
    const METHOD: Method = Method::SetManagedBotAccessSettings;
}

/// 转移商业账户Stars请求。
/// 官方文档：<https://core.telegram.org/bots/api#transferbusinessaccountstars>。
#[derive(Clone, Serialize, Deserialize)]
pub struct TransferBusinessAccountStars {
    /// 商业账户连接标识符。
    business_connection_id: String,
    /// Stars数量。
    star_count: i64,
}

impl std::fmt::Debug for TransferBusinessAccountStars {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("TransferBusinessAccountStars")
            .finish_non_exhaustive()
    }
}

impl TransferBusinessAccountStars {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#transferbusinessaccountstars>。
    pub fn new(business_connection_id: impl Into<String>, star_count: i64) -> Self {
        Self {
            business_connection_id: business_connection_id.into(),
            star_count,
        }
    }
}

impl Request for TransferBusinessAccountStars {
    type Response = bool;
    const METHOD: Method = Method::TransferBusinessAccountStars;
}

use crate::Sticker;
use crate::files::CollectAttachments;
use crate::{
    Attachment, ChatFullInfo, ChatId, ChatInviteLink, ChatMember, ChatPermissions,
    ChatShareThemeBackdrops, ForumTopic, InputFile, Message, Method, Request, UserChatBoosts,
};
use serde::{Deserialize, Serialize};

/// 回答聊天加入请求查询请求。
/// 官方文档：<https://core.telegram.org/bots/api#answerchatjoinrequestquery>。
#[derive(Clone, Serialize, Deserialize)]
pub struct AnswerChatJoinRequestQuery {
    /// 聊天加入请求查询标识符。
    chat_join_request_query_id: String,
    /// 查询结果。
    result: String,
}

impl std::fmt::Debug for AnswerChatJoinRequestQuery {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("AnswerChatJoinRequestQuery")
            .finish_non_exhaustive()
    }
}

impl AnswerChatJoinRequestQuery {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#answerchatjoinrequestquery>。
    pub fn new(chat_join_request_query_id: impl Into<String>, result: impl Into<String>) -> Self {
        Self {
            chat_join_request_query_id: chat_join_request_query_id.into(),
            result: result.into(),
        }
    }
}

impl Request for AnswerChatJoinRequestQuery {
    type Response = bool;
    const METHOD: Method = Method::AnswerChatJoinRequestQuery;
}

/// 批准聊天加入请求请求。
/// 官方文档：<https://core.telegram.org/bots/api#approvechatjoinrequest>。
#[derive(Clone, Serialize, Deserialize)]
pub struct ApproveChatJoinRequest {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 用户标识符。
    user_id: i64,
}

impl std::fmt::Debug for ApproveChatJoinRequest {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ApproveChatJoinRequest")
            .finish_non_exhaustive()
    }
}

impl ApproveChatJoinRequest {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#approvechatjoinrequest>。
    pub fn new(chat_id: impl Into<ChatId>, user_id: i64) -> Self {
        Self {
            chat_id: chat_id.into(),
            user_id,
        }
    }
}

impl Request for ApproveChatJoinRequest {
    type Response = bool;
    const METHOD: Method = Method::ApproveChatJoinRequest;
}

/// 封禁聊天成员请求。
/// 官方文档：<https://core.telegram.org/bots/api#banchatmember>。
#[derive(Clone, Serialize, Deserialize)]
pub struct BanChatMember {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 用户标识符。
    user_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 截止日期。
    until_date: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 撤销消息。
    revoke_messages: Option<bool>,
}

impl std::fmt::Debug for BanChatMember {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("BanChatMember")
            .finish_non_exhaustive()
    }
}

impl BanChatMember {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#banchatmember>。
    pub fn new(chat_id: impl Into<ChatId>, user_id: i64) -> Self {
        Self {
            chat_id: chat_id.into(),
            user_id,
            until_date: None,
            revoke_messages: None,
        }
    }

    /// 设置截止日期。
    /// 官方文档：<https://core.telegram.org/bots/api#banchatmember>。
    pub fn until_date(mut self, value: i64) -> Self {
        self.until_date = Some(value);
        self
    }

    /// 设置撤销消息。
    /// 官方文档：<https://core.telegram.org/bots/api#banchatmember>。
    pub fn revoke_messages(mut self, value: bool) -> Self {
        self.revoke_messages = Some(value);
        self
    }
}

impl Request for BanChatMember {
    type Response = bool;
    const METHOD: Method = Method::BanChatMember;
}

/// 封禁聊天发送者聊天请求。
/// 官方文档：<https://core.telegram.org/bots/api#banchatsenderchat>。
#[derive(Clone, Serialize, Deserialize)]
pub struct BanChatSenderChat {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 发送者聊天标识符。
    sender_chat_id: i64,
}

impl std::fmt::Debug for BanChatSenderChat {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("BanChatSenderChat")
            .finish_non_exhaustive()
    }
}

impl BanChatSenderChat {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#banchatsenderchat>。
    pub fn new(chat_id: impl Into<ChatId>, sender_chat_id: i64) -> Self {
        Self {
            chat_id: chat_id.into(),
            sender_chat_id,
        }
    }
}

impl Request for BanChatSenderChat {
    type Response = bool;
    const METHOD: Method = Method::BanChatSenderChat;
}

/// 创建聊天邀请链接请求。
/// 官方文档：<https://core.telegram.org/bots/api#createchatinvitelink>。
#[derive(Clone, Serialize, Deserialize)]
pub struct CreateChatInviteLink {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 名称。
    name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 过期日期。
    expire_date: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 成员上限。
    member_limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 创建加入请求。
    creates_join_request: Option<bool>,
}

impl std::fmt::Debug for CreateChatInviteLink {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CreateChatInviteLink")
            .finish_non_exhaustive()
    }
}

impl CreateChatInviteLink {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#createchatinvitelink>。
    pub fn new(chat_id: impl Into<ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
            name: None,
            expire_date: None,
            member_limit: None,
            creates_join_request: None,
        }
    }

    /// 设置名称。
    /// 官方文档：<https://core.telegram.org/bots/api#createchatinvitelink>。
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// 设置过期日期。
    /// 官方文档：<https://core.telegram.org/bots/api#createchatinvitelink>。
    pub fn expire_date(mut self, value: i64) -> Self {
        self.expire_date = Some(value);
        self
    }

    /// 设置成员上限。
    /// 官方文档：<https://core.telegram.org/bots/api#createchatinvitelink>。
    pub fn member_limit(mut self, value: i64) -> Self {
        self.member_limit = Some(value);
        self
    }

    /// 设置创建加入请求。
    /// 官方文档：<https://core.telegram.org/bots/api#createchatinvitelink>。
    pub fn creates_join_request(mut self, value: bool) -> Self {
        self.creates_join_request = Some(value);
        self
    }
}

impl Request for CreateChatInviteLink {
    type Response = ChatInviteLink;
    const METHOD: Method = Method::CreateChatInviteLink;
}

/// 创建论坛话题请求。
/// 官方文档：<https://core.telegram.org/bots/api#createforumtopic>。
#[derive(Clone, Serialize, Deserialize)]
pub struct CreateForumTopic {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 名称。
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 图标颜色。
    icon_color: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 图标自定义表情标识符。
    icon_custom_emoji_id: Option<String>,
}

impl std::fmt::Debug for CreateForumTopic {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CreateForumTopic")
            .finish_non_exhaustive()
    }
}

impl CreateForumTopic {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#createforumtopic>。
    pub fn new(chat_id: impl Into<ChatId>, name: impl Into<String>) -> Self {
        Self {
            chat_id: chat_id.into(),
            name: name.into(),
            icon_color: None,
            icon_custom_emoji_id: None,
        }
    }

    /// 设置图标颜色。
    /// 官方文档：<https://core.telegram.org/bots/api#createforumtopic>。
    pub fn icon_color(mut self, value: i64) -> Self {
        self.icon_color = Some(value);
        self
    }

    /// 设置图标自定义表情标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#createforumtopic>。
    pub fn icon_custom_emoji_id(mut self, value: impl Into<String>) -> Self {
        self.icon_custom_emoji_id = Some(value.into());
        self
    }
}

impl Request for CreateForumTopic {
    type Response = ForumTopic;
    const METHOD: Method = Method::CreateForumTopic;
}

/// 拒绝聊天加入请求请求。
/// 官方文档：<https://core.telegram.org/bots/api#declinechatjoinrequest>。
#[derive(Clone, Serialize, Deserialize)]
pub struct DeclineChatJoinRequest {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 用户标识符。
    user_id: i64,
}

impl std::fmt::Debug for DeclineChatJoinRequest {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DeclineChatJoinRequest")
            .finish_non_exhaustive()
    }
}

impl DeclineChatJoinRequest {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#declinechatjoinrequest>。
    pub fn new(chat_id: impl Into<ChatId>, user_id: i64) -> Self {
        Self {
            chat_id: chat_id.into(),
            user_id,
        }
    }
}

impl Request for DeclineChatJoinRequest {
    type Response = bool;
    const METHOD: Method = Method::DeclineChatJoinRequest;
}

/// 删除聊天图片请求。
/// 官方文档：<https://core.telegram.org/bots/api#deletechatphoto>。
#[derive(Clone, Serialize, Deserialize)]
pub struct DeleteChatPhoto {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
}

impl std::fmt::Debug for DeleteChatPhoto {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DeleteChatPhoto")
            .finish_non_exhaustive()
    }
}

impl DeleteChatPhoto {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#deletechatphoto>。
    pub fn new(chat_id: impl Into<ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
        }
    }
}

impl Request for DeleteChatPhoto {
    type Response = bool;
    const METHOD: Method = Method::DeleteChatPhoto;
}

/// 删除论坛话题请求。
/// 官方文档：<https://core.telegram.org/bots/api#deleteforumtopic>。
#[derive(Clone, Serialize, Deserialize)]
pub struct DeleteForumTopic {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 消息所属的话题标识符。
    message_thread_id: i64,
}

impl std::fmt::Debug for DeleteForumTopic {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DeleteForumTopic")
            .finish_non_exhaustive()
    }
}

impl DeleteForumTopic {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#deleteforumtopic>。
    pub fn new(chat_id: impl Into<ChatId>, message_thread_id: i64) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_thread_id,
        }
    }
}

impl Request for DeleteForumTopic {
    type Response = bool;
    const METHOD: Method = Method::DeleteForumTopic;
}

/// 编辑聊天邀请链接请求。
/// 官方文档：<https://core.telegram.org/bots/api#editchatinvitelink>。
#[derive(Clone, Serialize, Deserialize)]
pub struct EditChatInviteLink {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 邀请链接。
    invite_link: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 名称。
    name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 过期日期。
    expire_date: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 成员上限。
    member_limit: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 创建加入请求。
    creates_join_request: Option<bool>,
}

impl std::fmt::Debug for EditChatInviteLink {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EditChatInviteLink")
            .finish_non_exhaustive()
    }
}

impl EditChatInviteLink {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#editchatinvitelink>。
    pub fn new(chat_id: impl Into<ChatId>, invite_link: impl Into<String>) -> Self {
        Self {
            chat_id: chat_id.into(),
            invite_link: invite_link.into(),
            name: None,
            expire_date: None,
            member_limit: None,
            creates_join_request: None,
        }
    }

    /// 设置名称。
    /// 官方文档：<https://core.telegram.org/bots/api#editchatinvitelink>。
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// 设置过期日期。
    /// 官方文档：<https://core.telegram.org/bots/api#editchatinvitelink>。
    pub fn expire_date(mut self, value: i64) -> Self {
        self.expire_date = Some(value);
        self
    }

    /// 设置成员上限。
    /// 官方文档：<https://core.telegram.org/bots/api#editchatinvitelink>。
    pub fn member_limit(mut self, value: i64) -> Self {
        self.member_limit = Some(value);
        self
    }

    /// 设置创建加入请求。
    /// 官方文档：<https://core.telegram.org/bots/api#editchatinvitelink>。
    pub fn creates_join_request(mut self, value: bool) -> Self {
        self.creates_join_request = Some(value);
        self
    }
}

impl Request for EditChatInviteLink {
    type Response = ChatInviteLink;
    const METHOD: Method = Method::EditChatInviteLink;
}

/// 编辑论坛话题请求。
/// 官方文档：<https://core.telegram.org/bots/api#editforumtopic>。
#[derive(Clone, Serialize, Deserialize)]
pub struct EditForumTopic {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 消息所属的话题标识符。
    message_thread_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 名称。
    name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 图标自定义表情标识符。
    icon_custom_emoji_id: Option<String>,
}

impl std::fmt::Debug for EditForumTopic {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EditForumTopic")
            .finish_non_exhaustive()
    }
}

impl EditForumTopic {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#editforumtopic>。
    pub fn new(chat_id: impl Into<ChatId>, message_thread_id: i64) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_thread_id,
            name: None,
            icon_custom_emoji_id: None,
        }
    }

    /// 设置名称。
    /// 官方文档：<https://core.telegram.org/bots/api#editforumtopic>。
    pub fn name(mut self, value: impl Into<String>) -> Self {
        self.name = Some(value.into());
        self
    }

    /// 设置图标自定义表情标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#editforumtopic>。
    pub fn icon_custom_emoji_id(mut self, value: impl Into<String>) -> Self {
        self.icon_custom_emoji_id = Some(value.into());
        self
    }
}

impl Request for EditForumTopic {
    type Response = bool;
    const METHOD: Method = Method::EditForumTopic;
}

/// 编辑默认话题请求。
/// 官方文档：<https://core.telegram.org/bots/api#editgeneralforumtopic>。
#[derive(Clone, Serialize, Deserialize)]
pub struct EditGeneralForumTopic {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 名称。
    name: String,
}

impl std::fmt::Debug for EditGeneralForumTopic {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EditGeneralForumTopic")
            .finish_non_exhaustive()
    }
}

impl EditGeneralForumTopic {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#editgeneralforumtopic>。
    pub fn new(chat_id: impl Into<ChatId>, name: impl Into<String>) -> Self {
        Self {
            chat_id: chat_id.into(),
            name: name.into(),
        }
    }
}

impl Request for EditGeneralForumTopic {
    type Response = bool;
    const METHOD: Method = Method::EditGeneralForumTopic;
}

/// 导出聊天邀请链接请求。
/// 官方文档：<https://core.telegram.org/bots/api#exportchatinvitelink>。
#[derive(Clone, Serialize, Deserialize)]
pub struct ExportChatInviteLink {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
}

impl std::fmt::Debug for ExportChatInviteLink {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ExportChatInviteLink")
            .finish_non_exhaustive()
    }
}

impl ExportChatInviteLink {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#exportchatinvitelink>。
    pub fn new(chat_id: impl Into<ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
        }
    }
}

impl Request for ExportChatInviteLink {
    type Response = String;
    const METHOD: Method = Method::ExportChatInviteLink;
}

/// 获取聊天请求。
/// 官方文档：<https://core.telegram.org/bots/api#getchat>。
#[derive(Clone, Serialize, Deserialize)]
pub struct GetChat {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
}

impl std::fmt::Debug for GetChat {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("GetChat").finish_non_exhaustive()
    }
}

impl GetChat {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getchat>。
    pub fn new(chat_id: impl Into<ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
        }
    }
}

impl Request for GetChat {
    type Response = ChatFullInfo;
    const METHOD: Method = Method::GetChat;
}

/// 获取聊天管理员请求。
/// 官方文档：<https://core.telegram.org/bots/api#getchatadministrators>。
#[derive(Clone, Serialize, Deserialize)]
pub struct GetChatAdministrators {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 返回机器人。
    return_bots: Option<bool>,
}

impl std::fmt::Debug for GetChatAdministrators {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GetChatAdministrators")
            .finish_non_exhaustive()
    }
}

impl GetChatAdministrators {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getchatadministrators>。
    pub fn new(chat_id: impl Into<ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
            return_bots: None,
        }
    }

    /// 设置返回机器人。
    /// 官方文档：<https://core.telegram.org/bots/api#getchatadministrators>。
    pub fn return_bots(mut self, value: bool) -> Self {
        self.return_bots = Some(value);
        self
    }
}

impl Request for GetChatAdministrators {
    type Response = Vec<ChatMember>;
    const METHOD: Method = Method::GetChatAdministrators;
}

/// 获取聊天成员请求。
/// 官方文档：<https://core.telegram.org/bots/api#getchatmember>。
#[derive(Clone, Serialize, Deserialize)]
pub struct GetChatMember {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 用户标识符。
    user_id: i64,
}

impl std::fmt::Debug for GetChatMember {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GetChatMember")
            .finish_non_exhaustive()
    }
}

impl GetChatMember {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getchatmember>。
    pub fn new(chat_id: impl Into<ChatId>, user_id: i64) -> Self {
        Self {
            chat_id: chat_id.into(),
            user_id,
        }
    }
}

impl Request for GetChatMember {
    type Response = ChatMember;
    const METHOD: Method = Method::GetChatMember;
}

/// 获取聊天成员数量请求。
/// 官方文档：<https://core.telegram.org/bots/api#getchatmembercount>。
#[derive(Clone, Serialize, Deserialize)]
pub struct GetChatMemberCount {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
}

impl std::fmt::Debug for GetChatMemberCount {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GetChatMemberCount")
            .finish_non_exhaustive()
    }
}

impl GetChatMemberCount {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getchatmembercount>。
    pub fn new(chat_id: impl Into<ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
        }
    }
}

impl Request for GetChatMemberCount {
    type Response = i64;
    const METHOD: Method = Method::GetChatMemberCount;
}

/// 获取聊天分享主题背景请求。
/// 官方文档：<https://core.telegram.org/bots/api#getchatsharethemebackdrops>。
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct GetChatShareThemeBackdrops {}

impl std::fmt::Debug for GetChatShareThemeBackdrops {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GetChatShareThemeBackdrops")
            .finish_non_exhaustive()
    }
}

impl GetChatShareThemeBackdrops {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getchatsharethemebackdrops>。
    pub fn new() -> Self {
        Self {}
    }
}

impl Request for GetChatShareThemeBackdrops {
    type Response = ChatShareThemeBackdrops;
    const METHOD: Method = Method::GetChatShareThemeBackdrops;
}

/// 获取用户聊天助推请求。
/// 官方文档：<https://core.telegram.org/bots/api#getuserchatboosts>。
#[derive(Clone, Serialize, Deserialize)]
pub struct GetUserChatBoosts {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 用户标识符。
    user_id: i64,
}

impl std::fmt::Debug for GetUserChatBoosts {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GetUserChatBoosts")
            .finish_non_exhaustive()
    }
}

impl GetUserChatBoosts {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getuserchatboosts>。
    pub fn new(chat_id: impl Into<ChatId>, user_id: i64) -> Self {
        Self {
            chat_id: chat_id.into(),
            user_id,
        }
    }
}

impl Request for GetUserChatBoosts {
    type Response = UserChatBoosts;
    const METHOD: Method = Method::GetUserChatBoosts;
}

/// 获取用户个人聊天消息请求。
/// 官方文档：<https://core.telegram.org/bots/api#getuserpersonalchatmessages>。
#[derive(Clone, Serialize, Deserialize)]
pub struct GetUserPersonalChatMessages {
    /// 用户标识符。
    user_id: i64,
    /// 返回数量上限。
    limit: i64,
}

impl std::fmt::Debug for GetUserPersonalChatMessages {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GetUserPersonalChatMessages")
            .finish_non_exhaustive()
    }
}

impl GetUserPersonalChatMessages {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getuserpersonalchatmessages>。
    pub fn new(user_id: i64, limit: i64) -> Self {
        Self { user_id, limit }
    }
}

impl Request for GetUserPersonalChatMessages {
    type Response = Vec<Message>;
    const METHOD: Method = Method::GetUserPersonalChatMessages;
}

/// 隐藏默认话题请求。
/// 官方文档：<https://core.telegram.org/bots/api#hidegeneralforumtopic>。
#[derive(Clone, Serialize, Deserialize)]
pub struct HideGeneralForumTopic {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
}

impl std::fmt::Debug for HideGeneralForumTopic {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("HideGeneralForumTopic")
            .finish_non_exhaustive()
    }
}

impl HideGeneralForumTopic {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#hidegeneralforumtopic>。
    pub fn new(chat_id: impl Into<ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
        }
    }
}

impl Request for HideGeneralForumTopic {
    type Response = bool;
    const METHOD: Method = Method::HideGeneralForumTopic;
}

/// 离开聊天请求。
/// 官方文档：<https://core.telegram.org/bots/api#leavechat>。
#[derive(Clone, Serialize, Deserialize)]
pub struct LeaveChat {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
}

impl std::fmt::Debug for LeaveChat {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("LeaveChat").finish_non_exhaustive()
    }
}

impl LeaveChat {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#leavechat>。
    pub fn new(chat_id: impl Into<ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
        }
    }
}

impl Request for LeaveChat {
    type Response = bool;
    const METHOD: Method = Method::LeaveChat;
}

/// 置顶聊天消息请求。
/// 官方文档：<https://core.telegram.org/bots/api#pinchatmessage>。
#[derive(Clone, Serialize, Deserialize)]
pub struct PinChatMessage {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 商业账户连接标识符。
    business_connection_id: Option<String>,
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 消息标识符。
    message_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 是否静默发送。
    disable_notification: Option<bool>,
}

impl std::fmt::Debug for PinChatMessage {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PinChatMessage")
            .finish_non_exhaustive()
    }
}

impl PinChatMessage {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#pinchatmessage>。
    pub fn new(chat_id: impl Into<ChatId>, message_id: i64) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_id,
            disable_notification: None,
        }
    }

    /// 设置商业账户连接标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#pinchatmessage>。
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// 设置是否静默发送。
    /// 官方文档：<https://core.telegram.org/bots/api#pinchatmessage>。
    pub fn disable_notification(mut self, value: bool) -> Self {
        self.disable_notification = Some(value);
        self
    }
}

impl Request for PinChatMessage {
    type Response = bool;
    const METHOD: Method = Method::PinChatMessage;
}

/// 提升聊天成员请求。
/// 官方文档：<https://core.telegram.org/bots/api#promotechatmember>。
#[derive(Clone, Serialize, Deserialize)]
pub struct PromoteChatMember {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 用户标识符。
    user_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 是否匿名。
    is_anonymous: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 可管理聊天。
    can_manage_chat: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 可删除消息。
    can_delete_messages: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 可管理视频聊天。
    can_manage_video_chats: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 可限制成员。
    can_restrict_members: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 可提升成员。
    can_promote_members: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 可修改信息。
    can_change_info: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 可邀请用户。
    can_invite_users: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 可发布故事。
    can_post_stories: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 可编辑故事。
    can_edit_stories: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 可删除故事。
    can_delete_stories: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 可发布消息。
    can_post_messages: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 可编辑消息。
    can_edit_messages: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 可置顶消息。
    can_pin_messages: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 可管理话题。
    can_manage_topics: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 可管理私信消息。
    can_manage_direct_messages: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 可管理标签。
    can_manage_tags: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 可发送欢迎消息。
    can_send_welcome_messages: Option<bool>,
}

impl std::fmt::Debug for PromoteChatMember {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PromoteChatMember")
            .finish_non_exhaustive()
    }
}

impl PromoteChatMember {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#promotechatmember>。
    pub fn new(chat_id: impl Into<ChatId>, user_id: i64) -> Self {
        Self {
            chat_id: chat_id.into(),
            user_id,
            is_anonymous: None,
            can_manage_chat: None,
            can_delete_messages: None,
            can_manage_video_chats: None,
            can_restrict_members: None,
            can_promote_members: None,
            can_change_info: None,
            can_invite_users: None,
            can_post_stories: None,
            can_edit_stories: None,
            can_delete_stories: None,
            can_post_messages: None,
            can_edit_messages: None,
            can_pin_messages: None,
            can_manage_topics: None,
            can_manage_direct_messages: None,
            can_manage_tags: None,
            can_send_welcome_messages: None,
        }
    }

    /// 设置是否匿名。
    /// 官方文档：<https://core.telegram.org/bots/api#promotechatmember>。
    pub fn is_anonymous(mut self, value: bool) -> Self {
        self.is_anonymous = Some(value);
        self
    }

    /// 设置可管理聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#promotechatmember>。
    pub fn can_manage_chat(mut self, value: bool) -> Self {
        self.can_manage_chat = Some(value);
        self
    }

    /// 设置可删除消息。
    /// 官方文档：<https://core.telegram.org/bots/api#promotechatmember>。
    pub fn can_delete_messages(mut self, value: bool) -> Self {
        self.can_delete_messages = Some(value);
        self
    }

    /// 设置可管理视频聊天。
    /// 官方文档：<https://core.telegram.org/bots/api#promotechatmember>。
    pub fn can_manage_video_chats(mut self, value: bool) -> Self {
        self.can_manage_video_chats = Some(value);
        self
    }

    /// 设置可限制成员。
    /// 官方文档：<https://core.telegram.org/bots/api#promotechatmember>。
    pub fn can_restrict_members(mut self, value: bool) -> Self {
        self.can_restrict_members = Some(value);
        self
    }

    /// 设置可提升成员。
    /// 官方文档：<https://core.telegram.org/bots/api#promotechatmember>。
    pub fn can_promote_members(mut self, value: bool) -> Self {
        self.can_promote_members = Some(value);
        self
    }

    /// 设置可修改信息。
    /// 官方文档：<https://core.telegram.org/bots/api#promotechatmember>。
    pub fn can_change_info(mut self, value: bool) -> Self {
        self.can_change_info = Some(value);
        self
    }

    /// 设置可邀请用户。
    /// 官方文档：<https://core.telegram.org/bots/api#promotechatmember>。
    pub fn can_invite_users(mut self, value: bool) -> Self {
        self.can_invite_users = Some(value);
        self
    }

    /// 设置可发布故事。
    /// 官方文档：<https://core.telegram.org/bots/api#promotechatmember>。
    pub fn can_post_stories(mut self, value: bool) -> Self {
        self.can_post_stories = Some(value);
        self
    }

    /// 设置可编辑故事。
    /// 官方文档：<https://core.telegram.org/bots/api#promotechatmember>。
    pub fn can_edit_stories(mut self, value: bool) -> Self {
        self.can_edit_stories = Some(value);
        self
    }

    /// 设置可删除故事。
    /// 官方文档：<https://core.telegram.org/bots/api#promotechatmember>。
    pub fn can_delete_stories(mut self, value: bool) -> Self {
        self.can_delete_stories = Some(value);
        self
    }

    /// 设置可发布消息。
    /// 官方文档：<https://core.telegram.org/bots/api#promotechatmember>。
    pub fn can_post_messages(mut self, value: bool) -> Self {
        self.can_post_messages = Some(value);
        self
    }

    /// 设置可编辑消息。
    /// 官方文档：<https://core.telegram.org/bots/api#promotechatmember>。
    pub fn can_edit_messages(mut self, value: bool) -> Self {
        self.can_edit_messages = Some(value);
        self
    }

    /// 设置可置顶消息。
    /// 官方文档：<https://core.telegram.org/bots/api#promotechatmember>。
    pub fn can_pin_messages(mut self, value: bool) -> Self {
        self.can_pin_messages = Some(value);
        self
    }

    /// 设置可管理话题。
    /// 官方文档：<https://core.telegram.org/bots/api#promotechatmember>。
    pub fn can_manage_topics(mut self, value: bool) -> Self {
        self.can_manage_topics = Some(value);
        self
    }

    /// 设置可管理私信消息。
    /// 官方文档：<https://core.telegram.org/bots/api#promotechatmember>。
    pub fn can_manage_direct_messages(mut self, value: bool) -> Self {
        self.can_manage_direct_messages = Some(value);
        self
    }

    /// 设置可管理标签。
    /// 官方文档：<https://core.telegram.org/bots/api#promotechatmember>。
    pub fn can_manage_tags(mut self, value: bool) -> Self {
        self.can_manage_tags = Some(value);
        self
    }

    /// 设置可发送欢迎消息。
    /// 官方文档：<https://core.telegram.org/bots/api#promotechatmember>。
    pub fn can_send_welcome_messages(mut self, value: bool) -> Self {
        self.can_send_welcome_messages = Some(value);
        self
    }
}

impl Request for PromoteChatMember {
    type Response = bool;
    const METHOD: Method = Method::PromoteChatMember;
}

/// 重开论坛话题请求。
/// 官方文档：<https://core.telegram.org/bots/api#reopenforumtopic>。
#[derive(Clone, Serialize, Deserialize)]
pub struct ReopenForumTopic {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 消息所属的话题标识符。
    message_thread_id: i64,
}

impl std::fmt::Debug for ReopenForumTopic {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ReopenForumTopic")
            .finish_non_exhaustive()
    }
}

impl ReopenForumTopic {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#reopenforumtopic>。
    pub fn new(chat_id: impl Into<ChatId>, message_thread_id: i64) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_thread_id,
        }
    }
}

impl Request for ReopenForumTopic {
    type Response = bool;
    const METHOD: Method = Method::ReopenForumTopic;
}

/// 重开默认话题请求。
/// 官方文档：<https://core.telegram.org/bots/api#reopengeneralforumtopic>。
#[derive(Clone, Serialize, Deserialize)]
pub struct ReopenGeneralForumTopic {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
}

impl std::fmt::Debug for ReopenGeneralForumTopic {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ReopenGeneralForumTopic")
            .finish_non_exhaustive()
    }
}

impl ReopenGeneralForumTopic {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#reopengeneralforumtopic>。
    pub fn new(chat_id: impl Into<ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
        }
    }
}

impl Request for ReopenGeneralForumTopic {
    type Response = bool;
    const METHOD: Method = Method::ReopenGeneralForumTopic;
}

/// 限制聊天成员请求。
/// 官方文档：<https://core.telegram.org/bots/api#restrictchatmember>。
#[derive(Clone, Serialize, Deserialize)]
pub struct RestrictChatMember {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 用户标识符。
    user_id: i64,
    /// 聊天成员权限。
    permissions: Box<ChatPermissions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 使用独立聊天权限。
    use_independent_chat_permissions: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 截止日期。
    until_date: Option<i64>,
}

impl std::fmt::Debug for RestrictChatMember {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RestrictChatMember")
            .finish_non_exhaustive()
    }
}

impl RestrictChatMember {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#restrictchatmember>。
    pub fn new(
        chat_id: impl Into<ChatId>,
        user_id: i64,
        permissions: impl Into<ChatPermissions>,
    ) -> Self {
        Self {
            chat_id: chat_id.into(),
            user_id,
            permissions: Box::new(permissions.into()),
            use_independent_chat_permissions: None,
            until_date: None,
        }
    }

    /// 设置使用独立聊天权限。
    /// 官方文档：<https://core.telegram.org/bots/api#restrictchatmember>。
    pub fn use_independent_chat_permissions(mut self, value: bool) -> Self {
        self.use_independent_chat_permissions = Some(value);
        self
    }

    /// 设置截止日期。
    /// 官方文档：<https://core.telegram.org/bots/api#restrictchatmember>。
    pub fn until_date(mut self, value: i64) -> Self {
        self.until_date = Some(value);
        self
    }
}

impl Request for RestrictChatMember {
    type Response = bool;
    const METHOD: Method = Method::RestrictChatMember;
}

/// 撤销聊天邀请链接请求。
/// 官方文档：<https://core.telegram.org/bots/api#revokechatinvitelink>。
#[derive(Clone, Serialize, Deserialize)]
pub struct RevokeChatInviteLink {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 邀请链接。
    invite_link: String,
}

impl std::fmt::Debug for RevokeChatInviteLink {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("RevokeChatInviteLink")
            .finish_non_exhaustive()
    }
}

impl RevokeChatInviteLink {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#revokechatinvitelink>。
    pub fn new(chat_id: impl Into<ChatId>, invite_link: impl Into<String>) -> Self {
        Self {
            chat_id: chat_id.into(),
            invite_link: invite_link.into(),
        }
    }
}

impl Request for RevokeChatInviteLink {
    type Response = ChatInviteLink;
    const METHOD: Method = Method::RevokeChatInviteLink;
}

/// 发送聊天加入请求Web应用请求。
/// 官方文档：<https://core.telegram.org/bots/api#sendchatjoinrequestwebapp>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SendChatJoinRequestWebApp {
    /// 聊天加入请求查询标识符。
    chat_join_request_query_id: String,
    /// Web应用URL。
    web_app_url: String,
}

impl std::fmt::Debug for SendChatJoinRequestWebApp {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SendChatJoinRequestWebApp")
            .finish_non_exhaustive()
    }
}

impl SendChatJoinRequestWebApp {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#sendchatjoinrequestwebapp>。
    pub fn new(
        chat_join_request_query_id: impl Into<String>,
        web_app_url: impl Into<String>,
    ) -> Self {
        Self {
            chat_join_request_query_id: chat_join_request_query_id.into(),
            web_app_url: web_app_url.into(),
        }
    }
}

impl Request for SendChatJoinRequestWebApp {
    type Response = bool;
    const METHOD: Method = Method::SendChatJoinRequestWebApp;
}

/// 设置聊天管理员自定义标题请求。
/// 官方文档：<https://core.telegram.org/bots/api#setchatadministratorcustomtitle>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SetChatAdministratorCustomTitle {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 用户标识符。
    user_id: i64,
    /// 自定义标题。
    custom_title: String,
}

impl std::fmt::Debug for SetChatAdministratorCustomTitle {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetChatAdministratorCustomTitle")
            .finish_non_exhaustive()
    }
}

impl SetChatAdministratorCustomTitle {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setchatadministratorcustomtitle>。
    pub fn new(chat_id: impl Into<ChatId>, user_id: i64, custom_title: impl Into<String>) -> Self {
        Self {
            chat_id: chat_id.into(),
            user_id,
            custom_title: custom_title.into(),
        }
    }
}

impl Request for SetChatAdministratorCustomTitle {
    type Response = bool;
    const METHOD: Method = Method::SetChatAdministratorCustomTitle;
}

/// 设置聊天描述请求。
/// 官方文档：<https://core.telegram.org/bots/api#setchatdescription>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SetChatDescription {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 说明。
    description: Option<String>,
}

impl std::fmt::Debug for SetChatDescription {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetChatDescription")
            .finish_non_exhaustive()
    }
}

impl SetChatDescription {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setchatdescription>。
    pub fn new(chat_id: impl Into<ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
            description: None,
        }
    }

    /// 设置说明。
    /// 官方文档：<https://core.telegram.org/bots/api#setchatdescription>。
    pub fn description(mut self, value: impl Into<String>) -> Self {
        self.description = Some(value.into());
        self
    }
}

impl Request for SetChatDescription {
    type Response = bool;
    const METHOD: Method = Method::SetChatDescription;
}

/// 设置聊天成员标签请求。
/// 官方文档：<https://core.telegram.org/bots/api#setchatmembertag>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SetChatMemberTag {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 用户标识符。
    user_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 标签。
    tag: Option<String>,
}

impl std::fmt::Debug for SetChatMemberTag {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetChatMemberTag")
            .finish_non_exhaustive()
    }
}

impl SetChatMemberTag {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setchatmembertag>。
    pub fn new(chat_id: impl Into<ChatId>, user_id: i64) -> Self {
        Self {
            chat_id: chat_id.into(),
            user_id,
            tag: None,
        }
    }

    /// 设置标签。
    /// 官方文档：<https://core.telegram.org/bots/api#setchatmembertag>。
    pub fn tag(mut self, value: impl Into<String>) -> Self {
        self.tag = Some(value.into());
        self
    }
}

impl Request for SetChatMemberTag {
    type Response = bool;
    const METHOD: Method = Method::SetChatMemberTag;
}

/// 设置聊天权限请求。
/// 官方文档：<https://core.telegram.org/bots/api#setchatpermissions>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SetChatPermissions {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 聊天成员权限。
    permissions: Box<ChatPermissions>,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 使用独立聊天权限。
    use_independent_chat_permissions: Option<bool>,
}

impl std::fmt::Debug for SetChatPermissions {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetChatPermissions")
            .finish_non_exhaustive()
    }
}

impl SetChatPermissions {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setchatpermissions>。
    pub fn new(chat_id: impl Into<ChatId>, permissions: impl Into<ChatPermissions>) -> Self {
        Self {
            chat_id: chat_id.into(),
            permissions: Box::new(permissions.into()),
            use_independent_chat_permissions: None,
        }
    }

    /// 设置使用独立聊天权限。
    /// 官方文档：<https://core.telegram.org/bots/api#setchatpermissions>。
    pub fn use_independent_chat_permissions(mut self, value: bool) -> Self {
        self.use_independent_chat_permissions = Some(value);
        self
    }
}

impl Request for SetChatPermissions {
    type Response = bool;
    const METHOD: Method = Method::SetChatPermissions;
}

/// 设置聊天图片请求。
/// 官方文档：<https://core.telegram.org/bots/api#setchatphoto>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SetChatPhoto {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 图片。
    photo: InputFile,
}

impl std::fmt::Debug for SetChatPhoto {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetChatPhoto")
            .finish_non_exhaustive()
    }
}

impl SetChatPhoto {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setchatphoto>。
    pub fn new(chat_id: impl Into<ChatId>, photo: impl Into<InputFile>) -> Self {
        Self {
            chat_id: chat_id.into(),
            photo: photo.into(),
        }
    }
}

impl Request for SetChatPhoto {
    type Response = bool;
    const METHOD: Method = Method::SetChatPhoto;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        let mut attachments = Vec::new();
        self.photo.collect("/photo", &mut attachments);
        attachments
    }
}

/// 设置聊天标题请求。
/// 官方文档：<https://core.telegram.org/bots/api#setchattitle>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SetChatTitle {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 标题。
    title: String,
}

impl std::fmt::Debug for SetChatTitle {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetChatTitle")
            .finish_non_exhaustive()
    }
}

impl SetChatTitle {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setchattitle>。
    pub fn new(chat_id: impl Into<ChatId>, title: impl Into<String>) -> Self {
        Self {
            chat_id: chat_id.into(),
            title: title.into(),
        }
    }
}

impl Request for SetChatTitle {
    type Response = bool;
    const METHOD: Method = Method::SetChatTitle;
}

/// 解封聊天成员请求。
/// 官方文档：<https://core.telegram.org/bots/api#unbanchatmember>。
#[derive(Clone, Serialize, Deserialize)]
pub struct UnbanChatMember {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 用户标识符。
    user_id: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 仅如果已封禁。
    only_if_banned: Option<bool>,
}

impl std::fmt::Debug for UnbanChatMember {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("UnbanChatMember")
            .finish_non_exhaustive()
    }
}

impl UnbanChatMember {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#unbanchatmember>。
    pub fn new(chat_id: impl Into<ChatId>, user_id: i64) -> Self {
        Self {
            chat_id: chat_id.into(),
            user_id,
            only_if_banned: None,
        }
    }

    /// 设置仅如果已封禁。
    /// 官方文档：<https://core.telegram.org/bots/api#unbanchatmember>。
    pub fn only_if_banned(mut self, value: bool) -> Self {
        self.only_if_banned = Some(value);
        self
    }
}

impl Request for UnbanChatMember {
    type Response = bool;
    const METHOD: Method = Method::UnbanChatMember;
}

/// 解封聊天发送者聊天请求。
/// 官方文档：<https://core.telegram.org/bots/api#unbanchatsenderchat>。
#[derive(Clone, Serialize, Deserialize)]
pub struct UnbanChatSenderChat {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 发送者聊天标识符。
    sender_chat_id: i64,
}

impl std::fmt::Debug for UnbanChatSenderChat {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("UnbanChatSenderChat")
            .finish_non_exhaustive()
    }
}

impl UnbanChatSenderChat {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#unbanchatsenderchat>。
    pub fn new(chat_id: impl Into<ChatId>, sender_chat_id: i64) -> Self {
        Self {
            chat_id: chat_id.into(),
            sender_chat_id,
        }
    }
}

impl Request for UnbanChatSenderChat {
    type Response = bool;
    const METHOD: Method = Method::UnbanChatSenderChat;
}

/// 显示默认话题请求。
/// 官方文档：<https://core.telegram.org/bots/api#unhidegeneralforumtopic>。
#[derive(Clone, Serialize, Deserialize)]
pub struct UnhideGeneralForumTopic {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
}

impl std::fmt::Debug for UnhideGeneralForumTopic {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("UnhideGeneralForumTopic")
            .finish_non_exhaustive()
    }
}

impl UnhideGeneralForumTopic {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#unhidegeneralforumtopic>。
    pub fn new(chat_id: impl Into<ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
        }
    }
}

impl Request for UnhideGeneralForumTopic {
    type Response = bool;
    const METHOD: Method = Method::UnhideGeneralForumTopic;
}

/// 取消置顶全部聊天消息请求。
/// 官方文档：<https://core.telegram.org/bots/api#unpinallchatmessages>。
#[derive(Clone, Serialize, Deserialize)]
pub struct UnpinAllChatMessages {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
}

impl std::fmt::Debug for UnpinAllChatMessages {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("UnpinAllChatMessages")
            .finish_non_exhaustive()
    }
}

impl UnpinAllChatMessages {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#unpinallchatmessages>。
    pub fn new(chat_id: impl Into<ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
        }
    }
}

impl Request for UnpinAllChatMessages {
    type Response = bool;
    const METHOD: Method = Method::UnpinAllChatMessages;
}

/// 取消置顶全部论坛话题消息请求。
/// 官方文档：<https://core.telegram.org/bots/api#unpinallforumtopicmessages>。
#[derive(Clone, Serialize, Deserialize)]
pub struct UnpinAllForumTopicMessages {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 消息所属的话题标识符。
    message_thread_id: i64,
}

impl std::fmt::Debug for UnpinAllForumTopicMessages {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("UnpinAllForumTopicMessages")
            .finish_non_exhaustive()
    }
}

impl UnpinAllForumTopicMessages {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#unpinallforumtopicmessages>。
    pub fn new(chat_id: impl Into<ChatId>, message_thread_id: i64) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_thread_id,
        }
    }
}

impl Request for UnpinAllForumTopicMessages {
    type Response = bool;
    const METHOD: Method = Method::UnpinAllForumTopicMessages;
}

/// 取消置顶全部默认话题消息请求。
/// 官方文档：<https://core.telegram.org/bots/api#unpinallgeneralforumtopicmessages>。
#[derive(Clone, Serialize, Deserialize)]
pub struct UnpinAllGeneralForumTopicMessages {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
}

impl std::fmt::Debug for UnpinAllGeneralForumTopicMessages {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("UnpinAllGeneralForumTopicMessages")
            .finish_non_exhaustive()
    }
}

impl UnpinAllGeneralForumTopicMessages {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#unpinallgeneralforumtopicmessages>。
    pub fn new(chat_id: impl Into<ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
        }
    }
}

impl Request for UnpinAllGeneralForumTopicMessages {
    type Response = bool;
    const METHOD: Method = Method::UnpinAllGeneralForumTopicMessages;
}

/// 取消置顶聊天消息请求。
/// 官方文档：<https://core.telegram.org/bots/api#unpinchatmessage>。
#[derive(Clone, Serialize, Deserialize)]
pub struct UnpinChatMessage {
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 商业账户连接标识符。
    business_connection_id: Option<String>,
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    #[serde(skip_serializing_if = "Option::is_none")]
    /// 消息标识符。
    message_id: Option<i64>,
}

impl std::fmt::Debug for UnpinChatMessage {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("UnpinChatMessage")
            .finish_non_exhaustive()
    }
}

impl UnpinChatMessage {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#unpinchatmessage>。
    pub fn new(chat_id: impl Into<ChatId>) -> Self {
        Self {
            business_connection_id: None,
            chat_id: chat_id.into(),
            message_id: None,
        }
    }

    /// 设置商业账户连接标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#unpinchatmessage>。
    pub fn business_connection_id(mut self, value: impl Into<String>) -> Self {
        self.business_connection_id = Some(value.into());
        self
    }

    /// 设置消息标识符。
    /// 官方文档：<https://core.telegram.org/bots/api#unpinchatmessage>。
    pub fn message_id(mut self, value: i64) -> Self {
        self.message_id = Some(value);
        self
    }
}

impl Request for UnpinChatMessage {
    type Response = bool;
    const METHOD: Method = Method::UnpinChatMessage;
}

/// 关闭论坛话题请求。
/// 官方文档：<https://core.telegram.org/bots/api#closeforumtopic>。
#[derive(Clone, Serialize, Deserialize)]
pub struct CloseForumTopic {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 消息所属的话题标识符。
    message_thread_id: i64,
}

impl std::fmt::Debug for CloseForumTopic {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CloseForumTopic")
            .finish_non_exhaustive()
    }
}

impl CloseForumTopic {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#closeforumtopic>。
    pub fn new(chat_id: impl Into<ChatId>, message_thread_id: i64) -> Self {
        Self {
            chat_id: chat_id.into(),
            message_thread_id,
        }
    }
}

impl Request for CloseForumTopic {
    type Response = bool;
    const METHOD: Method = Method::CloseForumTopic;
}

/// 关闭默认论坛话题。
/// 官方文档：<https://core.telegram.org/bots/api#closegeneralforumtopic>。
#[derive(Clone, Serialize, Deserialize)]
pub struct CloseGeneralForumTopic {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
}

impl std::fmt::Debug for CloseGeneralForumTopic {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("CloseGeneralForumTopic")
            .finish_non_exhaustive()
    }
}

impl CloseGeneralForumTopic {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#closegeneralforumtopic>。
    pub fn new(chat_id: impl Into<ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
        }
    }
}

impl Request for CloseGeneralForumTopic {
    type Response = bool;
    const METHOD: Method = Method::CloseGeneralForumTopic;
}
/// 获取论坛话题图标贴纸请求。
/// 官方文档：<https://core.telegram.org/bots/api#getforumtopiciconstickers>。
#[derive(Clone, Serialize, Deserialize, Default)]
pub struct GetForumTopicIconStickers {}

impl std::fmt::Debug for GetForumTopicIconStickers {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("GetForumTopicIconStickers")
            .finish_non_exhaustive()
    }
}

impl GetForumTopicIconStickers {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#getforumtopiciconstickers>。
    pub fn new() -> Self {
        Self {}
    }
}

impl Request for GetForumTopicIconStickers {
    type Response = Vec<Sticker>;
    const METHOD: Method = Method::GetForumTopicIconStickers;
}

/// 设置聊天贴纸集请求。
/// 官方文档：<https://core.telegram.org/bots/api#setchatstickerset>。
#[derive(Clone, Serialize, Deserialize)]
pub struct SetChatStickerSet {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
    /// 贴纸集名称。
    sticker_set_name: String,
}

impl std::fmt::Debug for SetChatStickerSet {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SetChatStickerSet")
            .finish_non_exhaustive()
    }
}

impl SetChatStickerSet {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#setchatstickerset>。
    pub fn new(chat_id: impl Into<ChatId>, sticker_set_name: impl Into<String>) -> Self {
        Self {
            chat_id: chat_id.into(),
            sticker_set_name: sticker_set_name.into(),
        }
    }
}

impl Request for SetChatStickerSet {
    type Response = bool;
    const METHOD: Method = Method::SetChatStickerSet;
}

/// 删除聊天贴纸集请求。
/// 官方文档：<https://core.telegram.org/bots/api#deletechatstickerset>。
#[derive(Clone, Serialize, Deserialize)]
pub struct DeleteChatStickerSet {
    /// 聊天标识符或公开用户名。
    chat_id: ChatId,
}

impl std::fmt::Debug for DeleteChatStickerSet {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DeleteChatStickerSet")
            .finish_non_exhaustive()
    }
}

impl DeleteChatStickerSet {
    /// 创建请求，构造时不读取文件或访问网络。
    /// 官方文档：<https://core.telegram.org/bots/api#deletechatstickerset>。
    pub fn new(chat_id: impl Into<ChatId>) -> Self {
        Self {
            chat_id: chat_id.into(),
        }
    }
}

impl Request for DeleteChatStickerSet {
    type Response = bool;
    const METHOD: Method = Method::DeleteChatStickerSet;
}

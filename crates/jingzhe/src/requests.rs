use crate::{Attachment, Error, InputFile, Result};
use serde::{Serialize, de::DeserializeOwned};
use std::time::Duration;

macro_rules! setters {
    ($link:literal; $($field:ident: $kind:ty => $description:literal),* $(,)?) => {
        $(
            #[doc = concat!($description, "\n\n官方文档：<", $link, ">。")]
            pub fn $field(mut self, value: $kind) -> Self {
                self.$field = Some(value);
                self
            }
        )*
    };
}

macro_rules! string_setters {
    ($link:literal; $($field:ident => $description:literal),* $(,)?) => {
        $(
            #[doc = concat!($description, "\n\n官方文档：<", $link, ">。")]
            pub fn $field(mut self, value: impl Into<String>) -> Self {
                self.$field = Some(value.into());
                self
            }
        )*
    };
}

/// 可由 [`crate::Bot::request`] 执行的 JSON Bot API 请求。
///
/// 构造和序列化请求不应发起网络操作。自定义请求可以实现此 trait，
/// 复用超时、响应大小限制、错误传播和日志处理；多文件上传可通过 `attachments` 扩展。
/// 官方协议：<https://core.telegram.org/bots/api#making-requests>。
pub trait Request: Serialize + Send + Sync {
    /// 成功响应的 `result` 字段所对应的 Rust 类型。
    type Response: DeserializeOwned;

    /// 请求对应的方法标识；内置请求使用明确的枚举变体。
    const METHOD: Method;

    /// 请求前的本地参数校验，不允许产生网络请求。
    ///
    /// # 错误
    /// 参数不符合协议时返回包含原因的错误。
    fn validate(&self) -> Result<()> {
        Ok(())
    }

    /// 返回需要上传的单个文件；JSON 中应使用 `attach://file` 引用它。
    fn upload(&self) -> Option<&InputFile> {
        None
    }

    /// 返回本地附件及其参数位置，支持嵌套媒体和缩略图。
    /// 默认实现兼容单文件 upload 扩展。
    fn attachments(&self) -> Vec<Attachment<'_>> {
        self.upload().map(Attachment::legacy).into_iter().collect()
    }

    /// 长轮询等请求所需的最短总超时，包含等待时间及网络余量。
    fn timeout_hint(&self) -> Option<Duration> {
        None
    }
}

pub(crate) fn validate_file(file: &InputFile) -> Result<()> {
    match file {
        InputFile::FileId(value) if value.is_empty() => Err(Error::InvalidParameter {
            message: "媒体 file_id 不能为空，请提供可复用文件标识符或本地文件",
        }),
        InputFile::Url(value) => {
            let url = reqwest::Url::parse(value).map_err(|_| Error::InvalidParameter {
                message: "远程媒体地址无效，请使用完整 HTTP/HTTPS URL",
            })?;
            if !matches!(url.scheme(), "http" | "https") || url.host_str().is_none() {
                return Err(Error::InvalidParameter {
                    message: "远程媒体地址必须使用 HTTP 或 HTTPS 并包含主机名",
                });
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

pub(crate) fn validate_caption(caption: Option<&str>, formatted: bool) -> Result<()> {
    if !formatted && caption.is_some_and(|text| text.chars().count() > 1024) {
        return Err(Error::InvalidParameter {
            message: "媒体说明不能超过 1024 个字符，请缩短说明文字",
        });
    }
    Ok(())
}

/// Telegram Bot API 方法名称。
/// 官方文档：<https://core.telegram.org/bots/api#available-methods>。
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
#[non_exhaustive]
pub enum Method {
    /// 添加贴纸目标设置。
    AddStickerToSet,
    /// 回答回调查询。
    AnswerCallbackQuery,
    /// 回答聊天加入请求查询。
    AnswerChatJoinRequestQuery,
    /// 回答访客查询。
    AnswerGuestQuery,
    /// 回答内联查询。
    AnswerInlineQuery,
    /// 回答预结账查询。
    AnswerPreCheckoutQuery,
    /// 回答配送查询。
    AnswerShippingQuery,
    /// 回答Web应用查询。
    AnswerWebAppQuery,
    /// 回答Widget查询。
    AnswerWidgetQuery,
    /// 批准聊天加入请求。
    ApproveChatJoinRequest,
    /// 批准建议邮政。
    ApproveSuggestedPost,
    /// 封禁聊天成员。
    BanChatMember,
    /// 封禁聊天发送者聊天。
    BanChatSenderChat,
    /// 关闭。
    Close,
    /// 关闭论坛话题。
    CloseForumTopic,
    /// 关闭常规论坛话题。
    CloseGeneralForumTopic,
    /// 转换礼物目标Stars。
    ConvertGiftToStars,
    /// 复制消息。
    CopyMessage,
    /// 复制消息。
    CopyMessages,
    /// 创建聊天邀请链接。
    CreateChatInviteLink,
    /// 创建聊天订阅邀请链接。
    CreateChatSubscriptionInviteLink,
    /// 创建论坛话题。
    CreateForumTopic,
    /// 创建发票链接。
    CreateInvoiceLink,
    /// 创建新贴纸集。
    CreateNewStickerSet,
    /// 拒绝聊天加入请求。
    DeclineChatJoinRequest,
    /// 拒绝建议邮政。
    DeclineSuggestedPost,
    /// 删除全部消息回应。
    DeleteAllMessageReactions,
    /// 删除商业账户礼物。
    DeleteBusinessAccountGift,
    /// 删除商业消息。
    DeleteBusinessMessages,
    /// 删除聊天图片。
    DeleteChatPhoto,
    /// 删除聊天贴纸集。
    DeleteChatStickerSet,
    /// 删除临时消息。
    DeleteEphemeralMessage,
    /// 删除论坛话题。
    DeleteForumTopic,
    /// 删除消息。
    DeleteMessage,
    /// 删除消息回应。
    DeleteMessageReaction,
    /// 删除消息。
    DeleteMessages,
    /// 删除机器人命令。
    DeleteMyCommands,
    /// 删除贴纸来源设置。
    DeleteStickerFromSet,
    /// 删除贴纸集。
    DeleteStickerSet,
    /// 删除故事。
    DeleteStory,
    /// 删除Webhook。
    DeleteWebhook,
    /// 编辑聊天邀请链接。
    EditChatInviteLink,
    /// 编辑聊天订阅邀请链接。
    EditChatSubscriptionInviteLink,
    /// 编辑临时消息媒体说明。
    EditEphemeralMessageCaption,
    /// 编辑临时消息媒体。
    EditEphemeralMessageMedia,
    /// 编辑临时消息回复标记。
    EditEphemeralMessageReplyMarkup,
    /// 编辑临时消息文本。
    EditEphemeralMessageText,
    /// 编辑论坛话题。
    EditForumTopic,
    /// 编辑常规论坛话题。
    EditGeneralForumTopic,
    /// 编辑消息媒体说明。
    EditMessageCaption,
    /// 编辑消息清单。
    EditMessageChecklist,
    /// 编辑消息实时位置。
    EditMessageLiveLocation,
    /// 编辑消息媒体。
    EditMessageMedia,
    /// 编辑消息回复标记。
    EditMessageReplyMarkup,
    /// 编辑消息文本。
    EditMessageText,
    /// 编辑消息Widget数据。
    EditMessageWidgetData,
    /// 编辑已分享Widget数据。
    EditSharedWidgetData,
    /// 编辑故事。
    EditStory,
    /// 编辑用户Stars订阅。
    EditUserStarSubscription,
    /// 导出聊天邀请链接。
    ExportChatInviteLink,
    /// 转发消息。
    ForwardMessage,
    /// 转发消息。
    ForwardMessages,
    /// 获取可用礼物。
    GetAvailableGifts,
    /// 获取商业账户礼物。
    GetBusinessAccountGifts,
    /// 获取商业账户Stars余额。
    GetBusinessAccountStarBalance,
    /// 获取商业连接。
    GetBusinessConnection,
    /// 获取聊天。
    GetChat,
    /// 获取聊天管理员。
    GetChatAdministrators,
    /// 获取聊天礼物。
    GetChatGifts,
    /// 获取聊天成员。
    GetChatMember,
    /// 获取聊天成员数量。
    GetChatMemberCount,
    /// 获取聊天菜单按钮。
    GetChatMenuButton,
    /// 获取聊天分享主题背景。
    GetChatShareThemeBackdrops,
    /// 获取自定义表情贴纸。
    GetCustomEmojiStickers,
    /// 获取文件。
    GetFile,
    /// 获取论坛话题图标贴纸。
    GetForumTopicIconStickers,
    /// 获取游戏最高分数。
    GetGameHighScores,
    /// 获取受管理机器人访问设置。
    GetManagedBotAccessSettings,
    /// 获取受管理机器人令牌。
    GetManagedBotToken,
    /// 获取当前机器人。
    GetMe,
    /// 获取机器人命令。
    GetMyCommands,
    /// 获取机器人默认管理员权限。
    GetMyDefaultAdministratorRights,
    /// 获取机器人描述。
    GetMyDescription,
    /// 获取机器人名称。
    GetMyName,
    /// 获取机器人简短描述。
    GetMyShortDescription,
    /// 获取机器人Stars余额。
    GetMyStarBalance,
    /// 获取Stars交易。
    GetStarTransactions,
    /// 获取贴纸集。
    GetStickerSet,
    /// 获取唯一礼物。
    GetUniqueGift,
    /// 获取更新。
    GetUpdates,
    /// 获取用户聊天助推。
    GetUserChatBoosts,
    /// 获取用户礼物。
    GetUserGifts,
    /// 获取用户个人聊天消息。
    GetUserPersonalChatMessages,
    /// 获取用户资料音频。
    GetUserProfileAudios,
    /// 获取用户资料图片。
    GetUserProfilePhotos,
    /// 获取Webhook信息。
    GetWebhookInfo,
    /// 礼物Premium订阅。
    GiftPremiumSubscription,
    /// 隐藏常规论坛话题。
    HideGeneralForumTopic,
    /// 离开聊天。
    LeaveChat,
    /// 退出退出。
    LogOut,
    /// 置顶聊天消息。
    PinChatMessage,
    /// 邮政故事。
    PostStory,
    /// 提升聊天成员。
    PromoteChatMember,
    /// 读取商业消息。
    ReadBusinessMessage,
    /// 退款Stars支付。
    RefundStarPayment,
    /// 移除商业账户资料图片。
    RemoveBusinessAccountProfilePhoto,
    /// 移除聊天认证。
    RemoveChatVerification,
    /// 移除机器人资料图片。
    RemoveMyProfilePhoto,
    /// 移除用户认证。
    RemoveUserVerification,
    /// 重开论坛话题。
    ReopenForumTopic,
    /// 重开常规论坛话题。
    ReopenGeneralForumTopic,
    /// 替换受管理机器人令牌。
    ReplaceManagedBotToken,
    /// 替换贴纸内设置。
    ReplaceStickerInSet,
    /// 转贴故事。
    RepostStory,
    /// 限制聊天成员。
    RestrictChatMember,
    /// 撤销聊天邀请链接。
    RevokeChatInviteLink,
    /// 保存预制内联消息。
    SavePreparedInlineMessage,
    /// 保存预制键盘按钮。
    SavePreparedKeyboardButton,
    /// 发送动画。
    SendAnimation,
    /// 发送音频。
    SendAudio,
    /// 发送聊天操作。
    SendChatAction,
    /// 发送聊天加入请求Web应用。
    SendChatJoinRequestWebApp,
    /// 发送清单。
    SendChecklist,
    /// 发送联系人。
    SendContact,
    /// 发送骰子。
    SendDice,
    /// 发送文档。
    SendDocument,
    /// 发送游戏。
    SendGame,
    /// 发送礼物。
    SendGift,
    /// 发送发票。
    SendInvoice,
    /// 发送实时图片。
    SendLivePhoto,
    /// 发送位置。
    SendLocation,
    /// 发送媒体群组。
    SendMediaGroup,
    /// 发送消息。
    SendMessage,
    /// 发送消息草稿。
    SendMessageDraft,
    /// 发送已支付媒体。
    SendPaidMedia,
    /// 发送图片。
    SendPhoto,
    /// 发送投票。
    SendPoll,
    /// 发送富文本消息。
    SendRichMessage,
    /// 发送富文本消息草稿。
    SendRichMessageDraft,
    /// 发送已分享Widget。
    SendSharedWidget,
    /// 发送贴纸。
    SendSticker,
    /// 发送场所。
    SendVenue,
    /// 发送视频。
    SendVideo,
    /// 发送视频短消息。
    SendVideoNote,
    /// 发送语音。
    SendVoice,
    /// 发送Widget。
    SendWidget,
    /// 设置商业账户简介。
    SetBusinessAccountBio,
    /// 设置商业账户礼物设置。
    SetBusinessAccountGiftSettings,
    /// 设置商业账户名称。
    SetBusinessAccountName,
    /// 设置商业账户资料图片。
    SetBusinessAccountProfilePhoto,
    /// 设置商业账户用户名。
    SetBusinessAccountUsername,
    /// 设置聊天管理员自定义标题。
    SetChatAdministratorCustomTitle,
    /// 设置聊天描述。
    SetChatDescription,
    /// 设置聊天成员标签。
    SetChatMemberTag,
    /// 设置聊天菜单按钮。
    SetChatMenuButton,
    /// 设置聊天权限。
    SetChatPermissions,
    /// 设置聊天图片。
    SetChatPhoto,
    /// 设置聊天贴纸集。
    SetChatStickerSet,
    /// 设置聊天标题。
    SetChatTitle,
    /// 设置自定义表情贴纸集缩略图。
    SetCustomEmojiStickerSetThumbnail,
    /// 设置游戏分数。
    SetGameScore,
    /// 设置受管理机器人访问设置。
    SetManagedBotAccessSettings,
    /// 设置消息回应。
    SetMessageReaction,
    /// 设置机器人命令。
    SetMyCommands,
    /// 设置机器人默认管理员权限。
    SetMyDefaultAdministratorRights,
    /// 设置机器人描述。
    SetMyDescription,
    /// 设置机器人名称。
    SetMyName,
    /// 设置机器人资料图片。
    SetMyProfilePhoto,
    /// 设置机器人设置。
    SetMySettings,
    /// 设置机器人简短描述。
    SetMyShortDescription,
    /// 设置Passport数据错误。
    SetPassportDataErrors,
    /// 设置贴纸表情列表。
    SetStickerEmojiList,
    /// 设置贴纸关键词。
    SetStickerKeywords,
    /// 设置贴纸蒙版位置。
    SetStickerMaskPosition,
    /// 设置贴纸位置内设置。
    SetStickerPositionInSet,
    /// 设置贴纸集缩略图。
    SetStickerSetThumbnail,
    /// 设置贴纸集标题。
    SetStickerSetTitle,
    /// 设置用户表情状态。
    SetUserEmojiStatus,
    /// 设置Webhook。
    SetWebhook,
    /// 停止消息实时位置。
    StopMessageLiveLocation,
    /// 停止投票。
    StopPoll,
    /// 转移商业账户Stars。
    TransferBusinessAccountStars,
    /// 转移礼物。
    TransferGift,
    /// 解封聊天成员。
    UnbanChatMember,
    /// 解封聊天发送者聊天。
    UnbanChatSenderChat,
    /// 显示常规论坛话题。
    UnhideGeneralForumTopic,
    /// 取消置顶全部聊天消息。
    UnpinAllChatMessages,
    /// 取消置顶全部论坛话题消息。
    UnpinAllForumTopicMessages,
    /// 取消置顶全部常规论坛话题消息。
    UnpinAllGeneralForumTopicMessages,
    /// 取消置顶聊天消息。
    UnpinChatMessage,
    /// 升级礼物。
    UpgradeGift,
    /// 上传贴纸文件。
    UploadStickerFile,
    /// 认证聊天。
    VerifyChat,
    /// 认证用户。
    VerifyUser,
    /// 自定义。
    Custom(&'static str),
}

impl Method {
    /// 返回该方法在 Telegram HTTP 路径中的名称。
    /// 官方文档：<https://core.telegram.org/bots/api#available-methods>。
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::AddStickerToSet => "addStickerToSet",
            Self::AnswerCallbackQuery => "answerCallbackQuery",
            Self::AnswerChatJoinRequestQuery => "answerChatJoinRequestQuery",
            Self::AnswerGuestQuery => "answerGuestQuery",
            Self::AnswerInlineQuery => "answerInlineQuery",
            Self::AnswerPreCheckoutQuery => "answerPreCheckoutQuery",
            Self::AnswerShippingQuery => "answerShippingQuery",
            Self::AnswerWebAppQuery => "answerWebAppQuery",
            Self::AnswerWidgetQuery => "answerWidgetQuery",
            Self::ApproveChatJoinRequest => "approveChatJoinRequest",
            Self::ApproveSuggestedPost => "approveSuggestedPost",
            Self::BanChatMember => "banChatMember",
            Self::BanChatSenderChat => "banChatSenderChat",
            Self::Close => "close",
            Self::CloseForumTopic => "closeForumTopic",
            Self::CloseGeneralForumTopic => "closeGeneralForumTopic",
            Self::ConvertGiftToStars => "convertGiftToStars",
            Self::CopyMessage => "copyMessage",
            Self::CopyMessages => "copyMessages",
            Self::CreateChatInviteLink => "createChatInviteLink",
            Self::CreateChatSubscriptionInviteLink => "createChatSubscriptionInviteLink",
            Self::CreateForumTopic => "createForumTopic",
            Self::CreateInvoiceLink => "createInvoiceLink",
            Self::CreateNewStickerSet => "createNewStickerSet",
            Self::DeclineChatJoinRequest => "declineChatJoinRequest",
            Self::DeclineSuggestedPost => "declineSuggestedPost",
            Self::DeleteAllMessageReactions => "deleteAllMessageReactions",
            Self::DeleteBusinessAccountGift => "deleteBusinessAccountGift",
            Self::DeleteBusinessMessages => "deleteBusinessMessages",
            Self::DeleteChatPhoto => "deleteChatPhoto",
            Self::DeleteChatStickerSet => "deleteChatStickerSet",
            Self::DeleteEphemeralMessage => "deleteEphemeralMessage",
            Self::DeleteForumTopic => "deleteForumTopic",
            Self::DeleteMessage => "deleteMessage",
            Self::DeleteMessageReaction => "deleteMessageReaction",
            Self::DeleteMessages => "deleteMessages",
            Self::DeleteMyCommands => "deleteMyCommands",
            Self::DeleteStickerFromSet => "deleteStickerFromSet",
            Self::DeleteStickerSet => "deleteStickerSet",
            Self::DeleteStory => "deleteStory",
            Self::DeleteWebhook => "deleteWebhook",
            Self::EditChatInviteLink => "editChatInviteLink",
            Self::EditChatSubscriptionInviteLink => "editChatSubscriptionInviteLink",
            Self::EditEphemeralMessageCaption => "editEphemeralMessageCaption",
            Self::EditEphemeralMessageMedia => "editEphemeralMessageMedia",
            Self::EditEphemeralMessageReplyMarkup => "editEphemeralMessageReplyMarkup",
            Self::EditEphemeralMessageText => "editEphemeralMessageText",
            Self::EditForumTopic => "editForumTopic",
            Self::EditGeneralForumTopic => "editGeneralForumTopic",
            Self::EditMessageCaption => "editMessageCaption",
            Self::EditMessageChecklist => "editMessageChecklist",
            Self::EditMessageLiveLocation => "editMessageLiveLocation",
            Self::EditMessageMedia => "editMessageMedia",
            Self::EditMessageReplyMarkup => "editMessageReplyMarkup",
            Self::EditMessageText => "editMessageText",
            Self::EditMessageWidgetData => "editMessageWidgetData",
            Self::EditSharedWidgetData => "editSharedWidgetData",
            Self::EditStory => "editStory",
            Self::EditUserStarSubscription => "editUserStarSubscription",
            Self::ExportChatInviteLink => "exportChatInviteLink",
            Self::ForwardMessage => "forwardMessage",
            Self::ForwardMessages => "forwardMessages",
            Self::GetAvailableGifts => "getAvailableGifts",
            Self::GetBusinessAccountGifts => "getBusinessAccountGifts",
            Self::GetBusinessAccountStarBalance => "getBusinessAccountStarBalance",
            Self::GetBusinessConnection => "getBusinessConnection",
            Self::GetChat => "getChat",
            Self::GetChatAdministrators => "getChatAdministrators",
            Self::GetChatGifts => "getChatGifts",
            Self::GetChatMember => "getChatMember",
            Self::GetChatMemberCount => "getChatMemberCount",
            Self::GetChatMenuButton => "getChatMenuButton",
            Self::GetChatShareThemeBackdrops => "getChatShareThemeBackdrops",
            Self::GetCustomEmojiStickers => "getCustomEmojiStickers",
            Self::GetFile => "getFile",
            Self::GetForumTopicIconStickers => "getForumTopicIconStickers",
            Self::GetGameHighScores => "getGameHighScores",
            Self::GetManagedBotAccessSettings => "getManagedBotAccessSettings",
            Self::GetManagedBotToken => "getManagedBotToken",
            Self::GetMe => "getMe",
            Self::GetMyCommands => "getMyCommands",
            Self::GetMyDefaultAdministratorRights => "getMyDefaultAdministratorRights",
            Self::GetMyDescription => "getMyDescription",
            Self::GetMyName => "getMyName",
            Self::GetMyShortDescription => "getMyShortDescription",
            Self::GetMyStarBalance => "getMyStarBalance",
            Self::GetStarTransactions => "getStarTransactions",
            Self::GetStickerSet => "getStickerSet",
            Self::GetUniqueGift => "getUniqueGift",
            Self::GetUpdates => "getUpdates",
            Self::GetUserChatBoosts => "getUserChatBoosts",
            Self::GetUserGifts => "getUserGifts",
            Self::GetUserPersonalChatMessages => "getUserPersonalChatMessages",
            Self::GetUserProfileAudios => "getUserProfileAudios",
            Self::GetUserProfilePhotos => "getUserProfilePhotos",
            Self::GetWebhookInfo => "getWebhookInfo",
            Self::GiftPremiumSubscription => "giftPremiumSubscription",
            Self::HideGeneralForumTopic => "hideGeneralForumTopic",
            Self::LeaveChat => "leaveChat",
            Self::LogOut => "logOut",
            Self::PinChatMessage => "pinChatMessage",
            Self::PostStory => "postStory",
            Self::PromoteChatMember => "promoteChatMember",
            Self::ReadBusinessMessage => "readBusinessMessage",
            Self::RefundStarPayment => "refundStarPayment",
            Self::RemoveBusinessAccountProfilePhoto => "removeBusinessAccountProfilePhoto",
            Self::RemoveChatVerification => "removeChatVerification",
            Self::RemoveMyProfilePhoto => "removeMyProfilePhoto",
            Self::RemoveUserVerification => "removeUserVerification",
            Self::ReopenForumTopic => "reopenForumTopic",
            Self::ReopenGeneralForumTopic => "reopenGeneralForumTopic",
            Self::ReplaceManagedBotToken => "replaceManagedBotToken",
            Self::ReplaceStickerInSet => "replaceStickerInSet",
            Self::RepostStory => "repostStory",
            Self::RestrictChatMember => "restrictChatMember",
            Self::RevokeChatInviteLink => "revokeChatInviteLink",
            Self::SavePreparedInlineMessage => "savePreparedInlineMessage",
            Self::SavePreparedKeyboardButton => "savePreparedKeyboardButton",
            Self::SendAnimation => "sendAnimation",
            Self::SendAudio => "sendAudio",
            Self::SendChatAction => "sendChatAction",
            Self::SendChatJoinRequestWebApp => "sendChatJoinRequestWebApp",
            Self::SendChecklist => "sendChecklist",
            Self::SendContact => "sendContact",
            Self::SendDice => "sendDice",
            Self::SendDocument => "sendDocument",
            Self::SendGame => "sendGame",
            Self::SendGift => "sendGift",
            Self::SendInvoice => "sendInvoice",
            Self::SendLivePhoto => "sendLivePhoto",
            Self::SendLocation => "sendLocation",
            Self::SendMediaGroup => "sendMediaGroup",
            Self::SendMessage => "sendMessage",
            Self::SendMessageDraft => "sendMessageDraft",
            Self::SendPaidMedia => "sendPaidMedia",
            Self::SendPhoto => "sendPhoto",
            Self::SendPoll => "sendPoll",
            Self::SendRichMessage => "sendRichMessage",
            Self::SendRichMessageDraft => "sendRichMessageDraft",
            Self::SendSharedWidget => "sendSharedWidget",
            Self::SendSticker => "sendSticker",
            Self::SendVenue => "sendVenue",
            Self::SendVideo => "sendVideo",
            Self::SendVideoNote => "sendVideoNote",
            Self::SendVoice => "sendVoice",
            Self::SendWidget => "sendWidget",
            Self::SetBusinessAccountBio => "setBusinessAccountBio",
            Self::SetBusinessAccountGiftSettings => "setBusinessAccountGiftSettings",
            Self::SetBusinessAccountName => "setBusinessAccountName",
            Self::SetBusinessAccountProfilePhoto => "setBusinessAccountProfilePhoto",
            Self::SetBusinessAccountUsername => "setBusinessAccountUsername",
            Self::SetChatAdministratorCustomTitle => "setChatAdministratorCustomTitle",
            Self::SetChatDescription => "setChatDescription",
            Self::SetChatMemberTag => "setChatMemberTag",
            Self::SetChatMenuButton => "setChatMenuButton",
            Self::SetChatPermissions => "setChatPermissions",
            Self::SetChatPhoto => "setChatPhoto",
            Self::SetChatStickerSet => "setChatStickerSet",
            Self::SetChatTitle => "setChatTitle",
            Self::SetCustomEmojiStickerSetThumbnail => "setCustomEmojiStickerSetThumbnail",
            Self::SetGameScore => "setGameScore",
            Self::SetManagedBotAccessSettings => "setManagedBotAccessSettings",
            Self::SetMessageReaction => "setMessageReaction",
            Self::SetMyCommands => "setMyCommands",
            Self::SetMyDefaultAdministratorRights => "setMyDefaultAdministratorRights",
            Self::SetMyDescription => "setMyDescription",
            Self::SetMyName => "setMyName",
            Self::SetMyProfilePhoto => "setMyProfilePhoto",
            Self::SetMySettings => "setMySettings",
            Self::SetMyShortDescription => "setMyShortDescription",
            Self::SetPassportDataErrors => "setPassportDataErrors",
            Self::SetStickerEmojiList => "setStickerEmojiList",
            Self::SetStickerKeywords => "setStickerKeywords",
            Self::SetStickerMaskPosition => "setStickerMaskPosition",
            Self::SetStickerPositionInSet => "setStickerPositionInSet",
            Self::SetStickerSetThumbnail => "setStickerSetThumbnail",
            Self::SetStickerSetTitle => "setStickerSetTitle",
            Self::SetUserEmojiStatus => "setUserEmojiStatus",
            Self::SetWebhook => "setWebhook",
            Self::StopMessageLiveLocation => "stopMessageLiveLocation",
            Self::StopPoll => "stopPoll",
            Self::TransferBusinessAccountStars => "transferBusinessAccountStars",
            Self::TransferGift => "transferGift",
            Self::UnbanChatMember => "unbanChatMember",
            Self::UnbanChatSenderChat => "unbanChatSenderChat",
            Self::UnhideGeneralForumTopic => "unhideGeneralForumTopic",
            Self::UnpinAllChatMessages => "unpinAllChatMessages",
            Self::UnpinAllForumTopicMessages => "unpinAllForumTopicMessages",
            Self::UnpinAllGeneralForumTopicMessages => "unpinAllGeneralForumTopicMessages",
            Self::UnpinChatMessage => "unpinChatMessage",
            Self::UpgradeGift => "upgradeGift",
            Self::UploadStickerFile => "uploadStickerFile",
            Self::VerifyChat => "verifyChat",
            Self::VerifyUser => "verifyUser",
            Self::Custom(name) => name,
        }
    }
}

mod bot;
pub use bot::*;
mod business;
pub use business::*;
mod chats;
pub use chats::*;
mod games;
pub use games::*;
mod gifts;
pub use gifts::*;
mod inline;
pub use inline::*;
mod media;
pub use media::*;
mod messages;
pub use messages::*;
mod passport;
pub use passport::*;
mod payments;
pub use payments::*;
mod rich;
pub use rich::*;
mod stickers;
pub use stickers::*;
mod stories;
pub use stories::*;
pub(crate) mod updates;
pub use updates::*;
mod widgets;
pub use widgets::*;

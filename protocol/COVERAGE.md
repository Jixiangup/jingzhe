# Bot API 10.5 覆盖表

由 `tools/generate_bot_api.py` 从审阅后的官方快照生成。来源：https://core.telegram.org/bots/api，核对日期：2026-11-27。

完整入口为 `jingzhe::api`：194 个方法、997 个参数、426 个类型和 1992 个字段。根命名空间保留原有便捷 API。覆盖表示协议建模和线格式测试，业务权限与条件约束由 Telegram 校验；未执行真实服务端到端验证。

## 方法

每行参数为全部官方参数，`*` 表示官方表格标为必填。条件必填关系请查看该方法的官方文档。无必填参数的请求使用 `new()`，其余请求按官方顺序向 `new(...)` 传入必填参数。

| 方法 | Rust 请求 | 成功结果 | 全部参数 |
| --- | --- | --- | --- |
| [addStickerToSet](https://core.telegram.org/bots/api#addstickertoset) | `api::AddStickerToSet` | True | `user_id*`, `name*`, `sticker*` |
| [answerCallbackQuery](https://core.telegram.org/bots/api#answercallbackquery) | `api::AnswerCallbackQuery` | True | `callback_query_id*`, `text`, `show_alert`, `url`, `cache_time` |
| [answerChatJoinRequestQuery](https://core.telegram.org/bots/api#answerchatjoinrequestquery) | `api::AnswerChatJoinRequestQuery` | True | `chat_join_request_query_id*`, `result*` |
| [answerGuestQuery](https://core.telegram.org/bots/api#answerguestquery) | `api::AnswerGuestQuery` | SentGuestMessage | `guest_query_id*`, `result*` |
| [answerInlineQuery](https://core.telegram.org/bots/api#answerinlinequery) | `api::AnswerInlineQuery` | True | `inline_query_id*`, `results*`, `cache_time`, `is_personal`, `next_offset`, `button` |
| [answerPreCheckoutQuery](https://core.telegram.org/bots/api#answerprecheckoutquery) | `api::AnswerPreCheckoutQuery` | True | `pre_checkout_query_id*`, `ok*`, `error_message` |
| [answerShippingQuery](https://core.telegram.org/bots/api#answershippingquery) | `api::AnswerShippingQuery` | True | `shipping_query_id*`, `ok*`, `shipping_options`, `error_message` |
| [answerWebAppQuery](https://core.telegram.org/bots/api#answerwebappquery) | `api::AnswerWebAppQuery` | SentWebAppMessage | `web_app_query_id*`, `result*` |
| [answerWidgetQuery](https://core.telegram.org/bots/api#answerwidgetquery) | `api::AnswerWidgetQuery` | True | `widget_query_id*`, `data` |
| [approveChatJoinRequest](https://core.telegram.org/bots/api#approvechatjoinrequest) | `api::ApproveChatJoinRequest` | True | `chat_id*`, `user_id*` |
| [approveSuggestedPost](https://core.telegram.org/bots/api#approvesuggestedpost) | `api::ApproveSuggestedPost` | True | `chat_id*`, `message_id*`, `send_date` |
| [banChatMember](https://core.telegram.org/bots/api#banchatmember) | `api::BanChatMember` | True | `chat_id*`, `user_id*`, `until_date`, `revoke_messages` |
| [banChatSenderChat](https://core.telegram.org/bots/api#banchatsenderchat) | `api::BanChatSenderChat` | True | `chat_id*`, `sender_chat_id*` |
| [close](https://core.telegram.org/bots/api#close) | `api::Close` | True | 无 |
| [closeForumTopic](https://core.telegram.org/bots/api#closeforumtopic) | `api::CloseForumTopic` | True | `chat_id*`, `message_thread_id*` |
| [closeGeneralForumTopic](https://core.telegram.org/bots/api#closegeneralforumtopic) | `api::CloseGeneralForumTopic` | True | `chat_id*` |
| [convertGiftToStars](https://core.telegram.org/bots/api#convertgifttostars) | `api::ConvertGiftToStars` | True | `business_connection_id*`, `owned_gift_id*` |
| [copyMessage](https://core.telegram.org/bots/api#copymessage) | `api::CopyMessage` | MessageId | `chat_id*`, `message_thread_id`, `direct_messages_topic_id`, `from_chat_id*`, `message_id*`, `video_start_timestamp`, `caption`, `parse_mode`, `caption_entities`, `show_caption_above_media`, `disable_notification`, `protect_content`, `allow_paid_broadcast`, `message_effect_id`, `suggested_post_parameters`, `reply_parameters`, `reply_markup` |
| [copyMessages](https://core.telegram.org/bots/api#copymessages) | `api::CopyMessages` | Array of MessageId | `chat_id*`, `message_thread_id`, `direct_messages_topic_id`, `from_chat_id*`, `message_ids*`, `disable_notification`, `protect_content`, `remove_caption` |
| [createChatInviteLink](https://core.telegram.org/bots/api#createchatinvitelink) | `api::CreateChatInviteLink` | ChatInviteLink | `chat_id*`, `name`, `expire_date`, `member_limit`, `creates_join_request` |
| [createChatSubscriptionInviteLink](https://core.telegram.org/bots/api#createchatsubscriptioninvitelink) | `api::CreateChatSubscriptionInviteLink` | ChatInviteLink | `chat_id*`, `name`, `subscription_period*`, `subscription_price*` |
| [createForumTopic](https://core.telegram.org/bots/api#createforumtopic) | `api::CreateForumTopic` | ForumTopic | `chat_id*`, `name*`, `icon_color`, `icon_custom_emoji_id` |
| [createInvoiceLink](https://core.telegram.org/bots/api#createinvoicelink) | `api::CreateInvoiceLink` | String | `business_connection_id`, `title*`, `description*`, `payload*`, `provider_token`, `currency*`, `prices*`, `subscription_period`, `max_tip_amount`, `suggested_tip_amounts`, `provider_data`, `photo_url`, `photo_size`, `photo_width`, `photo_height`, `need_name`, `need_phone_number`, `need_email`, `need_shipping_address`, `send_phone_number_to_provider`, `send_email_to_provider`, `is_flexible` |
| [createNewStickerSet](https://core.telegram.org/bots/api#createnewstickerset) | `api::CreateNewStickerSet` | True | `user_id*`, `name*`, `title*`, `stickers*`, `sticker_type`, `needs_repainting` |
| [declineChatJoinRequest](https://core.telegram.org/bots/api#declinechatjoinrequest) | `api::DeclineChatJoinRequest` | True | `chat_id*`, `user_id*` |
| [declineSuggestedPost](https://core.telegram.org/bots/api#declinesuggestedpost) | `api::DeclineSuggestedPost` | True | `chat_id*`, `message_id*`, `comment` |
| [deleteAllMessageReactions](https://core.telegram.org/bots/api#deleteallmessagereactions) | `api::DeleteAllMessageReactions` | True | `chat_id*`, `user_id`, `actor_chat_id` |
| [deleteBusinessAccountGift](https://core.telegram.org/bots/api#deletebusinessaccountgift) | `api::DeleteBusinessAccountGift` | True | `business_connection_id*`, `owned_gift_id*` |
| [deleteBusinessMessages](https://core.telegram.org/bots/api#deletebusinessmessages) | `api::DeleteBusinessMessages` | True | `business_connection_id*`, `message_ids*` |
| [deleteChatPhoto](https://core.telegram.org/bots/api#deletechatphoto) | `api::DeleteChatPhoto` | True | `chat_id*` |
| [deleteChatStickerSet](https://core.telegram.org/bots/api#deletechatstickerset) | `api::DeleteChatStickerSet` | True | `chat_id*` |
| [deleteEphemeralMessage](https://core.telegram.org/bots/api#deleteephemeralmessage) | `api::DeleteEphemeralMessage` | True | `chat_id*`, `receiver_user_id*`, `ephemeral_message_id*` |
| [deleteForumTopic](https://core.telegram.org/bots/api#deleteforumtopic) | `api::DeleteForumTopic` | True | `chat_id*`, `message_thread_id*` |
| [deleteMessage](https://core.telegram.org/bots/api#deletemessage) | `api::DeleteMessage` | True | `chat_id*`, `message_id*` |
| [deleteMessageReaction](https://core.telegram.org/bots/api#deletemessagereaction) | `api::DeleteMessageReaction` | True | `chat_id*`, `message_id*`, `user_id`, `actor_chat_id` |
| [deleteMessages](https://core.telegram.org/bots/api#deletemessages) | `api::DeleteMessages` | True | `chat_id*`, `message_ids*` |
| [deleteMyCommands](https://core.telegram.org/bots/api#deletemycommands) | `api::DeleteMyCommands` | True | `scope`, `language_code` |
| [deleteStickerFromSet](https://core.telegram.org/bots/api#deletestickerfromset) | `api::DeleteStickerFromSet` | True | `sticker*` |
| [deleteStickerSet](https://core.telegram.org/bots/api#deletestickerset) | `api::DeleteStickerSet` | True | `name*` |
| [deleteStory](https://core.telegram.org/bots/api#deletestory) | `api::DeleteStory` | True | `business_connection_id*`, `story_id*` |
| [deleteWebhook](https://core.telegram.org/bots/api#deletewebhook) | `api::DeleteWebhook` | True | `drop_pending_updates` |
| [editChatInviteLink](https://core.telegram.org/bots/api#editchatinvitelink) | `api::EditChatInviteLink` | ChatInviteLink | `chat_id*`, `invite_link*`, `name`, `expire_date`, `member_limit`, `creates_join_request` |
| [editChatSubscriptionInviteLink](https://core.telegram.org/bots/api#editchatsubscriptioninvitelink) | `api::EditChatSubscriptionInviteLink` | ChatInviteLink | `chat_id*`, `invite_link*`, `name` |
| [editEphemeralMessageCaption](https://core.telegram.org/bots/api#editephemeralmessagecaption) | `api::EditEphemeralMessageCaption` | True | `chat_id*`, `receiver_user_id*`, `ephemeral_message_id*`, `caption`, `parse_mode`, `caption_entities`, `show_caption_above_media`, `reply_markup` |
| [editEphemeralMessageMedia](https://core.telegram.org/bots/api#editephemeralmessagemedia) | `api::EditEphemeralMessageMedia` | True | `chat_id*`, `receiver_user_id*`, `ephemeral_message_id*`, `media*`, `reply_markup` |
| [editEphemeralMessageReplyMarkup](https://core.telegram.org/bots/api#editephemeralmessagereplymarkup) | `api::EditEphemeralMessageReplyMarkup` | True | `chat_id*`, `receiver_user_id*`, `ephemeral_message_id*`, `reply_markup` |
| [editEphemeralMessageText](https://core.telegram.org/bots/api#editephemeralmessagetext) | `api::EditEphemeralMessageText` | True | `chat_id*`, `receiver_user_id*`, `ephemeral_message_id*`, `text`, `parse_mode`, `entities`, `rich_message`, `link_preview_options`, `reply_markup` |
| [editForumTopic](https://core.telegram.org/bots/api#editforumtopic) | `api::EditForumTopic` | True | `chat_id*`, `message_thread_id*`, `name`, `icon_custom_emoji_id` |
| [editGeneralForumTopic](https://core.telegram.org/bots/api#editgeneralforumtopic) | `api::EditGeneralForumTopic` | True | `chat_id*`, `name*` |
| [editMessageCaption](https://core.telegram.org/bots/api#editmessagecaption) | `api::EditMessageCaption` | Message or True | `business_connection_id`, `chat_id`, `message_id`, `inline_message_id`, `caption`, `parse_mode`, `caption_entities`, `show_caption_above_media`, `reply_markup` |
| [editMessageChecklist](https://core.telegram.org/bots/api#editmessagechecklist) | `api::EditMessageChecklist` | Message | `business_connection_id*`, `chat_id*`, `message_id*`, `checklist*`, `reply_markup` |
| [editMessageLiveLocation](https://core.telegram.org/bots/api#editmessagelivelocation) | `api::EditMessageLiveLocation` | Message or True | `business_connection_id`, `chat_id`, `message_id`, `inline_message_id`, `latitude*`, `longitude*`, `live_period`, `horizontal_accuracy`, `heading`, `proximity_alert_radius`, `reply_markup` |
| [editMessageMedia](https://core.telegram.org/bots/api#editmessagemedia) | `api::EditMessageMedia` | Message or True | `business_connection_id`, `chat_id`, `message_id`, `inline_message_id`, `media*`, `reply_markup` |
| [editMessageReplyMarkup](https://core.telegram.org/bots/api#editmessagereplymarkup) | `api::EditMessageReplyMarkup` | Message or True | `business_connection_id`, `chat_id`, `message_id`, `inline_message_id`, `reply_markup` |
| [editMessageText](https://core.telegram.org/bots/api#editmessagetext) | `api::EditMessageText` | Message or True | `business_connection_id`, `chat_id`, `message_id`, `inline_message_id`, `text`, `parse_mode`, `entities`, `link_preview_options`, `rich_message`, `reply_markup` |
| [editMessageWidgetData](https://core.telegram.org/bots/api#editmessagewidgetdata) | `api::EditMessageWidgetData` | True | `chat_id`, `message_id`, `inline_message_id`, `public_data`, `chat_data` |
| [editSharedWidgetData](https://core.telegram.org/bots/api#editsharedwidgetdata) | `api::EditSharedWidgetData` | True | `widget_id*`, `public_data*`, `cache_time` |
| [editStory](https://core.telegram.org/bots/api#editstory) | `api::EditStory` | Story | `business_connection_id*`, `story_id*`, `content*`, `caption`, `parse_mode`, `caption_entities`, `areas` |
| [editUserStarSubscription](https://core.telegram.org/bots/api#edituserstarsubscription) | `api::EditUserStarSubscription` | True | `user_id*`, `telegram_payment_charge_id*`, `is_canceled*` |
| [exportChatInviteLink](https://core.telegram.org/bots/api#exportchatinvitelink) | `api::ExportChatInviteLink` | String | `chat_id*` |
| [forwardMessage](https://core.telegram.org/bots/api#forwardmessage) | `api::ForwardMessage` | Message | `chat_id*`, `message_thread_id`, `direct_messages_topic_id`, `from_chat_id*`, `video_start_timestamp`, `disable_notification`, `protect_content`, `message_effect_id`, `suggested_post_parameters`, `message_id*` |
| [forwardMessages](https://core.telegram.org/bots/api#forwardmessages) | `api::ForwardMessages` | Array of MessageId | `chat_id*`, `message_thread_id`, `direct_messages_topic_id`, `from_chat_id*`, `message_ids*`, `disable_notification`, `protect_content` |
| [getAvailableGifts](https://core.telegram.org/bots/api#getavailablegifts) | `api::GetAvailableGifts` | Gifts | 无 |
| [getBusinessAccountGifts](https://core.telegram.org/bots/api#getbusinessaccountgifts) | `api::GetBusinessAccountGifts` | OwnedGifts | `business_connection_id*`, `exclude_unsaved`, `exclude_saved`, `exclude_unlimited`, `exclude_limited_upgradable`, `exclude_limited_non_upgradable`, `exclude_unique`, `exclude_from_blockchain`, `sort_by_price`, `offset`, `limit` |
| [getBusinessAccountStarBalance](https://core.telegram.org/bots/api#getbusinessaccountstarbalance) | `api::GetBusinessAccountStarBalance` | StarAmount | `business_connection_id*` |
| [getBusinessConnection](https://core.telegram.org/bots/api#getbusinessconnection) | `api::GetBusinessConnection` | BusinessConnection | `business_connection_id*` |
| [getChat](https://core.telegram.org/bots/api#getchat) | `api::GetChat` | ChatFullInfo | `chat_id*` |
| [getChatAdministrators](https://core.telegram.org/bots/api#getchatadministrators) | `api::GetChatAdministrators` | Array of ChatMember | `chat_id*`, `return_bots` |
| [getChatGifts](https://core.telegram.org/bots/api#getchatgifts) | `api::GetChatGifts` | OwnedGifts | `chat_id*`, `exclude_unsaved`, `exclude_saved`, `exclude_unlimited`, `exclude_limited_upgradable`, `exclude_limited_non_upgradable`, `exclude_from_blockchain`, `exclude_unique`, `sort_by_price`, `offset`, `limit` |
| [getChatMember](https://core.telegram.org/bots/api#getchatmember) | `api::GetChatMember` | ChatMember | `chat_id*`, `user_id*` |
| [getChatMemberCount](https://core.telegram.org/bots/api#getchatmembercount) | `api::GetChatMemberCount` | Integer | `chat_id*` |
| [getChatMenuButton](https://core.telegram.org/bots/api#getchatmenubutton) | `api::GetChatMenuButton` | MenuButton | `chat_id` |
| [getChatShareThemeBackdrops](https://core.telegram.org/bots/api#getchatsharethemebackdrops) | `api::GetChatShareThemeBackdrops` | ChatShareThemeBackdrops | 无 |
| [getCustomEmojiStickers](https://core.telegram.org/bots/api#getcustomemojistickers) | `api::GetCustomEmojiStickers` | Array of Sticker | `custom_emoji_ids*` |
| [getFile](https://core.telegram.org/bots/api#getfile) | `api::GetFile` | File | `file_id*` |
| [getForumTopicIconStickers](https://core.telegram.org/bots/api#getforumtopiciconstickers) | `api::GetForumTopicIconStickers` | Array of Sticker | 无 |
| [getGameHighScores](https://core.telegram.org/bots/api#getgamehighscores) | `api::GetGameHighScores` | Array of GameHighScore | `user_id*`, `chat_id`, `message_id`, `inline_message_id` |
| [getManagedBotAccessSettings](https://core.telegram.org/bots/api#getmanagedbotaccesssettings) | `api::GetManagedBotAccessSettings` | BotAccessSettings | `user_id*` |
| [getManagedBotToken](https://core.telegram.org/bots/api#getmanagedbottoken) | `api::GetManagedBotToken` | String | `user_id*` |
| [getMe](https://core.telegram.org/bots/api#getme) | `api::GetMe` | BotFullInfo | 无 |
| [getMyCommands](https://core.telegram.org/bots/api#getmycommands) | `api::GetMyCommands` | Array of BotCommand | `scope`, `language_code` |
| [getMyDefaultAdministratorRights](https://core.telegram.org/bots/api#getmydefaultadministratorrights) | `api::GetMyDefaultAdministratorRights` | ChatAdministratorRights | `for_channels` |
| [getMyDescription](https://core.telegram.org/bots/api#getmydescription) | `api::GetMyDescription` | BotDescription | `language_code` |
| [getMyName](https://core.telegram.org/bots/api#getmyname) | `api::GetMyName` | BotName | `language_code` |
| [getMyShortDescription](https://core.telegram.org/bots/api#getmyshortdescription) | `api::GetMyShortDescription` | BotShortDescription | `language_code` |
| [getMyStarBalance](https://core.telegram.org/bots/api#getmystarbalance) | `api::GetMyStarBalance` | StarAmount | 无 |
| [getStarTransactions](https://core.telegram.org/bots/api#getstartransactions) | `api::GetStarTransactions` | StarTransactions | `offset`, `limit` |
| [getStickerSet](https://core.telegram.org/bots/api#getstickerset) | `api::GetStickerSet` | StickerSet | `name*` |
| [getUniqueGift](https://core.telegram.org/bots/api#getuniquegift) | `api::GetUniqueGift` | UniqueGift | `name*` |
| [getUpdates](https://core.telegram.org/bots/api#getupdates) | `api::GetUpdates` | Array of Update | `offset`, `limit`, `timeout`, `allowed_updates` |
| [getUserChatBoosts](https://core.telegram.org/bots/api#getuserchatboosts) | `api::GetUserChatBoosts` | UserChatBoosts | `chat_id*`, `user_id*` |
| [getUserGifts](https://core.telegram.org/bots/api#getusergifts) | `api::GetUserGifts` | OwnedGifts | `user_id*`, `exclude_unlimited`, `exclude_limited_upgradable`, `exclude_limited_non_upgradable`, `exclude_from_blockchain`, `exclude_unique`, `sort_by_price`, `offset`, `limit` |
| [getUserPersonalChatMessages](https://core.telegram.org/bots/api#getuserpersonalchatmessages) | `api::GetUserPersonalChatMessages` | Array of Message | `user_id*`, `limit*` |
| [getUserProfileAudios](https://core.telegram.org/bots/api#getuserprofileaudios) | `api::GetUserProfileAudios` | UserProfileAudios | `user_id*`, `offset`, `limit` |
| [getUserProfilePhotos](https://core.telegram.org/bots/api#getuserprofilephotos) | `api::GetUserProfilePhotos` | UserProfilePhotos | `user_id*`, `offset`, `limit` |
| [getWebhookInfo](https://core.telegram.org/bots/api#getwebhookinfo) | `api::GetWebhookInfo` | WebhookInfo | 无 |
| [giftPremiumSubscription](https://core.telegram.org/bots/api#giftpremiumsubscription) | `api::GiftPremiumSubscription` | True | `user_id*`, `month_count*`, `star_count*`, `text`, `text_parse_mode`, `text_entities` |
| [hideGeneralForumTopic](https://core.telegram.org/bots/api#hidegeneralforumtopic) | `api::HideGeneralForumTopic` | True | `chat_id*` |
| [leaveChat](https://core.telegram.org/bots/api#leavechat) | `api::LeaveChat` | True | `chat_id*` |
| [logOut](https://core.telegram.org/bots/api#logout) | `api::LogOut` | True | 无 |
| [pinChatMessage](https://core.telegram.org/bots/api#pinchatmessage) | `api::PinChatMessage` | True | `business_connection_id`, `chat_id*`, `message_id*`, `disable_notification` |
| [postStory](https://core.telegram.org/bots/api#poststory) | `api::PostStory` | Story | `business_connection_id*`, `content*`, `active_period*`, `caption`, `parse_mode`, `caption_entities`, `areas`, `post_to_chat_page`, `protect_content` |
| [promoteChatMember](https://core.telegram.org/bots/api#promotechatmember) | `api::PromoteChatMember` | True | `chat_id*`, `user_id*`, `is_anonymous`, `can_manage_chat`, `can_delete_messages`, `can_manage_video_chats`, `can_restrict_members`, `can_promote_members`, `can_change_info`, `can_invite_users`, `can_post_stories`, `can_edit_stories`, `can_delete_stories`, `can_post_messages`, `can_edit_messages`, `can_pin_messages`, `can_manage_topics`, `can_manage_direct_messages`, `can_manage_tags`, `can_send_welcome_messages` |
| [readBusinessMessage](https://core.telegram.org/bots/api#readbusinessmessage) | `api::ReadBusinessMessage` | True | `business_connection_id*`, `chat_id*`, `message_id*` |
| [refundStarPayment](https://core.telegram.org/bots/api#refundstarpayment) | `api::RefundStarPayment` | True | `user_id*`, `telegram_payment_charge_id*` |
| [removeBusinessAccountProfilePhoto](https://core.telegram.org/bots/api#removebusinessaccountprofilephoto) | `api::RemoveBusinessAccountProfilePhoto` | True | `business_connection_id*`, `is_public` |
| [removeChatVerification](https://core.telegram.org/bots/api#removechatverification) | `api::RemoveChatVerification` | True | `chat_id*` |
| [removeMyProfilePhoto](https://core.telegram.org/bots/api#removemyprofilephoto) | `api::RemoveMyProfilePhoto` | True | 无 |
| [removeUserVerification](https://core.telegram.org/bots/api#removeuserverification) | `api::RemoveUserVerification` | True | `user_id*` |
| [reopenForumTopic](https://core.telegram.org/bots/api#reopenforumtopic) | `api::ReopenForumTopic` | True | `chat_id*`, `message_thread_id*` |
| [reopenGeneralForumTopic](https://core.telegram.org/bots/api#reopengeneralforumtopic) | `api::ReopenGeneralForumTopic` | True | `chat_id*` |
| [replaceManagedBotToken](https://core.telegram.org/bots/api#replacemanagedbottoken) | `api::ReplaceManagedBotToken` | String | `user_id*` |
| [replaceStickerInSet](https://core.telegram.org/bots/api#replacestickerinset) | `api::ReplaceStickerInSet` | True | `user_id*`, `name*`, `old_sticker*`, `sticker*` |
| [repostStory](https://core.telegram.org/bots/api#repoststory) | `api::RepostStory` | Story | `business_connection_id*`, `from_chat_id*`, `from_story_id*`, `active_period*`, `post_to_chat_page`, `protect_content` |
| [restrictChatMember](https://core.telegram.org/bots/api#restrictchatmember) | `api::RestrictChatMember` | True | `chat_id*`, `user_id*`, `permissions*`, `use_independent_chat_permissions`, `until_date` |
| [revokeChatInviteLink](https://core.telegram.org/bots/api#revokechatinvitelink) | `api::RevokeChatInviteLink` | ChatInviteLink | `chat_id*`, `invite_link*` |
| [savePreparedInlineMessage](https://core.telegram.org/bots/api#savepreparedinlinemessage) | `api::SavePreparedInlineMessage` | PreparedInlineMessage | `user_id*`, `result*`, `allow_user_chats`, `allow_bot_chats`, `allow_group_chats`, `allow_channel_chats` |
| [savePreparedKeyboardButton](https://core.telegram.org/bots/api#savepreparedkeyboardbutton) | `api::SavePreparedKeyboardButton` | PreparedKeyboardButton | `user_id*`, `button*` |
| [sendAnimation](https://core.telegram.org/bots/api#sendanimation) | `api::SendAnimation` | Message | `business_connection_id`, `chat_id`, `message_thread_id`, `direct_messages_topic_id`, `ephemeral_message_parameters`, `animation*`, `duration`, `width`, `height`, `thumbnail`, `caption`, `parse_mode`, `caption_entities`, `show_caption_above_media`, `has_spoiler`, `disable_notification`, `protect_content`, `allow_paid_broadcast`, `message_effect_id`, `suggested_post_parameters`, `reply_parameters`, `reply_markup` |
| [sendAudio](https://core.telegram.org/bots/api#sendaudio) | `api::SendAudio` | Message | `business_connection_id`, `chat_id`, `message_thread_id`, `direct_messages_topic_id`, `ephemeral_message_parameters`, `audio*`, `caption`, `parse_mode`, `caption_entities`, `duration`, `performer`, `title`, `thumbnail`, `disable_notification`, `protect_content`, `allow_paid_broadcast`, `message_effect_id`, `suggested_post_parameters`, `reply_parameters`, `reply_markup` |
| [sendChatAction](https://core.telegram.org/bots/api#sendchataction) | `api::SendChatAction` | True | `business_connection_id`, `chat_id*`, `message_thread_id`, `action*` |
| [sendChatJoinRequestWebApp](https://core.telegram.org/bots/api#sendchatjoinrequestwebapp) | `api::SendChatJoinRequestWebApp` | True | `chat_join_request_query_id*`, `web_app_url*` |
| [sendChecklist](https://core.telegram.org/bots/api#sendchecklist) | `api::SendChecklist` | Message | `business_connection_id*`, `chat_id*`, `checklist*`, `disable_notification`, `protect_content`, `message_effect_id`, `reply_parameters`, `reply_markup` |
| [sendContact](https://core.telegram.org/bots/api#sendcontact) | `api::SendContact` | Message | `business_connection_id`, `chat_id`, `message_thread_id`, `direct_messages_topic_id`, `ephemeral_message_parameters`, `phone_number*`, `first_name*`, `last_name`, `vcard`, `disable_notification`, `protect_content`, `allow_paid_broadcast`, `message_effect_id`, `suggested_post_parameters`, `reply_parameters`, `reply_markup` |
| [sendDice](https://core.telegram.org/bots/api#senddice) | `api::SendDice` | Message | `business_connection_id`, `chat_id*`, `message_thread_id`, `direct_messages_topic_id`, `emoji`, `disable_notification`, `protect_content`, `allow_paid_broadcast`, `message_effect_id`, `suggested_post_parameters`, `reply_parameters`, `reply_markup` |
| [sendDocument](https://core.telegram.org/bots/api#senddocument) | `api::SendDocument` | Message | `business_connection_id`, `chat_id`, `message_thread_id`, `direct_messages_topic_id`, `ephemeral_message_parameters`, `document*`, `thumbnail`, `caption`, `parse_mode`, `caption_entities`, `disable_content_type_detection`, `disable_notification`, `protect_content`, `allow_paid_broadcast`, `message_effect_id`, `suggested_post_parameters`, `reply_parameters`, `reply_markup` |
| [sendGame](https://core.telegram.org/bots/api#sendgame) | `api::SendGame` | Message | `business_connection_id`, `chat_id*`, `message_thread_id`, `game_short_name*`, `disable_notification`, `protect_content`, `allow_paid_broadcast`, `message_effect_id`, `reply_parameters`, `reply_markup` |
| [sendGift](https://core.telegram.org/bots/api#sendgift) | `api::SendGift` | True | `user_id`, `chat_id`, `gift_id*`, `pay_for_upgrade`, `text`, `text_parse_mode`, `text_entities` |
| [sendInvoice](https://core.telegram.org/bots/api#sendinvoice) | `api::SendInvoice` | Message | `chat_id*`, `message_thread_id`, `direct_messages_topic_id`, `title*`, `description*`, `payload*`, `provider_token`, `currency*`, `prices*`, `max_tip_amount`, `suggested_tip_amounts`, `start_parameter`, `provider_data`, `photo_url`, `photo_size`, `photo_width`, `photo_height`, `need_name`, `need_phone_number`, `need_email`, `need_shipping_address`, `send_phone_number_to_provider`, `send_email_to_provider`, `is_flexible`, `disable_notification`, `protect_content`, `allow_paid_broadcast`, `message_effect_id`, `suggested_post_parameters`, `reply_parameters`, `reply_markup` |
| [sendLivePhoto](https://core.telegram.org/bots/api#sendlivephoto) | `api::SendLivePhoto` | Message | `business_connection_id`, `chat_id`, `message_thread_id`, `direct_messages_topic_id`, `ephemeral_message_parameters`, `live_photo*`, `photo*`, `caption`, `parse_mode`, `caption_entities`, `show_caption_above_media`, `has_spoiler`, `disable_notification`, `protect_content`, `allow_paid_broadcast`, `message_effect_id`, `suggested_post_parameters`, `reply_parameters`, `reply_markup` |
| [sendLocation](https://core.telegram.org/bots/api#sendlocation) | `api::SendLocation` | Message | `business_connection_id`, `chat_id`, `message_thread_id`, `direct_messages_topic_id`, `ephemeral_message_parameters`, `latitude*`, `longitude*`, `horizontal_accuracy`, `live_period`, `heading`, `proximity_alert_radius`, `disable_notification`, `protect_content`, `allow_paid_broadcast`, `message_effect_id`, `suggested_post_parameters`, `reply_parameters`, `reply_markup` |
| [sendMediaGroup](https://core.telegram.org/bots/api#sendmediagroup) | `api::SendMediaGroup` | Array of Message | `business_connection_id`, `chat_id*`, `message_thread_id`, `direct_messages_topic_id`, `media*`, `disable_notification`, `protect_content`, `allow_paid_broadcast`, `message_effect_id`, `reply_parameters` |
| [sendMessage](https://core.telegram.org/bots/api#sendmessage) | `api::SendMessage` | Message | `business_connection_id`, `chat_id`, `message_thread_id`, `direct_messages_topic_id`, `ephemeral_message_parameters`, `text*`, `parse_mode`, `entities`, `link_preview_options`, `disable_notification`, `protect_content`, `allow_paid_broadcast`, `message_effect_id`, `suggested_post_parameters`, `reply_parameters`, `reply_markup` |
| [sendMessageDraft](https://core.telegram.org/bots/api#sendmessagedraft) | `api::SendMessageDraft` | True | `chat_id*`, `message_thread_id`, `draft_id*`, `text`, `parse_mode`, `entities`, `can_stop`, `keep_on_stop` |
| [sendPaidMedia](https://core.telegram.org/bots/api#sendpaidmedia) | `api::SendPaidMedia` | Message | `business_connection_id`, `chat_id*`, `message_thread_id`, `direct_messages_topic_id`, `star_count*`, `media*`, `payload`, `caption`, `parse_mode`, `caption_entities`, `show_caption_above_media`, `disable_notification`, `protect_content`, `allow_paid_broadcast`, `suggested_post_parameters`, `reply_parameters`, `reply_markup` |
| [sendPhoto](https://core.telegram.org/bots/api#sendphoto) | `api::SendPhoto` | Message | `business_connection_id`, `chat_id`, `message_thread_id`, `direct_messages_topic_id`, `ephemeral_message_parameters`, `photo*`, `caption`, `parse_mode`, `caption_entities`, `show_caption_above_media`, `has_spoiler`, `disable_notification`, `protect_content`, `allow_paid_broadcast`, `message_effect_id`, `suggested_post_parameters`, `reply_parameters`, `reply_markup` |
| [sendPoll](https://core.telegram.org/bots/api#sendpoll) | `api::SendPoll` | Message | `business_connection_id`, `chat_id*`, `message_thread_id`, `question*`, `question_parse_mode`, `question_entities`, `options*`, `is_anonymous`, `type`, `allows_multiple_answers`, `allows_revoting`, `shuffle_options`, `allow_adding_options`, `hide_results_until_closes`, `members_only`, `country_codes`, `correct_option_ids`, `explanation`, `explanation_parse_mode`, `explanation_entities`, `explanation_media`, `open_period`, `close_date`, `is_closed`, `description`, `description_parse_mode`, `description_entities`, `media`, `disable_notification`, `protect_content`, `allow_paid_broadcast`, `message_effect_id`, `reply_parameters`, `reply_markup` |
| [sendRichMessage](https://core.telegram.org/bots/api#sendrichmessage) | `api::SendRichMessage` | Message | `business_connection_id`, `chat_id`, `message_thread_id`, `direct_messages_topic_id`, `ephemeral_message_parameters`, `rich_message*`, `disable_notification`, `protect_content`, `allow_paid_broadcast`, `message_effect_id`, `suggested_post_parameters`, `reply_parameters`, `reply_markup` |
| [sendRichMessageDraft](https://core.telegram.org/bots/api#sendrichmessagedraft) | `api::SendRichMessageDraft` | True | `chat_id*`, `message_thread_id`, `draft_id*`, `rich_message*`, `can_stop`, `keep_on_stop` |
| [sendSharedWidget](https://core.telegram.org/bots/api#sendsharedwidget) | `api::SendSharedWidget` | Message | `chat_id*`, `message_thread_id`, `widget_id*`, `chat_data`, `caption`, `parse_mode`, `caption_entities`, `show_caption_above_media`, `disable_notification`, `protect_content`, `allow_paid_broadcast`, `message_effect_id`, `reply_parameters`, `reply_markup` |
| [sendSticker](https://core.telegram.org/bots/api#sendsticker) | `api::SendSticker` | Message | `business_connection_id`, `chat_id`, `message_thread_id`, `direct_messages_topic_id`, `ephemeral_message_parameters`, `sticker*`, `emoji`, `disable_notification`, `protect_content`, `allow_paid_broadcast`, `message_effect_id`, `suggested_post_parameters`, `reply_parameters`, `reply_markup` |
| [sendVenue](https://core.telegram.org/bots/api#sendvenue) | `api::SendVenue` | Message | `business_connection_id`, `chat_id`, `message_thread_id`, `direct_messages_topic_id`, `ephemeral_message_parameters`, `latitude*`, `longitude*`, `title*`, `address*`, `foursquare_id`, `foursquare_type`, `google_place_id`, `google_place_type`, `disable_notification`, `protect_content`, `allow_paid_broadcast`, `message_effect_id`, `suggested_post_parameters`, `reply_parameters`, `reply_markup` |
| [sendVideo](https://core.telegram.org/bots/api#sendvideo) | `api::SendVideo` | Message | `business_connection_id`, `chat_id`, `message_thread_id`, `direct_messages_topic_id`, `ephemeral_message_parameters`, `video*`, `duration`, `width`, `height`, `thumbnail`, `cover`, `start_timestamp`, `caption`, `parse_mode`, `caption_entities`, `show_caption_above_media`, `has_spoiler`, `supports_streaming`, `disable_notification`, `protect_content`, `allow_paid_broadcast`, `message_effect_id`, `suggested_post_parameters`, `reply_parameters`, `reply_markup` |
| [sendVideoNote](https://core.telegram.org/bots/api#sendvideonote) | `api::SendVideoNote` | Message | `business_connection_id`, `chat_id`, `message_thread_id`, `direct_messages_topic_id`, `ephemeral_message_parameters`, `video_note*`, `duration`, `length`, `thumbnail`, `disable_notification`, `protect_content`, `allow_paid_broadcast`, `message_effect_id`, `suggested_post_parameters`, `reply_parameters`, `reply_markup` |
| [sendVoice](https://core.telegram.org/bots/api#sendvoice) | `api::SendVoice` | Message | `business_connection_id`, `chat_id`, `message_thread_id`, `direct_messages_topic_id`, `ephemeral_message_parameters`, `voice*`, `caption`, `parse_mode`, `caption_entities`, `duration`, `disable_notification`, `protect_content`, `allow_paid_broadcast`, `message_effect_id`, `suggested_post_parameters`, `reply_parameters`, `reply_markup` |
| [sendWidget](https://core.telegram.org/bots/api#sendwidget) | `api::SendWidget` | Message | `chat_id*`, `message_thread_id`, `html*`, `width`, `height`, `public_data`, `chat_data`, `caption`, `parse_mode`, `caption_entities`, `show_caption_above_media`, `allow_queries`, `is_shared`, `disable_notification`, `protect_content`, `allow_paid_broadcast`, `message_effect_id`, `reply_parameters`, `reply_markup` |
| [setBusinessAccountBio](https://core.telegram.org/bots/api#setbusinessaccountbio) | `api::SetBusinessAccountBio` | True | `business_connection_id*`, `bio` |
| [setBusinessAccountGiftSettings](https://core.telegram.org/bots/api#setbusinessaccountgiftsettings) | `api::SetBusinessAccountGiftSettings` | True | `business_connection_id*`, `show_gift_button*`, `accepted_gift_types*` |
| [setBusinessAccountName](https://core.telegram.org/bots/api#setbusinessaccountname) | `api::SetBusinessAccountName` | True | `business_connection_id*`, `first_name*`, `last_name` |
| [setBusinessAccountProfilePhoto](https://core.telegram.org/bots/api#setbusinessaccountprofilephoto) | `api::SetBusinessAccountProfilePhoto` | True | `business_connection_id*`, `photo*`, `is_public` |
| [setBusinessAccountUsername](https://core.telegram.org/bots/api#setbusinessaccountusername) | `api::SetBusinessAccountUsername` | True | `business_connection_id*`, `username` |
| [setChatAdministratorCustomTitle](https://core.telegram.org/bots/api#setchatadministratorcustomtitle) | `api::SetChatAdministratorCustomTitle` | True | `chat_id*`, `user_id*`, `custom_title*` |
| [setChatDescription](https://core.telegram.org/bots/api#setchatdescription) | `api::SetChatDescription` | True | `chat_id*`, `description` |
| [setChatMemberTag](https://core.telegram.org/bots/api#setchatmembertag) | `api::SetChatMemberTag` | True | `chat_id*`, `user_id*`, `tag` |
| [setChatMenuButton](https://core.telegram.org/bots/api#setchatmenubutton) | `api::SetChatMenuButton` | True | `chat_id`, `menu_button` |
| [setChatPermissions](https://core.telegram.org/bots/api#setchatpermissions) | `api::SetChatPermissions` | True | `chat_id*`, `permissions*`, `use_independent_chat_permissions` |
| [setChatPhoto](https://core.telegram.org/bots/api#setchatphoto) | `api::SetChatPhoto` | True | `chat_id*`, `photo*` |
| [setChatStickerSet](https://core.telegram.org/bots/api#setchatstickerset) | `api::SetChatStickerSet` | True | `chat_id*`, `sticker_set_name*` |
| [setChatTitle](https://core.telegram.org/bots/api#setchattitle) | `api::SetChatTitle` | True | `chat_id*`, `title*` |
| [setCustomEmojiStickerSetThumbnail](https://core.telegram.org/bots/api#setcustomemojistickersetthumbnail) | `api::SetCustomEmojiStickerSetThumbnail` | True | `name*`, `custom_emoji_id` |
| [setGameScore](https://core.telegram.org/bots/api#setgamescore) | `api::SetGameScore` | Message or True | `user_id*`, `score*`, `force`, `disable_edit_message`, `chat_id`, `message_id`, `inline_message_id` |
| [setManagedBotAccessSettings](https://core.telegram.org/bots/api#setmanagedbotaccesssettings) | `api::SetManagedBotAccessSettings` | True | `user_id*`, `is_access_restricted*`, `added_user_ids` |
| [setMessageReaction](https://core.telegram.org/bots/api#setmessagereaction) | `api::SetMessageReaction` | True | `chat_id*`, `message_id*`, `reaction`, `is_big` |
| [setMyCommands](https://core.telegram.org/bots/api#setmycommands) | `api::SetMyCommands` | True | `commands*`, `scope`, `language_code` |
| [setMyDefaultAdministratorRights](https://core.telegram.org/bots/api#setmydefaultadministratorrights) | `api::SetMyDefaultAdministratorRights` | True | `rights`, `for_channels` |
| [setMyDescription](https://core.telegram.org/bots/api#setmydescription) | `api::SetMyDescription` | True | `description`, `language_code` |
| [setMyName](https://core.telegram.org/bots/api#setmyname) | `api::SetMyName` | True | `name`, `language_code` |
| [setMyProfilePhoto](https://core.telegram.org/bots/api#setmyprofilephoto) | `api::SetMyProfilePhoto` | True | `photo*` |
| [setMySettings](https://core.telegram.org/bots/api#setmysettings) | `api::SetMySettings` | True | `supports_inline_queries`, `inline_query_placeholder`, `needs_inline_query_location`, `inline_feedback_share_denominator`, `can_join_groups`, `can_read_all_group_messages`, `can_connect_to_business`, `can_manage_bots`, `supports_guest_queries`, `supports_join_request_queries`, `has_topics_enabled`, `allows_users_to_create_topics`, `has_topic_sidebar`, `can_communicate_with_bots`, `callback_query_mode` |
| [setMyShortDescription](https://core.telegram.org/bots/api#setmyshortdescription) | `api::SetMyShortDescription` | True | `short_description`, `language_code` |
| [setPassportDataErrors](https://core.telegram.org/bots/api#setpassportdataerrors) | `api::SetPassportDataErrors` | True | `user_id*`, `errors*` |
| [setStickerEmojiList](https://core.telegram.org/bots/api#setstickeremojilist) | `api::SetStickerEmojiList` | True | `sticker*`, `emoji_list*` |
| [setStickerKeywords](https://core.telegram.org/bots/api#setstickerkeywords) | `api::SetStickerKeywords` | True | `sticker*`, `keywords` |
| [setStickerMaskPosition](https://core.telegram.org/bots/api#setstickermaskposition) | `api::SetStickerMaskPosition` | True | `sticker*`, `mask_position` |
| [setStickerPositionInSet](https://core.telegram.org/bots/api#setstickerpositioninset) | `api::SetStickerPositionInSet` | True | `sticker*`, `position*` |
| [setStickerSetThumbnail](https://core.telegram.org/bots/api#setstickersetthumbnail) | `api::SetStickerSetThumbnail` | True | `name*`, `user_id*`, `thumbnail`, `format*` |
| [setStickerSetTitle](https://core.telegram.org/bots/api#setstickersettitle) | `api::SetStickerSetTitle` | True | `name*`, `title*` |
| [setUserEmojiStatus](https://core.telegram.org/bots/api#setuseremojistatus) | `api::SetUserEmojiStatus` | True | `user_id*`, `emoji_status_custom_emoji_id`, `emoji_status_expiration_date` |
| [setWebhook](https://core.telegram.org/bots/api#setwebhook) | `api::SetWebhook` | True | `url*`, `certificate`, `ip_address`, `max_connections`, `allowed_updates`, `drop_pending_updates`, `secret_token` |
| [stopMessageLiveLocation](https://core.telegram.org/bots/api#stopmessagelivelocation) | `api::StopMessageLiveLocation` | Message or True | `business_connection_id`, `chat_id`, `message_id`, `inline_message_id`, `reply_markup` |
| [stopPoll](https://core.telegram.org/bots/api#stoppoll) | `api::StopPoll` | Poll | `business_connection_id`, `chat_id*`, `message_id*`, `reply_markup` |
| [transferBusinessAccountStars](https://core.telegram.org/bots/api#transferbusinessaccountstars) | `api::TransferBusinessAccountStars` | True | `business_connection_id*`, `star_count*` |
| [transferGift](https://core.telegram.org/bots/api#transfergift) | `api::TransferGift` | True | `business_connection_id*`, `owned_gift_id*`, `new_owner_chat_id*`, `star_count` |
| [unbanChatMember](https://core.telegram.org/bots/api#unbanchatmember) | `api::UnbanChatMember` | True | `chat_id*`, `user_id*`, `only_if_banned` |
| [unbanChatSenderChat](https://core.telegram.org/bots/api#unbanchatsenderchat) | `api::UnbanChatSenderChat` | True | `chat_id*`, `sender_chat_id*` |
| [unhideGeneralForumTopic](https://core.telegram.org/bots/api#unhidegeneralforumtopic) | `api::UnhideGeneralForumTopic` | True | `chat_id*` |
| [unpinAllChatMessages](https://core.telegram.org/bots/api#unpinallchatmessages) | `api::UnpinAllChatMessages` | True | `chat_id*` |
| [unpinAllForumTopicMessages](https://core.telegram.org/bots/api#unpinallforumtopicmessages) | `api::UnpinAllForumTopicMessages` | True | `chat_id*`, `message_thread_id*` |
| [unpinAllGeneralForumTopicMessages](https://core.telegram.org/bots/api#unpinallgeneralforumtopicmessages) | `api::UnpinAllGeneralForumTopicMessages` | True | `chat_id*` |
| [unpinChatMessage](https://core.telegram.org/bots/api#unpinchatmessage) | `api::UnpinChatMessage` | True | `business_connection_id`, `chat_id*`, `message_id` |
| [upgradeGift](https://core.telegram.org/bots/api#upgradegift) | `api::UpgradeGift` | True | `business_connection_id*`, `owned_gift_id*`, `keep_original_details`, `star_count` |
| [uploadStickerFile](https://core.telegram.org/bots/api#uploadstickerfile) | `api::UploadStickerFile` | File | `user_id*`, `sticker*`, `sticker_format*` |
| [verifyChat](https://core.telegram.org/bots/api#verifychat) | `api::VerifyChat` | True | `chat_id*`, `custom_description`, `custom_description_parse_mode`, `custom_description_entities` |
| [verifyUser](https://core.telegram.org/bots/api#verifyuser) | `api::VerifyUser` | True | `user_id*`, `custom_description`, `custom_description_parse_mode`, `custom_description_entities` |

## 类型

全部字段类型和说明见 [版本快照](bot-api-10.5.json)。联合类型列出全部具名分支；RichText 还支持字符串和递归数组。InputFile 使用共享的本地文件模型。

| 官方类型 | 字段数或联合分支 |
| --- | --- |
| [Update](https://core.telegram.org/bots/api#update) | 30 |
| [WebhookInfo](https://core.telegram.org/bots/api#webhookinfo) | 9 |
| [BotFullInfo](https://core.telegram.org/bots/api#botfullinfo) | 18 |
| [User](https://core.telegram.org/bots/api#user) | 8 |
| [Chat](https://core.telegram.org/bots/api#chat) | 8 |
| [ChatFullInfo](https://core.telegram.org/bots/api#chatfullinfo) | 55 |
| [Message](https://core.telegram.org/bots/api#message) | 123 |
| [MessageId](https://core.telegram.org/bots/api#messageid) | 1 |
| [InaccessibleMessage](https://core.telegram.org/bots/api#inaccessiblemessage) | 3 |
| [MaybeInaccessibleMessage](https://core.telegram.org/bots/api#maybeinaccessiblemessage) | `Message`, `InaccessibleMessage` |
| [MessageEntity](https://core.telegram.org/bots/api#messageentity) | 9 |
| [TextQuote](https://core.telegram.org/bots/api#textquote) | 5 |
| [ExternalReplyInfo](https://core.telegram.org/bots/api#externalreplyinfo) | 27 |
| [ReplyParameters](https://core.telegram.org/bots/api#replyparameters) | 11 |
| [EphemeralMessageParameters](https://core.telegram.org/bots/api#ephemeralmessageparameters) | 3 |
| [MessageOrigin](https://core.telegram.org/bots/api#messageorigin) | `MessageOriginUser`, `MessageOriginHiddenUser`, `MessageOriginChat`, `MessageOriginChannel` |
| [MessageOriginUser](https://core.telegram.org/bots/api#messageoriginuser) | 3 |
| [MessageOriginHiddenUser](https://core.telegram.org/bots/api#messageoriginhiddenuser) | 3 |
| [MessageOriginChat](https://core.telegram.org/bots/api#messageoriginchat) | 4 |
| [MessageOriginChannel](https://core.telegram.org/bots/api#messageoriginchannel) | 5 |
| [PhotoSize](https://core.telegram.org/bots/api#photosize) | 5 |
| [Animation](https://core.telegram.org/bots/api#animation) | 9 |
| [Audio](https://core.telegram.org/bots/api#audio) | 9 |
| [Document](https://core.telegram.org/bots/api#document) | 6 |
| [LivePhoto](https://core.telegram.org/bots/api#livephoto) | 8 |
| [Story](https://core.telegram.org/bots/api#story) | 2 |
| [VideoQuality](https://core.telegram.org/bots/api#videoquality) | 6 |
| [Video](https://core.telegram.org/bots/api#video) | 12 |
| [VideoNote](https://core.telegram.org/bots/api#videonote) | 6 |
| [Voice](https://core.telegram.org/bots/api#voice) | 5 |
| [Widget](https://core.telegram.org/bots/api#widget) | 6 |
| [PaidMediaInfo](https://core.telegram.org/bots/api#paidmediainfo) | 2 |
| [PaidMedia](https://core.telegram.org/bots/api#paidmedia) | `PaidMediaLivePhoto`, `PaidMediaPhoto`, `PaidMediaPreview`, `PaidMediaVideo` |
| [PaidMediaLivePhoto](https://core.telegram.org/bots/api#paidmedialivephoto) | 2 |
| [PaidMediaPhoto](https://core.telegram.org/bots/api#paidmediaphoto) | 2 |
| [PaidMediaPreview](https://core.telegram.org/bots/api#paidmediapreview) | 4 |
| [PaidMediaVideo](https://core.telegram.org/bots/api#paidmediavideo) | 2 |
| [Contact](https://core.telegram.org/bots/api#contact) | 5 |
| [Dice](https://core.telegram.org/bots/api#dice) | 2 |
| [Link](https://core.telegram.org/bots/api#link) | 1 |
| [PollMedia](https://core.telegram.org/bots/api#pollmedia) | 10 |
| [InputPollMedia](https://core.telegram.org/bots/api#inputpollmedia) | `InputMediaAnimation`, `InputMediaAudio`, `InputMediaDocument`, `InputMediaLivePhoto`, `InputMediaLocation`, `InputMediaPhoto`, `InputMediaVenue`, `InputMediaVideo` |
| [InputPollOptionMedia](https://core.telegram.org/bots/api#inputpolloptionmedia) | `InputMediaAnimation`, `InputMediaLink`, `InputMediaLivePhoto`, `InputMediaLocation`, `InputMediaPhoto`, `InputMediaSticker`, `InputMediaVenue`, `InputMediaVideo` |
| [PollOption](https://core.telegram.org/bots/api#polloption) | 8 |
| [InputPollOption](https://core.telegram.org/bots/api#inputpolloption) | 4 |
| [PollAnswer](https://core.telegram.org/bots/api#pollanswer) | 5 |
| [Poll](https://core.telegram.org/bots/api#poll) | 21 |
| [ChecklistTask](https://core.telegram.org/bots/api#checklisttask) | 6 |
| [Checklist](https://core.telegram.org/bots/api#checklist) | 5 |
| [InputChecklistTask](https://core.telegram.org/bots/api#inputchecklisttask) | 4 |
| [InputChecklist](https://core.telegram.org/bots/api#inputchecklist) | 6 |
| [Location](https://core.telegram.org/bots/api#location) | 6 |
| [Venue](https://core.telegram.org/bots/api#venue) | 7 |
| [WebAppData](https://core.telegram.org/bots/api#webappdata) | 2 |
| [ProximityAlertTriggered](https://core.telegram.org/bots/api#proximityalerttriggered) | 3 |
| [MessageAutoDeleteTimerChanged](https://core.telegram.org/bots/api#messageautodeletetimerchanged) | 1 |
| [ManagedBotCreated](https://core.telegram.org/bots/api#managedbotcreated) | 1 |
| [ManagedBotUpdated](https://core.telegram.org/bots/api#managedbotupdated) | 2 |
| [BotSubscriptionUpdated](https://core.telegram.org/bots/api#botsubscriptionupdated) | 3 |
| [MessageGenerationStopped](https://core.telegram.org/bots/api#messagegenerationstopped) | 3 |
| [PollOptionAdded](https://core.telegram.org/bots/api#polloptionadded) | 4 |
| [PollOptionDeleted](https://core.telegram.org/bots/api#polloptiondeleted) | 4 |
| [ChatBoostAdded](https://core.telegram.org/bots/api#chatboostadded) | 1 |
| [BackgroundFill](https://core.telegram.org/bots/api#backgroundfill) | `BackgroundFillSolid`, `BackgroundFillGradient`, `BackgroundFillFreeformGradient` |
| [BackgroundFillSolid](https://core.telegram.org/bots/api#backgroundfillsolid) | 2 |
| [BackgroundFillGradient](https://core.telegram.org/bots/api#backgroundfillgradient) | 4 |
| [BackgroundFillFreeformGradient](https://core.telegram.org/bots/api#backgroundfillfreeformgradient) | 2 |
| [BackgroundType](https://core.telegram.org/bots/api#backgroundtype) | `BackgroundTypeFill`, `BackgroundTypeWallpaper`, `BackgroundTypePattern`, `BackgroundTypeChatTheme` |
| [BackgroundTypeFill](https://core.telegram.org/bots/api#backgroundtypefill) | 3 |
| [BackgroundTypeWallpaper](https://core.telegram.org/bots/api#backgroundtypewallpaper) | 5 |
| [BackgroundTypePattern](https://core.telegram.org/bots/api#backgroundtypepattern) | 6 |
| [BackgroundTypeChatTheme](https://core.telegram.org/bots/api#backgroundtypechattheme) | 2 |
| [ChatBackground](https://core.telegram.org/bots/api#chatbackground) | 1 |
| [ChecklistTasksDone](https://core.telegram.org/bots/api#checklisttasksdone) | 3 |
| [ChecklistTasksAdded](https://core.telegram.org/bots/api#checklisttasksadded) | 2 |
| [CommunityChatAdded](https://core.telegram.org/bots/api#communitychatadded) | 1 |
| [CommunityChatJoined](https://core.telegram.org/bots/api#communitychatjoined) | 1 |
| [CommunityChatRemoved](https://core.telegram.org/bots/api#communitychatremoved) | 0 |
| [ForumTopicCreated](https://core.telegram.org/bots/api#forumtopiccreated) | 4 |
| [ForumTopicClosed](https://core.telegram.org/bots/api#forumtopicclosed) | 0 |
| [ForumTopicEdited](https://core.telegram.org/bots/api#forumtopicedited) | 2 |
| [ForumTopicReopened](https://core.telegram.org/bots/api#forumtopicreopened) | 0 |
| [GeneralForumTopicHidden](https://core.telegram.org/bots/api#generalforumtopichidden) | 0 |
| [GeneralForumTopicUnhidden](https://core.telegram.org/bots/api#generalforumtopicunhidden) | 0 |
| [SharedUser](https://core.telegram.org/bots/api#shareduser) | 5 |
| [UsersShared](https://core.telegram.org/bots/api#usersshared) | 2 |
| [ChatShared](https://core.telegram.org/bots/api#chatshared) | 5 |
| [WriteAccessAllowed](https://core.telegram.org/bots/api#writeaccessallowed) | 4 |
| [VideoChatScheduled](https://core.telegram.org/bots/api#videochatscheduled) | 1 |
| [VideoChatStarted](https://core.telegram.org/bots/api#videochatstarted) | 0 |
| [VideoChatEnded](https://core.telegram.org/bots/api#videochatended) | 1 |
| [VideoChatParticipantsInvited](https://core.telegram.org/bots/api#videochatparticipantsinvited) | 1 |
| [PaidMessagePriceChanged](https://core.telegram.org/bots/api#paidmessagepricechanged) | 1 |
| [DirectMessagePriceChanged](https://core.telegram.org/bots/api#directmessagepricechanged) | 2 |
| [SuggestedPostApproved](https://core.telegram.org/bots/api#suggestedpostapproved) | 3 |
| [SuggestedPostApprovalFailed](https://core.telegram.org/bots/api#suggestedpostapprovalfailed) | 2 |
| [SuggestedPostDeclined](https://core.telegram.org/bots/api#suggestedpostdeclined) | 2 |
| [SuggestedPostPaid](https://core.telegram.org/bots/api#suggestedpostpaid) | 4 |
| [SuggestedPostRefunded](https://core.telegram.org/bots/api#suggestedpostrefunded) | 2 |
| [PaidMessagesWaived](https://core.telegram.org/bots/api#paidmessageswaived) | 0 |
| [TonWalletTransfer](https://core.telegram.org/bots/api#tonwallettransfer) | 4 |
| [GiveawayCreated](https://core.telegram.org/bots/api#giveawaycreated) | 1 |
| [Giveaway](https://core.telegram.org/bots/api#giveaway) | 9 |
| [GiveawayWinners](https://core.telegram.org/bots/api#giveawaywinners) | 12 |
| [GiveawayCompleted](https://core.telegram.org/bots/api#giveawaycompleted) | 4 |
| [LinkPreviewOptions](https://core.telegram.org/bots/api#linkpreviewoptions) | 5 |
| [SuggestedPostPrice](https://core.telegram.org/bots/api#suggestedpostprice) | 2 |
| [SuggestedPostInfo](https://core.telegram.org/bots/api#suggestedpostinfo) | 3 |
| [SuggestedPostParameters](https://core.telegram.org/bots/api#suggestedpostparameters) | 2 |
| [DirectMessagesTopic](https://core.telegram.org/bots/api#directmessagestopic) | 2 |
| [UserProfilePhotos](https://core.telegram.org/bots/api#userprofilephotos) | 2 |
| [UserProfileAudios](https://core.telegram.org/bots/api#userprofileaudios) | 2 |
| [File](https://core.telegram.org/bots/api#file) | 4 |
| [WebAppInfo](https://core.telegram.org/bots/api#webappinfo) | 1 |
| [ReplyKeyboardMarkup](https://core.telegram.org/bots/api#replykeyboardmarkup) | 7 |
| [KeyboardButton](https://core.telegram.org/bots/api#keyboardbutton) | 10 |
| [KeyboardButtonRequestUsers](https://core.telegram.org/bots/api#keyboardbuttonrequestusers) | 7 |
| [KeyboardButtonRequestChat](https://core.telegram.org/bots/api#keyboardbuttonrequestchat) | 11 |
| [KeyboardButtonRequestManagedBot](https://core.telegram.org/bots/api#keyboardbuttonrequestmanagedbot) | 3 |
| [KeyboardButtonPollType](https://core.telegram.org/bots/api#keyboardbuttonpolltype) | 1 |
| [ReplyKeyboardRemove](https://core.telegram.org/bots/api#replykeyboardremove) | 2 |
| [InlineKeyboardMarkup](https://core.telegram.org/bots/api#inlinekeyboardmarkup) | 2 |
| [InlineKeyboardButton](https://core.telegram.org/bots/api#inlinekeyboardbutton) | 14 |
| [LoginUrl](https://core.telegram.org/bots/api#loginurl) | 4 |
| [SwitchInlineQueryChosenChat](https://core.telegram.org/bots/api#switchinlinequerychosenchat) | 5 |
| [CopyTextButton](https://core.telegram.org/bots/api#copytextbutton) | 1 |
| [DisabledButton](https://core.telegram.org/bots/api#disabledbutton) | 0 |
| [CallbackQuery](https://core.telegram.org/bots/api#callbackquery) | 7 |
| [WidgetQueryType](https://core.telegram.org/bots/api#widgetquerytype) | `WidgetQueryTypeData`, `WidgetQueryTypeSignData`, `WidgetQueryTypeSentTransaction` |
| [WidgetQueryTypeData](https://core.telegram.org/bots/api#widgetquerytypedata) | 2 |
| [WidgetQueryTypeSignData](https://core.telegram.org/bots/api#widgetquerytypesigndata) | 3 |
| [WidgetQueryTypeSentTransaction](https://core.telegram.org/bots/api#widgetquerytypesenttransaction) | 3 |
| [WidgetQueryWallet](https://core.telegram.org/bots/api#widgetquerywallet) | 4 |
| [WidgetQuery](https://core.telegram.org/bots/api#widgetquery) | 10 |
| [SharedWidgetQuery](https://core.telegram.org/bots/api#sharedwidgetquery) | 5 |
| [ForceReply](https://core.telegram.org/bots/api#forcereply) | 3 |
| [Community](https://core.telegram.org/bots/api#community) | 2 |
| [ChatPhoto](https://core.telegram.org/bots/api#chatphoto) | 4 |
| [ChatInviteLink](https://core.telegram.org/bots/api#chatinvitelink) | 11 |
| [ChatAdministratorRights](https://core.telegram.org/bots/api#chatadministratorrights) | 18 |
| [ChatMemberUpdated](https://core.telegram.org/bots/api#chatmemberupdated) | 8 |
| [ChatMember](https://core.telegram.org/bots/api#chatmember) | `ChatMemberOwner`, `ChatMemberAdministrator`, `ChatMemberMember`, `ChatMemberRestricted`, `ChatMemberLeft`, `ChatMemberBanned` |
| [ChatMemberOwner](https://core.telegram.org/bots/api#chatmemberowner) | 4 |
| [ChatMemberAdministrator](https://core.telegram.org/bots/api#chatmemberadministrator) | 22 |
| [ChatMemberMember](https://core.telegram.org/bots/api#chatmembermember) | 4 |
| [ChatMemberRestricted](https://core.telegram.org/bots/api#chatmemberrestricted) | 21 |
| [ChatMemberLeft](https://core.telegram.org/bots/api#chatmemberleft) | 2 |
| [ChatMemberBanned](https://core.telegram.org/bots/api#chatmemberbanned) | 3 |
| [ChatJoinRequest](https://core.telegram.org/bots/api#chatjoinrequest) | 7 |
| [ChatPermissions](https://core.telegram.org/bots/api#chatpermissions) | 16 |
| [Birthdate](https://core.telegram.org/bots/api#birthdate) | 3 |
| [BusinessIntro](https://core.telegram.org/bots/api#businessintro) | 3 |
| [BusinessLocation](https://core.telegram.org/bots/api#businesslocation) | 2 |
| [BusinessOpeningHoursInterval](https://core.telegram.org/bots/api#businessopeninghoursinterval) | 2 |
| [BusinessOpeningHours](https://core.telegram.org/bots/api#businessopeninghours) | 2 |
| [UserRating](https://core.telegram.org/bots/api#userrating) | 4 |
| [AreaPosition](https://core.telegram.org/bots/api#areaposition) | 6 |
| [TonNft](https://core.telegram.org/bots/api#tonnft) | 7 |
| [TonNftAttribute](https://core.telegram.org/bots/api#tonnftattribute) | 2 |
| [TonWalletCardSticker](https://core.telegram.org/bots/api#tonwalletcardsticker) | 2 |
| [TonWalletCard](https://core.telegram.org/bots/api#tonwalletcard) | 4 |
| [EmojiType](https://core.telegram.org/bots/api#emojitype) | `EmojiTypeEmoji`, `EmojiTypeCustomEmoji` |
| [EmojiTypeEmoji](https://core.telegram.org/bots/api#emojitypeemoji) | 2 |
| [EmojiTypeCustomEmoji](https://core.telegram.org/bots/api#emojitypecustomemoji) | 2 |
| [ChatShareTheme](https://core.telegram.org/bots/api#chatsharetheme) | `ChatShareThemeEmoji`, `ChatShareThemeUniqueGift` |
| [ChatShareThemeEmoji](https://core.telegram.org/bots/api#chatsharethemeemoji) | 3 |
| [ChatShareThemeUniqueGift](https://core.telegram.org/bots/api#chatsharethemeuniquegift) | 2 |
| [ChatShareThemeBackdrops](https://core.telegram.org/bots/api#chatsharethemebackdrops) | 1 |
| [ChatShareThemeBackdrop](https://core.telegram.org/bots/api#chatsharethemebackdrop) | 3 |
| [LocationAddress](https://core.telegram.org/bots/api#locationaddress) | 4 |
| [StoryAreaType](https://core.telegram.org/bots/api#storyareatype) | `StoryAreaTypeLocation`, `StoryAreaTypeSuggestedReaction`, `StoryAreaTypeLink`, `StoryAreaTypeWeather`, `StoryAreaTypeUniqueGift` |
| [StoryAreaTypeLocation](https://core.telegram.org/bots/api#storyareatypelocation) | 4 |
| [StoryAreaTypeSuggestedReaction](https://core.telegram.org/bots/api#storyareatypesuggestedreaction) | 4 |
| [StoryAreaTypeLink](https://core.telegram.org/bots/api#storyareatypelink) | 2 |
| [StoryAreaTypeWeather](https://core.telegram.org/bots/api#storyareatypeweather) | 4 |
| [StoryAreaTypeUniqueGift](https://core.telegram.org/bots/api#storyareatypeuniquegift) | 2 |
| [StoryArea](https://core.telegram.org/bots/api#storyarea) | 2 |
| [ChatLocation](https://core.telegram.org/bots/api#chatlocation) | 2 |
| [ReactionType](https://core.telegram.org/bots/api#reactiontype) | `ReactionTypeEmoji`, `ReactionTypeCustomEmoji`, `ReactionTypePaid` |
| [ReactionTypeEmoji](https://core.telegram.org/bots/api#reactiontypeemoji) | 2 |
| [ReactionTypeCustomEmoji](https://core.telegram.org/bots/api#reactiontypecustomemoji) | 2 |
| [ReactionTypePaid](https://core.telegram.org/bots/api#reactiontypepaid) | 1 |
| [ReactionCount](https://core.telegram.org/bots/api#reactioncount) | 2 |
| [MessageReactionUpdated](https://core.telegram.org/bots/api#messagereactionupdated) | 7 |
| [MessageReactionCountUpdated](https://core.telegram.org/bots/api#messagereactioncountupdated) | 4 |
| [ForumTopic](https://core.telegram.org/bots/api#forumtopic) | 5 |
| [GiftBackground](https://core.telegram.org/bots/api#giftbackground) | 3 |
| [Gift](https://core.telegram.org/bots/api#gift) | 13 |
| [Gifts](https://core.telegram.org/bots/api#gifts) | 1 |
| [UniqueGiftModel](https://core.telegram.org/bots/api#uniquegiftmodel) | 4 |
| [UniqueGiftSymbol](https://core.telegram.org/bots/api#uniquegiftsymbol) | 3 |
| [UniqueGiftBackdropColors](https://core.telegram.org/bots/api#uniquegiftbackdropcolors) | 4 |
| [UniqueGiftBackdrop](https://core.telegram.org/bots/api#uniquegiftbackdrop) | 3 |
| [UniqueGiftColors](https://core.telegram.org/bots/api#uniquegiftcolors) | 6 |
| [UniqueGift](https://core.telegram.org/bots/api#uniquegift) | 12 |
| [GiftInfo](https://core.telegram.org/bots/api#giftinfo) | 10 |
| [UniqueGiftInfo](https://core.telegram.org/bots/api#uniquegiftinfo) | 10 |
| [OwnedGift](https://core.telegram.org/bots/api#ownedgift) | `OwnedGiftRegular`, `OwnedGiftUnique` |
| [OwnedGiftRegular](https://core.telegram.org/bots/api#ownedgiftregular) | 15 |
| [OwnedGiftUnique](https://core.telegram.org/bots/api#ownedgiftunique) | 9 |
| [OwnedGifts](https://core.telegram.org/bots/api#ownedgifts) | 3 |
| [BotAccessSettings](https://core.telegram.org/bots/api#botaccesssettings) | 2 |
| [AcceptedGiftTypes](https://core.telegram.org/bots/api#acceptedgifttypes) | 5 |
| [StarAmount](https://core.telegram.org/bots/api#staramount) | 2 |
| [BotCommand](https://core.telegram.org/bots/api#botcommand) | 3 |
| [BotCommandScope](https://core.telegram.org/bots/api#botcommandscope) | `BotCommandScopeDefault`, `BotCommandScopeAllPrivateChats`, `BotCommandScopeAllGroupChats`, `BotCommandScopeAllChatAdministrators`, `BotCommandScopeChat`, `BotCommandScopeChatAdministrators`, `BotCommandScopeChatMember` |
| [BotCommandScopeDefault](https://core.telegram.org/bots/api#botcommandscopedefault) | 1 |
| [BotCommandScopeAllPrivateChats](https://core.telegram.org/bots/api#botcommandscopeallprivatechats) | 1 |
| [BotCommandScopeAllGroupChats](https://core.telegram.org/bots/api#botcommandscopeallgroupchats) | 1 |
| [BotCommandScopeAllChatAdministrators](https://core.telegram.org/bots/api#botcommandscopeallchatadministrators) | 1 |
| [BotCommandScopeChat](https://core.telegram.org/bots/api#botcommandscopechat) | 2 |
| [BotCommandScopeChatAdministrators](https://core.telegram.org/bots/api#botcommandscopechatadministrators) | 2 |
| [BotCommandScopeChatMember](https://core.telegram.org/bots/api#botcommandscopechatmember) | 3 |
| [BotName](https://core.telegram.org/bots/api#botname) | 1 |
| [BotDescription](https://core.telegram.org/bots/api#botdescription) | 1 |
| [BotShortDescription](https://core.telegram.org/bots/api#botshortdescription) | 1 |
| [MenuButton](https://core.telegram.org/bots/api#menubutton) | `MenuButtonCommands`, `MenuButtonWebApp`, `MenuButtonDefault` |
| [MenuButtonCommands](https://core.telegram.org/bots/api#menubuttoncommands) | 1 |
| [MenuButtonWebApp](https://core.telegram.org/bots/api#menubuttonwebapp) | 3 |
| [MenuButtonDefault](https://core.telegram.org/bots/api#menubuttondefault) | 1 |
| [ChatBoostSource](https://core.telegram.org/bots/api#chatboostsource) | `ChatBoostSourcePremium`, `ChatBoostSourceGiftCode`, `ChatBoostSourceGiveaway` |
| [ChatBoostSourcePremium](https://core.telegram.org/bots/api#chatboostsourcepremium) | 2 |
| [ChatBoostSourceGiftCode](https://core.telegram.org/bots/api#chatboostsourcegiftcode) | 2 |
| [ChatBoostSourceGiveaway](https://core.telegram.org/bots/api#chatboostsourcegiveaway) | 5 |
| [ChatBoost](https://core.telegram.org/bots/api#chatboost) | 4 |
| [ChatBoostUpdated](https://core.telegram.org/bots/api#chatboostupdated) | 2 |
| [ChatBoostRemoved](https://core.telegram.org/bots/api#chatboostremoved) | 4 |
| [ChatOwnerLeft](https://core.telegram.org/bots/api#chatownerleft) | 1 |
| [ChatOwnerChanged](https://core.telegram.org/bots/api#chatownerchanged) | 1 |
| [UserChatBoosts](https://core.telegram.org/bots/api#userchatboosts) | 1 |
| [BusinessBotRights](https://core.telegram.org/bots/api#businessbotrights) | 14 |
| [BusinessConnection](https://core.telegram.org/bots/api#businessconnection) | 6 |
| [BusinessMessagesDeleted](https://core.telegram.org/bots/api#businessmessagesdeleted) | 3 |
| [SentWebAppMessage](https://core.telegram.org/bots/api#sentwebappmessage) | 1 |
| [SentGuestMessage](https://core.telegram.org/bots/api#sentguestmessage) | 1 |
| [PreparedInlineMessage](https://core.telegram.org/bots/api#preparedinlinemessage) | 2 |
| [PreparedKeyboardButton](https://core.telegram.org/bots/api#preparedkeyboardbutton) | 1 |
| [ResponseParameters](https://core.telegram.org/bots/api#responseparameters) | 2 |
| [InputMedia](https://core.telegram.org/bots/api#inputmedia) | `InputMediaAnimation`, `InputMediaAudio`, `InputMediaDocument`, `InputMediaLivePhoto`, `InputMediaPhoto`, `InputMediaVideo` |
| [InputMediaAnimation](https://core.telegram.org/bots/api#inputmediaanimation) | 11 |
| [InputMediaAudio](https://core.telegram.org/bots/api#inputmediaaudio) | 9 |
| [InputMediaDocument](https://core.telegram.org/bots/api#inputmediadocument) | 7 |
| [InputMediaLink](https://core.telegram.org/bots/api#inputmedialink) | 2 |
| [InputMediaLivePhoto](https://core.telegram.org/bots/api#inputmedialivephoto) | 8 |
| [InputMediaLocation](https://core.telegram.org/bots/api#inputmedialocation) | 4 |
| [InputMediaPhoto](https://core.telegram.org/bots/api#inputmediaphoto) | 7 |
| [InputMediaSticker](https://core.telegram.org/bots/api#inputmediasticker) | 3 |
| [InputMediaVenue](https://core.telegram.org/bots/api#inputmediavenue) | 9 |
| [InputMediaVideo](https://core.telegram.org/bots/api#inputmediavideo) | 14 |
| [InputMediaVoiceNote](https://core.telegram.org/bots/api#inputmediavoicenote) | 6 |
| [InputFile](https://core.telegram.org/bots/api#inputfile) | 0 |
| [InputPaidMedia](https://core.telegram.org/bots/api#inputpaidmedia) | `InputPaidMediaLivePhoto`, `InputPaidMediaPhoto`, `InputPaidMediaVideo` |
| [InputPaidMediaLivePhoto](https://core.telegram.org/bots/api#inputpaidmedialivephoto) | 3 |
| [InputPaidMediaPhoto](https://core.telegram.org/bots/api#inputpaidmediaphoto) | 2 |
| [InputPaidMediaVideo](https://core.telegram.org/bots/api#inputpaidmediavideo) | 9 |
| [InputProfilePhoto](https://core.telegram.org/bots/api#inputprofilephoto) | `InputProfilePhotoStatic`, `InputProfilePhotoAnimated` |
| [InputProfilePhotoStatic](https://core.telegram.org/bots/api#inputprofilephotostatic) | 2 |
| [InputProfilePhotoAnimated](https://core.telegram.org/bots/api#inputprofilephotoanimated) | 3 |
| [InputStoryContent](https://core.telegram.org/bots/api#inputstorycontent) | `InputStoryContentPhoto`, `InputStoryContentVideo` |
| [InputStoryContentPhoto](https://core.telegram.org/bots/api#inputstorycontentphoto) | 2 |
| [InputStoryContentVideo](https://core.telegram.org/bots/api#inputstorycontentvideo) | 5 |
| [Sticker](https://core.telegram.org/bots/api#sticker) | 15 |
| [StickerSet](https://core.telegram.org/bots/api#stickerset) | 5 |
| [MaskPosition](https://core.telegram.org/bots/api#maskposition) | 4 |
| [InputSticker](https://core.telegram.org/bots/api#inputsticker) | 5 |
| [RichMessage](https://core.telegram.org/bots/api#richmessage) | 2 |
| [InputRichMessage](https://core.telegram.org/bots/api#inputrichmessage) | 6 |
| [InputRichMessageMedia](https://core.telegram.org/bots/api#inputrichmessagemedia) | 2 |
| [RichMessageButton](https://core.telegram.org/bots/api#richmessagebutton) | 11 |
| [RichText](https://core.telegram.org/bots/api#richtext) | `RichTextBold`, `RichTextItalic`, `RichTextUnderline`, `RichTextStrikethrough`, `RichTextSpoiler`, `RichTextDateTime`, `RichTextTextMention`, `RichTextSubscript`, `RichTextSuperscript`, `RichTextMarked`, `RichTextCode`, `RichTextCustomEmoji`, `RichTextMathematicalExpression`, `RichTextUrl`, `RichTextEmailAddress`, `RichTextPhoneNumber`, `RichTextBankCardNumber`, `RichTextTonAddress`, `RichTextMention`, `RichTextHashtag`, `RichTextCashtag`, `RichTextBotCommand`, `RichTextButton`, `RichTextAnchor`, `RichTextAnchorLink`, `RichTextReference`, `RichTextReferenceLink` |
| [RichTextBold](https://core.telegram.org/bots/api#richtextbold) | 2 |
| [RichTextItalic](https://core.telegram.org/bots/api#richtextitalic) | 2 |
| [RichTextUnderline](https://core.telegram.org/bots/api#richtextunderline) | 2 |
| [RichTextStrikethrough](https://core.telegram.org/bots/api#richtextstrikethrough) | 2 |
| [RichTextSpoiler](https://core.telegram.org/bots/api#richtextspoiler) | 2 |
| [RichTextDateTime](https://core.telegram.org/bots/api#richtextdatetime) | 4 |
| [RichTextTextMention](https://core.telegram.org/bots/api#richtexttextmention) | 3 |
| [RichTextSubscript](https://core.telegram.org/bots/api#richtextsubscript) | 2 |
| [RichTextSuperscript](https://core.telegram.org/bots/api#richtextsuperscript) | 2 |
| [RichTextMarked](https://core.telegram.org/bots/api#richtextmarked) | 2 |
| [RichTextCode](https://core.telegram.org/bots/api#richtextcode) | 2 |
| [RichTextCustomEmoji](https://core.telegram.org/bots/api#richtextcustomemoji) | 3 |
| [RichTextMathematicalExpression](https://core.telegram.org/bots/api#richtextmathematicalexpression) | 2 |
| [RichTextUrl](https://core.telegram.org/bots/api#richtexturl) | 3 |
| [RichTextEmailAddress](https://core.telegram.org/bots/api#richtextemailaddress) | 3 |
| [RichTextPhoneNumber](https://core.telegram.org/bots/api#richtextphonenumber) | 3 |
| [RichTextBankCardNumber](https://core.telegram.org/bots/api#richtextbankcardnumber) | 3 |
| [RichTextTonAddress](https://core.telegram.org/bots/api#richtexttonaddress) | 3 |
| [RichTextMention](https://core.telegram.org/bots/api#richtextmention) | 3 |
| [RichTextHashtag](https://core.telegram.org/bots/api#richtexthashtag) | 3 |
| [RichTextCashtag](https://core.telegram.org/bots/api#richtextcashtag) | 3 |
| [RichTextBotCommand](https://core.telegram.org/bots/api#richtextbotcommand) | 3 |
| [RichTextButton](https://core.telegram.org/bots/api#richtextbutton) | 2 |
| [RichTextAnchor](https://core.telegram.org/bots/api#richtextanchor) | 2 |
| [RichTextAnchorLink](https://core.telegram.org/bots/api#richtextanchorlink) | 3 |
| [RichTextReference](https://core.telegram.org/bots/api#richtextreference) | 3 |
| [RichTextReferenceLink](https://core.telegram.org/bots/api#richtextreferencelink) | 3 |
| [RichBlockCaption](https://core.telegram.org/bots/api#richblockcaption) | 2 |
| [RichBlockTableCell](https://core.telegram.org/bots/api#richblocktablecell) | 6 |
| [RichBlockListItem](https://core.telegram.org/bots/api#richblocklistitem) | 6 |
| [RichBlock](https://core.telegram.org/bots/api#richblock) | `RichBlockParagraph`, `RichBlockSectionHeading`, `RichBlockPreformatted`, `RichBlockFooter`, `RichBlockDivider`, `RichBlockMathematicalExpression`, `RichBlockAnchor`, `RichBlockList`, `RichBlockBlockQuotation`, `RichBlockExpandableBlockQuotation`, `RichBlockPullQuotation`, `RichBlockCollage`, `RichBlockSlideshow`, `RichBlockTable`, `RichBlockDetails`, `RichBlockMap`, `RichBlockButtons`, `RichBlockAnimation`, `RichBlockAudio`, `RichBlockDocument`, `RichBlockPhoto`, `RichBlockVideo`, `RichBlockVoiceNote`, `RichBlockThinking` |
| [RichBlockParagraph](https://core.telegram.org/bots/api#richblockparagraph) | 2 |
| [RichBlockSectionHeading](https://core.telegram.org/bots/api#richblocksectionheading) | 3 |
| [RichBlockPreformatted](https://core.telegram.org/bots/api#richblockpreformatted) | 3 |
| [RichBlockFooter](https://core.telegram.org/bots/api#richblockfooter) | 2 |
| [RichBlockDivider](https://core.telegram.org/bots/api#richblockdivider) | 1 |
| [RichBlockMathematicalExpression](https://core.telegram.org/bots/api#richblockmathematicalexpression) | 2 |
| [RichBlockAnchor](https://core.telegram.org/bots/api#richblockanchor) | 2 |
| [RichBlockList](https://core.telegram.org/bots/api#richblocklist) | 2 |
| [RichBlockBlockQuotation](https://core.telegram.org/bots/api#richblockblockquotation) | 3 |
| [RichBlockExpandableBlockQuotation](https://core.telegram.org/bots/api#richblockexpandableblockquotation) | 3 |
| [RichBlockPullQuotation](https://core.telegram.org/bots/api#richblockpullquotation) | 3 |
| [RichBlockCollage](https://core.telegram.org/bots/api#richblockcollage) | 3 |
| [RichBlockSlideshow](https://core.telegram.org/bots/api#richblockslideshow) | 3 |
| [RichBlockTable](https://core.telegram.org/bots/api#richblocktable) | 6 |
| [RichBlockDetails](https://core.telegram.org/bots/api#richblockdetails) | 4 |
| [RichBlockMap](https://core.telegram.org/bots/api#richblockmap) | 6 |
| [RichBlockButtons](https://core.telegram.org/bots/api#richblockbuttons) | 3 |
| [RichBlockAnimation](https://core.telegram.org/bots/api#richblockanimation) | 4 |
| [RichBlockAudio](https://core.telegram.org/bots/api#richblockaudio) | 3 |
| [RichBlockDocument](https://core.telegram.org/bots/api#richblockdocument) | 3 |
| [RichBlockPhoto](https://core.telegram.org/bots/api#richblockphoto) | 4 |
| [RichBlockVideo](https://core.telegram.org/bots/api#richblockvideo) | 4 |
| [RichBlockVoiceNote](https://core.telegram.org/bots/api#richblockvoicenote) | 3 |
| [RichBlockThinking](https://core.telegram.org/bots/api#richblockthinking) | 2 |
| [InputRichBlockListItem](https://core.telegram.org/bots/api#inputrichblocklistitem) | 5 |
| [InputRichBlock](https://core.telegram.org/bots/api#inputrichblock) | `InputRichBlockParagraph`, `InputRichBlockSectionHeading`, `InputRichBlockPreformatted`, `InputRichBlockFooter`, `InputRichBlockDivider`, `InputRichBlockMathematicalExpression`, `InputRichBlockAnchor`, `InputRichBlockList`, `InputRichBlockBlockQuotation`, `InputRichBlockExpandableBlockQuotation`, `InputRichBlockPullQuotation`, `InputRichBlockCollage`, `InputRichBlockSlideshow`, `InputRichBlockTable`, `InputRichBlockDetails`, `InputRichBlockMap`, `InputRichBlockButtons`, `InputRichBlockAnimation`, `InputRichBlockAudio`, `InputRichBlockDocument`, `InputRichBlockPhoto`, `InputRichBlockVideo`, `InputRichBlockVoiceNote`, `InputRichBlockThinking` |
| [InputRichBlockParagraph](https://core.telegram.org/bots/api#inputrichblockparagraph) | 2 |
| [InputRichBlockSectionHeading](https://core.telegram.org/bots/api#inputrichblocksectionheading) | 3 |
| [InputRichBlockPreformatted](https://core.telegram.org/bots/api#inputrichblockpreformatted) | 3 |
| [InputRichBlockFooter](https://core.telegram.org/bots/api#inputrichblockfooter) | 2 |
| [InputRichBlockDivider](https://core.telegram.org/bots/api#inputrichblockdivider) | 1 |
| [InputRichBlockMathematicalExpression](https://core.telegram.org/bots/api#inputrichblockmathematicalexpression) | 2 |
| [InputRichBlockAnchor](https://core.telegram.org/bots/api#inputrichblockanchor) | 2 |
| [InputRichBlockList](https://core.telegram.org/bots/api#inputrichblocklist) | 2 |
| [InputRichBlockBlockQuotation](https://core.telegram.org/bots/api#inputrichblockblockquotation) | 3 |
| [InputRichBlockExpandableBlockQuotation](https://core.telegram.org/bots/api#inputrichblockexpandableblockquotation) | 3 |
| [InputRichBlockPullQuotation](https://core.telegram.org/bots/api#inputrichblockpullquotation) | 3 |
| [InputRichBlockCollage](https://core.telegram.org/bots/api#inputrichblockcollage) | 3 |
| [InputRichBlockSlideshow](https://core.telegram.org/bots/api#inputrichblockslideshow) | 3 |
| [InputRichBlockTable](https://core.telegram.org/bots/api#inputrichblocktable) | 6 |
| [InputRichBlockDetails](https://core.telegram.org/bots/api#inputrichblockdetails) | 4 |
| [InputRichBlockMap](https://core.telegram.org/bots/api#inputrichblockmap) | 6 |
| [InputRichBlockButtons](https://core.telegram.org/bots/api#inputrichblockbuttons) | 3 |
| [InputRichBlockAnimation](https://core.telegram.org/bots/api#inputrichblockanimation) | 3 |
| [InputRichBlockAudio](https://core.telegram.org/bots/api#inputrichblockaudio) | 3 |
| [InputRichBlockDocument](https://core.telegram.org/bots/api#inputrichblockdocument) | 3 |
| [InputRichBlockPhoto](https://core.telegram.org/bots/api#inputrichblockphoto) | 3 |
| [InputRichBlockVideo](https://core.telegram.org/bots/api#inputrichblockvideo) | 3 |
| [InputRichBlockVoiceNote](https://core.telegram.org/bots/api#inputrichblockvoicenote) | 3 |
| [InputRichBlockThinking](https://core.telegram.org/bots/api#inputrichblockthinking) | 2 |
| [InlineQuery](https://core.telegram.org/bots/api#inlinequery) | 6 |
| [InlineQueryResultsButton](https://core.telegram.org/bots/api#inlinequeryresultsbutton) | 3 |
| [InlineQueryResult](https://core.telegram.org/bots/api#inlinequeryresult) | `InlineQueryResultCachedAudio`, `InlineQueryResultCachedDocument`, `InlineQueryResultCachedGif`, `InlineQueryResultCachedMpeg4Gif`, `InlineQueryResultCachedPhoto`, `InlineQueryResultCachedSticker`, `InlineQueryResultCachedVideo`, `InlineQueryResultCachedVoice`, `InlineQueryResultArticle`, `InlineQueryResultAudio`, `InlineQueryResultContact`, `InlineQueryResultGame`, `InlineQueryResultDocument`, `InlineQueryResultGif`, `InlineQueryResultLocation`, `InlineQueryResultMpeg4Gif`, `InlineQueryResultPhoto`, `InlineQueryResultVenue`, `InlineQueryResultVideo`, `InlineQueryResultVoice` |
| [InlineQueryResultArticle](https://core.telegram.org/bots/api#inlinequeryresultarticle) | 10 |
| [InlineQueryResultPhoto](https://core.telegram.org/bots/api#inlinequeryresultphoto) | 14 |
| [InlineQueryResultGif](https://core.telegram.org/bots/api#inlinequeryresultgif) | 15 |
| [InlineQueryResultMpeg4Gif](https://core.telegram.org/bots/api#inlinequeryresultmpeg4gif) | 15 |
| [InlineQueryResultVideo](https://core.telegram.org/bots/api#inlinequeryresultvideo) | 16 |
| [InlineQueryResultAudio](https://core.telegram.org/bots/api#inlinequeryresultaudio) | 11 |
| [InlineQueryResultVoice](https://core.telegram.org/bots/api#inlinequeryresultvoice) | 10 |
| [InlineQueryResultDocument](https://core.telegram.org/bots/api#inlinequeryresultdocument) | 14 |
| [InlineQueryResultLocation](https://core.telegram.org/bots/api#inlinequeryresultlocation) | 14 |
| [InlineQueryResultVenue](https://core.telegram.org/bots/api#inlinequeryresultvenue) | 15 |
| [InlineQueryResultContact](https://core.telegram.org/bots/api#inlinequeryresultcontact) | 11 |
| [InlineQueryResultGame](https://core.telegram.org/bots/api#inlinequeryresultgame) | 4 |
| [InlineQueryResultCachedPhoto](https://core.telegram.org/bots/api#inlinequeryresultcachedphoto) | 11 |
| [InlineQueryResultCachedGif](https://core.telegram.org/bots/api#inlinequeryresultcachedgif) | 10 |
| [InlineQueryResultCachedMpeg4Gif](https://core.telegram.org/bots/api#inlinequeryresultcachedmpeg4gif) | 10 |
| [InlineQueryResultCachedSticker](https://core.telegram.org/bots/api#inlinequeryresultcachedsticker) | 5 |
| [InlineQueryResultCachedDocument](https://core.telegram.org/bots/api#inlinequeryresultcacheddocument) | 10 |
| [InlineQueryResultCachedVideo](https://core.telegram.org/bots/api#inlinequeryresultcachedvideo) | 11 |
| [InlineQueryResultCachedVoice](https://core.telegram.org/bots/api#inlinequeryresultcachedvoice) | 9 |
| [InlineQueryResultCachedAudio](https://core.telegram.org/bots/api#inlinequeryresultcachedaudio) | 8 |
| [InputMessageContent](https://core.telegram.org/bots/api#inputmessagecontent) | `InputTextMessageContent`, `InputRichMessageContent`, `InputLocationMessageContent`, `InputVenueMessageContent`, `InputContactMessageContent`, `InputInvoiceMessageContent`, `InputWidgetMessageContent`, `InputSharedWidgetMessageContent` |
| [InputTextMessageContent](https://core.telegram.org/bots/api#inputtextmessagecontent) | 4 |
| [InputRichMessageContent](https://core.telegram.org/bots/api#inputrichmessagecontent) | 1 |
| [InputLocationMessageContent](https://core.telegram.org/bots/api#inputlocationmessagecontent) | 6 |
| [InputVenueMessageContent](https://core.telegram.org/bots/api#inputvenuemessagecontent) | 8 |
| [InputContactMessageContent](https://core.telegram.org/bots/api#inputcontactmessagecontent) | 4 |
| [InputInvoiceMessageContent](https://core.telegram.org/bots/api#inputinvoicemessagecontent) | 20 |
| [InputWidgetMessageContent](https://core.telegram.org/bots/api#inputwidgetmessagecontent) | 11 |
| [InputSharedWidgetMessageContent](https://core.telegram.org/bots/api#inputsharedwidgetmessagecontent) | 6 |
| [ChosenInlineResult](https://core.telegram.org/bots/api#choseninlineresult) | 5 |
| [LabeledPrice](https://core.telegram.org/bots/api#labeledprice) | 2 |
| [Invoice](https://core.telegram.org/bots/api#invoice) | 5 |
| [ShippingAddress](https://core.telegram.org/bots/api#shippingaddress) | 6 |
| [OrderInfo](https://core.telegram.org/bots/api#orderinfo) | 4 |
| [ShippingOption](https://core.telegram.org/bots/api#shippingoption) | 3 |
| [SuccessfulPayment](https://core.telegram.org/bots/api#successfulpayment) | 10 |
| [RefundedPayment](https://core.telegram.org/bots/api#refundedpayment) | 5 |
| [ShippingQuery](https://core.telegram.org/bots/api#shippingquery) | 4 |
| [PreCheckoutQuery](https://core.telegram.org/bots/api#precheckoutquery) | 7 |
| [PaidMediaPurchased](https://core.telegram.org/bots/api#paidmediapurchased) | 2 |
| [RevenueWithdrawalState](https://core.telegram.org/bots/api#revenuewithdrawalstate) | `RevenueWithdrawalStatePending`, `RevenueWithdrawalStateSucceeded`, `RevenueWithdrawalStateFailed` |
| [RevenueWithdrawalStatePending](https://core.telegram.org/bots/api#revenuewithdrawalstatepending) | 1 |
| [RevenueWithdrawalStateSucceeded](https://core.telegram.org/bots/api#revenuewithdrawalstatesucceeded) | 3 |
| [RevenueWithdrawalStateFailed](https://core.telegram.org/bots/api#revenuewithdrawalstatefailed) | 1 |
| [AffiliateInfo](https://core.telegram.org/bots/api#affiliateinfo) | 5 |
| [TransactionPartner](https://core.telegram.org/bots/api#transactionpartner) | `TransactionPartnerUser`, `TransactionPartnerChat`, `TransactionPartnerAffiliateProgram`, `TransactionPartnerFragment`, `TransactionPartnerTelegramAds`, `TransactionPartnerTelegramApi`, `TransactionPartnerOther` |
| [TransactionPartnerUser](https://core.telegram.org/bots/api#transactionpartneruser) | 10 |
| [TransactionPartnerChat](https://core.telegram.org/bots/api#transactionpartnerchat) | 3 |
| [TransactionPartnerAffiliateProgram](https://core.telegram.org/bots/api#transactionpartneraffiliateprogram) | 3 |
| [TransactionPartnerFragment](https://core.telegram.org/bots/api#transactionpartnerfragment) | 2 |
| [TransactionPartnerTelegramAds](https://core.telegram.org/bots/api#transactionpartnertelegramads) | 1 |
| [TransactionPartnerTelegramApi](https://core.telegram.org/bots/api#transactionpartnertelegramapi) | 2 |
| [TransactionPartnerOther](https://core.telegram.org/bots/api#transactionpartnerother) | 1 |
| [StarTransaction](https://core.telegram.org/bots/api#startransaction) | 6 |
| [StarTransactions](https://core.telegram.org/bots/api#startransactions) | 1 |
| [PassportData](https://core.telegram.org/bots/api#passportdata) | 2 |
| [PassportFile](https://core.telegram.org/bots/api#passportfile) | 4 |
| [EncryptedPassportElement](https://core.telegram.org/bots/api#encryptedpassportelement) | 10 |
| [EncryptedCredentials](https://core.telegram.org/bots/api#encryptedcredentials) | 3 |
| [PassportElementError](https://core.telegram.org/bots/api#passportelementerror) | `PassportElementErrorDataField`, `PassportElementErrorFrontSide`, `PassportElementErrorReverseSide`, `PassportElementErrorSelfie`, `PassportElementErrorFile`, `PassportElementErrorFiles`, `PassportElementErrorTranslationFile`, `PassportElementErrorTranslationFiles`, `PassportElementErrorUnspecified` |
| [PassportElementErrorDataField](https://core.telegram.org/bots/api#passportelementerrordatafield) | 5 |
| [PassportElementErrorFrontSide](https://core.telegram.org/bots/api#passportelementerrorfrontside) | 4 |
| [PassportElementErrorReverseSide](https://core.telegram.org/bots/api#passportelementerrorreverseside) | 4 |
| [PassportElementErrorSelfie](https://core.telegram.org/bots/api#passportelementerrorselfie) | 4 |
| [PassportElementErrorFile](https://core.telegram.org/bots/api#passportelementerrorfile) | 4 |
| [PassportElementErrorFiles](https://core.telegram.org/bots/api#passportelementerrorfiles) | 4 |
| [PassportElementErrorTranslationFile](https://core.telegram.org/bots/api#passportelementerrortranslationfile) | 4 |
| [PassportElementErrorTranslationFiles](https://core.telegram.org/bots/api#passportelementerrortranslationfiles) | 4 |
| [PassportElementErrorUnspecified](https://core.telegram.org/bots/api#passportelementerrorunspecified) | 4 |
| [Game](https://core.telegram.org/bots/api#game) | 6 |
| [CallbackGame](https://core.telegram.org/bots/api#callbackgame) | 0 |
| [GameHighScore](https://core.telegram.org/bots/api#gamehighscore) | 3 |

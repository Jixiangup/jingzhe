use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum MessageOriginUserType {
    #[default]
    #[serde(rename = "user")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum MessageOriginHiddenUserType {
    #[default]
    #[serde(rename = "hidden_user")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum MessageOriginChatType {
    #[default]
    #[serde(rename = "chat")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum MessageOriginChannelType {
    #[default]
    #[serde(rename = "channel")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum PaidMediaLivePhotoType {
    #[default]
    #[serde(rename = "live_photo")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum PaidMediaPhotoType {
    #[default]
    #[serde(rename = "photo")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum PaidMediaPreviewType {
    #[default]
    #[serde(rename = "preview")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum PaidMediaVideoType {
    #[default]
    #[serde(rename = "video")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum BackgroundFillSolidType {
    #[default]
    #[serde(rename = "solid")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum BackgroundFillGradientType {
    #[default]
    #[serde(rename = "gradient")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum BackgroundFillFreeformGradientType {
    #[default]
    #[serde(rename = "freeform_gradient")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum BackgroundTypeFillType {
    #[default]
    #[serde(rename = "fill")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum BackgroundTypeWallpaperType {
    #[default]
    #[serde(rename = "wallpaper")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum BackgroundTypePatternType {
    #[default]
    #[serde(rename = "pattern")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum BackgroundTypeChatThemeType {
    #[default]
    #[serde(rename = "chat_theme")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum WidgetQueryTypeDataType {
    #[default]
    #[serde(rename = "data")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum WidgetQueryTypeSignDataType {
    #[default]
    #[serde(rename = "sign_data")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum WidgetQueryTypeSentTransactionType {
    #[default]
    #[serde(rename = "sent_transaction")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum ChatMemberOwnerStatus {
    #[default]
    #[serde(rename = "creator")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum ChatMemberAdministratorStatus {
    #[default]
    #[serde(rename = "administrator")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum ChatMemberMemberStatus {
    #[default]
    #[serde(rename = "member")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum ChatMemberRestrictedStatus {
    #[default]
    #[serde(rename = "restricted")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum ChatMemberLeftStatus {
    #[default]
    #[serde(rename = "left")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum ChatMemberBannedStatus {
    #[default]
    #[serde(rename = "kicked")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum EmojiTypeEmojiType {
    #[default]
    #[serde(rename = "emoji")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum EmojiTypeCustomEmojiType {
    #[default]
    #[serde(rename = "custom_emoji")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum ChatShareThemeEmojiType {
    #[default]
    #[serde(rename = "emoji")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum ChatShareThemeUniqueGiftType {
    #[default]
    #[serde(rename = "unique_gift")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum StoryAreaTypeLocationType {
    #[default]
    #[serde(rename = "location")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum StoryAreaTypeSuggestedReactionType {
    #[default]
    #[serde(rename = "suggested_reaction")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum StoryAreaTypeLinkType {
    #[default]
    #[serde(rename = "link")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum StoryAreaTypeWeatherType {
    #[default]
    #[serde(rename = "weather")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum StoryAreaTypeUniqueGiftType {
    #[default]
    #[serde(rename = "unique_gift")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum ReactionTypeEmojiType {
    #[default]
    #[serde(rename = "emoji")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum ReactionTypeCustomEmojiType {
    #[default]
    #[serde(rename = "custom_emoji")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum ReactionTypePaidType {
    #[default]
    #[serde(rename = "paid")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum OwnedGiftRegularType {
    #[default]
    #[serde(rename = "regular")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum OwnedGiftUniqueType {
    #[default]
    #[serde(rename = "unique")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum BotCommandScopeDefaultType {
    #[default]
    #[serde(rename = "default")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum BotCommandScopeAllPrivateChatsType {
    #[default]
    #[serde(rename = "all_private_chats")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum BotCommandScopeAllGroupChatsType {
    #[default]
    #[serde(rename = "all_group_chats")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum BotCommandScopeAllChatAdministratorsType {
    #[default]
    #[serde(rename = "all_chat_administrators")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum BotCommandScopeChatType {
    #[default]
    #[serde(rename = "chat")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum BotCommandScopeChatAdministratorsType {
    #[default]
    #[serde(rename = "chat_administrators")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum BotCommandScopeChatMemberType {
    #[default]
    #[serde(rename = "chat_member")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum MenuButtonCommandsType {
    #[default]
    #[serde(rename = "commands")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum MenuButtonWebAppType {
    #[default]
    #[serde(rename = "web_app")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum MenuButtonDefaultType {
    #[default]
    #[serde(rename = "default")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum ChatBoostSourcePremiumSource {
    #[default]
    #[serde(rename = "premium")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum ChatBoostSourceGiftCodeSource {
    #[default]
    #[serde(rename = "gift_code")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum ChatBoostSourceGiveawaySource {
    #[default]
    #[serde(rename = "giveaway")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputMediaAnimationType {
    #[default]
    #[serde(rename = "animation")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputMediaAudioType {
    #[default]
    #[serde(rename = "audio")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputMediaDocumentType {
    #[default]
    #[serde(rename = "document")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputMediaLinkType {
    #[default]
    #[serde(rename = "link")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputMediaLivePhotoType {
    #[default]
    #[serde(rename = "live_photo")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputMediaLocationType {
    #[default]
    #[serde(rename = "location")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputMediaPhotoType {
    #[default]
    #[serde(rename = "photo")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputMediaStickerType {
    #[default]
    #[serde(rename = "sticker")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputMediaVenueType {
    #[default]
    #[serde(rename = "venue")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputMediaVideoType {
    #[default]
    #[serde(rename = "video")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputMediaVoiceNoteType {
    #[default]
    #[serde(rename = "voice_note")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputPaidMediaLivePhotoType {
    #[default]
    #[serde(rename = "live_photo")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputPaidMediaPhotoType {
    #[default]
    #[serde(rename = "photo")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputPaidMediaVideoType {
    #[default]
    #[serde(rename = "video")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputProfilePhotoStaticType {
    #[default]
    #[serde(rename = "static")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputProfilePhotoAnimatedType {
    #[default]
    #[serde(rename = "animated")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputStoryContentPhotoType {
    #[default]
    #[serde(rename = "photo")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputStoryContentVideoType {
    #[default]
    #[serde(rename = "video")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichTextBoldType {
    #[default]
    #[serde(rename = "bold")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichTextItalicType {
    #[default]
    #[serde(rename = "italic")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichTextUnderlineType {
    #[default]
    #[serde(rename = "underline")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichTextStrikethroughType {
    #[default]
    #[serde(rename = "strikethrough")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichTextSpoilerType {
    #[default]
    #[serde(rename = "spoiler")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichTextDateTimeType {
    #[default]
    #[serde(rename = "date_time")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichTextTextMentionType {
    #[default]
    #[serde(rename = "text_mention")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichTextSubscriptType {
    #[default]
    #[serde(rename = "subscript")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichTextSuperscriptType {
    #[default]
    #[serde(rename = "superscript")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichTextMarkedType {
    #[default]
    #[serde(rename = "marked")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichTextCodeType {
    #[default]
    #[serde(rename = "code")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichTextCustomEmojiType {
    #[default]
    #[serde(rename = "custom_emoji")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichTextMathematicalExpressionType {
    #[default]
    #[serde(rename = "mathematical_expression")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichTextUrlType {
    #[default]
    #[serde(rename = "url")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichTextEmailAddressType {
    #[default]
    #[serde(rename = "email_address")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichTextPhoneNumberType {
    #[default]
    #[serde(rename = "phone_number")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichTextBankCardNumberType {
    #[default]
    #[serde(rename = "bank_card_number")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichTextTonAddressType {
    #[default]
    #[serde(rename = "ton_address")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichTextMentionType {
    #[default]
    #[serde(rename = "mention")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichTextHashtagType {
    #[default]
    #[serde(rename = "hashtag")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichTextCashtagType {
    #[default]
    #[serde(rename = "cashtag")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichTextBotCommandType {
    #[default]
    #[serde(rename = "bot_command")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichTextButtonType {
    #[default]
    #[serde(rename = "button")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichTextAnchorType {
    #[default]
    #[serde(rename = "anchor")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichTextAnchorLinkType {
    #[default]
    #[serde(rename = "anchor_link")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichTextReferenceType {
    #[default]
    #[serde(rename = "reference")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichTextReferenceLinkType {
    #[default]
    #[serde(rename = "reference_link")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichBlockParagraphType {
    #[default]
    #[serde(rename = "paragraph")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichBlockSectionHeadingType {
    #[default]
    #[serde(rename = "heading")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichBlockPreformattedType {
    #[default]
    #[serde(rename = "pre")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichBlockFooterType {
    #[default]
    #[serde(rename = "footer")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichBlockDividerType {
    #[default]
    #[serde(rename = "divider")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichBlockMathematicalExpressionType {
    #[default]
    #[serde(rename = "mathematical_expression")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichBlockAnchorType {
    #[default]
    #[serde(rename = "anchor")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichBlockListType {
    #[default]
    #[serde(rename = "list")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichBlockBlockQuotationType {
    #[default]
    #[serde(rename = "blockquote")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichBlockExpandableBlockQuotationType {
    #[default]
    #[serde(rename = "expandable_blockquote")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichBlockPullQuotationType {
    #[default]
    #[serde(rename = "pullquote")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichBlockCollageType {
    #[default]
    #[serde(rename = "collage")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichBlockSlideshowType {
    #[default]
    #[serde(rename = "slideshow")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichBlockTableType {
    #[default]
    #[serde(rename = "table")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichBlockDetailsType {
    #[default]
    #[serde(rename = "details")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichBlockMapType {
    #[default]
    #[serde(rename = "map")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichBlockButtonsType {
    #[default]
    #[serde(rename = "buttons")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichBlockAnimationType {
    #[default]
    #[serde(rename = "animation")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichBlockAudioType {
    #[default]
    #[serde(rename = "audio")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichBlockDocumentType {
    #[default]
    #[serde(rename = "document")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichBlockPhotoType {
    #[default]
    #[serde(rename = "photo")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichBlockVideoType {
    #[default]
    #[serde(rename = "video")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichBlockVoiceNoteType {
    #[default]
    #[serde(rename = "voice_note")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RichBlockThinkingType {
    #[default]
    #[serde(rename = "thinking")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputRichBlockParagraphType {
    #[default]
    #[serde(rename = "paragraph")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputRichBlockSectionHeadingType {
    #[default]
    #[serde(rename = "heading")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputRichBlockPreformattedType {
    #[default]
    #[serde(rename = "pre")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputRichBlockFooterType {
    #[default]
    #[serde(rename = "footer")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputRichBlockDividerType {
    #[default]
    #[serde(rename = "divider")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputRichBlockMathematicalExpressionType {
    #[default]
    #[serde(rename = "mathematical_expression")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputRichBlockAnchorType {
    #[default]
    #[serde(rename = "anchor")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputRichBlockListType {
    #[default]
    #[serde(rename = "list")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputRichBlockBlockQuotationType {
    #[default]
    #[serde(rename = "blockquote")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputRichBlockExpandableBlockQuotationType {
    #[default]
    #[serde(rename = "expandable_blockquote")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputRichBlockPullQuotationType {
    #[default]
    #[serde(rename = "pullquote")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputRichBlockCollageType {
    #[default]
    #[serde(rename = "collage")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputRichBlockSlideshowType {
    #[default]
    #[serde(rename = "slideshow")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputRichBlockTableType {
    #[default]
    #[serde(rename = "table")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputRichBlockDetailsType {
    #[default]
    #[serde(rename = "details")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputRichBlockMapType {
    #[default]
    #[serde(rename = "map")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputRichBlockButtonsType {
    #[default]
    #[serde(rename = "buttons")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputRichBlockAnimationType {
    #[default]
    #[serde(rename = "animation")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputRichBlockAudioType {
    #[default]
    #[serde(rename = "audio")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputRichBlockDocumentType {
    #[default]
    #[serde(rename = "document")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputRichBlockPhotoType {
    #[default]
    #[serde(rename = "photo")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputRichBlockVideoType {
    #[default]
    #[serde(rename = "video")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputRichBlockVoiceNoteType {
    #[default]
    #[serde(rename = "voice_note")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InputRichBlockThinkingType {
    #[default]
    #[serde(rename = "thinking")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InlineQueryResultArticleType {
    #[default]
    #[serde(rename = "article")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InlineQueryResultPhotoType {
    #[default]
    #[serde(rename = "photo")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InlineQueryResultGifType {
    #[default]
    #[serde(rename = "gif")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InlineQueryResultMpeg4GifType {
    #[default]
    #[serde(rename = "mpeg4_gif")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InlineQueryResultVideoType {
    #[default]
    #[serde(rename = "video")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InlineQueryResultAudioType {
    #[default]
    #[serde(rename = "audio")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InlineQueryResultVoiceType {
    #[default]
    #[serde(rename = "voice")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InlineQueryResultDocumentType {
    #[default]
    #[serde(rename = "document")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InlineQueryResultLocationType {
    #[default]
    #[serde(rename = "location")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InlineQueryResultVenueType {
    #[default]
    #[serde(rename = "venue")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InlineQueryResultContactType {
    #[default]
    #[serde(rename = "contact")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InlineQueryResultGameType {
    #[default]
    #[serde(rename = "game")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InlineQueryResultCachedPhotoType {
    #[default]
    #[serde(rename = "photo")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InlineQueryResultCachedGifType {
    #[default]
    #[serde(rename = "gif")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InlineQueryResultCachedMpeg4GifType {
    #[default]
    #[serde(rename = "mpeg4_gif")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InlineQueryResultCachedStickerType {
    #[default]
    #[serde(rename = "sticker")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InlineQueryResultCachedDocumentType {
    #[default]
    #[serde(rename = "document")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InlineQueryResultCachedVideoType {
    #[default]
    #[serde(rename = "video")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InlineQueryResultCachedVoiceType {
    #[default]
    #[serde(rename = "voice")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum InlineQueryResultCachedAudioType {
    #[default]
    #[serde(rename = "audio")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RevenueWithdrawalStatePendingType {
    #[default]
    #[serde(rename = "pending")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RevenueWithdrawalStateSucceededType {
    #[default]
    #[serde(rename = "succeeded")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum RevenueWithdrawalStateFailedType {
    #[default]
    #[serde(rename = "failed")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum TransactionPartnerUserType {
    #[default]
    #[serde(rename = "user")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum TransactionPartnerChatType {
    #[default]
    #[serde(rename = "chat")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum TransactionPartnerAffiliateProgramType {
    #[default]
    #[serde(rename = "affiliate_program")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum TransactionPartnerFragmentType {
    #[default]
    #[serde(rename = "fragment")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum TransactionPartnerTelegramAdsType {
    #[default]
    #[serde(rename = "telegram_ads")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum TransactionPartnerTelegramApiType {
    #[default]
    #[serde(rename = "telegram_api")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum TransactionPartnerOtherType {
    #[default]
    #[serde(rename = "other")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum PassportElementErrorDataFieldSource {
    #[default]
    #[serde(rename = "data")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum PassportElementErrorFrontSideSource {
    #[default]
    #[serde(rename = "front_side")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum PassportElementErrorReverseSideSource {
    #[default]
    #[serde(rename = "reverse_side")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum PassportElementErrorSelfieSource {
    #[default]
    #[serde(rename = "selfie")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum PassportElementErrorFileSource {
    #[default]
    #[serde(rename = "file")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum PassportElementErrorFilesSource {
    #[default]
    #[serde(rename = "files")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum PassportElementErrorTranslationFileSource {
    #[default]
    #[serde(rename = "translation_file")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum PassportElementErrorTranslationFilesSource {
    #[default]
    #[serde(rename = "translation_files")]
    Value,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub(crate) enum PassportElementErrorUnspecifiedSource {
    #[default]
    #[serde(rename = "unspecified")]
    Value,
}

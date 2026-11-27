//! Generated protocol wire-shape contracts; values do not imply server-side authorization.
use jingzhe::{Bot, Request, api};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_json, method, path},
};

fn schema() -> anyhow::Result<Value> {
    Ok(serde_json::from_str(include_str!(
        "../../../protocol/bot-api-10.5.json"
    ))?)
}

fn member<'a>(value: &'a Value, key: &str) -> anyhow::Result<&'a Value> {
    value
        .get(key)
        .ok_or_else(|| anyhow::anyhow!("protocol schema missing {key}"))
}

fn text(value: &Value) -> anyhow::Result<&str> {
    value
        .as_str()
        .ok_or_else(|| anyhow::anyhow!("protocol schema expected a string"))
}

fn sample(schema: &Value, kind: &str, depth: usize) -> anyhow::Result<Value> {
    if kind.starts_with("Array of ") {
        if depth > 4 {
            return Ok(json!([]));
        }
        let element = kind
            .strip_prefix("Array of ")
            .ok_or_else(|| anyhow::anyhow!("array element type missing"))?;
        let element = if element.contains(", ") {
            "InputMediaPhoto"
        } else {
            element
        };
        return Ok(json!([sample(schema, element, depth + 1)?]));
    }
    Ok(match kind {
        "String" | "InputFile" | "InputFile or String" | "RichText" => json!("wire-value"),
        "Integer" | "Integer or String" => json!(42),
        "Float" | "Float number" => json!(1.5),
        "Boolean" | "True" | "Message or True" => json!(true),
        union if union.contains(" or ") => sample(
            schema,
            union
                .split(" or ")
                .next()
                .ok_or_else(|| anyhow::anyhow!("union missing variant"))?,
            depth + 1,
        )?,
        name => {
            let object = member(member(schema, "types")?, name)?;
            if let Some(variants) = object.get("variants").and_then(Value::as_array)
                && let Some(variant) = variants.first()
            {
                sample(schema, text(variant)?, depth + 1)?
            } else {
                object_sample(schema, object, depth)?
            }
        }
    })
}

fn object_sample(schema: &Value, object: &Value, depth: usize) -> anyhow::Result<Value> {
    let mut output = serde_json::Map::new();
    let fields = member(object, "fields")?
        .as_array()
        .ok_or_else(|| anyhow::anyhow!("schema fields must be an array"))?;
    for field in fields {
        let required = member(field, "required")?
            .as_bool()
            .ok_or_else(|| anyhow::anyhow!("schema required must be boolean"))?;
        if depth > 0 && !required {
            continue;
        }
        let name = text(member(field, "name")?)?;
        let kind = text(member(field, "type")?)?;
        let description = text(member(field, "description")?)?;
        let mut value = sample(schema, kind, depth + 1)?;
        if required && kind == "String" && ["type", "source", "status"].contains(&name) {
            for prefix in ["always ", "must be "] {
                if let Some((_, tail)) = description.split_once(prefix) {
                    let literal = tail
                        .trim_start_matches(['“', '"', '\''])
                        .split(|character: char| {
                            !character.is_ascii_alphanumeric() && character != '_'
                        })
                        .next()
                        .ok_or_else(|| anyhow::anyhow!("literal missing"))?;
                    value = json!(literal);
                    break;
                }
            }
        }
        if name == "date" && description.contains("Always 0") {
            value = json!(0);
        }
        output.insert(name.to_owned(), value);
    }
    Ok(output.into())
}

fn check_object<Object: DeserializeOwned + Serialize>(
    schema: &Value,
    name: &str,
) -> anyhow::Result<()> {
    let input = sample(schema, name, 0)?;
    let object: Object = serde_json::from_value(input.clone())
        .map_err(|error| anyhow::anyhow!("{name} decode: {error}"))?;
    assert_eq!(
        serde_json::to_value(object)?,
        input,
        "{name} lost or changed an official field"
    );
    Ok(())
}

async fn check_request<RequestType>(
    schema: &Value,
    name: &str,
    bot: &Bot,
    server: &MockServer,
) -> anyhow::Result<()>
where
    RequestType: Request + DeserializeOwned,
    RequestType::Response: Serialize,
{
    let definition = member(member(schema, "methods")?, name)?;
    let input = object_sample(schema, definition, 0)?;
    let response = sample(schema, text(member(definition, "response")?)?, 1)?;
    Mock::given(method("POST"))
        .and(path(format!("/bot123456:INVENTORY/{name}")))
        .and(body_json(&input))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"ok":true,"result":response})),
        )
        .expect(1)
        .mount(server)
        .await;
    let request: RequestType = serde_json::from_value(input.clone())?;
    assert_eq!(RequestType::METHOD.as_str(), name);
    assert_eq!(
        serde_json::to_value(&request)?,
        input,
        "{name} request lost an official parameter"
    );
    let result = bot
        .request(request)
        .await
        .map_err(|error| anyhow::anyhow!("{name} request: {error}"))?;
    assert_eq!(
        serde_json::to_value(result)?,
        response,
        "{name} response type mismatch"
    );
    Ok(())
}

#[test]
fn every_official_object_roundtrips_all_top_level_fields() -> anyhow::Result<()> {
    let schema = schema()?;
    assert_eq!(api::TYPES.len(), 426);
    check_object::<api::Update>(&schema, "Update")?;
    check_object::<api::WebhookInfo>(&schema, "WebhookInfo")?;
    check_object::<api::BotFullInfo>(&schema, "BotFullInfo")?;
    check_object::<api::User>(&schema, "User")?;
    check_object::<api::Chat>(&schema, "Chat")?;
    check_object::<api::ChatFullInfo>(&schema, "ChatFullInfo")?;
    check_object::<api::Message>(&schema, "Message")?;
    check_object::<api::MessageId>(&schema, "MessageId")?;
    check_object::<api::InaccessibleMessage>(&schema, "InaccessibleMessage")?;
    check_object::<api::MaybeInaccessibleMessage>(&schema, "MaybeInaccessibleMessage")?;
    check_object::<api::MessageEntity>(&schema, "MessageEntity")?;
    check_object::<api::TextQuote>(&schema, "TextQuote")?;
    check_object::<api::ExternalReplyInfo>(&schema, "ExternalReplyInfo")?;
    check_object::<api::ReplyParameters>(&schema, "ReplyParameters")?;
    check_object::<api::EphemeralMessageParameters>(&schema, "EphemeralMessageParameters")?;
    check_object::<api::MessageOrigin>(&schema, "MessageOrigin")?;
    check_object::<api::MessageOriginUser>(&schema, "MessageOriginUser")?;
    check_object::<api::MessageOriginHiddenUser>(&schema, "MessageOriginHiddenUser")?;
    check_object::<api::MessageOriginChat>(&schema, "MessageOriginChat")?;
    check_object::<api::MessageOriginChannel>(&schema, "MessageOriginChannel")?;
    check_object::<api::PhotoSize>(&schema, "PhotoSize")?;
    check_object::<api::Animation>(&schema, "Animation")?;
    check_object::<api::Audio>(&schema, "Audio")?;
    check_object::<api::Document>(&schema, "Document")?;
    check_object::<api::LivePhoto>(&schema, "LivePhoto")?;
    check_object::<api::Story>(&schema, "Story")?;
    check_object::<api::VideoQuality>(&schema, "VideoQuality")?;
    check_object::<api::Video>(&schema, "Video")?;
    check_object::<api::VideoNote>(&schema, "VideoNote")?;
    check_object::<api::Voice>(&schema, "Voice")?;
    check_object::<api::Widget>(&schema, "Widget")?;
    check_object::<api::PaidMediaInfo>(&schema, "PaidMediaInfo")?;
    check_object::<api::PaidMedia>(&schema, "PaidMedia")?;
    check_object::<api::PaidMediaLivePhoto>(&schema, "PaidMediaLivePhoto")?;
    check_object::<api::PaidMediaPhoto>(&schema, "PaidMediaPhoto")?;
    check_object::<api::PaidMediaPreview>(&schema, "PaidMediaPreview")?;
    check_object::<api::PaidMediaVideo>(&schema, "PaidMediaVideo")?;
    check_object::<api::Contact>(&schema, "Contact")?;
    check_object::<api::Dice>(&schema, "Dice")?;
    check_object::<api::Link>(&schema, "Link")?;
    check_object::<api::PollMedia>(&schema, "PollMedia")?;
    check_object::<api::InputPollMedia>(&schema, "InputPollMedia")?;
    check_object::<api::InputPollOptionMedia>(&schema, "InputPollOptionMedia")?;
    check_object::<api::PollOption>(&schema, "PollOption")?;
    check_object::<api::InputPollOption>(&schema, "InputPollOption")?;
    check_object::<api::PollAnswer>(&schema, "PollAnswer")?;
    check_object::<api::Poll>(&schema, "Poll")?;
    check_object::<api::ChecklistTask>(&schema, "ChecklistTask")?;
    check_object::<api::Checklist>(&schema, "Checklist")?;
    check_object::<api::InputChecklistTask>(&schema, "InputChecklistTask")?;
    check_object::<api::InputChecklist>(&schema, "InputChecklist")?;
    check_object::<api::Location>(&schema, "Location")?;
    check_object::<api::Venue>(&schema, "Venue")?;
    check_object::<api::WebAppData>(&schema, "WebAppData")?;
    check_object::<api::ProximityAlertTriggered>(&schema, "ProximityAlertTriggered")?;
    check_object::<api::MessageAutoDeleteTimerChanged>(&schema, "MessageAutoDeleteTimerChanged")?;
    check_object::<api::ManagedBotCreated>(&schema, "ManagedBotCreated")?;
    check_object::<api::ManagedBotUpdated>(&schema, "ManagedBotUpdated")?;
    check_object::<api::BotSubscriptionUpdated>(&schema, "BotSubscriptionUpdated")?;
    check_object::<api::MessageGenerationStopped>(&schema, "MessageGenerationStopped")?;
    check_object::<api::PollOptionAdded>(&schema, "PollOptionAdded")?;
    check_object::<api::PollOptionDeleted>(&schema, "PollOptionDeleted")?;
    check_object::<api::ChatBoostAdded>(&schema, "ChatBoostAdded")?;
    check_object::<api::BackgroundFill>(&schema, "BackgroundFill")?;
    check_object::<api::BackgroundFillSolid>(&schema, "BackgroundFillSolid")?;
    check_object::<api::BackgroundFillGradient>(&schema, "BackgroundFillGradient")?;
    check_object::<api::BackgroundFillFreeformGradient>(&schema, "BackgroundFillFreeformGradient")?;
    check_object::<api::BackgroundType>(&schema, "BackgroundType")?;
    check_object::<api::BackgroundTypeFill>(&schema, "BackgroundTypeFill")?;
    check_object::<api::BackgroundTypeWallpaper>(&schema, "BackgroundTypeWallpaper")?;
    check_object::<api::BackgroundTypePattern>(&schema, "BackgroundTypePattern")?;
    check_object::<api::BackgroundTypeChatTheme>(&schema, "BackgroundTypeChatTheme")?;
    check_object::<api::ChatBackground>(&schema, "ChatBackground")?;
    check_object::<api::ChecklistTasksDone>(&schema, "ChecklistTasksDone")?;
    check_object::<api::ChecklistTasksAdded>(&schema, "ChecklistTasksAdded")?;
    check_object::<api::CommunityChatAdded>(&schema, "CommunityChatAdded")?;
    check_object::<api::CommunityChatJoined>(&schema, "CommunityChatJoined")?;
    check_object::<api::CommunityChatRemoved>(&schema, "CommunityChatRemoved")?;
    check_object::<api::ForumTopicCreated>(&schema, "ForumTopicCreated")?;
    check_object::<api::ForumTopicClosed>(&schema, "ForumTopicClosed")?;
    check_object::<api::ForumTopicEdited>(&schema, "ForumTopicEdited")?;
    check_object::<api::ForumTopicReopened>(&schema, "ForumTopicReopened")?;
    check_object::<api::GeneralForumTopicHidden>(&schema, "GeneralForumTopicHidden")?;
    check_object::<api::GeneralForumTopicUnhidden>(&schema, "GeneralForumTopicUnhidden")?;
    check_object::<api::SharedUser>(&schema, "SharedUser")?;
    check_object::<api::UsersShared>(&schema, "UsersShared")?;
    check_object::<api::ChatShared>(&schema, "ChatShared")?;
    check_object::<api::WriteAccessAllowed>(&schema, "WriteAccessAllowed")?;
    check_object::<api::VideoChatScheduled>(&schema, "VideoChatScheduled")?;
    check_object::<api::VideoChatStarted>(&schema, "VideoChatStarted")?;
    check_object::<api::VideoChatEnded>(&schema, "VideoChatEnded")?;
    check_object::<api::VideoChatParticipantsInvited>(&schema, "VideoChatParticipantsInvited")?;
    check_object::<api::PaidMessagePriceChanged>(&schema, "PaidMessagePriceChanged")?;
    check_object::<api::DirectMessagePriceChanged>(&schema, "DirectMessagePriceChanged")?;
    check_object::<api::SuggestedPostApproved>(&schema, "SuggestedPostApproved")?;
    check_object::<api::SuggestedPostApprovalFailed>(&schema, "SuggestedPostApprovalFailed")?;
    check_object::<api::SuggestedPostDeclined>(&schema, "SuggestedPostDeclined")?;
    check_object::<api::SuggestedPostPaid>(&schema, "SuggestedPostPaid")?;
    check_object::<api::SuggestedPostRefunded>(&schema, "SuggestedPostRefunded")?;
    check_object::<api::PaidMessagesWaived>(&schema, "PaidMessagesWaived")?;
    check_object::<api::TonWalletTransfer>(&schema, "TonWalletTransfer")?;
    check_object::<api::GiveawayCreated>(&schema, "GiveawayCreated")?;
    check_object::<api::Giveaway>(&schema, "Giveaway")?;
    check_object::<api::GiveawayWinners>(&schema, "GiveawayWinners")?;
    check_object::<api::GiveawayCompleted>(&schema, "GiveawayCompleted")?;
    check_object::<api::LinkPreviewOptions>(&schema, "LinkPreviewOptions")?;
    check_object::<api::SuggestedPostPrice>(&schema, "SuggestedPostPrice")?;
    check_object::<api::SuggestedPostInfo>(&schema, "SuggestedPostInfo")?;
    check_object::<api::SuggestedPostParameters>(&schema, "SuggestedPostParameters")?;
    check_object::<api::DirectMessagesTopic>(&schema, "DirectMessagesTopic")?;
    check_object::<api::UserProfilePhotos>(&schema, "UserProfilePhotos")?;
    check_object::<api::UserProfileAudios>(&schema, "UserProfileAudios")?;
    check_object::<api::File>(&schema, "File")?;
    check_object::<api::WebAppInfo>(&schema, "WebAppInfo")?;
    check_object::<api::ReplyKeyboardMarkup>(&schema, "ReplyKeyboardMarkup")?;
    check_object::<api::KeyboardButton>(&schema, "KeyboardButton")?;
    check_object::<api::KeyboardButtonRequestUsers>(&schema, "KeyboardButtonRequestUsers")?;
    check_object::<api::KeyboardButtonRequestChat>(&schema, "KeyboardButtonRequestChat")?;
    check_object::<api::KeyboardButtonRequestManagedBot>(
        &schema,
        "KeyboardButtonRequestManagedBot",
    )?;
    check_object::<api::KeyboardButtonPollType>(&schema, "KeyboardButtonPollType")?;
    check_object::<api::ReplyKeyboardRemove>(&schema, "ReplyKeyboardRemove")?;
    check_object::<api::InlineKeyboardMarkup>(&schema, "InlineKeyboardMarkup")?;
    check_object::<api::InlineKeyboardButton>(&schema, "InlineKeyboardButton")?;
    check_object::<api::LoginUrl>(&schema, "LoginUrl")?;
    check_object::<api::SwitchInlineQueryChosenChat>(&schema, "SwitchInlineQueryChosenChat")?;
    check_object::<api::CopyTextButton>(&schema, "CopyTextButton")?;
    check_object::<api::DisabledButton>(&schema, "DisabledButton")?;
    check_object::<api::CallbackQuery>(&schema, "CallbackQuery")?;
    check_object::<api::WidgetQueryType>(&schema, "WidgetQueryType")?;
    check_object::<api::WidgetQueryTypeData>(&schema, "WidgetQueryTypeData")?;
    check_object::<api::WidgetQueryTypeSignData>(&schema, "WidgetQueryTypeSignData")?;
    check_object::<api::WidgetQueryTypeSentTransaction>(&schema, "WidgetQueryTypeSentTransaction")?;
    check_object::<api::WidgetQueryWallet>(&schema, "WidgetQueryWallet")?;
    check_object::<api::WidgetQuery>(&schema, "WidgetQuery")?;
    check_object::<api::SharedWidgetQuery>(&schema, "SharedWidgetQuery")?;
    check_object::<api::ForceReply>(&schema, "ForceReply")?;
    check_object::<api::Community>(&schema, "Community")?;
    check_object::<api::ChatPhoto>(&schema, "ChatPhoto")?;
    check_object::<api::ChatInviteLink>(&schema, "ChatInviteLink")?;
    check_object::<api::ChatAdministratorRights>(&schema, "ChatAdministratorRights")?;
    check_object::<api::ChatMemberUpdated>(&schema, "ChatMemberUpdated")?;
    check_object::<api::ChatMember>(&schema, "ChatMember")?;
    check_object::<api::ChatMemberOwner>(&schema, "ChatMemberOwner")?;
    check_object::<api::ChatMemberAdministrator>(&schema, "ChatMemberAdministrator")?;
    check_object::<api::ChatMemberMember>(&schema, "ChatMemberMember")?;
    check_object::<api::ChatMemberRestricted>(&schema, "ChatMemberRestricted")?;
    check_object::<api::ChatMemberLeft>(&schema, "ChatMemberLeft")?;
    check_object::<api::ChatMemberBanned>(&schema, "ChatMemberBanned")?;
    check_object::<api::ChatJoinRequest>(&schema, "ChatJoinRequest")?;
    check_object::<api::ChatPermissions>(&schema, "ChatPermissions")?;
    check_object::<api::Birthdate>(&schema, "Birthdate")?;
    check_object::<api::BusinessIntro>(&schema, "BusinessIntro")?;
    check_object::<api::BusinessLocation>(&schema, "BusinessLocation")?;
    check_object::<api::BusinessOpeningHoursInterval>(&schema, "BusinessOpeningHoursInterval")?;
    check_object::<api::BusinessOpeningHours>(&schema, "BusinessOpeningHours")?;
    check_object::<api::UserRating>(&schema, "UserRating")?;
    check_object::<api::AreaPosition>(&schema, "AreaPosition")?;
    check_object::<api::TonNft>(&schema, "TonNft")?;
    check_object::<api::TonNftAttribute>(&schema, "TonNftAttribute")?;
    check_object::<api::TonWalletCardSticker>(&schema, "TonWalletCardSticker")?;
    check_object::<api::TonWalletCard>(&schema, "TonWalletCard")?;
    check_object::<api::EmojiType>(&schema, "EmojiType")?;
    check_object::<api::EmojiTypeEmoji>(&schema, "EmojiTypeEmoji")?;
    check_object::<api::EmojiTypeCustomEmoji>(&schema, "EmojiTypeCustomEmoji")?;
    check_object::<api::ChatShareTheme>(&schema, "ChatShareTheme")?;
    check_object::<api::ChatShareThemeEmoji>(&schema, "ChatShareThemeEmoji")?;
    check_object::<api::ChatShareThemeUniqueGift>(&schema, "ChatShareThemeUniqueGift")?;
    check_object::<api::ChatShareThemeBackdrops>(&schema, "ChatShareThemeBackdrops")?;
    check_object::<api::ChatShareThemeBackdrop>(&schema, "ChatShareThemeBackdrop")?;
    check_object::<api::LocationAddress>(&schema, "LocationAddress")?;
    check_object::<api::StoryAreaType>(&schema, "StoryAreaType")?;
    check_object::<api::StoryAreaTypeLocation>(&schema, "StoryAreaTypeLocation")?;
    check_object::<api::StoryAreaTypeSuggestedReaction>(&schema, "StoryAreaTypeSuggestedReaction")?;
    check_object::<api::StoryAreaTypeLink>(&schema, "StoryAreaTypeLink")?;
    check_object::<api::StoryAreaTypeWeather>(&schema, "StoryAreaTypeWeather")?;
    check_object::<api::StoryAreaTypeUniqueGift>(&schema, "StoryAreaTypeUniqueGift")?;
    check_object::<api::StoryArea>(&schema, "StoryArea")?;
    check_object::<api::ChatLocation>(&schema, "ChatLocation")?;
    check_object::<api::ReactionType>(&schema, "ReactionType")?;
    check_object::<api::ReactionTypeEmoji>(&schema, "ReactionTypeEmoji")?;
    check_object::<api::ReactionTypeCustomEmoji>(&schema, "ReactionTypeCustomEmoji")?;
    check_object::<api::ReactionTypePaid>(&schema, "ReactionTypePaid")?;
    check_object::<api::ReactionCount>(&schema, "ReactionCount")?;
    check_object::<api::MessageReactionUpdated>(&schema, "MessageReactionUpdated")?;
    check_object::<api::MessageReactionCountUpdated>(&schema, "MessageReactionCountUpdated")?;
    check_object::<api::ForumTopic>(&schema, "ForumTopic")?;
    check_object::<api::GiftBackground>(&schema, "GiftBackground")?;
    check_object::<api::Gift>(&schema, "Gift")?;
    check_object::<api::Gifts>(&schema, "Gifts")?;
    check_object::<api::UniqueGiftModel>(&schema, "UniqueGiftModel")?;
    check_object::<api::UniqueGiftSymbol>(&schema, "UniqueGiftSymbol")?;
    check_object::<api::UniqueGiftBackdropColors>(&schema, "UniqueGiftBackdropColors")?;
    check_object::<api::UniqueGiftBackdrop>(&schema, "UniqueGiftBackdrop")?;
    check_object::<api::UniqueGiftColors>(&schema, "UniqueGiftColors")?;
    check_object::<api::UniqueGift>(&schema, "UniqueGift")?;
    check_object::<api::GiftInfo>(&schema, "GiftInfo")?;
    check_object::<api::UniqueGiftInfo>(&schema, "UniqueGiftInfo")?;
    check_object::<api::OwnedGift>(&schema, "OwnedGift")?;
    check_object::<api::OwnedGiftRegular>(&schema, "OwnedGiftRegular")?;
    check_object::<api::OwnedGiftUnique>(&schema, "OwnedGiftUnique")?;
    check_object::<api::OwnedGifts>(&schema, "OwnedGifts")?;
    check_object::<api::BotAccessSettings>(&schema, "BotAccessSettings")?;
    check_object::<api::AcceptedGiftTypes>(&schema, "AcceptedGiftTypes")?;
    check_object::<api::StarAmount>(&schema, "StarAmount")?;
    check_object::<api::BotCommand>(&schema, "BotCommand")?;
    check_object::<api::BotCommandScope>(&schema, "BotCommandScope")?;
    check_object::<api::BotCommandScopeDefault>(&schema, "BotCommandScopeDefault")?;
    check_object::<api::BotCommandScopeAllPrivateChats>(&schema, "BotCommandScopeAllPrivateChats")?;
    check_object::<api::BotCommandScopeAllGroupChats>(&schema, "BotCommandScopeAllGroupChats")?;
    check_object::<api::BotCommandScopeAllChatAdministrators>(
        &schema,
        "BotCommandScopeAllChatAdministrators",
    )?;
    check_object::<api::BotCommandScopeChat>(&schema, "BotCommandScopeChat")?;
    check_object::<api::BotCommandScopeChatAdministrators>(
        &schema,
        "BotCommandScopeChatAdministrators",
    )?;
    check_object::<api::BotCommandScopeChatMember>(&schema, "BotCommandScopeChatMember")?;
    check_object::<api::BotName>(&schema, "BotName")?;
    check_object::<api::BotDescription>(&schema, "BotDescription")?;
    check_object::<api::BotShortDescription>(&schema, "BotShortDescription")?;
    check_object::<api::MenuButton>(&schema, "MenuButton")?;
    check_object::<api::MenuButtonCommands>(&schema, "MenuButtonCommands")?;
    check_object::<api::MenuButtonWebApp>(&schema, "MenuButtonWebApp")?;
    check_object::<api::MenuButtonDefault>(&schema, "MenuButtonDefault")?;
    check_object::<api::ChatBoostSource>(&schema, "ChatBoostSource")?;
    check_object::<api::ChatBoostSourcePremium>(&schema, "ChatBoostSourcePremium")?;
    check_object::<api::ChatBoostSourceGiftCode>(&schema, "ChatBoostSourceGiftCode")?;
    check_object::<api::ChatBoostSourceGiveaway>(&schema, "ChatBoostSourceGiveaway")?;
    check_object::<api::ChatBoost>(&schema, "ChatBoost")?;
    check_object::<api::ChatBoostUpdated>(&schema, "ChatBoostUpdated")?;
    check_object::<api::ChatBoostRemoved>(&schema, "ChatBoostRemoved")?;
    check_object::<api::ChatOwnerLeft>(&schema, "ChatOwnerLeft")?;
    check_object::<api::ChatOwnerChanged>(&schema, "ChatOwnerChanged")?;
    check_object::<api::UserChatBoosts>(&schema, "UserChatBoosts")?;
    check_object::<api::BusinessBotRights>(&schema, "BusinessBotRights")?;
    check_object::<api::BusinessConnection>(&schema, "BusinessConnection")?;
    check_object::<api::BusinessMessagesDeleted>(&schema, "BusinessMessagesDeleted")?;
    check_object::<api::SentWebAppMessage>(&schema, "SentWebAppMessage")?;
    check_object::<api::SentGuestMessage>(&schema, "SentGuestMessage")?;
    check_object::<api::PreparedInlineMessage>(&schema, "PreparedInlineMessage")?;
    check_object::<api::PreparedKeyboardButton>(&schema, "PreparedKeyboardButton")?;
    check_object::<api::ResponseParameters>(&schema, "ResponseParameters")?;
    check_object::<api::InputMedia>(&schema, "InputMedia")?;
    check_object::<api::InputMediaAnimation>(&schema, "InputMediaAnimation")?;
    check_object::<api::InputMediaAudio>(&schema, "InputMediaAudio")?;
    check_object::<api::InputMediaDocument>(&schema, "InputMediaDocument")?;
    check_object::<api::InputMediaLink>(&schema, "InputMediaLink")?;
    check_object::<api::InputMediaLivePhoto>(&schema, "InputMediaLivePhoto")?;
    check_object::<api::InputMediaLocation>(&schema, "InputMediaLocation")?;
    check_object::<api::InputMediaPhoto>(&schema, "InputMediaPhoto")?;
    check_object::<api::InputMediaSticker>(&schema, "InputMediaSticker")?;
    check_object::<api::InputMediaVenue>(&schema, "InputMediaVenue")?;
    check_object::<api::InputMediaVideo>(&schema, "InputMediaVideo")?;
    check_object::<api::InputMediaVoiceNote>(&schema, "InputMediaVoiceNote")?;
    check_object::<api::InputFile>(&schema, "InputFile")?;
    check_object::<api::InputPaidMedia>(&schema, "InputPaidMedia")?;
    check_object::<api::InputPaidMediaLivePhoto>(&schema, "InputPaidMediaLivePhoto")?;
    check_object::<api::InputPaidMediaPhoto>(&schema, "InputPaidMediaPhoto")?;
    check_object::<api::InputPaidMediaVideo>(&schema, "InputPaidMediaVideo")?;
    check_object::<api::InputProfilePhoto>(&schema, "InputProfilePhoto")?;
    check_object::<api::InputProfilePhotoStatic>(&schema, "InputProfilePhotoStatic")?;
    check_object::<api::InputProfilePhotoAnimated>(&schema, "InputProfilePhotoAnimated")?;
    check_object::<api::InputStoryContent>(&schema, "InputStoryContent")?;
    check_object::<api::InputStoryContentPhoto>(&schema, "InputStoryContentPhoto")?;
    check_object::<api::InputStoryContentVideo>(&schema, "InputStoryContentVideo")?;
    check_object::<api::Sticker>(&schema, "Sticker")?;
    check_object::<api::StickerSet>(&schema, "StickerSet")?;
    check_object::<api::MaskPosition>(&schema, "MaskPosition")?;
    check_object::<api::InputSticker>(&schema, "InputSticker")?;
    check_object::<api::RichMessage>(&schema, "RichMessage")?;
    check_object::<api::InputRichMessage>(&schema, "InputRichMessage")?;
    check_object::<api::InputRichMessageMedia>(&schema, "InputRichMessageMedia")?;
    check_object::<api::RichMessageButton>(&schema, "RichMessageButton")?;
    check_object::<api::RichText>(&schema, "RichText")?;
    check_object::<api::RichTextBold>(&schema, "RichTextBold")?;
    check_object::<api::RichTextItalic>(&schema, "RichTextItalic")?;
    check_object::<api::RichTextUnderline>(&schema, "RichTextUnderline")?;
    check_object::<api::RichTextStrikethrough>(&schema, "RichTextStrikethrough")?;
    check_object::<api::RichTextSpoiler>(&schema, "RichTextSpoiler")?;
    check_object::<api::RichTextDateTime>(&schema, "RichTextDateTime")?;
    check_object::<api::RichTextTextMention>(&schema, "RichTextTextMention")?;
    check_object::<api::RichTextSubscript>(&schema, "RichTextSubscript")?;
    check_object::<api::RichTextSuperscript>(&schema, "RichTextSuperscript")?;
    check_object::<api::RichTextMarked>(&schema, "RichTextMarked")?;
    check_object::<api::RichTextCode>(&schema, "RichTextCode")?;
    check_object::<api::RichTextCustomEmoji>(&schema, "RichTextCustomEmoji")?;
    check_object::<api::RichTextMathematicalExpression>(&schema, "RichTextMathematicalExpression")?;
    check_object::<api::RichTextUrl>(&schema, "RichTextUrl")?;
    check_object::<api::RichTextEmailAddress>(&schema, "RichTextEmailAddress")?;
    check_object::<api::RichTextPhoneNumber>(&schema, "RichTextPhoneNumber")?;
    check_object::<api::RichTextBankCardNumber>(&schema, "RichTextBankCardNumber")?;
    check_object::<api::RichTextTonAddress>(&schema, "RichTextTonAddress")?;
    check_object::<api::RichTextMention>(&schema, "RichTextMention")?;
    check_object::<api::RichTextHashtag>(&schema, "RichTextHashtag")?;
    check_object::<api::RichTextCashtag>(&schema, "RichTextCashtag")?;
    check_object::<api::RichTextBotCommand>(&schema, "RichTextBotCommand")?;
    check_object::<api::RichTextButton>(&schema, "RichTextButton")?;
    check_object::<api::RichTextAnchor>(&schema, "RichTextAnchor")?;
    check_object::<api::RichTextAnchorLink>(&schema, "RichTextAnchorLink")?;
    check_object::<api::RichTextReference>(&schema, "RichTextReference")?;
    check_object::<api::RichTextReferenceLink>(&schema, "RichTextReferenceLink")?;
    check_object::<api::RichBlockCaption>(&schema, "RichBlockCaption")?;
    check_object::<api::RichBlockTableCell>(&schema, "RichBlockTableCell")?;
    check_object::<api::RichBlockListItem>(&schema, "RichBlockListItem")?;
    check_object::<api::RichBlock>(&schema, "RichBlock")?;
    check_object::<api::RichBlockParagraph>(&schema, "RichBlockParagraph")?;
    check_object::<api::RichBlockSectionHeading>(&schema, "RichBlockSectionHeading")?;
    check_object::<api::RichBlockPreformatted>(&schema, "RichBlockPreformatted")?;
    check_object::<api::RichBlockFooter>(&schema, "RichBlockFooter")?;
    check_object::<api::RichBlockDivider>(&schema, "RichBlockDivider")?;
    check_object::<api::RichBlockMathematicalExpression>(
        &schema,
        "RichBlockMathematicalExpression",
    )?;
    check_object::<api::RichBlockAnchor>(&schema, "RichBlockAnchor")?;
    check_object::<api::RichBlockList>(&schema, "RichBlockList")?;
    check_object::<api::RichBlockBlockQuotation>(&schema, "RichBlockBlockQuotation")?;
    check_object::<api::RichBlockExpandableBlockQuotation>(
        &schema,
        "RichBlockExpandableBlockQuotation",
    )?;
    check_object::<api::RichBlockPullQuotation>(&schema, "RichBlockPullQuotation")?;
    check_object::<api::RichBlockCollage>(&schema, "RichBlockCollage")?;
    check_object::<api::RichBlockSlideshow>(&schema, "RichBlockSlideshow")?;
    check_object::<api::RichBlockTable>(&schema, "RichBlockTable")?;
    check_object::<api::RichBlockDetails>(&schema, "RichBlockDetails")?;
    check_object::<api::RichBlockMap>(&schema, "RichBlockMap")?;
    check_object::<api::RichBlockButtons>(&schema, "RichBlockButtons")?;
    check_object::<api::RichBlockAnimation>(&schema, "RichBlockAnimation")?;
    check_object::<api::RichBlockAudio>(&schema, "RichBlockAudio")?;
    check_object::<api::RichBlockDocument>(&schema, "RichBlockDocument")?;
    check_object::<api::RichBlockPhoto>(&schema, "RichBlockPhoto")?;
    check_object::<api::RichBlockVideo>(&schema, "RichBlockVideo")?;
    check_object::<api::RichBlockVoiceNote>(&schema, "RichBlockVoiceNote")?;
    check_object::<api::RichBlockThinking>(&schema, "RichBlockThinking")?;
    check_object::<api::InputRichBlockListItem>(&schema, "InputRichBlockListItem")?;
    check_object::<api::InputRichBlock>(&schema, "InputRichBlock")?;
    check_object::<api::InputRichBlockParagraph>(&schema, "InputRichBlockParagraph")?;
    check_object::<api::InputRichBlockSectionHeading>(&schema, "InputRichBlockSectionHeading")?;
    check_object::<api::InputRichBlockPreformatted>(&schema, "InputRichBlockPreformatted")?;
    check_object::<api::InputRichBlockFooter>(&schema, "InputRichBlockFooter")?;
    check_object::<api::InputRichBlockDivider>(&schema, "InputRichBlockDivider")?;
    check_object::<api::InputRichBlockMathematicalExpression>(
        &schema,
        "InputRichBlockMathematicalExpression",
    )?;
    check_object::<api::InputRichBlockAnchor>(&schema, "InputRichBlockAnchor")?;
    check_object::<api::InputRichBlockList>(&schema, "InputRichBlockList")?;
    check_object::<api::InputRichBlockBlockQuotation>(&schema, "InputRichBlockBlockQuotation")?;
    check_object::<api::InputRichBlockExpandableBlockQuotation>(
        &schema,
        "InputRichBlockExpandableBlockQuotation",
    )?;
    check_object::<api::InputRichBlockPullQuotation>(&schema, "InputRichBlockPullQuotation")?;
    check_object::<api::InputRichBlockCollage>(&schema, "InputRichBlockCollage")?;
    check_object::<api::InputRichBlockSlideshow>(&schema, "InputRichBlockSlideshow")?;
    check_object::<api::InputRichBlockTable>(&schema, "InputRichBlockTable")?;
    check_object::<api::InputRichBlockDetails>(&schema, "InputRichBlockDetails")?;
    check_object::<api::InputRichBlockMap>(&schema, "InputRichBlockMap")?;
    check_object::<api::InputRichBlockButtons>(&schema, "InputRichBlockButtons")?;
    check_object::<api::InputRichBlockAnimation>(&schema, "InputRichBlockAnimation")?;
    check_object::<api::InputRichBlockAudio>(&schema, "InputRichBlockAudio")?;
    check_object::<api::InputRichBlockDocument>(&schema, "InputRichBlockDocument")?;
    check_object::<api::InputRichBlockPhoto>(&schema, "InputRichBlockPhoto")?;
    check_object::<api::InputRichBlockVideo>(&schema, "InputRichBlockVideo")?;
    check_object::<api::InputRichBlockVoiceNote>(&schema, "InputRichBlockVoiceNote")?;
    check_object::<api::InputRichBlockThinking>(&schema, "InputRichBlockThinking")?;
    check_object::<api::InlineQuery>(&schema, "InlineQuery")?;
    check_object::<api::InlineQueryResultsButton>(&schema, "InlineQueryResultsButton")?;
    check_object::<api::InlineQueryResult>(&schema, "InlineQueryResult")?;
    check_object::<api::InlineQueryResultArticle>(&schema, "InlineQueryResultArticle")?;
    check_object::<api::InlineQueryResultPhoto>(&schema, "InlineQueryResultPhoto")?;
    check_object::<api::InlineQueryResultGif>(&schema, "InlineQueryResultGif")?;
    check_object::<api::InlineQueryResultMpeg4Gif>(&schema, "InlineQueryResultMpeg4Gif")?;
    check_object::<api::InlineQueryResultVideo>(&schema, "InlineQueryResultVideo")?;
    check_object::<api::InlineQueryResultAudio>(&schema, "InlineQueryResultAudio")?;
    check_object::<api::InlineQueryResultVoice>(&schema, "InlineQueryResultVoice")?;
    check_object::<api::InlineQueryResultDocument>(&schema, "InlineQueryResultDocument")?;
    check_object::<api::InlineQueryResultLocation>(&schema, "InlineQueryResultLocation")?;
    check_object::<api::InlineQueryResultVenue>(&schema, "InlineQueryResultVenue")?;
    check_object::<api::InlineQueryResultContact>(&schema, "InlineQueryResultContact")?;
    check_object::<api::InlineQueryResultGame>(&schema, "InlineQueryResultGame")?;
    check_object::<api::InlineQueryResultCachedPhoto>(&schema, "InlineQueryResultCachedPhoto")?;
    check_object::<api::InlineQueryResultCachedGif>(&schema, "InlineQueryResultCachedGif")?;
    check_object::<api::InlineQueryResultCachedMpeg4Gif>(
        &schema,
        "InlineQueryResultCachedMpeg4Gif",
    )?;
    check_object::<api::InlineQueryResultCachedSticker>(&schema, "InlineQueryResultCachedSticker")?;
    check_object::<api::InlineQueryResultCachedDocument>(
        &schema,
        "InlineQueryResultCachedDocument",
    )?;
    check_object::<api::InlineQueryResultCachedVideo>(&schema, "InlineQueryResultCachedVideo")?;
    check_object::<api::InlineQueryResultCachedVoice>(&schema, "InlineQueryResultCachedVoice")?;
    check_object::<api::InlineQueryResultCachedAudio>(&schema, "InlineQueryResultCachedAudio")?;
    check_object::<api::InputMessageContent>(&schema, "InputMessageContent")?;
    check_object::<api::InputTextMessageContent>(&schema, "InputTextMessageContent")?;
    check_object::<api::InputRichMessageContent>(&schema, "InputRichMessageContent")?;
    check_object::<api::InputLocationMessageContent>(&schema, "InputLocationMessageContent")?;
    check_object::<api::InputVenueMessageContent>(&schema, "InputVenueMessageContent")?;
    check_object::<api::InputContactMessageContent>(&schema, "InputContactMessageContent")?;
    check_object::<api::InputInvoiceMessageContent>(&schema, "InputInvoiceMessageContent")?;
    check_object::<api::InputWidgetMessageContent>(&schema, "InputWidgetMessageContent")?;
    check_object::<api::InputSharedWidgetMessageContent>(
        &schema,
        "InputSharedWidgetMessageContent",
    )?;
    check_object::<api::ChosenInlineResult>(&schema, "ChosenInlineResult")?;
    check_object::<api::LabeledPrice>(&schema, "LabeledPrice")?;
    check_object::<api::Invoice>(&schema, "Invoice")?;
    check_object::<api::ShippingAddress>(&schema, "ShippingAddress")?;
    check_object::<api::OrderInfo>(&schema, "OrderInfo")?;
    check_object::<api::ShippingOption>(&schema, "ShippingOption")?;
    check_object::<api::SuccessfulPayment>(&schema, "SuccessfulPayment")?;
    check_object::<api::RefundedPayment>(&schema, "RefundedPayment")?;
    check_object::<api::ShippingQuery>(&schema, "ShippingQuery")?;
    check_object::<api::PreCheckoutQuery>(&schema, "PreCheckoutQuery")?;
    check_object::<api::PaidMediaPurchased>(&schema, "PaidMediaPurchased")?;
    check_object::<api::RevenueWithdrawalState>(&schema, "RevenueWithdrawalState")?;
    check_object::<api::RevenueWithdrawalStatePending>(&schema, "RevenueWithdrawalStatePending")?;
    check_object::<api::RevenueWithdrawalStateSucceeded>(
        &schema,
        "RevenueWithdrawalStateSucceeded",
    )?;
    check_object::<api::RevenueWithdrawalStateFailed>(&schema, "RevenueWithdrawalStateFailed")?;
    check_object::<api::AffiliateInfo>(&schema, "AffiliateInfo")?;
    check_object::<api::TransactionPartner>(&schema, "TransactionPartner")?;
    check_object::<api::TransactionPartnerUser>(&schema, "TransactionPartnerUser")?;
    check_object::<api::TransactionPartnerChat>(&schema, "TransactionPartnerChat")?;
    check_object::<api::TransactionPartnerAffiliateProgram>(
        &schema,
        "TransactionPartnerAffiliateProgram",
    )?;
    check_object::<api::TransactionPartnerFragment>(&schema, "TransactionPartnerFragment")?;
    check_object::<api::TransactionPartnerTelegramAds>(&schema, "TransactionPartnerTelegramAds")?;
    check_object::<api::TransactionPartnerTelegramApi>(&schema, "TransactionPartnerTelegramApi")?;
    check_object::<api::TransactionPartnerOther>(&schema, "TransactionPartnerOther")?;
    check_object::<api::StarTransaction>(&schema, "StarTransaction")?;
    check_object::<api::StarTransactions>(&schema, "StarTransactions")?;
    check_object::<api::PassportData>(&schema, "PassportData")?;
    check_object::<api::PassportFile>(&schema, "PassportFile")?;
    check_object::<api::EncryptedPassportElement>(&schema, "EncryptedPassportElement")?;
    check_object::<api::EncryptedCredentials>(&schema, "EncryptedCredentials")?;
    check_object::<api::PassportElementError>(&schema, "PassportElementError")?;
    check_object::<api::PassportElementErrorDataField>(&schema, "PassportElementErrorDataField")?;
    check_object::<api::PassportElementErrorFrontSide>(&schema, "PassportElementErrorFrontSide")?;
    check_object::<api::PassportElementErrorReverseSide>(
        &schema,
        "PassportElementErrorReverseSide",
    )?;
    check_object::<api::PassportElementErrorSelfie>(&schema, "PassportElementErrorSelfie")?;
    check_object::<api::PassportElementErrorFile>(&schema, "PassportElementErrorFile")?;
    check_object::<api::PassportElementErrorFiles>(&schema, "PassportElementErrorFiles")?;
    check_object::<api::PassportElementErrorTranslationFile>(
        &schema,
        "PassportElementErrorTranslationFile",
    )?;
    check_object::<api::PassportElementErrorTranslationFiles>(
        &schema,
        "PassportElementErrorTranslationFiles",
    )?;
    check_object::<api::PassportElementErrorUnspecified>(
        &schema,
        "PassportElementErrorUnspecified",
    )?;
    check_object::<api::Game>(&schema, "Game")?;
    check_object::<api::CallbackGame>(&schema, "CallbackGame")?;
    check_object::<api::GameHighScore>(&schema, "GameHighScore")?;
    Ok(())
}

#[tokio::test]
async fn every_official_method_sends_its_full_parameter_shape_and_decodes_its_result()
-> anyhow::Result<()> {
    let schema = schema()?;
    let server = MockServer::start().await;
    let bot = Bot::with_api_url("123456:INVENTORY", &server.uri())?.no_proxy()?;
    assert_eq!(api::METHODS.len(), 194);
    check_request::<api::AddStickerToSet>(&schema, "addStickerToSet", &bot, &server).await?;
    check_request::<api::AnswerCallbackQuery>(&schema, "answerCallbackQuery", &bot, &server)
        .await?;
    check_request::<api::AnswerChatJoinRequestQuery>(
        &schema,
        "answerChatJoinRequestQuery",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::AnswerGuestQuery>(&schema, "answerGuestQuery", &bot, &server).await?;
    check_request::<api::AnswerInlineQuery>(&schema, "answerInlineQuery", &bot, &server).await?;
    check_request::<api::AnswerPreCheckoutQuery>(&schema, "answerPreCheckoutQuery", &bot, &server)
        .await?;
    check_request::<api::AnswerShippingQuery>(&schema, "answerShippingQuery", &bot, &server)
        .await?;
    check_request::<api::AnswerWebAppQuery>(&schema, "answerWebAppQuery", &bot, &server).await?;
    check_request::<api::AnswerWidgetQuery>(&schema, "answerWidgetQuery", &bot, &server).await?;
    check_request::<api::ApproveChatJoinRequest>(&schema, "approveChatJoinRequest", &bot, &server)
        .await?;
    check_request::<api::ApproveSuggestedPost>(&schema, "approveSuggestedPost", &bot, &server)
        .await?;
    check_request::<api::BanChatMember>(&schema, "banChatMember", &bot, &server).await?;
    check_request::<api::BanChatSenderChat>(&schema, "banChatSenderChat", &bot, &server).await?;
    check_request::<api::Close>(&schema, "close", &bot, &server).await?;
    check_request::<api::CloseForumTopic>(&schema, "closeForumTopic", &bot, &server).await?;
    check_request::<api::CloseGeneralForumTopic>(&schema, "closeGeneralForumTopic", &bot, &server)
        .await?;
    check_request::<api::ConvertGiftToStars>(&schema, "convertGiftToStars", &bot, &server).await?;
    check_request::<api::CopyMessage>(&schema, "copyMessage", &bot, &server).await?;
    check_request::<api::CopyMessages>(&schema, "copyMessages", &bot, &server).await?;
    check_request::<api::CreateChatInviteLink>(&schema, "createChatInviteLink", &bot, &server)
        .await?;
    check_request::<api::CreateChatSubscriptionInviteLink>(
        &schema,
        "createChatSubscriptionInviteLink",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::CreateForumTopic>(&schema, "createForumTopic", &bot, &server).await?;
    check_request::<api::CreateInvoiceLink>(&schema, "createInvoiceLink", &bot, &server).await?;
    check_request::<api::CreateNewStickerSet>(&schema, "createNewStickerSet", &bot, &server)
        .await?;
    check_request::<api::DeclineChatJoinRequest>(&schema, "declineChatJoinRequest", &bot, &server)
        .await?;
    check_request::<api::DeclineSuggestedPost>(&schema, "declineSuggestedPost", &bot, &server)
        .await?;
    check_request::<api::DeleteAllMessageReactions>(
        &schema,
        "deleteAllMessageReactions",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::DeleteBusinessAccountGift>(
        &schema,
        "deleteBusinessAccountGift",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::DeleteBusinessMessages>(&schema, "deleteBusinessMessages", &bot, &server)
        .await?;
    check_request::<api::DeleteChatPhoto>(&schema, "deleteChatPhoto", &bot, &server).await?;
    check_request::<api::DeleteChatStickerSet>(&schema, "deleteChatStickerSet", &bot, &server)
        .await?;
    check_request::<api::DeleteEphemeralMessage>(&schema, "deleteEphemeralMessage", &bot, &server)
        .await?;
    check_request::<api::DeleteForumTopic>(&schema, "deleteForumTopic", &bot, &server).await?;
    check_request::<api::DeleteMessage>(&schema, "deleteMessage", &bot, &server).await?;
    check_request::<api::DeleteMessageReaction>(&schema, "deleteMessageReaction", &bot, &server)
        .await?;
    check_request::<api::DeleteMessages>(&schema, "deleteMessages", &bot, &server).await?;
    check_request::<api::DeleteMyCommands>(&schema, "deleteMyCommands", &bot, &server).await?;
    check_request::<api::DeleteStickerFromSet>(&schema, "deleteStickerFromSet", &bot, &server)
        .await?;
    check_request::<api::DeleteStickerSet>(&schema, "deleteStickerSet", &bot, &server).await?;
    check_request::<api::DeleteStory>(&schema, "deleteStory", &bot, &server).await?;
    check_request::<api::DeleteWebhook>(&schema, "deleteWebhook", &bot, &server).await?;
    check_request::<api::EditChatInviteLink>(&schema, "editChatInviteLink", &bot, &server).await?;
    check_request::<api::EditChatSubscriptionInviteLink>(
        &schema,
        "editChatSubscriptionInviteLink",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::EditEphemeralMessageCaption>(
        &schema,
        "editEphemeralMessageCaption",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::EditEphemeralMessageMedia>(
        &schema,
        "editEphemeralMessageMedia",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::EditEphemeralMessageReplyMarkup>(
        &schema,
        "editEphemeralMessageReplyMarkup",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::EditEphemeralMessageText>(
        &schema,
        "editEphemeralMessageText",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::EditForumTopic>(&schema, "editForumTopic", &bot, &server).await?;
    check_request::<api::EditGeneralForumTopic>(&schema, "editGeneralForumTopic", &bot, &server)
        .await?;
    check_request::<api::EditMessageCaption>(&schema, "editMessageCaption", &bot, &server).await?;
    check_request::<api::EditMessageChecklist>(&schema, "editMessageChecklist", &bot, &server)
        .await?;
    check_request::<api::EditMessageLiveLocation>(
        &schema,
        "editMessageLiveLocation",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::EditMessageMedia>(&schema, "editMessageMedia", &bot, &server).await?;
    check_request::<api::EditMessageReplyMarkup>(&schema, "editMessageReplyMarkup", &bot, &server)
        .await?;
    check_request::<api::EditMessageText>(&schema, "editMessageText", &bot, &server).await?;
    check_request::<api::EditMessageWidgetData>(&schema, "editMessageWidgetData", &bot, &server)
        .await?;
    check_request::<api::EditSharedWidgetData>(&schema, "editSharedWidgetData", &bot, &server)
        .await?;
    check_request::<api::EditStory>(&schema, "editStory", &bot, &server).await?;
    check_request::<api::EditUserStarSubscription>(
        &schema,
        "editUserStarSubscription",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::ExportChatInviteLink>(&schema, "exportChatInviteLink", &bot, &server)
        .await?;
    check_request::<api::ForwardMessage>(&schema, "forwardMessage", &bot, &server).await?;
    check_request::<api::ForwardMessages>(&schema, "forwardMessages", &bot, &server).await?;
    check_request::<api::GetAvailableGifts>(&schema, "getAvailableGifts", &bot, &server).await?;
    check_request::<api::GetBusinessAccountGifts>(
        &schema,
        "getBusinessAccountGifts",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::GetBusinessAccountStarBalance>(
        &schema,
        "getBusinessAccountStarBalance",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::GetBusinessConnection>(&schema, "getBusinessConnection", &bot, &server)
        .await?;
    check_request::<api::GetChat>(&schema, "getChat", &bot, &server).await?;
    check_request::<api::GetChatAdministrators>(&schema, "getChatAdministrators", &bot, &server)
        .await?;
    check_request::<api::GetChatGifts>(&schema, "getChatGifts", &bot, &server).await?;
    check_request::<api::GetChatMember>(&schema, "getChatMember", &bot, &server).await?;
    check_request::<api::GetChatMemberCount>(&schema, "getChatMemberCount", &bot, &server).await?;
    check_request::<api::GetChatMenuButton>(&schema, "getChatMenuButton", &bot, &server).await?;
    check_request::<api::GetChatShareThemeBackdrops>(
        &schema,
        "getChatShareThemeBackdrops",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::GetCustomEmojiStickers>(&schema, "getCustomEmojiStickers", &bot, &server)
        .await?;
    check_request::<api::GetFile>(&schema, "getFile", &bot, &server).await?;
    check_request::<api::GetForumTopicIconStickers>(
        &schema,
        "getForumTopicIconStickers",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::GetGameHighScores>(&schema, "getGameHighScores", &bot, &server).await?;
    check_request::<api::GetManagedBotAccessSettings>(
        &schema,
        "getManagedBotAccessSettings",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::GetManagedBotToken>(&schema, "getManagedBotToken", &bot, &server).await?;
    check_request::<api::GetMe>(&schema, "getMe", &bot, &server).await?;
    check_request::<api::GetMyCommands>(&schema, "getMyCommands", &bot, &server).await?;
    check_request::<api::GetMyDefaultAdministratorRights>(
        &schema,
        "getMyDefaultAdministratorRights",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::GetMyDescription>(&schema, "getMyDescription", &bot, &server).await?;
    check_request::<api::GetMyName>(&schema, "getMyName", &bot, &server).await?;
    check_request::<api::GetMyShortDescription>(&schema, "getMyShortDescription", &bot, &server)
        .await?;
    check_request::<api::GetMyStarBalance>(&schema, "getMyStarBalance", &bot, &server).await?;
    check_request::<api::GetStarTransactions>(&schema, "getStarTransactions", &bot, &server)
        .await?;
    check_request::<api::GetStickerSet>(&schema, "getStickerSet", &bot, &server).await?;
    check_request::<api::GetUniqueGift>(&schema, "getUniqueGift", &bot, &server).await?;
    check_request::<api::GetUpdates>(&schema, "getUpdates", &bot, &server).await?;
    check_request::<api::GetUserChatBoosts>(&schema, "getUserChatBoosts", &bot, &server).await?;
    check_request::<api::GetUserGifts>(&schema, "getUserGifts", &bot, &server).await?;
    check_request::<api::GetUserPersonalChatMessages>(
        &schema,
        "getUserPersonalChatMessages",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::GetUserProfileAudios>(&schema, "getUserProfileAudios", &bot, &server)
        .await?;
    check_request::<api::GetUserProfilePhotos>(&schema, "getUserProfilePhotos", &bot, &server)
        .await?;
    check_request::<api::GetWebhookInfo>(&schema, "getWebhookInfo", &bot, &server).await?;
    check_request::<api::GiftPremiumSubscription>(
        &schema,
        "giftPremiumSubscription",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::HideGeneralForumTopic>(&schema, "hideGeneralForumTopic", &bot, &server)
        .await?;
    check_request::<api::LeaveChat>(&schema, "leaveChat", &bot, &server).await?;
    check_request::<api::LogOut>(&schema, "logOut", &bot, &server).await?;
    check_request::<api::PinChatMessage>(&schema, "pinChatMessage", &bot, &server).await?;
    check_request::<api::PostStory>(&schema, "postStory", &bot, &server).await?;
    check_request::<api::PromoteChatMember>(&schema, "promoteChatMember", &bot, &server).await?;
    check_request::<api::ReadBusinessMessage>(&schema, "readBusinessMessage", &bot, &server)
        .await?;
    check_request::<api::RefundStarPayment>(&schema, "refundStarPayment", &bot, &server).await?;
    check_request::<api::RemoveBusinessAccountProfilePhoto>(
        &schema,
        "removeBusinessAccountProfilePhoto",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::RemoveChatVerification>(&schema, "removeChatVerification", &bot, &server)
        .await?;
    check_request::<api::RemoveMyProfilePhoto>(&schema, "removeMyProfilePhoto", &bot, &server)
        .await?;
    check_request::<api::RemoveUserVerification>(&schema, "removeUserVerification", &bot, &server)
        .await?;
    check_request::<api::ReopenForumTopic>(&schema, "reopenForumTopic", &bot, &server).await?;
    check_request::<api::ReopenGeneralForumTopic>(
        &schema,
        "reopenGeneralForumTopic",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::ReplaceManagedBotToken>(&schema, "replaceManagedBotToken", &bot, &server)
        .await?;
    check_request::<api::ReplaceStickerInSet>(&schema, "replaceStickerInSet", &bot, &server)
        .await?;
    check_request::<api::RepostStory>(&schema, "repostStory", &bot, &server).await?;
    check_request::<api::RestrictChatMember>(&schema, "restrictChatMember", &bot, &server).await?;
    check_request::<api::RevokeChatInviteLink>(&schema, "revokeChatInviteLink", &bot, &server)
        .await?;
    check_request::<api::SavePreparedInlineMessage>(
        &schema,
        "savePreparedInlineMessage",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::SavePreparedKeyboardButton>(
        &schema,
        "savePreparedKeyboardButton",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::SendAnimation>(&schema, "sendAnimation", &bot, &server).await?;
    check_request::<api::SendAudio>(&schema, "sendAudio", &bot, &server).await?;
    check_request::<api::SendChatAction>(&schema, "sendChatAction", &bot, &server).await?;
    check_request::<api::SendChatJoinRequestWebApp>(
        &schema,
        "sendChatJoinRequestWebApp",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::SendChecklist>(&schema, "sendChecklist", &bot, &server).await?;
    check_request::<api::SendContact>(&schema, "sendContact", &bot, &server).await?;
    check_request::<api::SendDice>(&schema, "sendDice", &bot, &server).await?;
    check_request::<api::SendDocument>(&schema, "sendDocument", &bot, &server).await?;
    check_request::<api::SendGame>(&schema, "sendGame", &bot, &server).await?;
    check_request::<api::SendGift>(&schema, "sendGift", &bot, &server).await?;
    check_request::<api::SendInvoice>(&schema, "sendInvoice", &bot, &server).await?;
    check_request::<api::SendLivePhoto>(&schema, "sendLivePhoto", &bot, &server).await?;
    check_request::<api::SendLocation>(&schema, "sendLocation", &bot, &server).await?;
    check_request::<api::SendMediaGroup>(&schema, "sendMediaGroup", &bot, &server).await?;
    check_request::<api::SendMessage>(&schema, "sendMessage", &bot, &server).await?;
    check_request::<api::SendMessageDraft>(&schema, "sendMessageDraft", &bot, &server).await?;
    check_request::<api::SendPaidMedia>(&schema, "sendPaidMedia", &bot, &server).await?;
    check_request::<api::SendPhoto>(&schema, "sendPhoto", &bot, &server).await?;
    check_request::<api::SendPoll>(&schema, "sendPoll", &bot, &server).await?;
    check_request::<api::SendRichMessage>(&schema, "sendRichMessage", &bot, &server).await?;
    check_request::<api::SendRichMessageDraft>(&schema, "sendRichMessageDraft", &bot, &server)
        .await?;
    check_request::<api::SendSharedWidget>(&schema, "sendSharedWidget", &bot, &server).await?;
    check_request::<api::SendSticker>(&schema, "sendSticker", &bot, &server).await?;
    check_request::<api::SendVenue>(&schema, "sendVenue", &bot, &server).await?;
    check_request::<api::SendVideo>(&schema, "sendVideo", &bot, &server).await?;
    check_request::<api::SendVideoNote>(&schema, "sendVideoNote", &bot, &server).await?;
    check_request::<api::SendVoice>(&schema, "sendVoice", &bot, &server).await?;
    check_request::<api::SendWidget>(&schema, "sendWidget", &bot, &server).await?;
    check_request::<api::SetBusinessAccountBio>(&schema, "setBusinessAccountBio", &bot, &server)
        .await?;
    check_request::<api::SetBusinessAccountGiftSettings>(
        &schema,
        "setBusinessAccountGiftSettings",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::SetBusinessAccountName>(&schema, "setBusinessAccountName", &bot, &server)
        .await?;
    check_request::<api::SetBusinessAccountProfilePhoto>(
        &schema,
        "setBusinessAccountProfilePhoto",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::SetBusinessAccountUsername>(
        &schema,
        "setBusinessAccountUsername",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::SetChatAdministratorCustomTitle>(
        &schema,
        "setChatAdministratorCustomTitle",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::SetChatDescription>(&schema, "setChatDescription", &bot, &server).await?;
    check_request::<api::SetChatMemberTag>(&schema, "setChatMemberTag", &bot, &server).await?;
    check_request::<api::SetChatMenuButton>(&schema, "setChatMenuButton", &bot, &server).await?;
    check_request::<api::SetChatPermissions>(&schema, "setChatPermissions", &bot, &server).await?;
    check_request::<api::SetChatPhoto>(&schema, "setChatPhoto", &bot, &server).await?;
    check_request::<api::SetChatStickerSet>(&schema, "setChatStickerSet", &bot, &server).await?;
    check_request::<api::SetChatTitle>(&schema, "setChatTitle", &bot, &server).await?;
    check_request::<api::SetCustomEmojiStickerSetThumbnail>(
        &schema,
        "setCustomEmojiStickerSetThumbnail",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::SetGameScore>(&schema, "setGameScore", &bot, &server).await?;
    check_request::<api::SetManagedBotAccessSettings>(
        &schema,
        "setManagedBotAccessSettings",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::SetMessageReaction>(&schema, "setMessageReaction", &bot, &server).await?;
    check_request::<api::SetMyCommands>(&schema, "setMyCommands", &bot, &server).await?;
    check_request::<api::SetMyDefaultAdministratorRights>(
        &schema,
        "setMyDefaultAdministratorRights",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::SetMyDescription>(&schema, "setMyDescription", &bot, &server).await?;
    check_request::<api::SetMyName>(&schema, "setMyName", &bot, &server).await?;
    check_request::<api::SetMyProfilePhoto>(&schema, "setMyProfilePhoto", &bot, &server).await?;
    check_request::<api::SetMySettings>(&schema, "setMySettings", &bot, &server).await?;
    check_request::<api::SetMyShortDescription>(&schema, "setMyShortDescription", &bot, &server)
        .await?;
    check_request::<api::SetPassportDataErrors>(&schema, "setPassportDataErrors", &bot, &server)
        .await?;
    check_request::<api::SetStickerEmojiList>(&schema, "setStickerEmojiList", &bot, &server)
        .await?;
    check_request::<api::SetStickerKeywords>(&schema, "setStickerKeywords", &bot, &server).await?;
    check_request::<api::SetStickerMaskPosition>(&schema, "setStickerMaskPosition", &bot, &server)
        .await?;
    check_request::<api::SetStickerPositionInSet>(
        &schema,
        "setStickerPositionInSet",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::SetStickerSetThumbnail>(&schema, "setStickerSetThumbnail", &bot, &server)
        .await?;
    check_request::<api::SetStickerSetTitle>(&schema, "setStickerSetTitle", &bot, &server).await?;
    check_request::<api::SetUserEmojiStatus>(&schema, "setUserEmojiStatus", &bot, &server).await?;
    check_request::<api::SetWebhook>(&schema, "setWebhook", &bot, &server).await?;
    check_request::<api::StopMessageLiveLocation>(
        &schema,
        "stopMessageLiveLocation",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::StopPoll>(&schema, "stopPoll", &bot, &server).await?;
    check_request::<api::TransferBusinessAccountStars>(
        &schema,
        "transferBusinessAccountStars",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::TransferGift>(&schema, "transferGift", &bot, &server).await?;
    check_request::<api::UnbanChatMember>(&schema, "unbanChatMember", &bot, &server).await?;
    check_request::<api::UnbanChatSenderChat>(&schema, "unbanChatSenderChat", &bot, &server)
        .await?;
    check_request::<api::UnhideGeneralForumTopic>(
        &schema,
        "unhideGeneralForumTopic",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::UnpinAllChatMessages>(&schema, "unpinAllChatMessages", &bot, &server)
        .await?;
    check_request::<api::UnpinAllForumTopicMessages>(
        &schema,
        "unpinAllForumTopicMessages",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::UnpinAllGeneralForumTopicMessages>(
        &schema,
        "unpinAllGeneralForumTopicMessages",
        &bot,
        &server,
    )
    .await?;
    check_request::<api::UnpinChatMessage>(&schema, "unpinChatMessage", &bot, &server).await?;
    check_request::<api::UpgradeGift>(&schema, "upgradeGift", &bot, &server).await?;
    check_request::<api::UploadStickerFile>(&schema, "uploadStickerFile", &bot, &server).await?;
    check_request::<api::VerifyChat>(&schema, "verifyChat", &bot, &server).await?;
    check_request::<api::VerifyUser>(&schema, "verifyUser", &bot, &server).await?;
    server.verify().await;
    Ok(())
}

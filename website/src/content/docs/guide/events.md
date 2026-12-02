---
title: Typed events
description: Subscribe to Telegram Update fields with #[event(UpdateEvent::...)], with payload types, routing rules, delivery requirements, and a complete event catalog.
---

A Telegram [`Update`](https://core.telegram.org/bots/api#update) contains `update_id` plus at most one event field such as `message`, `inline_query`, or `callback_query`. Jingzhe exposes those fields through the `UpdateEvent` enum and the `#[event(...)]` attribute macro.

Typed events remove the event-name string and bind the `Update` field to its Rust payload type at compile time:

```rust
#[event(UpdateEvent::InlineQuery)]
async fn inline_query(context: Context, query: InlineQuery) -> anyhow::Result<()> {
    // query is Update.inline_query
    Ok(())
}
```

The macro does not answer Telegram requests automatically. It registers a typed handler; your code still calls `answerInlineQuery`, `answerCallbackQuery`, `sendMessage`, and so on.

## Quick start

Register generated `EventDefinition` values explicitly with `.event(...)`:

```rust title="src/main.rs"
use jingzhe::{
    AnswerInlineQuery, Bot, BotConfig, Context, InlineQuery, InlineQueryResultArticle,
    InputTextMessageContent, UpdateEvent, event,
};

#[event(UpdateEvent::InlineQuery)]
async fn inline_query(
    context: Context,
    query: InlineQuery,
) -> anyhow::Result<()> {
    let result = InlineQueryResultArticle::new(
        "echo-query",
        "Send the query text",
        InputTextMessageContent::new(query.query.clone()),
    );

    context
        .request(AnswerInlineQuery::new(query.id, vec![result.into()]).cache_time(0))
        .await?;
    Ok(())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let token = std::env::var("TELEGRAM_BOT_TOKEN")
        .map_err(|_| anyhow::anyhow!("Set TELEGRAM_BOT_TOKEN"))?;

    Bot::new(BotConfig::new(token))?.event(inline_query).run_polling().await?;
    Ok(())
}
```

The repository also contains a complete [`events`](https://github.com/Jixiangup/jingzhe/blob/main/examples/events.rs) example covering message, inline-query, and callback-query handlers.

## Handler contract

| Requirement | Rule |
| --- | --- |
| Function kind | An `async fn` without generic parameters |
| First argument | `Context` or `Context<State>` |
| Second argument | The payload type shown in the event catalog below |
| Return type | `Result<(), E>` where `E: Into<HandlerError>`, including `anyhow::Result<()>` |
| Registration | `.event(handler_definition)` on `Bot` |
| Network behavior | Registration is local; only the request methods called inside the handler access the network |

The macro generates a constant with the same name as the function, just like `#[command]`. For example, `inline_query` becomes an `EventDefinition<State>` value.

## Registration and routing

Call `.state(...)` before registering handlers:

```rust
let bot = Bot::new(BotConfig::new(token))?
    .state(AppState::new())
    .event(message_event)
    .event(inline_query_event)
    .event(callback_event);
```

Only one handler can be registered for the same `Update` field. Duplicate registration is reported by `validate()` or before the runner starts.

Current route priority is:

1. Typed event handlers registered with `.event(...)` or `.on_event(...)`
2. Typed callback handlers and callback fallback
3. Commands
4. Message fallback registered with `.on_message(...)`
5. Unhandled-update fallback

This priority matters:

- Registering `UpdateEvent::Message` handles every new message, including messages that start with a bot command.
- Registering `UpdateEvent::CallbackQuery` handles the raw callback before `.callback::<Data>(...)` can decode typed callback data.
- Use `.callback::<Data>(...)` when you need `Callback<Data>`; use `#[event(UpdateEvent::CallbackQuery)]` when you need the complete raw `CallbackQuery`.

## Handler examples

### Messages

```rust
#[event(UpdateEvent::Message)]
async fn message_event(
    context: Context,
    message: Message,
) -> anyhow::Result<()> {
    if let Some(text) = message.text {
        context.reply(format!("Received: {text}")).await?;
    }
    Ok(())
}
```

Use `UpdateEvent::EditedMessage`, `ChannelPost`, or `EditedChannelPost` for the other message fields. They all use the [`Message`](https://core.telegram.org/bots/api#message) payload but represent different update fields.

### Inline queries

Inline queries have no current chat, so answer them with `AnswerInlineQuery` instead of `Context::reply(...)`:

```rust
#[event(UpdateEvent::InlineQuery)]
async fn inline_query(
    context: Context,
    query: InlineQuery,
) -> anyhow::Result<()> {
    let result = InlineQueryResultArticle::new(
        "result-1",
        "Reply",
        InputTextMessageContent::new(query.query.clone()),
    );

    context
        .request(AnswerInlineQuery::new(query.id, vec![result.into()]))
        .await?;
    Ok(())
}
```

### Callback queries

```rust
#[event(UpdateEvent::CallbackQuery)]
async fn callback_event(
    context: Context,
    query: CallbackQuery,
) -> anyhow::Result<()> {
    context
        .request(AnswerCallbackQuery::new(query.id).text("Received"))
        .await?;
    Ok(())
}
```

If the button carries typed data derived with `#[derive(CallbackData)]`, prefer `.callback::<Action>(handler)`. That route decodes `Action` and passes `Callback<Action>` to the handler.

### Chat join requests

```rust
#[event(UpdateEvent::ChatJoinRequest)]
async fn join_request(
    context: Context,
    request: ChatJoinRequest,
) -> anyhow::Result<()> {
    context
        .request(ApproveChatJoinRequest::new(request.chat.id, request.from.id))
        .await?;
    Ok(())
}
```

Joining requires the bot to have the appropriate administrator rights. The handler must still perform application-level authorization before approving someone.

## Complete event catalog

Every variant below corresponds to a field on [`Update`](https://core.telegram.org/bots/api#update).

### Messages

| Event | Update field | Payload | What it means |
| --- | --- | --- | --- |
| `UpdateEvent::Message` | `message` | [`Message`](https://core.telegram.org/bots/api#message) | A new incoming message of any kind |
| `UpdateEvent::EditedMessage` | `edited_message` | [`Message`](https://core.telegram.org/bots/api#message) | A message known to the bot was edited |
| `UpdateEvent::ChannelPost` | `channel_post` | [`Message`](https://core.telegram.org/bots/api#message) | A new channel post |
| `UpdateEvent::EditedChannelPost` | `edited_channel_post` | [`Message`](https://core.telegram.org/bots/api#message) | A channel post was edited |

### Business and guest messages

| Event | Update field | Payload | What it means |
| --- | --- | --- | --- |
| `UpdateEvent::BusinessConnection` | `business_connection` | [`BusinessConnection`](https://core.telegram.org/bots/api#businessconnection) | A business-account connection was created, removed, or changed |
| `UpdateEvent::BusinessMessage` | `business_message` | [`Message`](https://core.telegram.org/bots/api#message) | A new message from a connected business account |
| `UpdateEvent::EditedBusinessMessage` | `edited_business_message` | [`Message`](https://core.telegram.org/bots/api#message) | A business message was edited |
| `UpdateEvent::DeletedBusinessMessages` | `deleted_business_messages` | [`BusinessMessagesDeleted`](https://core.telegram.org/bots/api#businessmessagesdeleted) | Messages were deleted from a connected business account |
| `UpdateEvent::GuestMessage` | `guest_message` | [`Message`](https://core.telegram.org/bots/api#message) | A new guest message; reply with [`answerGuestQuery`](https://core.telegram.org/bots/api#answerguestquery) |

### Reactions

| Event | Update field | Payload | What it means |
| --- | --- | --- | --- |
| `UpdateEvent::MessageReaction` | `message_reaction` | [`MessageReactionUpdated`](https://core.telegram.org/bots/api#messagereactionupdated) | A user changed a message reaction |
| `UpdateEvent::MessageReactionCount` | `message_reaction_count` | [`MessageReactionCountUpdated`](https://core.telegram.org/bots/api#messagereactioncountupdated) | Anonymous reaction counts changed |

These events generally require the bot to be an administrator and may need the field in `allowed_updates`.

### Inline, callback, and Widget events

| Event | Update field | Payload | What it means |
| --- | --- | --- | --- |
| `UpdateEvent::InlineQuery` | `inline_query` | [`InlineQuery`](https://core.telegram.org/bots/api#inlinequery) | A user invoked inline mode; answer with [`answerInlineQuery`](https://core.telegram.org/bots/api#answerinlinequery) |
| `UpdateEvent::ChosenInlineResult` | `chosen_inline_result` | [`ChosenInlineResult`](https://core.telegram.org/bots/api#choseninlineresult) | A user selected an inline result |
| `UpdateEvent::CallbackQuery` | `callback_query` | [`CallbackQuery`](https://core.telegram.org/bots/api#callbackquery) | A button callback; answer with [`answerCallbackQuery`](https://core.telegram.org/bots/api#answercallbackquery) |
| `UpdateEvent::WidgetQuery` | `widget_query` | [`WidgetQuery`](https://core.telegram.org/bots/api#widgetquery) | A widget in a bot message sent a query; answer with [`answerWidgetQuery`](https://core.telegram.org/bots/api#answerwidgetquery) |
| `UpdateEvent::SharedWidgetQuery` | `shared_widget_query` | [`SharedWidgetQuery`](https://core.telegram.org/bots/api#sharedwidgetquery) | A forwarded shared widget sent a query |

### Payments and polls

| Event | Update field | Payload | What it means |
| --- | --- | --- | --- |
| `UpdateEvent::ShippingQuery` | `shipping_query` | [`ShippingQuery`](https://core.telegram.org/bots/api#shippingquery) | A flexible-price invoice asks for a shipping option |
| `UpdateEvent::PreCheckoutQuery` | `pre_checkout_query` | [`PreCheckoutQuery`](https://core.telegram.org/bots/api#precheckoutquery) | Telegram asks whether the order may proceed |
| `UpdateEvent::PurchasedPaidMedia` | `purchased_paid_media` | [`PaidMediaPurchased`](https://core.telegram.org/bots/api#paidmediapurchased) | A user completed a paid-media purchase |
| `UpdateEvent::Poll` | `poll` | [`Poll`](https://core.telegram.org/bots/api#poll) | A poll state changed |
| `UpdateEvent::PollAnswer` | `poll_answer` | [`PollAnswer`](https://core.telegram.org/bots/api#pollanswer) | A user changed an answer in a non-anonymous poll |

`ShippingQuery` and `PreCheckoutQuery` must be answered with `answerShippingQuery` and `answerPreCheckoutQuery` respectively.

### Chat membership and boosts

| Event | Update field | Payload | What it means |
| --- | --- | --- | --- |
| `UpdateEvent::MyChatMember` | `my_chat_member` | [`ChatMemberUpdated`](https://core.telegram.org/bots/api#chatmemberupdated) | The bot's own membership status changed |
| `UpdateEvent::ChatMember` | `chat_member` | [`ChatMemberUpdated`](https://core.telegram.org/bots/api#chatmemberupdated) | Another member's status changed |
| `UpdateEvent::ChatJoinRequest` | `chat_join_request` | [`ChatJoinRequest`](https://core.telegram.org/bots/api#chatjoinrequest) | A user requested to join a chat |
| `UpdateEvent::ChatBoost` | `chat_boost` | [`ChatBoostUpdated`](https://core.telegram.org/bots/api#chatboostupdated) | A chat boost was added or changed |
| `UpdateEvent::RemovedChatBoost` | `removed_chat_boost` | [`ChatBoostRemoved`](https://core.telegram.org/bots/api#chatboostremoved) | A chat boost was removed |

`ChatMember`, `ChatJoinRequest`, and boost events usually require administrator rights. `ChatMember` may also require `allowed_updates`.

### Managed bots and subscriptions

| Event | Update field | Payload | What it means |
| --- | --- | --- | --- |
| `UpdateEvent::ManagedBot` | `managed_bot` | [`ManagedBotUpdated`](https://core.telegram.org/bots/api#managedbotupdated) | A managed bot was created, or its token or owner changed |
| `UpdateEvent::Subscription` | `subscription` | [`BotSubscriptionUpdated`](https://core.telegram.org/bots/api#botsubscriptionupdated) | A user's paid subscription changed |
| `UpdateEvent::StoppedMessageGeneration` | `stopped_message_generation` | [`MessageGenerationStopped`](https://core.telegram.org/bots/api#messagegenerationstopped) | A user asked the bot to stop generating a message |

## `allowed_updates` and delivery requirements

Receiving an event type is a Telegram delivery decision, not only a local routing decision. For long polling, configure `allowed_updates` explicitly when you need restricted delivery:

```rust
use jingzhe::{Bot, BotConfig, PollingConfig};

let config = BotConfig::new(token).polling_config(
    PollingConfig::new().allowed_updates([
        "message",
        "callback_query",
        "chat_member",
        "message_reaction",
    ]),
);
let bot = Bot::new(config)?;
```

Typical requirements:

- `message_reaction`, `message_reaction_count`, and `chat_member` may need explicit `allowed_updates`.
- `chat_join_request` requires the bot to have `can_invite_users` in the chat.
- `chosen_inline_result` may require inline feedback collection to be enabled.
- Business and managed-bot events require the corresponding business or management relationship.
- Inline-mode events require inline mode to be enabled for the bot.

The authoritative delivery requirements are the [`Update`](https://core.telegram.org/bots/api#update), [`getUpdates`](https://core.telegram.org/bots/api#getupdates), and [`setWebhook`](https://core.telegram.org/bots/api#setwebhook) documentation.

## Unknown and future events

`UpdateEvent` is `#[non_exhaustive]`. Telegram can add new update kinds in the future, and exhaustive matches in downstream crates must include a wildcard arm:

```rust
match event {
    UpdateEvent::Message => {}
    UpdateEvent::InlineQuery => {}
    _ => {}
}
```

The enum only contains events modeled by this library version. Unknown JSON fields are retained in `Update.extra`. Use `.on_update(...)` to inspect them, or the lower-level `.on_event("future_field", handler)` when you need a custom runtime-checked route.

## Related APIs

| API | Payload | Best for |
| --- | --- | --- |
| `#[event(UpdateEvent::Variant)]` + `.event(...)` | Compiled payload type | Normal typed event routing |
| `.on_event("field", handler)` | Runtime downcast | Custom or unknown fields |
| `.on_message(handler)` | `Context` | Fallback for messages not consumed by commands |
| `.callback::<Data>(handler)` | `Callback<Data>` | Decoded button callback data |
| `.on_update(handler)` | `Context` | Catch-all inspection of otherwise unhandled updates |

Official Telegram references:

- [Update](https://core.telegram.org/bots/api#update)
- [Getting updates](https://core.telegram.org/bots/api#getting-updates)
- [getUpdates](https://core.telegram.org/bots/api#getupdates)
- [setWebhook](https://core.telegram.org/bots/api#setwebhook)
- [AnswerInlineQuery](https://core.telegram.org/bots/api#answerinlinequery)
- [AnswerCallbackQuery](https://core.telegram.org/bots/api#answercallbackquery)

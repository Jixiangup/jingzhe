---
title: Skill development patterns
description: Canonical Jingzhe patterns for state, commands, typed events, callbacks, message fallbacks, Webhook, and verification.
---

These are the patterns the official skill teaches AI assistants to apply. They are intentionally about composition, not about hiding Telegram behavior behind another framework.

## State and commands

Install state before handlers and access it through `context.state()`:

```rust
struct AppState {
    greeting: String,
}

#[command(description = "Start")]
async fn start(context: Context<AppState>) -> anyhow::Result<()> {
    context.reply(&context.state().greeting).await?;
    Ok(())
}

let bot = Bot::new(BotConfig::new(token))?
    .state(AppState { greeting: "Welcome".into() })
    .command(start);
```

Do not use `Context` for cross-message storage. It is created for one update.

## Typed callbacks

Use `CallbackData` for inline-button payloads and register the matching handler with `.callback::<Action>(...)`:

```rust
#[derive(CallbackData)]
enum Action {
    ShowHelp,
    OpenPage { page: u32 },
}

async fn handle_action(
    context: Context<AppState>,
    callback: Callback<Action>,
) -> anyhow::Result<()> {
    callback.answer("Working").await?;

    match callback.data() {
        Action::ShowHelp => context.reply("Help").await?,
        Action::OpenPage { page } => context.reply(format!("Page: {page}")).await?,
    }

    Ok(())
}
```

Callback payloads are limited to 1–64 UTF-8 bytes. The payload routes behavior; it does not grant permissions.

## Events and message fallbacks

Choose the highest-level route that expresses the Telegram event:

- Commands for slash commands.
- Typed events for a specific Update field.
- Typed callbacks for inline-button data.
- `.on_message(...)` for ordinary messages not consumed by a command.
- `.on_callback(...)` for unmatched callback data.

Remember that a typed `UpdateEvent::Message` handler runs before commands. Do not use it when commands must remain a separate route.

## Webhook

Enable the feature explicitly:

```toml
jingzhe = { version = "0.1.0", features = ["webhook"] }
```

Then validate, bind, and publish through `run_webhook`, or merge `webhook_router` into an existing Axum application. The Telegram cloud API requires HTTPS. `allow_http()` is only for an explicitly local Bot API server.

Webhook delivery can duplicate updates. Make side effects idempotent and persist deduplication where required.

## Errors and output

- Propagate failures with context; do not use `unwrap()` in application code.
- Escape external text before HTML or MarkdownV2 formatting.
- Keep text within 4096 characters and captions within 1024 characters.
- Log identifiers and operation names, not secrets or full private messages.
- Treat local request validation as a fast guard, not as proof of Telegram permissions.

The full general checklist is available in the [review checklist](/skill/checklist/).

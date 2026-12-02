---
title: Commands and state
description: Build bots with command macros, Context, shared state, and routing rules.
---

## Define commands

```rust title="src/main.rs"
use jingzhe::{Bot, BotConfig, Context, command};

struct AppState {
    greeting: String,
}

#[command(description = "Start")]
async fn start(context: Context<AppState>) -> anyhow::Result<()> {
    context.reply(&context.state().greeting).await?;
    Ok(())
}

#[command(name = "settings", description = "Open settings")]
async fn open_settings(context: Context<AppState>) -> anyhow::Result<()> {
    context.reply("Settings").await?;
    Ok(())
}
```

Command names default to the function name and can be overridden with `name = "settings"`. If no description is provided, the command name is used. Names, descriptions, and signatures are checked at compile time.

For message, inline-query, callback-query, payment, poll, and other update fields, see [typed events](/guide/events/).

## Register and start

```rust
let bot = Bot::new(BotConfig::new(token))?
    .state(AppState { greeting: "Welcome to Jingzhe".into() })
    .command(start)
    .command(open_settings)
    .on_message(handle_message)
    .callback::<Action>(handle_action);

bot.run_polling().await?;
```

Call `.state(...)` before registering handlers. `run_polling()` validates the registrations and publishes the command menu with `CommandMenuPolicy::BestEffort` by default. A publication failure is logged and does not prevent polling from starting. Use `CommandMenuPolicy::Required` to make publication failure fatal, or `CommandMenuPolicy::Disabled` to disable automatic publication.

State is shared through `Arc<State>`, and `state()` returns `&State`. State does not need to implement `Clone`, and the whole value is not automatically wrapped in a `Mutex`. Each update gets a new Context. Multi-message workflows and persistence are owned by the application.

State must be `Send + Sync + 'static`. Use it for long-lived services such as configuration, HTTP clients, and database pools. Put per-update values on `Context` or in local variables, and store cross-message data in a database or explicit store.

| Data | Preferred location |
| --- | --- |
| Current message, sender, chat, update ID | `Context` |
| Configuration, clients, database pools | `State` |
| Conversation history and cross-message data | Database or explicit store |

The [official skill's Context and state guide](/skill/context-state/) covers the boundary in more detail. The [`postgres`](https://github.com/Jixiangup/jingzhe/blob/main/examples/postgres.rs) example shows a PostgreSQL pool stored in state.

## Context

Context exposes:

- `state()`: access shared state.
- `event()`: access the complete `Update`.
- `message()`, `chat()`, `sender()`: safely access optional fields.
- `request()`: send typed requests.
- `reply()`: reply while referencing the current accessible message.

`reply()` references the current accessible message by default when its ID is non-zero. Use `reply_with(text, None)` to disable the reference, or pass `ReplyParameters` to control it. For keyboards, formatting, and other options, use `context.request(SendMessage::new(...))`.

## Routing rules

- Commands match official `bot_command` entities at offset zero in new `message` updates. Lengths use UTF-16.
- `/start` and `/start@this_bot_username` match, while commands addressed to another bot do not.
- A matched command does not fall through to `.on_message(...)`. Unmatched commands and ordinary messages can use the message fallback.
- Edited messages, channel messages, and unknown events are ignored by default. Opt in with `.on_update(...)`.
- Explicit event handlers take priority over command, message, and callback routes. A field can be registered only once.
- Duplicate command names fail in `validate()` or before startup.

Handlers can return their own error type, such as `anyhow::Result<()>`. `.on_error(...)` can observe asynchronous failures without converting them into success.

See the complete [`examples/polling.rs`](https://github.com/Jixiangup/jingzhe/blob/main/examples/polling.rs).

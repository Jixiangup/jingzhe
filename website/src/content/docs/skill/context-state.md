---
title: Context and state
description: Understand what Context represents, what belongs in application State, and how to combine shared services with per-update handling.
---

`Context` and `State` solve different problems. Keeping the boundary clear avoids hidden global state, incorrect cross-message behavior, and unnecessary locking.

## Context is request-scoped

Every update creates a new `Context`. It carries the current `Update`, a shared client, and a reference to the application state.

| Method | Purpose |
| --- | --- |
| `event()` | Access the complete `Update`, including `update_id` |
| `message()` | Access the current message when the update has one |
| `chat()` | Access the current chat when available |
| `sender()` | Access the user who caused the update when available |
| `state()` | Borrow the shared application state |
| `request()` | Send a typed Telegram request |
| `reply()` | Reply to the current accessible message |
| `reply_with()` | Control whether the reply references a message |

`Context` is not a conversation object. Do not store history or cross-message data on it. Pass data to an explicit state service, database, or other store.

`reply()` references the current accessible message by default. Use `reply_with(text, None)` to send without a quote. Inline callback queries may not have a chat target, so a callback handler must not assume `reply()` is available.

## State is application-owned

Application state is the long-lived value installed with `.state(...)` before handlers are registered:

```rust
struct AppState {
    greeting: String,
}

let bot = Bot::new(BotConfig::new(token))?
    .state(AppState { greeting: "Welcome".into() })
    .command(start);
```

The library shares `Arc<State>` and `context.state()` returns `&State`. State:

- Must be `Send + Sync + 'static`
- Does not need to implement `Clone`
- Is not automatically wrapped in a mutex
- Must be installed before any handler registration

Put long-lived services in state: configuration, HTTP clients, database pools, caches, and application services. Mutable state needs an explicit strategy such as an internal synchronization primitive, a database, or a dedicated store. Do not add a global mutex merely to avoid designing the state boundary.

## What belongs where

| Data | Preferred location |
| --- | --- |
| Current message, sender, chat, update ID | `Context` |
| Bot token, timeouts, feature configuration | `State` |
| PostgreSQL pool or another reusable client | `State` |
| Per-update temporary values | Local variables in the handler |
| Conversation history and cross-message data | Database or explicit store |
| Shared mutable counters or caches | State with explicit synchronization |

## PostgreSQL pool example

A pool is a good example of state:

```rust
use sqlx::PgPool;

struct AppState {
    pool: PgPool,
}

#[command(description = "Count notes")]
async fn count(context: Context<AppState>) -> anyhow::Result<()> {
    let chat = context
        .chat()
        .ok_or_else(|| anyhow::anyhow!("command has no chat target"))?;
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM bot_notes WHERE chat_id = $1",
    )
    .bind(chat.id)
    .fetch_one(&context.state().pool)
    .await?;

    context.reply(format!("Notes: {count}")).await?;
    Ok(())
}
```

See [`examples/postgres.rs`](https://github.com/Jixiangup/jingzhe/blob/main/examples/postgres.rs) for a complete bot that creates a table, writes notes, reads recent rows, and counts records.

Use migrations in production. The example creates its demo table during startup so it can be run independently.

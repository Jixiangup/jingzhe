---
title: Quick start
description: Create your first Jingzhe bot, register a /start command, and run it with long polling.
---

## Set the bot token

Create a bot with [@BotFather](https://t.me/BotFather), then put the token in the process environment:

```sh title="Terminal"
export TELEGRAM_BOT_TOKEN='replace with your bot token'
```

Repository examples also read a `.env` file in the working directory. Copying the template does not overwrite an existing file:

```sh title="Terminal"
cp -n .env.example .env
```

## Write the bot

:::caution[Pre-1.0 breaking change]
Construct the bot with `Bot::new(BotConfig::new(token))`. The token-only `Bot::new(token)` form and `Bot::with_api_url` / `Bot::with_backend` constructors were removed. Runners now publish command menus automatically with `CommandMenuPolicy::BestEffort`; publication failures are logged and do not stop the runner.
:::

Save the following code as your application's `src/main.rs`:

```rust title="src/main.rs"
use anyhow::{Context as _, Result};
use jingzhe::{Bot, BotConfig, Context, command};

#[command(description = "Start")]
async fn start(context: Context) -> Result<()> {
    context.reply("Hello from Jingzhe!").await?;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let token = std::env::var("TELEGRAM_BOT_TOKEN")
        .context("Set TELEGRAM_BOT_TOKEN to the token from @BotFather")?;

    Bot::new(BotConfig::new(token))?.command(start).run_polling().await?;

    Ok(())
}
```

`Bot::new`, command registration, and request construction do not access the network. Network operations start only when `run_polling` is awaited. With registered commands, `run_polling` first attempts to publish the command menu.

## Run

```sh title="Terminal"
cargo run
```

Send `/start` to the bot in Telegram and it should reply with the welcome message. Press Ctrl-C to stop long polling.

## Next

- Use [API requests](/guide/api-requests/) to call built-in Telegram methods directly.
- Use [commands and state](/guide/commands/) to register commands and share application state.
- Use [typed events](/guide/events/) to subscribe to messages, inline queries, callbacks, payments, polls, and other update fields.
- Use [keyboards and callbacks](/guide/keyboards/) to add inline buttons and typed callbacks.

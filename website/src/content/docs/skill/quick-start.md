---
title: Use the skill
description: Install the official skill and ask an AI coding assistant to add typed Jingzhe bot features with a verification-first workflow.
---

## Install the skill

Follow the installation steps in [Official AI skill](/skill/overview/). The assistant should have access to `skills/jingzhe/SKILL.md` before it edits the project.

## Give a concrete request

The best requests name the Telegram behavior, not just the general goal:

```text
Use the jingzhe skill. Add a /settings command that shows an inline keyboard,
and handle the Settings callback with typed callback data. Preserve the
existing AppState and run the project's checks after editing.
```

The assistant should then:

1. Inspect `Cargo.toml`, features, state, and existing handlers.
2. Decide whether the feature belongs in a command, typed event, callback, or message fallback.
3. Extend the existing Bot instead of creating another runtime.
4. Use typed requests and models from the crate root.
5. Run formatting, compile, and test checks.

## Minimal result

A small bot should stay structurally simple:

```rust
use anyhow::{Context as _, Result};
use jingzhe::{Bot, BotConfig, Context as BotContext, command};

#[command(description = "Start the bot")]
async fn start(context: BotContext) -> Result<()> {
    context.reply("Ready").await?;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let token = std::env::var("TELEGRAM_BOT_TOKEN").context("set TELEGRAM_BOT_TOKEN")?;
    let bot = Bot::new(BotConfig::new(token))?.command(start);

    bot.run_polling().await?;
    Ok(())
}
```

With registered commands, `run_polling` publishes the command menu with `CommandMenuPolicy::BestEffort` by default. A publication failure is logged and polling continues. Use `CommandMenuPolicy::Required` or `CommandMenuPolicy::Disabled` to change that behavior.

Do not add an AI provider, session runtime, or unrelated abstraction just because a general-purpose coding assistant is involved. The skill is about using `jingzhe` correctly.

## Verify the result

The assistant should report which checks it actually ran:

```sh
cargo fmt --all -- --check
cargo check
cargo test
```

For Webhook work, feature checks are also required:

```sh
cargo check --features webhook
cargo test --features webhook
```

Next, review the [development patterns](/skill/patterns/) or use the [review checklist](/skill/checklist/).

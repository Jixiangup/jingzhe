<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/jingzhe-logo-dark.svg">
    <img src="assets/brand/jingzhe-logo-light.svg" width="128" alt="Jingzhe logo">
  </picture>
</p>

<h1 align="center">Jingzhe</h1>

<p align="center">
  <strong>Declarative, async, type-safe Rust Telegram Bot API library.</strong>
</p>

<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a>
</p>

> [!WARNING]
> **Pre-1.0 breaking changes**
>
> - Construct bots with `Bot::new(BotConfig::new(token))`. The token-only `Bot::new(token)` form and `Bot::with_api_url` / `Bot::with_backend` constructors were removed.
> - Configure API URL, backend, timeout, proxy, file limits, polling, and command menu behavior through `BotConfig`.
> - `run_polling` and `run_webhook` now publish registered command menus automatically with `CommandMenuPolicy::BestEffort`. Publication failures are logged and do not prevent the receiver from starting. Use `CommandMenuPolicy::Required` to fail startup or `CommandMenuPolicy::Disabled` to opt out.

Jingzhe combines typed API requests, command routing, typed event handling, and message routing behind one `Bot` entry point. It targets **Telegram Bot API 10.5**.

## Documentation

- [Documentation](https://jingzhe.liujixiang.me/) · [Documentation source](website/)
- [API reference](https://docs.rs/jingzhe/0.1.0/jingzhe/)
- [Examples](examples/)
- [Contributing](CONTRIBUTING.md)
- [Telegram Bot API](https://core.telegram.org/bots/api)

## Install

```sh
cargo add jingzhe
cargo add tokio --features macros,rt-multi-thread
cargo add anyhow
```

The default features enable `reqwest` and `rustls-tls`. See the [installation guide](website/src/content/docs/getting-started/installation.md) for alternative HTTP backends and TLS settings.

## Minimal bot

```rust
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

Run it with `cargo run`, then send `/start` to the bot.

## Typed events

Use `#[event(UpdateEvent::InlineQuery)]` to bind an update field and payload type at compile time, then register the generated definition with `.event(...)`:

```rust
use jingzhe::{
    AnswerInlineQuery, Bot, BotConfig, Context, InlineQuery, InlineQueryResultArticle,
    InputTextMessageContent, UpdateEvent, event,
};

#[event(UpdateEvent::InlineQuery)]
async fn inline_query(context: Context, query: InlineQuery) -> anyhow::Result<()> {
    let result = InlineQueryResultArticle::new(
        "result-1",
        "Reply",
        InputTextMessageContent::new(query.query),
    );
    context
        .request(AnswerInlineQuery::new(query.id, vec![result.into()]))
        .await?;
    Ok(())
}

fn inline_bot(token: String) -> jingzhe::Result<Bot> {
    Ok(Bot::new(BotConfig::new(token))?.event(inline_query))
}
```

`UpdateEvent` is `#[non_exhaustive]` and covers all currently modeled Telegram update fields. See the [typed events guide](https://jingzhe.liujixiang.me/guide/events/) for the complete catalog, routing rules, and delivery requirements.

## Development

```sh
cargo test --workspace --all-features

cd website
bun install
bun run dev
```

Licensed under the [MIT License](LICENSE).

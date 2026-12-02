# Jingzhe

[English](README.md) · [简体中文](README.zh-CN.md)

Declarative, async, type-safe Rust Telegram Bot API library.

Jingzhe combines typed API requests, command routing, and update handling behind one `Bot` entry point. It targets **Telegram Bot API 10.5**.

## Documentation

- [Documentation](https://jingzhe.liujixiang.me/) · [Documentation source](website/)
- [API reference](https://docs.rs/jingzhe/0.1.0/jingzhe/)
- [Examples](crates/jingzhe/examples/)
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
use jingzhe::{Bot, Context, command};

#[command(description = "Start")]
async fn start(context: Context) -> Result<()> {
    context.reply("Hello from Jingzhe!").await?;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let token = std::env::var("TELEGRAM_BOT_TOKEN")
        .context("Set TELEGRAM_BOT_TOKEN to the token from @BotFather")?;

    Bot::new(token)?.command(start).run_polling().await?;
    Ok(())
}
```

Run it with `cargo run`, then send `/start` to the bot.

## Development

```sh
cargo test --workspace --all-features

cd website
bun install
bun run dev
```

Licensed under the [MIT License](LICENSE).

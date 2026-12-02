---
title: Installation
description: Add Jingzhe to a Rust project and choose an HTTP backend and TLS implementation.
---

## Requirements

- A Rust toolchain that supports the Rust 2024 edition.
- A bot token from [@BotFather](https://t.me/BotFather).
- Bun when working on the documentation website.

Telegram Bot API documentation: <https://core.telegram.org/bots/api>.

## Add the dependency

```toml title="Cargo.toml"
[dependencies]
jingzhe = "0.1.0"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
anyhow = "1"
```

The default configuration enables `reqwest` and `rustls-tls`, which works for most async applications.

## Feature flags

HTTP backends and TLS are independent feature flags:

| Feature | Purpose | Default |
| --- | --- | --- |
| `reqwest` | Async reqwest backend | Yes |
| `ureq` | ureq backend with network work on Tokio blocking tasks | No |
| `rustls-tls` | Enable Rustls for the selected backend | Yes |
| `native-tls` | Enable Native TLS for the selected backend | No |
| `webhook` | Enable the Axum webhook server and router integration | No |

To use ureq with Native TLS:

```toml title="Cargo.toml"
jingzhe = { version = "0.1.0", default-features = false, features = ["ureq", "native-tls"] }
```

`BotConfig` construction and `ApiClient::new` automatically select the only enabled HTTP backend. Construction returns an actionable error when no backend is enabled or both backends are enabled.

Select a backend explicitly when both backends are compiled:

```rust
use jingzhe::{Bot, BotConfig, HttpBackend};

let bot = Bot::new(BotConfig::new(token).backend(HttpBackend::Reqwest))?;
```

TLS features do not implicitly enable an HTTP backend. Rustls wins when both TLS implementations are enabled. Without TLS, local HTTP endpoints remain available, but HTTPS requests return a configuration error.

## Next

Continue with the [quick start](/getting-started/quick-start/), or read the complete [HTTP backends and TLS](/guide/http/) reference.

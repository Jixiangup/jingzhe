---
title: Examples
description: From minimal requests to complete routing, files, webhooks, and Axum integration.
---

Repository examples live in [`crates/jingzhe/examples`](https://github.com/Jixiangup/jingzhe/tree/main/crates/jingzhe/examples).

| Example | Coverage |
| --- | --- |
| [`get_me`](https://github.com/Jixiangup/jingzhe/blob/main/crates/jingzhe/examples/get_me.rs) | Bot information and the smallest API request |
| [`events`](https://github.com/Jixiangup/jingzhe/blob/main/crates/jingzhe/examples/events.rs) | Typed message, inline-query, and callback-query event handlers |
| [`polling`](https://github.com/Jixiangup/jingzhe/blob/main/crates/jingzhe/examples/polling.rs) | Commands, shared state, message handling, and typed button callbacks |
| [`files`](https://github.com/Jixiangup/jingzhe/blob/main/crates/jingzhe/examples/files.rs) | Uploading, downloading, and reusing Telegram files |
| [`full_api`](https://github.com/Jixiangup/jingzhe/blob/main/crates/jingzhe/examples/full_api.rs) | Typed event macros, rich messages, Widgets, and Inline Mode |
| [`webhook`](https://github.com/Jixiangup/jingzhe/blob/main/crates/jingzhe/examples/webhook.rs) | Standalone Axum webhook service |
| [`axum_integration`](https://github.com/Jixiangup/jingzhe/blob/main/crates/jingzhe/examples/axum_integration.rs) | Merge webhook routes into an existing Axum service |

## Run examples

Regular examples:

```sh title="Terminal"
cargo run -p jingzhe --example get_me
cargo run -p jingzhe --example events
cargo run -p jingzhe --example polling
cargo run -p jingzhe --example files
cargo run -p jingzhe --example full_api
```

Webhook examples require the feature:

```sh title="Terminal"
cargo run -p jingzhe --features webhook --example webhook
cargo run -p jingzhe --features webhook --example axum_integration
```

## Environment variables

Copy the configuration template from the repository root:

```sh title="Terminal"
cp -n .env.example .env
```

At minimum:

```dotenv title=".env"
TELEGRAM_BOT_TOKEN=replace-with-your-bot-token
```

The file examples also need `TELEGRAM_CHAT_ID` and `UPLOAD_PATH`. Webhook examples also need `WEBHOOK_URL` and `WEBHOOK_SECRET`.

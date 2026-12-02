---
title: 安装
description: 在 Rust 项目中安装惊蛰，并选择 HTTP 后端与 TLS 实现。
---

## 环境要求

- 支持 Rust 2024 edition 的工具链。
- 从 [@BotFather](https://t.me/BotFather) 获取的 Bot Token。
- 使用网站开发服务器时需要 Bun。

Telegram Bot API 官方文档：<https://core.telegram.org/bots/api>。

## 添加依赖

```toml title="Cargo.toml"
[dependencies]
jingzhe = "0.1.0"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
anyhow = "1"
```

默认启用 `reqwest` 与 `rustls-tls`，适合大多数异步应用。

## 功能开关

HTTP 后端和 TLS 是独立的功能开关：

| Feature | 作用 | 默认启用 |
| --- | --- | --- |
| `reqwest` | 使用异步 reqwest 后端 | 是 |
| `ureq` | 使用 ureq，网络操作在 Tokio 阻塞任务中执行 | 否 |
| `rustls-tls` | 为已启用的后端启用 Rustls | 是 |
| `native-tls` | 为已启用的后端启用 Native TLS | 否 |
| `webhook` | 启用 Axum Webhook 服务端和路由集成 | 否 |

切换为 ureq 和 Native TLS：

```toml title="Cargo.toml"
jingzhe = { version = "0.1.0", default-features = false, features = ["ureq", "native-tls"] }
```

`BotConfig` 构造和 `ApiClient::new` 会自动选择唯一启用的 HTTP 后端。没有后端或同时启用两个后端时，构造阶段返回包含处理建议的错误。

同时启用两个后端时，显式选择：

```rust
use jingzhe::{Bot, BotConfig, HttpBackend};

let bot = Bot::new(BotConfig::new(token).backend(HttpBackend::Reqwest))?;
```

TLS feature 不会隐式启用 HTTP 后端。同时启用 Rustls 和 Native TLS 时选择 Rustls；未启用 TLS 时仍可访问 HTTP 本地服务，但 HTTPS 请求会返回配置错误。

## 下一步

继续阅读[快速开始](/zh-cn/getting-started/quick-start/)，或直接查看 [HTTP 后端与 TLS](/zh-cn/guide/http/) 的完整选择规则。

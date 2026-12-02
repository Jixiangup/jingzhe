---
title: 自定义 Bot API 服务器
description: 将惊蛰连接到 Telegram 本地 Bot API 服务器或其他兼容 API 根地址。
---

## 概览

Telegram 支持使用自行运行的**本地 Bot API 服务器**，替代 `api.telegram.org` 云服务。大多数机器人不需要这样做，但在需要更大文件、HTTP Webhook、本地网络回调或直接访问服务器文件路径时可以使用。

官方文档：[Using a local Bot API server](https://core.telegram.org/bots/api#using-a-local-bot-api-server)。

惊蛰通过 `BotConfig::api_url` 连接兼容的 API 根地址：

```rust
use jingzhe::{Bot, BotConfig};

let bot = Bot::new(BotConfig::new(token).api_url("http://127.0.0.1:8081"))?;
```

这里的地址是 API 根地址，不要包含 `bot<token>` 或方法名。

## 显式选择 HTTP 后端

同时编译 `reqwest` 和 `ureq` 时，需要显式选择后端：

```rust
use jingzhe::{Bot, BotConfig, HttpBackend};

let bot = Bot::new(BotConfig::new(token).api_url("http://127.0.0.1:8081").backend(HttpBackend::Reqwest))?;
```

如果应用需要独立的客户端，`ApiClient` 仍提供自己的构造器。

## 地址规则与路径前缀

API 根地址必须：

- 使用 `http` 或 `https`。
- 包含主机名。
- 不包含凭据、查询参数或片段。

支持并保留路径前缀：

```rust
let bot = Bot::new(BotConfig::new(token).api_url("http://127.0.0.1:8081/telegram"))?;
```

请求会追加为 `bot<token>/<方法名>`。

## HTTP Webhook

Telegram 官方本地 Bot API 服务器允许 HTTP Webhook、本地 IP 和任意端口。惊蛰默认仍要求 HTTPS，需要显式开启 HTTP：

```rust
use jingzhe::{Bot, BotConfig, WebhookConfig};

let webhook = WebhookConfig::new("http://127.0.0.1:3000/telegram")
    .allow_http()
    .secret_token(secret);

Bot::new(BotConfig::new(token).api_url("http://127.0.0.1:8081"))?
    .run_webhook(webhook)
    .await?;
```

直接设置 Webhook 时：

```rust
bot.request(
    SetWebhook::new("http://127.0.0.1:3000/telegram")
        .allow_http()
        .secret_token(secret),
).await?;
```

只有在 API 根地址是可信任的本地或兼容自建服务器时，才应调用 `allow_http()`。

:::caution
`allow_http()` 只关闭客户端校验，并不会让 `api.telegram.org` 接受 HTTP。连接 Telegram 云端 API 时必须使用 HTTPS Webhook，不要启用 `allow_http()`。
:::

## 文件限制

惊蛰默认上传和下载上限均为 20 MiB。本地服务器和部署环境允许时，可以调高客户端限制：

```rust
let bot = Bot::new(BotConfig::new(token).file_limits(2_000_000_000, 2_000_000_000))?;
```

Telegram 官方方法和本地服务器限制仍然适用。

`InputFile::path` 会从应用进程读取并上传文件，并不表示路径位于本地 Bot API 服务器。如果依赖服务器侧本地文件路径，请根据官方本地服务器行为验证实际请求格式。

## 切换服务器

在云端和本地服务器之间迁移机器人时，应遵循 Telegram 的操作规则：

1. 在本地服务器启动机器人前调用 `logOut`。
2. 从一个本地服务器迁移到另一个本地服务器前调用 `close`。
3. 需要时在调用 `close` 前删除 Webhook。

Telegram 不保证迁移期间的更新投递。请规划停机时间，并保证更新处理幂等。

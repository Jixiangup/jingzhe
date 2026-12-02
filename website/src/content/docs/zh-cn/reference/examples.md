---
title: 示例
description: 从最小请求到完整路由、文件、Webhook 与 Axum 集成。
---

仓库示例位于 [`crates/jingzhe/examples`](https://github.com/Jixiangup/jingzhe/tree/main/crates/jingzhe/examples)。

| 示例 | 内容 |
| --- | --- |
| [`get_me`](https://github.com/Jixiangup/jingzhe/blob/main/crates/jingzhe/examples/get_me.rs) | 查询机器人信息，了解最小 API 请求 |
| [`events`](https://github.com/Jixiangup/jingzhe/blob/main/crates/jingzhe/examples/events.rs) | 类型化消息、内联查询和按钮回调事件处理器 |
| [`polling`](https://github.com/Jixiangup/jingzhe/blob/main/crates/jingzhe/examples/polling.rs) | 命令、共享状态、消息处理与类型化按钮回调 |
| [`files`](https://github.com/Jixiangup/jingzhe/blob/main/crates/jingzhe/examples/files.rs) | 上传、下载与复用 Telegram 文件 |
| [`full_api`](https://github.com/Jixiangup/jingzhe/blob/main/crates/jingzhe/examples/full_api.rs) | 类型化事件宏、富消息、Widgets 与 Inline Mode |
| [`webhook`](https://github.com/Jixiangup/jingzhe/blob/main/crates/jingzhe/examples/webhook.rs) | 独立运行 Axum Webhook 服务 |
| [`axum_integration`](https://github.com/Jixiangup/jingzhe/blob/main/crates/jingzhe/examples/axum_integration.rs) | 将 Webhook 路由接入已有 Axum 服务 |

## 运行示例

普通示例：

```sh title="终端"
cargo run -p jingzhe --example get_me
cargo run -p jingzhe --example events
cargo run -p jingzhe --example polling
cargo run -p jingzhe --example files
cargo run -p jingzhe --example full_api
```

Webhook 示例需要启用 feature：

```sh title="终端"
cargo run -p jingzhe --features webhook --example webhook
cargo run -p jingzhe --features webhook --example axum_integration
```

## 环境变量

在仓库根目录复制配置模板：

```sh title="终端"
cp -n .env.example .env
```

至少填写：

```dotenv title=".env"
TELEGRAM_BOT_TOKEN=替换为你的BotToken
```

文件示例还需要 `TELEGRAM_CHAT_ID` 和 `UPLOAD_PATH`。Webhook 示例还需要 `WEBHOOK_URL` 和 `WEBHOOK_SECRET`。

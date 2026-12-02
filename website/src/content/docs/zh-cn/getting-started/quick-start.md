---
title: 快速开始
description: 创建第一个惊蛰机器人，注册 /start 命令并通过长轮询运行。
---

## 设置 Bot Token

先向 [@BotFather](https://t.me/BotFather) 创建机器人并取得 Token，然后写入进程环境变量：

```sh title="终端"
export TELEGRAM_BOT_TOKEN='替换为你的 Bot Token'
```

仓库示例也支持运行目录中的 `.env`。复制模板时不会覆盖已有文件：

```sh title="终端"
cp -n .env.example .env
```

## 编写机器人

:::caution[1.0 之前的不兼容变更]
使用 `Bot::new(BotConfig::new(token))` 构造 Bot。已移除仅接收 Token 的 `Bot::new(token)`，以及 `Bot::with_api_url` / `Bot::with_backend` 构造器。运行器现在默认使用 `CommandMenuPolicy::BestEffort` 自动发布命令菜单；发布失败只记录日志，不会阻止运行。
:::

将以下代码保存为应用的 `src/main.rs`：

```rust title="src/main.rs"
use anyhow::{Context as _, Result};
use jingzhe::{Bot, BotConfig, Context, command};

#[command(description = "开始使用")]
async fn start(context: Context) -> Result<()> {
    context.reply("你好，欢迎使用惊蛰！").await?;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let token = std::env::var("TELEGRAM_BOT_TOKEN")
        .context("请设置 TELEGRAM_BOT_TOKEN，可从 @BotFather 获取 Bot Token")?;

    Bot::new(BotConfig::new(token))?.command(start).run_polling().await?;

    Ok(())
}
```

`Bot::new`、命令注册和请求构造都不联网。`run_polling` 启动后才执行网络操作；存在已注册命令时，它会先尝试发布命令菜单。

## 运行

```sh title="终端"
cargo run
```

在 Telegram 中向机器人发送 `/start`，应当收到欢迎消息。按 Ctrl-C 停止长轮询。

## 下一步

- 使用 [API 请求](/zh-cn/guide/api-requests/) 直接调用任意内置 Telegram 方法。
- 使用 [命令与状态](/zh-cn/guide/commands/) 注册命令并共享应用状态。
- 使用 [类型化事件](/zh-cn/guide/events/) 订阅消息、内联查询、按钮回调、支付、投票及其他更新字段。
- 使用 [键盘与回调](/zh-cn/guide/keyboards/) 添加内联按钮和类型化回调。

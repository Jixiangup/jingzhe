<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/brand/jingzhe-logo-dark.svg">
    <img src="assets/brand/jingzhe-logo-light.svg" width="128" alt="惊蛰 Logo">
  </picture>
</p>

<h1 align="center">惊蛰</h1>

<p align="center">
  <strong>声明式、异步、类型安全的 Rust Telegram Bot API 库。</strong>
</p>

<p align="center">
  <a href="README.md">English</a> ·
  <a href="README.zh-CN.md">简体中文</a>
</p>

> [!WARNING]
> **1.0 之前的不兼容变更**
>
> - 使用 `Bot::new(BotConfig::new(token))` 构造 Bot。已移除仅接收 Token 的 `Bot::new(token)`，以及 `Bot::with_api_url` / `Bot::with_backend` 构造器。
> - API 地址、HTTP 后端、超时、代理、文件限制、长轮询和命令菜单行为统一通过 `BotConfig` 配置。
> - `run_polling` 和 `run_webhook` 现在默认使用 `CommandMenuPolicy::BestEffort` 自动发布已注册命令菜单。发布失败会记录日志，但不会阻止运行器启动；需要阻止启动时使用 `CommandMenuPolicy::Required`，需要关闭自动发布时使用 `CommandMenuPolicy::Disabled`。

惊蛰将类型化 API 请求、命令路由、类型化事件处理和消息路由整合在同一个 `Bot` 入口中，面向 **Telegram Bot API 10.5**。

## 文档

- [官网文档](https://jingzhe.liujixiang.me/zh-cn/) · [文档源码](website/)
- [Rust API 参考](https://docs.rs/jingzhe/0.1.0/jingzhe/)
- [示例](examples/)
- [贡献指南](CONTRIBUTING.md)
- [Telegram Bot API 官方文档](https://core.telegram.org/bots/api)

## 安装

```sh
cargo add jingzhe
cargo add tokio --features macros,rt-multi-thread
cargo add anyhow
```

默认启用 `reqwest` 与 `rustls-tls`。其他 HTTP 后端和 TLS 配置见[安装文档](website/src/content/docs/zh-cn/getting-started/installation.md)。

## 最小机器人

```rust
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

运行 `cargo run`，然后在 Telegram 中向机器人发送 `/start`。

## 类型化事件

使用 `#[event(UpdateEvent::InlineQuery)]` 在编译期绑定更新字段和载荷类型，再通过 `.event(...)` 注册生成的处理器定义：

```rust
use jingzhe::{
    AnswerInlineQuery, Bot, BotConfig, Context, InlineQuery, InlineQueryResultArticle,
    InputTextMessageContent, UpdateEvent, event,
};

#[event(UpdateEvent::InlineQuery)]
async fn inline_query(context: Context, query: InlineQuery) -> anyhow::Result<()> {
    let result = InlineQueryResultArticle::new(
        "result-1",
        "回复",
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

`UpdateEvent` 标记为 `#[non_exhaustive]`，覆盖当前已建模的全部 Telegram 更新字段。完整事件目录、路由规则和投递要求见[类型化事件指南](https://jingzhe.liujixiang.me/zh-cn/guide/events/)。

## 开发

```sh
cargo test --workspace --all-features

cd website
bun install
bun run dev
```

本项目采用 [MIT 许可证](LICENSE)。

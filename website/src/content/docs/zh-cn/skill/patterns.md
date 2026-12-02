---
title: Skill 开发模式
description: 官方 skill 采用的惊蛰标准模式，包括状态、命令、类型化事件、回调、消息兜底、Webhook 和验证。
---

这些是官方 skill 指导 AI 编码助手使用的模式。重点是正确组合现有能力，而不是再包一层隐藏 Telegram 语义的框架。

## 状态与命令

先安装状态，再注册处理器，并通过 `context.state()` 访问：

```rust
struct AppState {
    greeting: String,
}

#[command(description = "开始使用")]
async fn start(context: Context<AppState>) -> anyhow::Result<()> {
    context.reply(&context.state().greeting).await?;
    Ok(())
}

let bot = Bot::new(BotConfig::new(token))?
    .state(AppState { greeting: "欢迎使用".into() })
    .command(start);
```

不要把 `Context` 当作跨消息状态。它只代表一次更新。

## 类型化回调

内联按钮载荷使用 `CallbackData`，并通过 `.callback::<Action>(...)` 注册匹配的处理器：

```rust
#[derive(CallbackData)]
enum Action {
    ShowHelp,
    OpenPage { page: u32 },
}

async fn handle_action(
    context: Context<AppState>,
    callback: Callback<Action>,
) -> anyhow::Result<()> {
    callback.answer("正在处理").await?;

    match callback.data() {
        Action::ShowHelp => context.reply("帮助").await?,
        Action::OpenPage { page } => context.reply(format!("当前页：{page}")).await?,
    }

    Ok(())
}
```

回调载荷限制为 1–64 UTF-8 字节。载荷只负责路由行为，不代表权限。

## 事件与消息兜底

选择能准确表达 Telegram 事件的最高层抽象：

- 斜杠命令使用命令处理器。
- 特定 Update 字段使用类型化事件。
- 内联按钮数据使用类型化回调。
- 未被命令消费的普通消息使用 `.on_message(...)`。
- 未匹配的回调数据使用 `.on_callback(...)`。

注意：处理 `UpdateEvent::Message` 的类型化事件会先于命令运行。如果命令必须保持独立路由，就不要用这个事件接管全部消息。

## Webhook

显式启用 feature：

```toml
jingzhe = { version = "0.2.0", features = ["webhook"] }
```

然后通过 `run_webhook` 校验、绑定并发布，或者把 `webhook_router` 合并到已有 Axum 应用。Telegram 云端 API 要求 HTTPS，`allow_http()` 只适用于明确连接的本地 Bot API 服务器。

Webhook 可能重复投递更新。需要幂等的副作用，必要时应持久化去重。

## 错误与输出

- 使用上下文传播错误；应用代码不要使用 `unwrap()`。
- 使用 HTML 或 MarkdownV2 前必须转义外部文本。
- 文本不超过 4096 个字符，媒体说明不超过 1024 个字符。
- 日志记录标识符和操作名称，不记录密钥或完整私密消息。
- 本地请求校验只是快速防线，不代表 Telegram 权限一定满足。

完整的通用检查项见[检查清单](/zh-cn/skill/checklist/)。

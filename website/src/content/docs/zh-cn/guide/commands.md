---
title: 命令与状态
description: 使用命令宏、Context、共享状态和路由规则构建机器人。
---

## 定义命令

```rust title="src/main.rs"
use jingzhe::{Context, command};

struct AppState {
    greeting: String,
}

#[command(description = "开始使用")]
async fn start(context: Context<AppState>) -> anyhow::Result<()> {
    context.reply(&context.state().greeting).await?;
    Ok(())
}

#[command(name = "settings", description = "打开设置")]
async fn open_settings(context: Context<AppState>) -> anyhow::Result<()> {
    context.reply("设置").await?;
    Ok(())
}
```

命令名称默认来自函数名，可用 `name = "settings"` 覆盖；说明缺省时使用命令名。名称、说明和签名在编译时校验。

消息、内联查询、按钮回调、支付、投票及其他更新字段见[类型化事件](/zh-cn/guide/events/)。

## 注册与启动

```rust
let bot = Bot::new(token)?
    .state(AppState { greeting: "欢迎使用惊蛰".into() })
    .command(start)
    .command(open_settings)
    .on_message(handle_message)
    .callback::<Action>(handle_action);

bot.validate()?;
bot.publish_commands().await?;
bot.run_polling().await?;
```

`.state(...)` 必须先于处理器注册。`publish_commands().await` 才会显式发布命令菜单；注册本身不会联网。

状态通过 `Arc<State>` 共享，`state()` 返回 `&State`。State 不要求实现 `Clone`，也不会被整个自动加锁。每次更新都会创建新的 Context，跨消息流程和持久化由应用自己的状态或存储维护。

## Context

Context 提供：

- `state()`：访问共享状态。
- `event()`：取得完整的 `Update`。
- `message()`、`chat()`、`sender()`：安全访问可选字段。
- `request()`：发送类型化请求。
- `reply()`：引用当前可访问的消息并回复。

`reply()` 默认引用当前可访问且 ID 非零的消息。使用 `reply_with(text, None)` 禁用引用，或传入 `ReplyParameters` 控制引用。需要键盘、格式等参数时，使用 `context.request(SendMessage::new(...))`。

## 路由规则

- 命令只匹配新 `message` 中从偏移零开始的官方 `bot_command` 实体，长度按 UTF-16 处理。
- `/start` 和 `/start@本机器人用户名` 可匹配；发给其他机器人的命令不会误触发。
- 匹配命令后不再进入 `.on_message(...)`；未匹配命令和普通新消息可进入消息兜底。
- 默认不处理编辑消息、频道消息或未知事件。需要时可通过 `.on_update(...)` 显式接收。
- 显式事件处理器优先于命令、普通消息和回调路由，同一字段只能注册一次。
- 重复命令名在 `validate()` 或启动前报错。

业务处理器可以返回自己的错误类型，例如 `anyhow::Result<()>`。`.on_error(...)` 可以观察异步失败，但不会把失败转换为成功。

完整示例见 [`examples/polling.rs`](https://github.com/Jixiangup/jingzhe/blob/main/crates/jingzhe/examples/polling.rs)。

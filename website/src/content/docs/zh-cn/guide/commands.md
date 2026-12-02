---
title: 命令与状态
description: 使用命令宏、Context、共享状态和路由规则构建机器人。
---

## 定义命令

```rust title="src/main.rs"
use jingzhe::{Bot, BotConfig, Context, command};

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
let bot = Bot::new(BotConfig::new(token))?
    .state(AppState { greeting: "欢迎使用惊蛰".into() })
    .command(start)
    .command(open_settings)
    .on_message(handle_message)
    .callback::<Action>(handle_action);

bot.run_polling().await?;
```

`.state(...)` 必须先于处理器注册。`run_polling()` 默认会校验注册，并使用 `CommandMenuPolicy::BestEffort` 发布命令菜单；发布失败只记录日志，不阻止长轮询启动。需要发布失败即停止时使用 `CommandMenuPolicy::Required`，需要关闭自动发布时使用 `CommandMenuPolicy::Disabled`。

状态通过 `Arc<State>` 共享，`state()` 返回 `&State`。State 不要求实现 `Clone`，也不会被整个自动加锁。每次更新都会创建新的 Context，跨消息流程和持久化由应用自己的状态或存储维护。

State 必须满足 `Send + Sync + 'static`。它适合保存配置、HTTP 客户端和数据库连接池等长期服务。单次更新的数据应放在 `Context` 或局部变量中，跨消息数据应放在数据库或显式存储中。

| 数据 | 推荐位置 |
| --- | --- |
| 当前消息、发送者、聊天、update ID | `Context` |
| 配置、客户端、数据库连接池 | `State` |
| 会话历史和跨消息数据 | 数据库或显式存储 |

更完整的边界说明见[官方 skill 的 Context 与 State 页面](/zh-cn/skill/context-state/)。[`postgres`](https://github.com/Jixiangup/jingzhe/blob/main/examples/postgres.rs) 示例演示了如何在 State 中保存 PostgreSQL 连接池。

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

完整示例见 [`examples/polling.rs`](https://github.com/Jixiangup/jingzhe/blob/main/examples/polling.rs)。

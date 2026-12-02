---
title: Context 与 State
description: 理解 Context 代表什么、哪些内容应放入应用 State，以及如何组合共享服务和单次更新处理。
---

`Context` 和 `State` 解决的是不同问题。边界清楚可以避免隐藏的全局状态、错误的跨消息行为和没有必要的锁。

## Context 是单次请求上下文

每次更新都会创建一个新的 `Context`。它携带当前 `Update`、共享客户端和应用状态的引用。

| 方法 | 用途 |
| --- | --- |
| `event()` | 访问完整 `Update`，包括 `update_id` |
| `message()` | 在当前更新包含消息时访问消息 |
| `chat()` | 在当前更新包含聊天时访问聊天 |
| `sender()` | 在可用时访问触发更新的用户 |
| `state()` | 借用共享应用状态 |
| `request()` | 发送类型化 Telegram 请求 |
| `reply()` | 回复当前可访问消息 |
| `reply_with()` | 控制回复是否引用消息 |

`Context` 不是会话对象。不要把历史记录或跨消息数据放在 `Context` 上。应传递给显式的状态服务、数据库或其他存储。

`reply()` 默认引用当前可访问消息。使用 `reply_with(text, None)` 可以不引用。内联回调查询可能没有聊天目标，因此回调处理器不能假定 `reply()` 一定可用。

## State 属于应用

应用状态是通过 `.state(...)` 安装、由整个 Bot 长期共享的值：

```rust
struct AppState {
    greeting: String,
}

let bot = Bot::new(BotConfig::new(token))?
    .state(AppState { greeting: "欢迎使用".into() })
    .command(start);
```

库通过 `Arc<State>` 共享状态，`context.state()` 返回 `&State`。State：

- 必须满足 `Send + Sync + 'static`
- 不需要实现 `Clone`
- 不会自动套上 Mutex
- 必须在任何处理器注册之前安装

长期服务适合放在 State 中：配置、HTTP 客户端、数据库连接池、缓存和应用服务。可变状态需要明确策略，例如内部同步原语、数据库或专用 store。不要为了避免设计状态边界而引入全局 Mutex。

## 数据应该放在哪里

| 数据 | 推荐位置 |
| --- | --- |
| 当前消息、发送者、聊天、update ID | `Context` |
| Bot Token、超时、功能配置 | `State` |
| PostgreSQL 连接池或其他可复用客户端 | `State` |
| 单次更新内的临时值 | 处理器局部变量 |
| 会话历史和跨消息数据 | 数据库或显式存储 |
| 共享可变计数器或缓存 | 带明确同步策略的 State |

## PostgreSQL 连接池示例

连接池是 State 的典型用法：

```rust
use sqlx::PgPool;

struct AppState {
    pool: PgPool,
}

#[command(description = "统计笔记")]
async fn count(context: Context<AppState>) -> anyhow::Result<()> {
    let chat = context
        .chat()
        .ok_or_else(|| anyhow::anyhow!("命令没有聊天目标"))?;
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM bot_notes WHERE chat_id = $1",
    )
    .bind(chat.id)
    .fetch_one(&context.state().pool)
    .await?;

    context.reply(format!("笔记数量：{count}")).await?;
    Ok(())
}
```

完整示例见 [`examples/postgres.rs`](https://github.com/Jixiangup/jingzhe/blob/main/examples/postgres.rs)，演示了创建表、写入笔记、读取最近记录和统计数量。

生产环境应使用迁移管理数据库结构。示例为了能够独立运行，在启动时创建演示表。

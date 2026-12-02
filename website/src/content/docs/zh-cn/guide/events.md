---
title: 类型化事件
description: 使用 #[event(UpdateEvent::...)] 订阅 Telegram Update 字段，了解载荷类型、路由规则、投递要求与完整事件目录。
---

Telegram 的 [`Update`](https://core.telegram.org/bots/api#update) 包含 `update_id`，并且每次最多包含一个事件字段，例如 `message`、`inline_query` 或 `callback_query`。惊蛰通过 `UpdateEvent` 枚举和 `#[event(...)]` 属性宏把这些字段暴露为类型化处理器。

类型化事件不需要事件名字符串，会在编译期把 `Update` 字段和 Rust 载荷类型绑定起来：

```rust
#[event(UpdateEvent::InlineQuery)]
async fn inline_query(context: Context, query: InlineQuery) -> anyhow::Result<()> {
    // query 就是 Update.inline_query
    Ok(())
}
```

宏不会自动调用 Telegram 接口。它只负责注册类型化处理器；真正的业务能力仍由处理器调用 `answerInlineQuery`、`answerCallbackQuery`、`sendMessage` 等方法完成。

## 快速开始

使用 `.event(...)` 显式注册宏生成的 `EventDefinition`：

```rust title="src/main.rs"
use jingzhe::{
    AnswerInlineQuery, Bot, BotConfig, Context, InlineQuery, InlineQueryResultArticle,
    InputTextMessageContent, UpdateEvent, event,
};

#[event(UpdateEvent::InlineQuery)]
async fn inline_query(
    context: Context,
    query: InlineQuery,
) -> anyhow::Result<()> {
    let result = InlineQueryResultArticle::new(
        "echo-query",
        "发送查询内容",
        InputTextMessageContent::new(query.query.clone()),
    );

    context
        .request(AnswerInlineQuery::new(query.id, vec![result.into()]).cache_time(0))
        .await?;
    Ok(())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let token = std::env::var("TELEGRAM_BOT_TOKEN")
        .map_err(|_| anyhow::anyhow!("请设置 TELEGRAM_BOT_TOKEN"))?;

    Bot::new(BotConfig::new(token))?.event(inline_query).run_polling().await?;
    Ok(())
}
```

仓库还提供了可直接运行的 [`events`](https://github.com/Jixiangup/jingzhe/blob/main/examples/events.rs) 示例，覆盖消息、内联查询和按钮回调处理器。

## 处理器签名

| 要求 | 规则 |
| --- | --- |
| 函数类型 | 无泛型参数的 `async fn` |
| 第一个参数 | `Context` 或 `Context<State>` |
| 第二个参数 | 下方事件目录列出的载荷类型 |
| 返回类型 | `Result<(), E>`，其中 `E: Into<HandlerError>`，例如 `anyhow::Result<()>` |
| 注册方式 | 在 `Bot` 上调用 `.event(handler_definition)` |
| 网络行为 | 注册本身不联网；只有处理器内部调用的请求方法会访问网络 |

和 `#[command]` 一样，宏会生成与函数同名的常量。例如 `inline_query` 会生成一个 `EventDefinition<State>` 值。

## 注册与路由

`.state(...)` 必须在注册处理器之前调用：

```rust
let bot = Bot::new(BotConfig::new(token))?
    .state(AppState::new())
    .event(message_event)
    .event(inline_query_event)
    .event(callback_event);
```

同一个 `Update` 字段只能注册一个处理器。重复注册会在 `validate()` 或运行器启动前报错。

当前路由优先级为：

1. 通过 `.event(...)` 或 `.on_event(...)` 注册的类型化事件处理器
2. 类型化回调和回调兜底处理器
3. 命令
4. 通过 `.on_message(...)` 注册的普通消息兜底
5. 未处理更新兜底

因此需要特别注意：

- 注册 `UpdateEvent::Message` 会接管所有新消息，包括以命令开头的消息。
- 注册 `UpdateEvent::CallbackQuery` 会先于 `.callback::<Data>(...)` 接住原始回调。
- 需要 `Callback<Data>` 时使用 `.callback::<Data>(...)`；需要完整原始 `CallbackQuery` 时使用 `#[event(UpdateEvent::CallbackQuery)]`。

## 常见事件示例

### 消息

```rust
#[event(UpdateEvent::Message)]
async fn message_event(
    context: Context,
    message: Message,
) -> anyhow::Result<()> {
    if let Some(text) = message.text {
        context.reply(format!("收到消息：{text}")).await?;
    }
    Ok(())
}
```

其他消息字段使用 `UpdateEvent::EditedMessage`、`ChannelPost` 或 `EditedChannelPost`。它们都使用 [`Message`](https://core.telegram.org/bots/api#message) 载荷，但对应不同事件字段。

### 内联查询

内联查询没有当前聊天，应调用 `AnswerInlineQuery`，不能假定可以 `Context::reply(...)`：

```rust
#[event(UpdateEvent::InlineQuery)]
async fn inline_query(
    context: Context,
    query: InlineQuery,
) -> anyhow::Result<()> {
    let result = InlineQueryResultArticle::new(
        "result-1",
        "回复",
        InputTextMessageContent::new(query.query.clone()),
    );

    context
        .request(AnswerInlineQuery::new(query.id, vec![result.into()]))
        .await?;
    Ok(())
}
```

### 按钮回调

```rust
#[event(UpdateEvent::CallbackQuery)]
async fn callback_event(
    context: Context,
    query: CallbackQuery,
) -> anyhow::Result<()> {
    context
        .request(AnswerCallbackQuery::new(query.id).text("已收到"))
        .await?;
    Ok(())
}
```

如果按钮携带 `#[derive(CallbackData)]` 类型化数据，优先使用 `.callback::<Action>(handler)`。该路由会先解码 `Action`，再把 `Callback<Action>` 传给处理器。

### 聊天加入请求

```rust
#[event(UpdateEvent::ChatJoinRequest)]
async fn join_request(
    context: Context,
    request: ChatJoinRequest,
) -> anyhow::Result<()> {
    context
        .request(ApproveChatJoinRequest::new(request.chat.id, request.from.id))
        .await?;
    Ok(())
}
```

机器人需要具备相应管理员权限。批准前仍应执行应用自己的权限和业务校验。

## 完整事件目录

以下每个变体都对应 [`Update`](https://core.telegram.org/bots/api#update) 的一个字段。

### 消息

| 事件 | Update 字段 | 载荷 | 含义 |
| --- | --- | --- | --- |
| `UpdateEvent::Message` | `message` | [`Message`](https://core.telegram.org/bots/api#message) | 任意类型的新消息 |
| `UpdateEvent::EditedMessage` | `edited_message` | [`Message`](https://core.telegram.org/bots/api#message) | 机器人已知消息的编辑版本 |
| `UpdateEvent::ChannelPost` | `channel_post` | [`Message`](https://core.telegram.org/bots/api#message) | 频道新帖子 |
| `UpdateEvent::EditedChannelPost` | `edited_channel_post` | [`Message`](https://core.telegram.org/bots/api#message) | 频道帖子的编辑版本 |

### 商业与访客消息

| 事件 | Update 字段 | 载荷 | 含义 |
| --- | --- | --- | --- |
| `UpdateEvent::BusinessConnection` | `business_connection` | [`BusinessConnection`](https://core.telegram.org/bots/api#businessconnection) | 商业账户连接被创建、移除或修改 |
| `UpdateEvent::BusinessMessage` | `business_message` | [`Message`](https://core.telegram.org/bots/api#message) | 已连接商业账户的新消息 |
| `UpdateEvent::EditedBusinessMessage` | `edited_business_message` | [`Message`](https://core.telegram.org/bots/api#message) | 商业账户消息的编辑版本 |
| `UpdateEvent::DeletedBusinessMessages` | `deleted_business_messages` | [`BusinessMessagesDeleted`](https://core.telegram.org/bots/api#businessmessagesdeleted) | 商业账户消息被删除 |
| `UpdateEvent::GuestMessage` | `guest_message` | [`Message`](https://core.telegram.org/bots/api#message) | 新的访客消息；使用 [`answerGuestQuery`](https://core.telegram.org/bots/api#answerguestquery) 回复 |

### 消息回应

| 事件 | Update 字段 | 载荷 | 含义 |
| --- | --- | --- | --- |
| `UpdateEvent::MessageReaction` | `message_reaction` | [`MessageReactionUpdated`](https://core.telegram.org/bots/api#messagereactionupdated) | 用户修改了消息回应 |
| `UpdateEvent::MessageReactionCount` | `message_reaction_count` | [`MessageReactionCountUpdated`](https://core.telegram.org/bots/api#messagereactioncountupdated) | 匿名回应数量发生变化 |

这些事件通常要求机器人是管理员，并可能需要把字段加入 `allowed_updates`。

### 内联、回调与 Widget

| 事件 | Update 字段 | 载荷 | 含义 |
| --- | --- | --- | --- |
| `UpdateEvent::InlineQuery` | `inline_query` | [`InlineQuery`](https://core.telegram.org/bots/api#inlinequery) | 用户使用内联模式；使用 [`answerInlineQuery`](https://core.telegram.org/bots/api#answerinlinequery) 回答 |
| `UpdateEvent::ChosenInlineResult` | `chosen_inline_result` | [`ChosenInlineResult`](https://core.telegram.org/bots/api#choseninlineresult) | 用户选择了内联查询结果 |
| `UpdateEvent::CallbackQuery` | `callback_query` | [`CallbackQuery`](https://core.telegram.org/bots/api#callbackquery) | 按钮回调；使用 [`answerCallbackQuery`](https://core.telegram.org/bots/api#answercallbackquery) 回答 |
| `UpdateEvent::WidgetQuery` | `widget_query` | [`WidgetQuery`](https://core.telegram.org/bots/api#widgetquery) | 机器人消息中的 Widget 发起查询；使用 [`answerWidgetQuery`](https://core.telegram.org/bots/api#answerwidgetquery) 回答 |
| `UpdateEvent::SharedWidgetQuery` | `shared_widget_query` | [`SharedWidgetQuery`](https://core.telegram.org/bots/api#sharedwidgetquery) | 转发的共享 Widget 发起查询 |

### 支付与投票

| 事件 | Update 字段 | 载荷 | 含义 |
| --- | --- | --- | --- |
| `UpdateEvent::ShippingQuery` | `shipping_query` | [`ShippingQuery`](https://core.telegram.org/bots/api#shippingquery) | 灵活价格发票请求配送选项 |
| `UpdateEvent::PreCheckoutQuery` | `pre_checkout_query` | [`PreCheckoutQuery`](https://core.telegram.org/bots/api#precheckoutquery) | Telegram 询问订单是否可以继续 |
| `UpdateEvent::PurchasedPaidMedia` | `purchased_paid_media` | [`PaidMediaPurchased`](https://core.telegram.org/bots/api#paidmediapurchased) | 用户完成付费媒体购买 |
| `UpdateEvent::Poll` | `poll` | [`Poll`](https://core.telegram.org/bots/api#poll) | 投票状态变化 |
| `UpdateEvent::PollAnswer` | `poll_answer` | [`PollAnswer`](https://core.telegram.org/bots/api#pollanswer) | 用户在非匿名投票中修改答案 |

`ShippingQuery` 和 `PreCheckoutQuery` 必须分别通过 `answerShippingQuery` 与 `answerPreCheckoutQuery` 回答。

### 聊天成员与 Boost

| 事件 | Update 字段 | 载荷 | 含义 |
| --- | --- | --- | --- |
| `UpdateEvent::MyChatMember` | `my_chat_member` | [`ChatMemberUpdated`](https://core.telegram.org/bots/api#chatmemberupdated) | 机器人自身的成员状态变化 |
| `UpdateEvent::ChatMember` | `chat_member` | [`ChatMemberUpdated`](https://core.telegram.org/bots/api#chatmemberupdated) | 其他聊天成员的状态变化 |
| `UpdateEvent::ChatJoinRequest` | `chat_join_request` | [`ChatJoinRequest`](https://core.telegram.org/bots/api#chatjoinrequest) | 用户申请加入聊天 |
| `UpdateEvent::ChatBoost` | `chat_boost` | [`ChatBoostUpdated`](https://core.telegram.org/bots/api#chatboostupdated) | 聊天 Boost 被添加或修改 |
| `UpdateEvent::RemovedChatBoost` | `removed_chat_boost` | [`ChatBoostRemoved`](https://core.telegram.org/bots/api#chatboostremoved) | 聊天 Boost 被移除 |

`ChatMember`、`ChatJoinRequest` 和 Boost 事件通常要求管理员权限，`ChatMember` 还可能需要 `allowed_updates`。

### 受管理机器人与订阅

| 事件 | Update 字段 | 载荷 | 含义 |
| --- | --- | --- | --- |
| `UpdateEvent::ManagedBot` | `managed_bot` | [`ManagedBotUpdated`](https://core.telegram.org/bots/api#managedbotupdated) | 受管理机器人被创建，或其 Token、Owner 变化 |
| `UpdateEvent::Subscription` | `subscription` | [`BotSubscriptionUpdated`](https://core.telegram.org/bots/api#botsubscriptionupdated) | 用户付费订阅发生变化 |
| `UpdateEvent::StoppedMessageGeneration` | `stopped_message_generation` | [`MessageGenerationStopped`](https://core.telegram.org/bots/api#messagegenerationstopped) | 用户要求机器人停止生成消息 |

## `allowed_updates` 与投递条件

能否收到某类事件由 Telegram 决定，不只是本地路由问题。长轮询需要限制事件种类时，可以显式配置 `allowed_updates`：

```rust
use jingzhe::{Bot, BotConfig, PollingConfig};

let config = BotConfig::new(token).polling_config(
    PollingConfig::new().allowed_updates([
        "message",
        "callback_query",
        "chat_member",
        "message_reaction",
    ]),
);
let bot = Bot::new(config)?;
```

常见要求：

- `message_reaction`、`message_reaction_count`、`chat_member` 可能需要显式 `allowed_updates`。
- `chat_join_request` 要求机器人拥有聊天的 `can_invite_users` 权限。
- `chosen_inline_result` 可能需要启用内联反馈收集。
- 商业事件和受管理机器人事件要求对应的连接或管理关系。
- Inline Mode 事件要求 BotFather 中已启用内联模式。

最终投递条件以 [`Update`](https://core.telegram.org/bots/api#update)、[`getUpdates`](https://core.telegram.org/bots/api#getupdates) 和 [`setWebhook`](https://core.telegram.org/bots/api#setwebhook) 官方文档为准。

## 未知与未来事件

`UpdateEvent` 标记为 `#[non_exhaustive]`。Telegram 未来可能新增更新类型，因此外部 crate 的穷尽匹配必须包含兜底分支：

```rust
match event {
    UpdateEvent::Message => {}
    UpdateEvent::InlineQuery => {}
    _ => {}
}
```

枚举只包含当前库版本已建模的事件。未知 JSON 字段会保留在 `Update.extra`。可以通过 `.on_update(...)` 检查原始数据，或在确实需要运行时字段名时使用底层 `.on_event("future_field", handler)`。

## 相关 API 对比

| API | 载荷 | 适用场景 |
| --- | --- | --- |
| `#[event(UpdateEvent::Variant)]` + `.event(...)` | 编译期确定的载荷类型 | 常规类型化事件路由 |
| `.on_event("field", handler)` | 运行时 downcast | 自定义或未知字段 |
| `.on_message(handler)` | `Context` | 未被命令消费的消息兜底 |
| `.callback::<Data>(handler)` | `Callback<Data>` | 已解码的按钮回调数据 |
| `.on_update(handler)` | `Context` | 检查所有未处理更新 |

Telegram 官方参考：

- [Update](https://core.telegram.org/bots/api#update)
- [Getting updates](https://core.telegram.org/bots/api#getting-updates)
- [getUpdates](https://core.telegram.org/bots/api#getupdates)
- [setWebhook](https://core.telegram.org/bots/api#setwebhook)
- [AnswerInlineQuery](https://core.telegram.org/bots/api#answerinlinequery)
- [AnswerCallbackQuery](https://core.telegram.org/bots/api#answercallbackquery)

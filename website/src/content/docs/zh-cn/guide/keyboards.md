---
title: 键盘与回调
description: 构造内联键盘、类型化回调数据和回复键盘。
---

## 类型化内联按钮

```rust title="src/main.rs"
use jingzhe::{CallbackData, InlineButton, InlineKeyboard};

#[derive(CallbackData)]
enum Action {
    ShowHelp,
    OpenPage { page: u32 },
}

fn keyboard() -> InlineKeyboard {
    InlineKeyboard::new().row([
        InlineButton::callback("帮助", Action::ShowHelp),
        InlineButton::callback("下一页", Action::OpenPage { page: 2 }),
        InlineButton::callback("原始数据", "raw-help"),
    ])
}
```

派生宏默认使用 `类型名:1:变体名:JSON元组`，无字段载荷为 `null`。例如 `Action:1:OpenPage:[2]`。

可以使用命名空间和版本固定线协议：

```rust
#[derive(CallbackData)]
#[callback_data(namespace = "pages", version = 2)]
enum PageAction {
    Open { page: u32 },
}
```

修改字段顺序或含义时应增加版本，避免已有按钮被误解释。同一命名空间和版本不能重复注册。

## 处理回调

```rust
async fn handle_action(
    context: Context<AppState>,
    callback: Callback<Action>,
) -> anyhow::Result<()> {
    callback.answer("正在处理").await?;

    match callback.data() {
        Action::ShowHelp => context.reply("这是帮助说明。").await?,
        Action::OpenPage { page } => context.reply(format!("当前页：{page}")).await?,
    }

    Ok(())
}
```

通过 `.callback::<Action>(handle_action)` 注册。`callback.data()` 返回类型化数据，`query()` 返回原始查询。

内联回调可能没有聊天目标，此时仍可以回答回调，但不能假定能够 `reply()`。`Callback<Option<String>>` 兜底处理器会保留原始可选字符串。

## 载荷限制与权限

- 按钮载荷限制为 **1–64 UTF-8 字节**。
- 构造时保存错误，显式请求时返回编码错误，不 panic，也不发送无效请求。
- 回调数据是用户输入，不是授权凭据。业务仍需校验发起用户的权限。
- 默认没有自动回答未知回调，应用应注册兜底处理器并提示用户刷新按钮。

## 回复键盘

`SendMessage`、`SendPhoto`、`SendDocument` 和 `SendAnimation` 的 `.reply_markup(...)` 接受统一的 `ReplyMarkup`：

```rust
use jingzhe::{KeyboardButton, ReplyKeyboardMarkup, SendMessage};

fn menu(chat_id: i64) -> SendMessage {
    let keyboard = ReplyKeyboardMarkup::new()
        .row(["帮助", "设置"])
        .row([
            KeyboardButton::request_contact("分享联系方式"),
            KeyboardButton::request_location("分享位置"),
        ])
        .resize_keyboard(true)
        .one_time_keyboard(true)
        .input_field_placeholder("请选择操作");

    SendMessage::new(chat_id, "请选择操作").reply_markup(keyboard)
}
```

回复键盘文字按钮发送普通 Message，由 `.on_message(...)` 接收，不触发 `.callback::<Action>(...)`。特殊按钮仅在私聊可用，返回数据仍需由业务校验。

彻底移除回复键盘：

```rust
SendMessage::new(chat_id, "键盘已移除")
    .reply_markup(ReplyKeyboardRemove::new())
```

使用 `ForceReply::new()` 可以请求客户端展示回复界面，但它不会建立持久会话。

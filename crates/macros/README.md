# jingzhe-macros

惊蛰 0.2.0 的过程宏 crate，提供命令、事件属性宏和回调数据派生宏。宏从主库 `jingzhe` 重新导出，应用通常只需添加 `jingzhe = "0.2.0"`，无需直接依赖本 crate。

Telegram Bot API 官方文档：[https://core.telegram.org/bots/api](https://core.telegram.org/bots/api)。

## 命令属性宏

`#[command(description = "开始")]` 将异步处理函数转换为带名称、说明和适配函数的命令常量。名称默认来自函数名，可用 `name = "settings"` 覆盖；说明缺省时使用命令名。

注册使用 `bot.command(start).command(help)`，无全局扫描，无 `.commands()` 或批量注册宏，注册时不联网。名称、说明和签名在编译时校验，重复命令名由 Bot 启动前的 `validate` 校验。显式异步调用 `publish_commands` 才发布菜单。

当前支持无泛型 `async fn`，参数为单个 `Context` 或 `Context<State>`，返回支持转换为 `HandlerError` 的 `Result<(), E>`，包括 `anyhow::Result<()>`。事件专属参数由主库的回调处理器适配，无通用依赖注入容器。

官方文档：[BotCommand](https://core.telegram.org/bots/api#botcommand)、[setMyCommands](https://core.telegram.org/bots/api#setmycommands)。

## 事件属性宏

`#[event(UpdateEvent::InlineQuery)]` 将异步处理函数转换为带类型化字段提取的 `EventDefinition`。函数接收 `Context` 和对应事件模型，注册使用 `.event(inline_query)`。宏不会全局扫描处理器，也不会自动执行网络请求。

```rust
use jingzhe::{Context, InlineQuery, UpdateEvent, event};

#[event(UpdateEvent::InlineQuery)]
async fn inline_query(
    _context: Context,
    query: InlineQuery,
) -> anyhow::Result<()> {
    let _ = query.query;
    Ok(())
}
```

属性参数必须是 `UpdateEvent::Variant`，支持当前 `Update` 中全部已知事件字段。`UpdateEvent` 带有 `#[non_exhaustive]`，未来新增 Bot API 事件时可追加变体而不破坏外部穷尽匹配。字段名、handler 的事件类型和提取逻辑在宏展开时绑定；字段与模型不匹配会编译失败。

未知扩展字段、未建模事件仍可通过主库的 `.on_event(...)` 或 `.on_update(...)` 处理。

完整事件目录、路由优先级、`allowed_updates` 和权限要求见[类型化事件指南](https://jingzhe.liujixiang.me/zh-cn/guide/events/)。

官方文档：[Update](https://core.telegram.org/bots/api#update)、[Getting updates](https://core.telegram.org/bots/api#getting-updates)、[InlineQuery](https://core.telegram.org/bots/api#inlinequery)。

## 回调数据派生宏

`#[derive(CallbackData)]` 支持无字段、命名字段和元组枚举变体，字段需支持 serde 编码及拥有数据的反序列化。当前不支持泛型枚举。

默认格式为 `类型名:1:变体名:JSON元组`，无字段变体使用 `null`。可通过 `#[callback_data(namespace = "pages", version = 2)]` 固定线协议命名空间和版本。修改字段顺序或含义时应增加版本，避免已有按钮被误解释。编码检查 UTF-8 的 1–64 字节限制；解码区分其他命名空间、过期版本、未知变体和损坏载荷。

同一命名空间和版本不能重复注册。回调载荷不提供授权保证，业务仍需校验发起用户的权限。

官方文档：[InlineKeyboardButton](https://core.telegram.org/bots/api#inlinekeyboardbutton)、[CallbackQuery](https://core.telegram.org/bots/api#callbackquery)。

## 验证

主库的 `tests/macros.rs` 使用 trybuild 编译有效处理器，并验证非异步命令、非法事件变体、错误事件类型、错误签名、非法名称、错误 Context 参数及不支持的派生输入。`tests/api.rs` 和 `tests/routing.rs` 验证宏的实际编码与运行行为。

```sh
cargo test -p jingzhe --test macros --all-features
```

本 crate 使用 [MIT 许可证](LICENSE)。

# jingzhe-macros

惊蛰 0.1.0 的过程宏 crate，提供命令属性宏和回调数据派生宏。宏从主库 `jingzhe` 重新导出，应用通常只需添加 `jingzhe = "0.1.0"`，无需直接依赖本 crate。

Telegram Bot API 官方文档：[https://core.telegram.org/bots/api](https://core.telegram.org/bots/api)。

## 命令属性宏

`#[command(description = "开始")]` 将异步处理函数转换为带名称、说明和适配函数的命令常量。名称默认来自函数名，可用 `name = "settings"` 覆盖；说明缺省时使用命令名。

注册使用 `bot.command(start).command(help)`，无全局扫描，无 `.commands()` 或批量注册宏，注册时不联网。名称、说明和签名在编译时校验，重复命令名由 Bot 启动前的 `validate` 校验。显式异步调用 `publish_commands` 才发布菜单。

当前支持无泛型 `async fn`，参数为单个 `Context` 或 `Context<State>`，返回支持转换为 `HandlerError` 的 `Result<(), E>`，包括 `anyhow::Result<()>`。事件专属参数由主库的回调处理器适配，无通用依赖注入容器。

官方文档：[BotCommand](https://core.telegram.org/bots/api#botcommand)、[setMyCommands](https://core.telegram.org/bots/api#setmycommands)。

## 回调数据派生宏

`#[derive(CallbackData)]` 支持无字段、命名字段和元组枚举变体，字段需支持 serde 编码及拥有数据的反序列化。当前不支持泛型枚举。

默认格式为 `类型名:1:变体名:JSON元组`，无字段变体使用 `null`。可通过 `#[callback_data(namespace = "pages", version = 2)]` 固定线协议命名空间和版本。修改字段顺序或含义时应增加版本，避免已有按钮被误解释。编码检查 UTF-8 的 1–64 字节限制；解码区分其他命名空间、过期版本、未知变体和损坏载荷。

同一命名空间和版本不能重复注册。回调载荷不提供授权保证，业务仍需校验发起用户的权限。

官方文档：[InlineKeyboardButton](https://core.telegram.org/bots/api#inlinekeyboardbutton)、[CallbackQuery](https://core.telegram.org/bots/api#callbackquery)。

## 验证

主库的 `tests/macros.rs` 使用 trybuild 编译有效处理器，并验证非异步命令、非法名称、错误 Context 参数及不支持的派生输入。`tests/api.rs` 和 `tests/routing.rs` 验证宏的实际编码与运行行为。

```sh
cargo test -p jingzhe --test macros --all-features
```

本 crate 使用 [MIT 许可证](LICENSE)。

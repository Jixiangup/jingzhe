# 惊蛰（Jingzhe）

`jingzhe` 提供 Telegram API 通信、命令声明、共享状态、消息和回调路由、长轮询及可选的 Axum Webhook。入口为 `src/jingzhe.rs`。

官方 API 文档：[https://core.telegram.org/bots/api](https://core.telegram.org/bots/api)。于 **2026 年 11 月 27 日**核对[更新日志](https://core.telegram.org/bots/api-changelog)，当前按 **Bot API 10.5** 实现下面列出的部分方法及常用参数，尚未完整支持该版本。

## API 请求

项目尚未发布，当前可在 workspace 中运行示例，或由应用通过本地 path 依赖使用。

```rust
use jingzhe::{Bot, GetMe, ParseMode, SendMessage};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let token = std::env::var("TELEGRAM_BOT_TOKEN")
        .map_err(|_| anyhow::anyhow!("缺少 TELEGRAM_BOT_TOKEN，请设置 Bot Token"))?;
    let bot = Bot::new(token)?;
    let me = bot.request(GetMe::new()).await?;

    println!("机器人：{}，ID：{}", me.first_name, me.id);

    let chat_id: i64 = std::env::var("TELEGRAM_CHAT_ID")
        .map_err(|_| anyhow::anyhow!("缺少 TELEGRAM_CHAT_ID，请设置目标聊天 ID"))?
        .parse()?;
    bot.request(SendMessage::new(chat_id, "<b>你好</b>").parse_mode(ParseMode::Html)).await?;
    Ok(())
}
```

`Bot::new`、请求 Builder、按钮构造和处理器注册都不联网。只有显式异步调用执行网络操作。`Bot::client()` 提供可克隆的轻量 `ApiClient`，不包含路由和应用状态；Context 同样只共享该客户端。

扩展未内置方法时，实现 `Request`，声明 `Response` 和 `Method::Custom("方法名")`，复用 JSON、单文件 multipart、超时、错误处理和日志。内置方法统一使用 `Method` 枚举。自定义方法名必须非空且只含 ASCII 字母和数字。

## Context、State 与命令

```rust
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

状态通过 `Arc<State>` 共享，`state()` 返回 `&State`，不要求 State 实现 Clone，不为整个 State 自动加 Mutex。每次更新创建新 Context；跨消息流程和持久化由应用自己的状态或存储维护。

使用 `Bot::new(token)?.state(state).command(start).command(open_settings)` 逐个注册。`.state(...)` 必须先于处理器注册。命令宏产生包含名称和说明的真实注册定义，不能将普通函数当作带元数据的命令。默认名称来自函数名，重复名称在 `validate()` 或启动前报错。`publish_commands().await` 才显式发布菜单，注册不会偷偷联网。

Context 提供 `state()`、`event()`、`message()`、`chat()`、`sender()`、`request()` 和 `reply()`。聊天和发送者均使用 Option 表示缺失。`reply()` 默认引用当前可访问且 ID 非零的消息；不可访问回调消息仍可向所属聊天发消息，但不引用原消息。没有聊天目标时返回参数错误，不伪造 ID。

使用 `reply_with(text, None)` 禁用引用，或传入 `ReplyParameters` 显式控制引用。需要键盘、格式等参数时，使用 `context.request(SendMessage::new(...))`。

完整可编译实现见 [`examples/polling.rs`](examples/polling.rs)。

## 路由与错误行为

- 命令只匹配新 `message` 中从偏移零开始的官方 `bot_command` 实体；实体长度按 UTF-16 处理。
- `/start` 和 `/start@本机器人用户名` 可匹配命令；发给其他机器人的命令不会误触发本机器人命令。
- 可调用 `bot_username(...)` 显式设置用户名，否则第一次处理定向命令时调用 `getMe` 并缓存用户名。
- 匹配命令后不再进入 `.on_message(...)`。未匹配命令和普通新消息可进入消息兜底。
- 默认不处理编辑消息、频道消息或未知事件，避免编辑后重放命令；可通过 `.on_update(...)` 显式接收未被专用处理器消费的事件并检查 Update 原始字段。
- 类型化回调按注册顺序匹配，匹配后只执行一个处理器；其他命名空间、不兼容或过期载荷可由 `.on_callback(...)` 兜底处理。
- `.on_error(...)` 观察异步失败，但不会将失败转换为成功。`process_update` 返回 `HandlerFailure`，运行器按下面的策略停止或返回失败状态。

业务处理器可返回自己的错误类型，如 `anyhow::Result<()>`。`HandlerFailure` 保留原始错误及 update_id，`error()` 可检查具体错误类型；数据库或业务错误不会被塞进 `ApiError`。默认失败日志会对当前 Bot Token 脱敏。

## 按钮与回调

```rust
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

处理器使用 `async fn handle(context: Context<State>, callback: Callback<Action>) -> anyhow::Result<()>`，并通过 `.callback::<Action>(handle)` 注册。`callback.data()` 返回类型化数据，`query()` 返回原始查询。

`callback.answer("提示").await` 用于回答回调、结束加载或显示提示；`context.reply(...)` 用于向聊天发送消息。内联回调可能没有聊天目标，仍可以回答回调，但不能假定能够 reply。

原始字符串按钮和类型化按钮都检查官方 **1–64 UTF-8 字节**限制，构造时保存错误，显式请求时再返回编码错误，不 panic 或发出无效请求。

派生宏默认使用 `类型名:1:变体名:JSON元组`，无字段载荷为 `null`。例如 `Action:1:OpenPage:[2]`。可使用 `#[callback_data(namespace = "pages", version = 2)]` 固定命名空间和版本。结构或字段含义升级时应提高版本，避免旧按钮被重新解释；同一命名空间和版本不能重复注册。

不匹配的数据由兜底 `Callback<Option<String>>` 保留原始可选字符串。默认没有自动回答未知回调，应用应注册兜底并提示刷新按钮。回调数据是用户输入，不是授权凭据，应用仍需校验用户权限。

默认消息为纯文本，显式设置 `ParseMode::Html` 或 `MarkdownV2` 才进行格式化。外部文本可以使用 `escape_html` 或 `escape_markdown_v2`；后者面向普通文本，不适用于代码块或链接目标的特殊转义规则。

### 回复键盘、移除键盘与强制回复

`SendMessage`、`SendPhoto`、`SendDocument` 和 `SendAnimation` 的 `.reply_markup(...)` 接受统一的 `ReplyMarkup`，可直接传入 `InlineKeyboard`、`ReplyKeyboardMarkup`、`ReplyKeyboardRemove` 或 `ForceReply`。序列化使用 Telegram 原始对象格式，不添加枚举标签。原有内联键盘调用保持可用；`EditMessageText` 按官方协议仍只接受内联键盘，不能修改输入区域的回复键盘。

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

回复键盘支持 `is_persistent`、`resize_keyboard`、`one_time_keyboard`、`input_field_placeholder`、`selective` 和 Bot API 10.5 的 `force_reply`。`one_time_keyboard(true)` 仅在使用后隐藏，用户仍可重新打开；彻底移除请发送 `SendMessage::new(chat_id, "键盘已移除").reply_markup(ReplyKeyboardRemove::new())`。

使用 `SendMessage::new(chat_id, "请回复你的问题").reply_markup(ForceReply::new().input_field_placeholder("请输入问题"))` 请求客户端展示回复界面。它不建立持久会话，后续消息仍由应用 State 和处理器管理。移除键盘和 ForceReply 都支持 `selective`，各自必须为 true 的 `remove_keyboard`、`force_reply` 字段由类型固定。

`KeyboardButton::new` 和 `.row(["文字"])` 创建文字按钮。特殊按钮使用互斥构造器：`request_contact`、`request_location`、`request_poll`、`web_app`、`request_users`、`request_chat`、`request_managed_bot`；同时支持 `icon_custom_emoji_id` 和 `KeyboardButtonStyle`。投票类型使用 `KeyboardButtonPollType::any()`、`regular()` 或 `quiz()`。

用户、聊天和受管理机器人选择条件分别使用 `KeyboardButtonRequestUsers`、`KeyboardButtonRequestChat`、`KeyboardButtonRequestManagedBot`。聊天管理员权限条件暂使用官方 `ChatAdministratorRights` JSON 对象，字段及权限子集/超集关系由 Telegram 校验，未提供完整类型化权限模型。

文字按钮发送**普通 Message**，可由 `.on_message(...)` 接收，不触发 `.callback::<Action>(...)`。联系方式、位置、投票及选择结果通过消息或服务事件返回：未建模的 `contact`、`location`、`poll`、`users_shared`、`chat_shared`、`managed_bot_created` 保留在 `Message::extra`；`managed_bot` 保留在 `Update::extra`，可由 `.on_update(...)` 处理。Mini App 的 `web_app_data` 已类型化。返回数据仍需业务校验，不代表用户授权。

特殊按钮仅在私聊可用；回复键盘、移除键盘和 ForceReply 不支持频道及以商业账户名义发送的消息。图标、机器人管理或 Premium 等资格仍由 Telegram 校验。

空键盘、空行、空按钮文字、非 HTTPS Mini App 地址、重复 request_id、无效用户数量及占位文字长度在显式请求编码时返回 `Error::Encode`，不会联网。占位文字按 Unicode 字符计数，范围 1–64；request_id 在同一条消息中必须唯一，用户选择数量范围 1–10。

运行 [`examples/polling.rs`](examples/polling.rs) 后，在私聊发送 `/keyboard`、`/hide_keyboard` 和 `/ask` 即可体验展示、移除和回复提示。

官方文档：[ReplyKeyboardMarkup](https://core.telegram.org/bots/api#replykeyboardmarkup)、[KeyboardButton](https://core.telegram.org/bots/api#keyboardbutton)、[ReplyKeyboardRemove](https://core.telegram.org/bots/api#replykeyboardremove)、[ForceReply](https://core.telegram.org/bots/api#forcereply)。

## 长轮询

```sh
cargo run -p jingzhe --example polling
```

`run_polling()` 监听 Ctrl-C，`run_polling_until(shutdown_future)` 接受应用的退出信号。`PollingConfig` 支持等待时间、批量大小、非负恢复 offset 和 allowed_updates；本库将等待时间限制为 0–50 秒、批量为 1–100。长轮询 HTTP 超时至少为等待时间加 10 秒，避免默认请求超时截断正常等待。

更新按响应顺序处理，处理并发为 **1**，不会无限创建任务。处理器失败即停止，失败事件的 offset 不推进；已成功事件先推进内存 offset，下次 `getUpdates` 请求时才向 Telegram 确认。退出信号停止拉取，并完成已经收到的批次；尚未向 Telegram 确认的更新在重启后可能再次投递。

只对幂等的长轮询限流错误遵循 `retry_after` 等待，并支持退出取消等待。其他失败传播给调用方，不统一自动重试；发送和编辑请求不会隐式重发。

启动前检查 Webhook 状态，已设置时拒绝运行，不自动删除 Webhook。切换时由应用显式调用 `DeleteWebhook::new()`，默认保留待处理更新；只有显式设置 `drop_pending_updates(true)` 才丢弃。

## Webhook 与已有服务

通过可选 `webhook` feature 提供 Axum 0.8 集成，默认不引入 HTTP 服务端：

```sh
cargo run -p jingzhe --features webhook --example webhook
```

示例要求在进程环境中设置 `WEBHOOK_URL` 和 `WEBHOOK_SECRET`；公开地址必须是 HTTPS。本地监听默认 `127.0.0.1:3000`，TLS 通常由反向代理提供。

`run_webhook(WebhookConfig::new(url).listen("127.0.0.1:3000").secret_token(secret))` 会先校验、绑定监听，再显式请求 `setWebhook`。默认保留待处理事件，不自动发布命令菜单。退出时等待在途请求完成，不自动删除 Telegram Webhook；投递失败可由 Telegram 重试。

可使用 `run_webhook_until(config, shutdown_future)` 自定义退出；`WebhookConfig` 默认处理并发 1、请求体上限 1 MiB，可配置并发 1–1024、请求体上限至 16 MiB。托管服务器设置 Telegram 的 max_connections 为处理并发和 100 的较小值。

Webhook 在读取请求体前使用常量时间比较校验 `X-Telegram-Bot-Api-Secret-Token` 并取得处理容量：认证缺失或错误返回 401，满载返回 503。通过后再有界读取，超限返回 413，非法 JSON 返回 400；处理失败进入 on_error 并返回 500。**只有处理器成功完成后才返回 200**，不会将收到请求描述为业务已经完成。提高并发后，处理完成顺序不保证与 update_id 一致。

已有 Axum 服务可使用 `bot.webhook_router(&config)?` 合并路由。这个方法不启动第二个服务，也不调用 setWebhook；应用需显式发布 Webhook，并负责已有服务器的监听、反向代理和生命周期。完整示例：[`examples/axum_integration.rs`](examples/axum_integration.rs)。

其他 HTTP 框架可以解析 Update 后调用 `bot.process_update(update).await`；认证、体积限制、并发和成功响应时机由该应用管理。

本库禁止同一进程中同一个 Token 同时运行两个接收器，模式占用持续到运行器或 Webhook Router 的所有克隆释放。该保护不能协调其他进程，手工 process_update 也不代表库接管了外部 HTTP 服务的模式管理。

长轮询和 Webhook 都不承诺 exactly-once，不默认去重。Webhook 重试、失败、重启以及“副作用已完成但之后报错”都可能导致重复执行。应用可按 update_id 持久化去重，并自行处理业务幂等。

## 文件与 Mini App

[`examples/files.rs`](examples/files.rs) 演示 `InputFile::path` 上传、`GetFile`、`download` 和复用 file_id。在进程环境中设置 `TELEGRAM_CHAT_ID` 与 `UPLOAD_PATH` 后运行：

```sh
cargo run -p jingzhe --example files
```

`InputFile::file_id` 复用已有文件，`url` 由 Telegram 下载远程文件，`bytes` 上传内存字节，`path` 直到显式请求才有界读取本地文件。发送图片、文档和动画共享单文件 multipart 支持，JSON 参数仍使用官方字段名。当前上传和下载均限制为 20 MiB；这是库的资源上限，低于 Telegram 部分媒体接口的 50 MB 官方上限，图片还受官方 10 MB 及尺寸限制。未提供多文件媒体组、缩略图上传或流式下载。

Mini App 已提供 `InlineButton::web_app`、`KeyboardButton::web_app`、`MenuButton::WebApp`、`SetChatMenuButton`、消息中的 `WebAppData` 和 `AnswerWebAppQuery`。后者的 InlineQueryResult 暂以原始 JSON Value 提供，不宣称所有 Mini App 结果类型都已建模。用户输入和 Mini App 数据必须由业务验证。

## 配置与代理

配置加载仅在示例执行，运行目录中的 `config.toml` 和 `.env` 都是可选文件。优先级为：**进程环境变量 > .env > TOML > 默认值**。Token 仍必填；空的高优先级变量不会偷偷回退到低优先级值。

| 配置 | TOML | 环境变量或 .env | 默认 |
| --- | --- | --- | --- |
| 日志等级 | `logging.level` | `LOG_LEVEL` | INFO |
| 精细日志过滤 | 无 | `RUST_LOG` | 无 |
| 请求总超时 | `telegram.request_timeout_seconds` | `TELEGRAM_REQUEST_TIMEOUT_SECONDS` | 30 秒 |
| 显式 HTTP 代理 | `telegram.proxy_url` | `HTTPS_PROXY`、`ALL_PROXY`、`HTTP_PROXY` 及小写形式 | 自动检测 |
| 代理绕过 | `telegram.no_proxy` | `NO_PROXY` 或 `no_proxy` | 按 reqwest 环境配置 |
| Bot Token | 无 | `TELEGRAM_BOT_TOKEN` | 必填 |

同一来源中 `RUST_LOG` 优先于 `LOG_LEVEL`；进程 LOG_LEVEL 仍优先于 .env RUST_LOG。等级支持 TRACE、DEBUG、INFO、WARN、ERROR、OFF，大小写均可；空值和不合法配置会报错。未知 TOML 字段不静默忽略，错误提示给出行号或字段及处理建议，不输出原始行或凭据。

示例解析代理时，每个来源内部按 HTTPS_PROXY、ALL_PROXY、HTTP_PROXY 顺序查找（各自大写优先于小写），然后才读取低优先级来源。示例会将选中的地址作为统一代理应用，NO_PROXY 仍生效。

直接使用库时，默认由 reqwest 按请求协议自动检测标准环境代理及 NO_PROXY，**HTTPS 目标推荐设置 `HTTPS_PROXY=http://127.0.0.1:7890`**：前者是目标协议，后者表示使用 HTTP CONNECT 代理，不是配置错误。也可调用 `proxy_url` 显式指定统一代理，或 `proxy_url_with_bypass(url, bypass)` 指定绕过列表；`no_proxy()` 禁用环境、系统及显式代理。当前显式代理仅支持 HTTP/HTTPS，未启用 SOCKS。

库不读取 .env，不修改进程环境，也不安装全局日志订阅器。`.env` 已被 Git 忽略；`.env.example` 只保留 Token 模板。代理、Bot Token 和 Webhook Secret 不应写入共享配置或日志。

日志包含方法名、阶段、HTTP 状态、字节数、超时和耗时。`elapsed_ms` 是从请求校验开始直到响应解析结束的总毫秒数，包括本地上传读取；`2969` 表示 2.969 秒，不等于 Telegram 服务端处理耗时。info 记录成功，debug/trace 记录执行细节，warn 记录限流及回调失效，error 记录请求或处理器失败。日志不代替错误返回，不打印请求或响应原文。

## 协议覆盖

以下表格是本次内置范围，链接均为 Telegram 官方文档。可选字段只支持表中明确列出的常用参数，其余可通过自定义 Request 扩展。发送文字和媒体的 reply_markup 支持四种键盘/回复界面对象，编辑文字的 reply_markup 仅支持 InlineKeyboard。

| 请求 | 返回 | 已支持参数 |
| --- | --- | --- |
| [GetMe](https://core.telegram.org/bots/api#getme) | BotFullInfo | 无 |
| [SendMessage](https://core.telegram.org/bots/api#sendmessage) | Message | chat_id、text、parse_mode、reply_markup、reply_parameters、disable_notification、protect_content、message_thread_id |
| [EditMessageText](https://core.telegram.org/bots/api#editmessagetext) | Message 或 bool | chat_id/message_id 或 inline_message_id、text、parse_mode、reply_markup |
| [DeleteMessage](https://core.telegram.org/bots/api#deletemessage) | bool | chat_id、message_id |
| [AnswerCallbackQuery](https://core.telegram.org/bots/api#answercallbackquery) | bool | callback_query_id、text、show_alert、url、cache_time |
| [SendPhoto](https://core.telegram.org/bots/api#sendphoto) | Message | chat_id、photo、caption、parse_mode、reply_markup、reply_parameters |
| [SendDocument](https://core.telegram.org/bots/api#senddocument) | Message | chat_id、document、caption、parse_mode、reply_markup、reply_parameters |
| [SendAnimation](https://core.telegram.org/bots/api#sendanimation) | Message | chat_id、animation、caption、parse_mode、reply_markup、reply_parameters |
| [GetFile](https://core.telegram.org/bots/api#getfile) | File | file_id |
| [GetUpdates](https://core.telegram.org/bots/api#getupdates) | Vec<Update> | offset、limit、timeout、allowed_updates |
| [SetWebhook](https://core.telegram.org/bots/api#setwebhook) | bool | url、secret_token、drop_pending_updates、max_connections、allowed_updates |
| [DeleteWebhook](https://core.telegram.org/bots/api#deletewebhook) | bool | drop_pending_updates |
| [GetWebhookInfo](https://core.telegram.org/bots/api#getwebhookinfo) | WebhookInfo | 无 |
| [SetMyCommands](https://core.telegram.org/bots/api#setmycommands) | bool | 默认作用域的 commands |
| [GetMyCommands](https://core.telegram.org/bots/api#getmycommands) | Vec<BotCommand> | 默认作用域，无参数 |
| [DeleteMyCommands](https://core.telegram.org/bots/api#deletemycommands) | bool | 默认作用域，无参数 |
| [SetChatMenuButton](https://core.telegram.org/bots/api#setchatmenubutton) | bool | chat_id、menu_button |
| [AnswerWebAppQuery](https://core.telegram.org/bots/api#answerwebappquery) | SentWebAppMessage | web_app_query_id、原始 result JSON |

BotFullInfo 覆盖 10.5 当前字段。Message、User、Chat、Update 及媒体类型为常用字段的部分模型，未知字段保存在 `extra`，聊天和实体类型保留未知字符串，未知事件不会使整批更新因事件种类无法识别而解析失败。已知字段缺失或类型不符仍会返回解析错误。

尚未内置富消息、Widgets、媒体组、支付、论坛管理等其余 API，没有自签名证书上传、完整命令 scope/language 参数或业务数据库。官方已支持的功能不等于本库已提供。当前所有验证使用虚构凭据及本地 HTTP 服务，未执行真实 Telegram 服务端到端测试。

## 验证与许可证

所有测试均位于 `tests/`，包括 API JSON/multipart、文件、回复键盘及消息标记、Token 和代理脱敏、代理转发、Context/State、命令路由、回调边界、长轮询、Webhook 和配置覆盖。`tests/macros.rs` 使用 trybuild 执行真实编译通过与失败案例。

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test --workspace --no-default-features
RUSTDOCFLAGS='-D warnings' cargo doc --workspace --all-features --no-deps
```

本 crate 使用 [MIT 许可证](../../LICENSE)。

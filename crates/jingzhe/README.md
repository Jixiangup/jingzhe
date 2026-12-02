# 惊蛰（Jingzhe）

`jingzhe` 0.1.0 提供 Telegram API 通信、命令声明、共享状态、消息和回调路由、长轮询及可选的 Axum Webhook。

官方 API 文档：[https://core.telegram.org/bots/api](https://core.telegram.org/bots/api)。当前基于 **Bot API 10.5**，每个方法和类型的 Rust 文档都包含对应的官方链接。请求与模型由 Rust 源码直接维护，不依赖派生 JSON、抓取工具或生成器。

## 1.0 之前的不兼容变更

- 使用 `Bot::new(BotConfig::new(token))` 构造 Bot；已移除仅接收 Token 的 `Bot::new(token)` 和 `Bot::with_api_url` / `Bot::with_backend`。
- API 地址、HTTP 后端、超时、代理、文件限制、长轮询和命令菜单策略通过 `BotConfig` 配置。
- `run_polling` 和 `run_webhook` 默认使用 `CommandMenuPolicy::BestEffort` 自动发布命令菜单；失败记录日志并继续。使用 `Required` 阻止启动失败，或使用 `Disabled` 关闭自动发布。

## HTTP 后端与 TLS

默认启用 `reqwest` 和 `rustls-tls`。HTTP 后端与 TLS 是独立的功能开关：

| Feature | 作用 |
| --- | --- |
| `reqwest` | 使用异步 reqwest 后端，默认启用 |
| `ureq` | 使用 ureq 后端，网络操作在 Tokio 阻塞任务中执行 |
| `rustls-tls` | 为已启用的后端启用 Rustls，默认启用 |
| `native-tls` | 为已启用的后端启用 Native TLS |
| `webhook` | 启用 Axum Webhook 服务端和路由集成 |

```toml
jingzhe = { version = "0.1.0", default-features = false, features = ["ureq", "native-tls"] }
```

`Bot::new(BotConfig::new(token))` 和 `ApiClient::new(token)` 自动选择唯一启用的 HTTP 后端。未启用后端或同时启用两个后端时，在构造阶段返回 `Error::InvalidParameter`，错误包含处理建议。多个后端通过 `BotConfig::backend` 或 `ApiClient::with_backend` 显式选择；自定义服务地址使用 `BotConfig::api_url`。

显式选择未编译的后端会报错。两个后端都启用且已明确选择时，通过 `tracing::info!` 提示可关闭另一后端的 feature；代理配置更新保留所选后端。`bot.client().backend()` 可查询当前后端。

TLS feature 不会隐式启用 HTTP 后端。同时启用两种 TLS 实现时选择 Rustls。未启用 TLS 时允许连接 HTTP 本地服务，HTTPS 请求返回配置错误。

运行示例时可使用 `cargo run -p jingzhe --no-default-features --features ureq,rustls-tls --example get_me` 切换后端。示例使用自动选择，因此同时启用两个后端时也会报告歧义。

ureq 的响应通过有界通道流式读取。丢弃响应不能立即中断已开始的阻塞网络操作，但后台操作仍受请求超时限制。更详细的接口见 [jingzhe-http](../http/README.md)。

## 自定义 Bot API 服务器

Telegram 支持本地 Bot API 服务器。除大多数应用使用的云端 `https://api.telegram.org` 外，可以使用自定义 API 根地址连接本地服务器或兼容服务：

```rust
use jingzhe::{Bot, BotConfig, HttpBackend};

let bot = Bot::new(BotConfig::new(token).api_url("http://127.0.0.1:8081"))?;
let bot = Bot::new(BotConfig::new(token).api_url("http://127.0.0.1:8081").backend(HttpBackend::Reqwest))?;
```

根地址支持 HTTP/HTTPS 和路径前缀，不包含 `bot<token>` 或方法名。请求和长轮询可以直接使用自定义服务器；内置 `SetWebhook` 与 `WebhookConfig` 默认要求 HTTPS，本地服务器使用 HTTP 时需要显式调用 `allow_http()`；该开关只跳过客户端校验，`api.telegram.org` 云端仍要求 HTTPS。官方说明：[Using a local Bot API server](https://core.telegram.org/bots/api#using-a-local-bot-api-server)。

完整说明见官网文档：[Custom Bot API server](https://jingzhe.liujixiang.me/guide/custom-api-server/) / [自定义 Bot API 服务器](https://jingzhe.liujixiang.me/zh-cn/guide/custom-api-server/)。

## API 请求

在应用的 `Cargo.toml` 中添加依赖：

```toml
[dependencies]
jingzhe = "0.1.0"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
anyhow = "1"
```

以下示例从进程环境变量读取 Bot Token 和目标聊天 ID：

```rust
use jingzhe::{Bot, BotConfig, GetMe, ParseMode, SendMessage};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let token = std::env::var("TELEGRAM_BOT_TOKEN")
        .map_err(|_| anyhow::anyhow!("缺少 TELEGRAM_BOT_TOKEN，请设置 Bot Token"))?;
    let bot = Bot::new(BotConfig::new(token))?;
    let me = bot.request(GetMe::new()).await?;

    println!("机器人：{}，ID：{}", me.first_name, me.id);

    let chat_id: i64 = std::env::var("TELEGRAM_CHAT_ID")
        .map_err(|_| anyhow::anyhow!("缺少 TELEGRAM_CHAT_ID，请设置目标聊天 ID"))?
        .parse()?;
    bot.request(SendMessage::new(chat_id, "<b>你好</b>").parse_mode(ParseMode::Html)).await?;
    Ok(())
}
```

`Bot::new(BotConfig::new(token))`、请求 Builder、按钮构造和处理器注册都不联网。只有显式异步调用执行网络操作。`Bot::client()` 提供可克隆的轻量 `ApiClient`，不包含路由和应用状态；Context 同样只共享该客户端。

扩展未来新增方法时，实现 `Request`，声明 `Response` 和 `Method::Custom("方法名")`，复用 JSON、多文件 multipart、超时、错误处理和日志。内置方法统一使用 `Method` 枚举。自定义方法名必须非空且只含 ASCII 字母和数字；本地上传文件通过 `Attachment::at` 和 `Request::attachments` 绑定到 JSON pointer，旧的单文件 `upload` 扩展仍可使用。

### 统一的请求与模型

所有请求和模型直接从 `jingzhe` 导入。发送消息统一使用聊天目标在前的构造方式，例如 `SendMessage::new(chat_id, text)`、`SendVideo::new(chat_id, video)` 和 `SendRichMessage::new(chat_id, rich_message)`；可选参数通过同名设置方法补充。格式参数统一使用 `ParseMode`。成功结果统一返回同一套 `Message`、`File`、`User` 等模型，返回 true 的方法使用 `bool`。

```rust
use jingzhe::{Bot, InputFile, LinkPreviewOptions, ParseMode, SendMessage, SendVideo};

async fn send(bot: &Bot, chat_id: i64) -> jingzhe::Result<()> {
    bot.request(SendMessage::new(chat_id, "<b>惊蛰</b>")
        .parse_mode(ParseMode::Html)
        .link_preview_options(LinkPreviewOptions::new().is_disabled(true))).await?;

    bot.request(SendVideo::new(chat_id, InputFile::path("video.mp4"))
        .thumbnail(InputFile::path("thumbnail.jpg"))
        .supports_streaming(true)).await?;
    Ok(())
}
```

临时回调回复使用 `SendMessage::ephemeral(text, parameters)`；其他支持临时消息的发送请求使用 `ephemeral(parameters, ...)`，无需构造虚假的聊天 ID。编辑普通消息使用现有的 `EditMessageText::new(chat_id, message_id, text)`，编辑内联消息使用 `EditMessageText::inline(inline_message_id, text)`；`.rich_message(...)` 会用富消息替换普通文本。

`InlineKeyboard` 和 `InlineButton` 是唯一的内联键盘模型。内联和回复键盘都支持请求编码、响应解码及常用设置；按钮的操作类型由互斥构造器选择。`ReplyMarkup` 接受四种键盘/回复界面，修改消息按钮的接口仍只接受 `InlineKeyboard`。管理员权限统一使用 `ChatAdministratorRights`，不再接收原始 JSON。`AnswerWebAppQuery` 和 `AnswerInlineQuery` 接受同一个 `InlineQueryResult` 联合类型。

构造和注册过程不执行网络操作。构造器保证接口形状；本地校验会拒绝空文本、无效 URL、超限说明、重复命令、错误键盘或无效相册等请求，Telegram 继续校验账户权限、资格以及接口的其他业务约束。详细限制以方法链接的官方文档为准。

### 类型化事件

`Context::event()` 直接返回完整的 `Update`，无需转换到另一套协议模型。`Bot::process_update` 同时供长轮询、Webhook 和外部 HTTP 服务使用。

```rust
use jingzhe::{
    AnswerInlineQuery, Bot, Context, InlineQuery, InlineQueryResultArticle,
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

`#[event(UpdateEvent::InlineQuery)]` 在编译期把 `Update.inline_query` 与 `InlineQuery` 模型绑定，注册时使用生成的 `EventDefinition`，不依赖事件字符串。`UpdateEvent` 标记为 `#[non_exhaustive]`，Telegram 新增更新类型时可以在未来版本追加变体。需要接收未知扩展字段时，仍可使用底层的 `.on_event(...)` 或在 `.on_update(...)` 中检查原始 `Update`。

事件路由直接借用并克隆对应字段，不经过 JSON 往返转换。类型化事件处理器优先于命令、普通消息和回调路由；同一字段只能注册一次。注册 `message` 会接管新消息，包括其中的命令；未知扩展事件可以通过 `serde_json::Value` 接收。

完整事件目录、路由优先级、`allowed_updates` 和权限要求见[类型化事件指南](https://jingzhe.liujixiang.me/zh-cn/guide/events/)。

运行 `cargo run -p jingzhe --example events` 可体验消息、Inline Query 与按钮回调的类型化事件处理器。运行 `cargo run -p jingzhe --example full_api` 可体验富消息、Widgets 与 Inline Mode；Inline Mode 需要先在 BotFather 中启用。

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

使用 `Bot::new(BotConfig::new(token))?.state(state).command(start).command(open_settings)` 逐个注册。`.state(...)` 必须先于处理器注册。命令宏产生包含名称和说明的真实注册定义，不能将普通函数当作带元数据的命令。默认名称来自函数名，重复名称在 `validate()` 或启动前报错。运行器默认使用 `CommandMenuPolicy::BestEffort` 自动发布菜单；设置 `CommandMenuPolicy::Disabled` 可关闭自动发布。

Context 提供 `state()`、`event()`、`message()`、`chat()`、`sender()`、`request()` 和 `reply()`。聊天和发送者均使用 Option 表示缺失。`reply()` 默认引用当前可访问且 ID 非零的消息；不可访问回调消息仍可向所属聊天发消息，但不引用原消息。没有聊天目标时返回参数错误，不伪造 ID。

使用 `reply_with(text, None)` 禁用引用，或传入 `ReplyParameters` 显式控制引用。需要键盘、格式等参数时，使用 `context.request(SendMessage::new(...))`。

完整可编译实现见 [`examples/polling.rs`](https://github.com/Jixiangup/jingzhe/blob/main/examples/polling.rs)。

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

用户、聊天和受管理机器人选择条件分别使用 `KeyboardButtonRequestUsers`、`KeyboardButtonRequestChat`、`KeyboardButtonRequestManagedBot`。聊天管理员权限条件使用 `ChatAdministratorRights`，权限子集/超集关系由 Telegram 校验。

文字按钮发送**普通 Message**，可由 `.on_message(...)` 接收，不触发 `.callback::<Action>(...)`。联系方式、位置、投票及选择结果通过消息或服务事件返回：`contact`、`location`、`poll`、`users_shared`、`chat_shared`、`managed_bot_created` 和 `Update::managed_bot` 均有类型化字段，可通过消息处理器、`.event(...)` 或底层 `.on_event(...)` 处理。Mini App 的 `web_app_data` 已类型化。返回数据仍需业务校验，不代表用户授权。

特殊按钮仅在私聊可用；回复键盘、移除键盘和 ForceReply 不支持频道及以商业账户名义发送的消息。图标、机器人管理或 Premium 等资格仍由 Telegram 校验。

空键盘、空行、空按钮文字、非 HTTPS Mini App 地址、重复 request_id、无效用户数量及占位文字长度在显式请求编码时返回 `Error::Encode`，不会联网。占位文字按 Unicode 字符计数，范围 1–64；request_id 在同一条消息中必须唯一，用户选择数量范围 1–10。

运行 [`examples/polling.rs`](https://github.com/Jixiangup/jingzhe/blob/main/examples/polling.rs) 后，在私聊发送 `/keyboard`、`/hide_keyboard` 和 `/ask` 即可体验展示、移除和回复提示。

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

已有 Axum 服务可使用 `bot.webhook_router(&config)?` 合并路由。这个方法不启动第二个服务，也不调用 setWebhook；应用需显式发布 Webhook，并负责已有服务器的监听、反向代理和生命周期。完整示例：[`examples/axum_integration.rs`](https://github.com/Jixiangup/jingzhe/blob/main/examples/axum_integration.rs)。

其他 HTTP 框架可以解析 Update 后调用 `bot.process_update(update).await`；认证、体积限制、并发和成功响应时机由该应用管理。

本库禁止同一进程中同一个 Token 同时运行两个接收器，模式占用持续到运行器或 Webhook Router 的所有克隆释放。该保护不能协调其他进程，手工 process_update 也不代表库接管了外部 HTTP 服务的模式管理。

长轮询和 Webhook 都不承诺 exactly-once，不默认去重。Webhook 重试、失败、重启以及“副作用已完成但之后报错”都可能导致重复执行。应用可按 update_id 持久化去重，并自行处理业务幂等。

## 文件与 Mini App

[`examples/files.rs`](https://github.com/Jixiangup/jingzhe/blob/main/examples/files.rs) 演示 `InputFile::path` 上传、`GetFile`、`download` 和复用 file_id。在进程环境中设置 `TELEGRAM_CHAT_ID` 与 `UPLOAD_PATH` 后运行：

```sh
cargo run -p jingzhe --example files
```

`InputFile::file_id` 复用已有文件，`url` 由 Telegram 下载远程文件，`bytes` 上传内存字节，`path` 直到显式请求才有界读取本地文件。完整协议自动收集任意嵌套层级的上传文件，为相册、媒体缩略图、封面、富消息、贴纸、故事和 Webhook 证书生成独立 multipart 引用，JSON 参数保留官方字段名。

默认每个文件上传和下载上限仍为 20 MiB，可通过 `BotConfig::new(token).file_limits(50_000_000, 20_000_000)` 调整；官方各接口限制仍适用，本地还限制图片不超过 10 MB、缩略图不超过 200 kB。上传文件会有界读入内存；`download` 返回完整字节，`download_to(&file, &mut writer).await?` 将下载分块写入异步目标，避免缓存整个文件，使用统一的 `File` 模型。失败可能留下部分输出，调用方负责目标的 flush、原子替换和清理。

Mini App 入口包括 `InlineButton::web_app`、`KeyboardButton::web_app`、`MenuButton::WebApp`、菜单设置、`WebAppData`、`AnswerWebAppQuery` 及预制消息/按钮保存方法。查询结果由 `InlineQueryResult` 和 `InputMessageContent` 统一建模。用户输入和 Mini App 数据仍需由业务验证。

## 配置与代理

配置加载仅在示例执行，运行目录中的 `config.toml` 和 `.env` 都是可选文件。优先级为：**进程环境变量 > .env > TOML > 默认值**。Token 仍必填；空的高优先级变量不会偷偷回退到低优先级值。

| 配置 | TOML | 环境变量或 .env | 默认 |
| --- | --- | --- | --- |
| 日志等级 | `logging.level` | `LOG_LEVEL` | INFO |
| 精细日志过滤 | 无 | `RUST_LOG` | 无 |
| 请求总超时 | `telegram.request_timeout_seconds` | `TELEGRAM_REQUEST_TIMEOUT_SECONDS` | 30 秒 |
| 显式 HTTP 代理 | `telegram.proxy_url` | `HTTPS_PROXY`、`ALL_PROXY`、`HTTP_PROXY` 及小写形式 | 自动检测 |
| 代理绕过 | `telegram.no_proxy` | `NO_PROXY` 或 `no_proxy` | 按所选 HTTP 后端解释 |
| Bot Token | 无 | `TELEGRAM_BOT_TOKEN` | 必填 |

同一来源中 `RUST_LOG` 优先于 `LOG_LEVEL`；进程 LOG_LEVEL 仍优先于 .env RUST_LOG。等级支持 TRACE、DEBUG、INFO、WARN、ERROR、OFF，大小写均可；空值和不合法配置会报错。未知 TOML 字段不静默忽略，错误提示给出行号或字段及处理建议，不输出原始行或凭据。

示例解析代理时，每个来源内部按 HTTPS_PROXY、ALL_PROXY、HTTP_PROXY 顺序查找（各自大写优先于小写），然后才读取低优先级来源。示例会将选中的地址作为统一代理应用，NO_PROXY 仍生效。

直接使用库时，默认由所选 HTTP 后端按请求协议检测标准环境代理及 NO_PROXY，**HTTPS 目标推荐设置 `HTTPS_PROXY=http://127.0.0.1:7890`**：前者是目标协议，后者表示使用 HTTP CONNECT 代理，不是配置错误。也可调用 `proxy_url` 显式指定统一代理，或 `proxy_url_with_bypass(url, bypass)` 指定绕过列表；`no_proxy()` 禁用环境、系统及显式代理。当前显式代理仅支持 HTTP/HTTPS，未启用 SOCKS。NO_PROXY 的匹配规则由各 HTTP 后端解释。ureq 对 HTTP 目标也使用 CONNECT 隧道，代理需要允许相应的目标端口。

库不读取 .env，不修改进程环境，也不安装全局日志订阅器。`.env` 已被 Git 忽略；`.env.example` 只保留 Token 模板。代理、Bot Token 和 Webhook Secret 不应写入共享配置或日志。

日志包含方法名、阶段、HTTP 状态、字节数、超时和耗时。`elapsed_ms` 是从请求校验开始直到响应解析结束的总毫秒数，包括本地上传读取；`2969` 表示 2.969 秒，不等于 Telegram 服务端处理耗时。info 记录成功，debug/trace 记录执行细节，warn 记录限流及回调失效，error 记录请求或处理器失败。日志不代替错误返回，不打印请求或响应原文。

## 按领域维护

所有方法与模型统一导出，领域模块只负责组织源码，不建立第二套公共命名空间：

| 领域 | 请求源码 | 模型源码 |
| --- | --- | --- |
| 消息、编辑、转发、复制、回应、临时消息 | `src/requests/messages.rs` | `src/types.rs`、`src/types/messages.rs` |
| 文件、媒体、相册、位置、投票 | `src/requests/media.rs` | `src/types/media.rs` |
| 更新接收与 Webhook | `src/requests/updates.rs` | `src/types.rs` |
| 机器人资料、设置和命令菜单 | `src/requests/bot.rs` | `src/types/common.rs`、`src/types/keyboard.rs` |
| 聊天、成员、权限、邀请与论坛 | `src/requests/chats.rs` | `src/types/chats.rs` |
| 内联查询和 Mini App | `src/requests/inline.rs` | `src/types/inline.rs` |
| 商业账户、礼物、故事 | 对应的 `business.rs`、`gifts.rs`、`stories.rs` | 对应的同名领域文件 |
| 支付、Stars 与订阅 | `src/requests/payments.rs` | `src/types/payments.rs` |
| 贴纸、游戏、Passport | 对应的 `stickers.rs`、`games.rs`、`passport.rs` | 对应的同名领域文件 |
| 富消息与 Widgets | `src/requests/rich.rs`、`widgets.rs` | `src/types/rich.rs`、`widgets.rs` |
| 键盘 | 使用发送和编辑方法的 `reply_markup` | `src/keyboard.rs`、`src/keyboard/reply.rs` |

对象的已知字段直接建模，未知扩展字段通常保留在 `extra`。固定的 discriminator 使用私有受限类型实现，不暴露额外公共枚举。联合类型接受本版本已知的分支，协议字段缺失或类型错误会传播解析错误。大型递归对象使用 Box，避免解析消息树时耗尽异步线程栈。

多步会话、业务数据库、持久化队列、业务去重和发送调度由应用实现。线上权限、额度、支付资格和客户端兼容性以 Telegram 官方说明及实际账户行为为准。

## 验证与许可证

所有测试均位于 `tests/`。领域回归测试直接维护固定请求和响应样例，不从协议 schema 动态生成数据；独立场景验证嵌套文件、证书、键盘、格式、命令菜单、类型化事件及错误传播。原有 API、脱敏、代理、长轮询、Webhook 和配置测试继续执行。`tests/macros.rs` 使用 trybuild 验证真实编译成功和编译失败案例。线格式测试不等同于线上权限和业务约束验证。

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test --workspace --no-default-features
RUSTDOCFLAGS='-D warnings' cargo doc --workspace --all-features --no-deps
```

本 crate 使用 [MIT 许可证](LICENSE)。

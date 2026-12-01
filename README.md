# 惊蛰（Jingzhe）

声明式、异步、类型安全的 Rust Telegram Bot API 库。

惊蛰将 API 请求、命令处理和消息路由整合在同一个 `Bot` 入口中。你可以用它调用 Telegram 接口，也可以通过命令宏、共享状态和类型化回调构建机器人，使用长轮询或 Webhook 接收更新。

## 特性

- **声明式命令**：用 `#[command]` 定义命令，通过 `Context` 回复消息、访问应用状态。
- **类型化 API**：使用 Rust 类型构造请求、读取响应，通过 Builder 设置可选参数。
- **类型化回调**：用 `#[derive(CallbackData)]` 定义内联按钮载荷，将回调分发到对应处理器。
- **消息与文件**：支持内联键盘、回复键盘、媒体上传、文件下载及 Mini App 交互。
- **长轮询与 Webhook**：提供支持优雅退出的运行器，可选 `webhook` feature 支持独立运行或接入已有 Axum 服务。

当前版本 **0.1.0**，面向 **Telegram Bot API 10.5**。接口说明见 [Telegram Bot API 官方文档](https://core.telegram.org/bots/api)。

## 一个简单的机器人

下面的机器人收到 `/start` 后会回复一条欢迎消息。Token 从进程环境变量 `TELEGRAM_BOT_TOKEN` 读取。

```rust
use anyhow::{Context as _, Result};
use jingzhe::{Bot, Context, command};

#[command(description = "开始使用")]
async fn start(context: Context) -> Result<()> {
    context.reply("你好，欢迎使用惊蛰！").await?;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let token = std::env::var("TELEGRAM_BOT_TOKEN")
        .context("请设置 TELEGRAM_BOT_TOKEN，可从 @BotFather 获取 Bot Token")?;

    Bot::new(token)?.command(start).run_polling().await?;

    Ok(())
}
```

## 快速开始

需要支持 Rust 2024 edition 的 Rust 工具链，以及从 [@BotFather](https://t.me/BotFather) 获取的 Bot Token。

### 在自己的项目中使用

在应用的 `Cargo.toml` 中添加：

```toml
[dependencies]
jingzhe = "0.1.0"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
anyhow = "1"
```

将上面的机器人代码保存为应用的 `src/main.rs`，设置 Token 后运行：

```sh
export TELEGRAM_BOT_TOKEN='替换为你的 Bot Token'
cargo run
```

在 Telegram 中向机器人发送 `/start` 即可收到回复，按 Ctrl-C 停止运行。

使用 Webhook 时启用可选 feature：`jingzhe = { version = "0.1.0", features = ["webhook"] }`。

### HTTP 后端与 TLS

默认使用 **reqwest + Rustls**。切换为 ureq 时关闭默认 feature，并显式启用后端和 TLS：

```toml
jingzhe = { version = "0.1.0", default-features = false, features = ["ureq", "rustls-tls"] }
```

`native-tls` 可替代 `rustls-tls` 使用系统 TLS；同时启用两种 TLS 时选择 Rustls。

只有一个 HTTP 后端时，`Bot::new(token)` 自动选择。没有后端或同时启用 reqwest 和 ureq 时，构造返回错误。双后端构建需要显式指定：

```rust
use jingzhe::{Bot, HttpBackend};

let bot = Bot::with_backend(token, HttpBackend::Reqwest)?;
```

显式选择后，通过 `tracing` 提示可关闭未使用的后端 feature；选择未启用的后端会报错。完整的功能开关和传输行为见 [HTTP 传输层说明](crates/http/README.md)。

### 运行仓库示例

在仓库根目录复制配置模板；已有 `.env` 文件会保留：

```sh
cp -n .env.example .env
```

在 `.env` 中填写 Token：

```dotenv
TELEGRAM_BOT_TOKEN=替换为你的BotToken
```

运行带命令、共享状态和按钮交互的长轮询示例：

```sh
cargo run -p jingzhe --example polling
```

该示例还支持 `/keyboard`、`/hide_keyboard` 和 `/ask`，可在私聊中体验回复键盘和回复提示。

示例支持通过 `.env` 和 [`config.toml`](config.toml) 配置日志、超时和代理。需要 HTTP 代理时，可在 `.env` 中设置 `HTTPS_PROXY=http://127.0.0.1:7890`。配置优先级和库内代理设置见[配置与代理](crates/jingzhe/README.md#配置与代理)。

## 示例与文档

| 示例 | 内容 |
| --- | --- |
| [`get_me`](crates/jingzhe/examples/get_me.rs) | 查询机器人信息，了解最小 API 请求 |
| [`polling`](crates/jingzhe/examples/polling.rs) | 命令、共享状态、消息处理与类型化按钮回调 |
| [`files`](crates/jingzhe/examples/files.rs) | 上传、下载与复用 Telegram 文件 |
| [`full_api`](crates/jingzhe/examples/full_api.rs) | 类型化消息、富消息、Widgets 与 Inline Mode |
| [`webhook`](crates/jingzhe/examples/webhook.rs) | 运行独立的 Axum Webhook 服务 |
| [`axum_integration`](crates/jingzhe/examples/axum_integration.rs) | 将 Webhook 路由接入已有 Axum 服务 |

普通示例使用 `cargo run -p jingzhe --example <名称>` 运行；Webhook 示例还需添加 `--features webhook`。文件示例的环境变量见[文件与 Mini App](crates/jingzhe/README.md#文件与-mini-app)，Webhook 的环境变量及部署要求见[Webhook 与已有服务](crates/jingzhe/README.md#webhook-与已有服务)。

- [使用指南](crates/jingzhe/README.md)：API 请求、Context、State、消息路由、键盘、文件及运行配置。
- [HTTP 传输层](crates/http/README.md)：后端选择、TLS、代理和流式读取。
- [过程宏说明](crates/macros/README.md)：命令属性宏和回调数据派生宏。
- [API 参考](https://docs.rs/jingzhe/0.1.0/jingzhe/)：完整的类型与方法文档。也可运行 `cargo doc -p jingzhe --all-features --no-deps --open` 在本地查看。

## 更新处理

多步会话、数据库、持久化队列和发送调度由应用管理。更新可能重复投递，应用需要根据业务要求处理去重与幂等；具体行为见[长轮询](crates/jingzhe/README.md#长轮询)和 [Webhook](crates/jingzhe/README.md#webhook-与已有服务) 文档。

## 参与贡献

欢迎提交问题反馈和 Pull Request。项目结构、开发约定和验证命令见[贡献指南](CONTRIBUTING.md)。

## 许可证

本项目采用 [MIT 许可证](LICENSE)。

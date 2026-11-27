# 惊蛰（Jingzhe）

声明式、异步、类型安全的 Rust Telegram Bot API 库，使用 MIT 许可证。

以 `Bot` 为统一入口：既能单独请求 API，也能逐个注册命令、共享状态、处理消息和类型化回调，并通过长轮询或可选 Axum Webhook 接收更新。

当前针对 **Bot API 10.5**，于 **2026 年 11 月 27 日**核对[官方文档](https://core.telegram.org/bots/api)及[更新日志](https://core.telegram.org/bots/api-changelog)。`jingzhe::api` 完整建模 **194 个方法、997 个参数、426 个类型和 1992 个字段**，包括富消息、Widgets、临时消息、支付、论坛、商业账户等。根命名空间保留已有 18 个便捷请求和常用模型。完整清单见[协议覆盖表](protocol/COVERAGE.md)，用法及限制见[主 crate README](crates/jingzhe/README.md#完整-bot-api-105)。

## 运行示例

项目尚未发布。在 workspace 根目录首次复制 Token 配置模板，已有文件会保留：

```sh
cp -n .env.example .env
```

在 `.env` 中填写从 `@BotFather` 获取的 Token：

```dotenv
TELEGRAM_BOT_TOKEN=你的真实BotToken
```

然后运行：

```sh
cargo run -p jingzhe --example get_me
cargo run -p jingzhe --example polling
```

`get_me` 查询机器人信息；`polling` 示例包含命令、State、普通消息、类型化内联按钮、回复键盘、回调兜底、显式发布命令菜单、错误观察和 Ctrl-C 退出。在私聊中可用 `/keyboard` 展示回复键盘、`/hide_keyboard` 移除键盘、`/ask` 展示回复提示。

最小 API 调用如下。下面的独立片段从进程环境读取 Token，完整示例还会读取 `.env` 和 TOML：

```rust
use jingzhe::{Bot, GetMe};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let token = std::env::var("TELEGRAM_BOT_TOKEN")
        .map_err(|_| anyhow::anyhow!("缺少 TELEGRAM_BOT_TOKEN，请先设置 Bot Token"))?;
    let bot = Bot::new(token)?;
    let me = bot.request(GetMe::new()).await?;

    println!("机器人：{}，ID：{}", me.first_name, me.id);
    Ok(())
}
```

`getMe` 在 10.5 返回 [`BotFullInfo`](https://core.telegram.org/bots/api#botfullinfo)。构造 Bot、请求、按钮及注册处理器均不发起网络请求；`request(...).await` 等显式异步入口才执行网络操作。

## 配置与代理

示例读取运行目录中的 [`config.toml`](config.toml)：

```toml
[logging]
level = "info"

[telegram]
request_timeout_seconds = 30
```

优先级为：进程环境变量 > `.env` > TOML > 默认值。`LOG_LEVEL=INFO` 设置简单等级，`RUST_LOG=warn,jingzhe=trace` 可单独打开惊蛰的详细日志。同一来源中高级过滤 `RUST_LOG` 优先于 `LOG_LEVEL`。

```sh
LOG_LEVEL=DEBUG cargo run -p jingzhe --example polling
RUST_LOG=warn,jingzhe=trace cargo run -p jingzhe --example get_me
```

HTTP 代理默认自动检测，无需改请求代码。Telegram 默认使用 HTTPS，推荐在环境变量或示例的 `.env` 中设置：

```dotenv
HTTPS_PROXY=http://127.0.0.1:7890
NO_PROXY=localhost,127.0.0.1
```

也可在 TOML 中为示例设置 `telegram.proxy_url` 和 `telegram.no_proxy`，或通过 `Bot::proxy_url(...)`、`Bot::proxy_url_with_bypass(...)` 显式指定，使用 `Bot::no_proxy()` 禁用代理。代理地址和认证信息不会写入库日志。配置详情见[主 crate README](crates/jingzhe/README.md#配置与代理)。

库本身不读取配置文件、不修改进程环境变量、不安装全局日志订阅器。配置加载和日志初始化由示例或调用方应用负责。

## 示例与文档

| 示例 | 内容 | 运行 |
| --- | --- | --- |
| [`get_me`](crates/jingzhe/examples/get_me.rs) | 最小 API 请求、TOML、日志、代理 | `cargo run -p jingzhe --example get_me` |
| [`polling`](crates/jingzhe/examples/polling.rs) | 命令、State、消息、回调、菜单、退出 | `cargo run -p jingzhe --example polling` |
| [`files`](crates/jingzhe/examples/files.rs) | 路径上传、下载、复用 file_id | 设置 `TELEGRAM_CHAT_ID`、`UPLOAD_PATH` 后运行 `cargo run -p jingzhe --example files` |
| [`full_api`](crates/jingzhe/examples/full_api.rs) | 完整类型的消息、富消息、Widgets、Inline Mode | `cargo run -p jingzhe --example full_api` |
| [`webhook`](crates/jingzhe/examples/webhook.rs) | 自带 Axum 服务、认证、优雅退出 | 设置进程环境变量 `WEBHOOK_URL`、`WEBHOOK_SECRET` 后运行 `cargo run -p jingzhe --features webhook --example webhook` |
| [`axum_integration`](crates/jingzhe/examples/axum_integration.rs) | 将路由挂载到已有 Axum 服务 | 设置同样的 Webhook 环境变量后运行 `cargo run -p jingzhe --features webhook --example axum_integration` |

长轮询按响应顺序单任务处理，处理失败即停止，不确认失败更新；Webhook 在处理器完成后才返回 200，失败返回 500，超载返回 503。重复投递和进程重启可能重复执行处理器，不承诺 exactly-once；应用可按 `update_id` 持久化去重。

## 项目管理与验证

| 目录 | 包名 | 入口 | 职责 |
| --- | --- | --- | --- |
| [`crates/jingzhe`](crates/jingzhe/README.md) | `jingzhe` | `src/jingzhe.rs` | 协议、客户端、Context、路由和运行器 |
| [`crates/macros`](crates/macros/README.md) | `jingzhe-macros` | `src/macros.rs` | `command` 属性宏和 `CallbackData` 派生宏 |

依赖统一在根 `[workspace.dependencies]` 声明，成员通过 `workspace = true` 使用。crate 入口与目录同名，模块使用 `foo.rs` 配合 `foo/`，不使用 `lib.rs` 或 `mod.rs`。项目规则维护在 [`AGENTS.md`](AGENTS.md)，[`CLAUDE.md`](CLAUDE.md) 直接引用它。

所有测试位于所属 crate 的 `tests/`，使用本地模拟服务、虚构 Update 和 Token，包括宏的真实编译通过与编译失败测试，无需真实 Telegram 凭据。

```sh
python3 tools/generate_bot_api.py --check
python3 tools/verify_bot_api.py
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test --workspace --no-default-features
RUSTDOCFLAGS='-D warnings' cargo doc --workspace --all-features --no-deps
```

目前未执行真实 Telegram 服务的端到端验证。协议覆盖包含全部官方方法及类型，线上权限、额度、支付资格和客户端兼容仍需真实环境验证。多步会话、数据库、持久化队列、业务幂等与发送调度由应用负责。

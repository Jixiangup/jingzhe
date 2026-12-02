---
title: 配置与日志
description: 示例配置的优先级、环境变量、超时、代理和 tracing 日志。
---

## BotConfig

Bot 使用 `BotConfig` 构造。Token 必填，其他设置均有默认值：

```rust
use std::time::Duration;

use jingzhe::{Bot, BotConfig, CommandMenuPolicy, HttpBackend};

let config = BotConfig::new(token)
    .api_url("https://api.telegram.org")
    .backend(HttpBackend::Reqwest)
    .request_timeout(Duration::from_secs(30))
    .proxy_url("http://127.0.0.1:7890")
    .file_limits(50_000_000, 20_000_000)
    .command_menu_policy(CommandMenuPolicy::BestEffort);

let bot = Bot::new(config)?;
```

命令菜单策略决定 `run_polling` 和 `run_webhook` 校验注册后如何处理命令菜单：

| 策略 | 行为 |
| --- | --- |
| `BestEffort` | 尝试发布；失败只记录日志并继续运行。这是默认值。 |
| `Required` | 尝试发布；失败则阻止运行器启动。 |
| `Disabled` | 不自动发布。需要时显式调用 `publish_commands()`。 |

没有注册命令时会跳过自动发布，避免没有命令定义的部署清除已有的 Telegram 菜单。

## 配置优先级

示例在运行目录读取可选的 `config.toml` 和 `.env`：

**进程环境变量 > .env > TOML > 默认值**

Token 仍为必填项。空的高优先级变量不会回退到低优先级值。库本身不读取 `.env`，也不修改进程环境。

| 配置 | TOML | 环境变量或 .env | 默认 |
| --- | --- | --- | --- |
| 日志等级 | `logging.level` | `LOG_LEVEL` | INFO |
| 精细日志过滤 | 无 | `RUST_LOG` | 无 |
| 请求总超时 | `telegram.request_timeout_seconds` | `TELEGRAM_REQUEST_TIMEOUT_SECONDS` | 30 秒 |
| 显式 HTTP 代理 | `telegram.proxy_url` | `HTTPS_PROXY`、`ALL_PROXY`、`HTTP_PROXY` 及小写形式 | 自动检测 |
| 代理绕过 | `telegram.no_proxy` | `NO_PROXY` 或 `no_proxy` | 按后端解释 |
| Bot Token | 无 | `TELEGRAM_BOT_TOKEN` | 必填 |

同一来源中 `RUST_LOG` 优先于 `LOG_LEVEL`；进程 `LOG_LEVEL` 仍优先于 `.env` 中的 `RUST_LOG`。

等级支持 `TRACE`、`DEBUG`、`INFO`、`WARN`、`ERROR`、`OFF`，大小写均可。空值和不合法配置会报错。未知 TOML 字段不会静默忽略，错误会给出字段或行号及处理建议。

## 代理来源

示例解析代理时，每个来源内部按 `HTTPS_PROXY`、`ALL_PROXY`、`HTTP_PROXY` 顺序查找，各自大写优先于小写，然后才读取低优先级来源。

示例会将选中的地址作为统一代理应用，`NO_PROXY` 仍然生效。代理、Bot Token 和 Webhook Secret 不应写入共享配置或日志。

## tracing

项目统一使用 `tracing`。库不安装全局日志订阅器，由应用负责初始化。

```rust title="src/main.rs"
tracing_subscriber::fmt()
    .with_env_filter(std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into()))
    .try_init()
    .map_err(|error| anyhow::anyhow!("初始化 tracing 日志失败：{error}"))?;
```

日志包含方法名、阶段、HTTP 状态、字节数、超时和耗时：

- `info` 记录成功。
- `debug` 和 `trace` 记录执行细节。
- `warn` 记录限流和回调失效。
- `error` 记录请求或处理器失败。

`elapsed_ms` 是从请求校验开始直到响应解析结束的总毫秒数，包括本地上传读取，不等于 Telegram 服务端处理耗时。日志不会打印请求或响应原文，也不会替代错误返回。

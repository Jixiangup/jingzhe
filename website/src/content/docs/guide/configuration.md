---
title: Configuration and logging
description: Example configuration precedence, environment variables, timeouts, proxies, and tracing.
---

## BotConfig

Bot construction uses `BotConfig`. The token is required; all other settings have defaults:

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

The command menu policy controls what `run_polling` and `run_webhook` do after validating registered commands:

| Policy | Behavior |
| --- | --- |
| `BestEffort` | Publish the menu; log failures and continue. This is the default. |
| `Required` | Publish the menu; a failure prevents the runner from starting. |
| `Disabled` | Do not publish automatically. Call `publish_commands()` explicitly if needed. |

Automatic publication is skipped when no commands are registered, so a runner does not clear an existing menu during a bot deploy that has no command definitions.

## Configuration precedence

Examples read optional `config.toml` and `.env` files from the working directory:

**Process environment > .env > TOML > defaults**

The bot token remains required. An empty high-priority value does not silently fall back to a lower-priority source. The library itself does not read `.env` or modify the process environment.

| Setting | TOML | Environment or .env | Default |
| --- | --- | --- | --- |
| Log level | `logging.level` | `LOG_LEVEL` | INFO |
| Detailed log filter | None | `RUST_LOG` | None |
| Total request timeout | `telegram.request_timeout_seconds` | `TELEGRAM_REQUEST_TIMEOUT_SECONDS` | 30 seconds |
| Explicit HTTP proxy | `telegram.proxy_url` | `HTTPS_PROXY`, `ALL_PROXY`, `HTTP_PROXY`, and lowercase variants | Auto-detect |
| Proxy bypass | `telegram.no_proxy` | `NO_PROXY` or `no_proxy` | Backend-specific |
| Bot token | None | `TELEGRAM_BOT_TOKEN` | Required |

Within one source, `RUST_LOG` takes priority over `LOG_LEVEL`. A process-level `LOG_LEVEL` still takes priority over `RUST_LOG` from `.env`.

Levels support `TRACE`, `DEBUG`, `INFO`, `WARN`, `ERROR`, and `OFF` in any case. Empty and invalid values return errors. Unknown TOML fields are not ignored silently; errors include the field or line and a suggested action.

## Proxy sources

Examples search each source in `HTTPS_PROXY`, `ALL_PROXY`, `HTTP_PROXY` order, with uppercase variants before lowercase, before falling back to lower-priority sources.

The selected address is applied as a unified proxy, while `NO_PROXY` still applies. Do not commit proxies, bot tokens, or webhook secrets to shared configuration or logs.

## tracing

The project uses `tracing`. The library does not install a global subscriber; applications own logger initialization.

```rust title="src/main.rs"
tracing_subscriber::fmt()
    .with_env_filter(std::env::var("RUST_LOG").unwrap_or_else(|_| "info".into()))
    .try_init()
    .map_err(|error| anyhow::anyhow!("Failed to initialize tracing: {error}"))?;
```

Logs include method names, phases, HTTP status, byte counts, timeouts, and elapsed time:

- `info` records success.
- `debug` and `trace` record execution details.
- `warn` records rate limits and expired callbacks.
- `error` records request or handler failures.

`elapsed_ms` is the total time from request validation through response parsing, including local upload reads. It is not Telegram server processing time. Logs do not print raw request or response bodies and do not replace returned errors.

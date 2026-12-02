---
title: HTTP backends and TLS
description: Choose reqwest or ureq, and configure Rustls, Native TLS, proxies, and timeouts.
---

## Backend selection

The default stack is **reqwest + Rustls**:

```toml title="Cargo.toml"
jingzhe = "0.2.0"
```

To use ureq with Native TLS:

```toml title="Cargo.toml"
jingzhe = { version = "0.2.0", default-features = false, features = ["ureq", "native-tls"] }
```

| Feature | Purpose | Default |
| --- | --- | --- |
| `reqwest` | Tokio-native async HTTP client | Yes |
| `ureq` | HTTP client executed on Tokio blocking tasks | No |
| `rustls-tls` | Enable Rustls for the selected backend | Yes |
| `native-tls` | Enable Native TLS for the selected backend | No |

When exactly one HTTP backend is enabled, `BotConfig::new(token)` selects it automatically. Construction fails when no backend or both backends are enabled.

Select a backend explicitly:

```rust
use jingzhe::{Bot, BotConfig, HttpBackend};

let bot = Bot::new(BotConfig::new(token).backend(HttpBackend::Reqwest))?;
```

Selecting a backend that was not compiled returns an error. With both backends compiled and an explicit choice, `tracing` suggests disabling the unused feature. Query the active backend with `bot.client().backend()`.

## TLS behavior

- TLS features do not implicitly enable an HTTP backend.
- Rustls wins when both TLS implementations are enabled.
- Without TLS, local HTTP endpoints are allowed, but HTTPS requests return a configuration error.

## Transport behavior

Constructing a client does not access the network. The total request timeout covers connection, sending, and response reading. The connection timeout is capped at 10 seconds.

Both backends disable redirects and automatic retries, and preserve unsuccessful HTTP responses for the caller to interpret. `Response::chunk()` returns chunks; the caller is responsible for enforcing a total size limit.

ureq transfers data through a channel with capacity one to prevent an unbounded background buffer. Dropping the response stops background reading when the channel closes or the current network operation ends. A blocking operation that already started cannot be interrupted immediately, but it remains subject to the request timeout.

## Proxies

When using the library directly, the selected backend detects standard environment proxies and `NO_PROXY` according to the target protocol.

Recommended for HTTPS targets:

```sh title="Terminal"
export HTTPS_PROXY=http://127.0.0.1:7890
```

Proxy settings can also be configured explicitly:

```rust
let config = BotConfig::new(token)
    .proxy_url_with_bypass("http://127.0.0.1:7890", "localhost");
let bot = Bot::new(config)?;
```

Use `proxy_url(...)` when no bypass list is needed, or `no_proxy()` to disable environment and system proxies. Explicit proxies currently support HTTP/HTTPS only; SOCKS is not enabled. `NO_PROXY` matching rules are interpreted by the selected backend.

See the complete transport reference in [`crates/http/README.md`](https://github.com/Jixiangup/jingzhe/blob/main/crates/http/README.md).

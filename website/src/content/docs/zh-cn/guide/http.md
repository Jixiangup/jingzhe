---
title: HTTP 后端与 TLS
description: 选择 reqwest 或 ureq，并配置 Rustls、Native TLS、代理和超时。
---

## 后端选择

默认使用 **reqwest + Rustls**：

```toml title="Cargo.toml"
jingzhe = "0.2.0"
```

切换为 ureq 和 Native TLS：

```toml title="Cargo.toml"
jingzhe = { version = "0.2.0", default-features = false, features = ["ureq", "native-tls"] }
```

| Feature | 作用 | 默认启用 |
| --- | --- | --- |
| `reqwest` | Tokio 原生异步 HTTP 客户端 | 是 |
| `ureq` | 在 Tokio 阻塞任务中执行的 HTTP 客户端 | 否 |
| `rustls-tls` | 为已启用的后端启用 Rustls | 是 |
| `native-tls` | 为已启用的后端启用 Native TLS | 否 |

只有一个 HTTP 后端时，`BotConfig::new(token)` 自动选择。没有后端或同时启用两个后端时，构造返回错误。

显式选择后端：

```rust
use jingzhe::{Bot, BotConfig, HttpBackend};

let bot = Bot::new(BotConfig::new(token).backend(HttpBackend::Reqwest))?;
```

选择未编译的后端会报错。双后端构建显式选择后，`tracing` 会提示可以关闭另一个后端的 feature。`bot.client().backend()` 可查询当前后端。

## TLS 行为

- TLS feature 不会隐式启用 HTTP 后端。
- 同时启用两种 TLS 实现时选择 Rustls。
- 未启用 TLS 时允许连接 HTTP 本地服务，HTTPS 请求返回配置错误。

## 传输行为

构造客户端不联网。请求总超时覆盖连接、发送和响应读取，连接超时上限为 10 秒。

两个后端都禁用重定向和自动请求重试，并保留非成功 HTTP 响应供调用方解释。`Response::chunk()` 返回分块响应数据，调用方负责累计大小上限。

ureq 使用容量为一的通道传递数据，避免后台线程无界缓存响应。丢弃响应后，后台读取会在通道关闭或当前网络操作结束时停止；已经开始的阻塞操作不能立即中断，但仍受请求超时限制。

## 代理

直接使用库时，默认由所选后端按请求协议检测标准环境代理和 `NO_PROXY`。

HTTPS 目标推荐设置：

```sh title="终端"
export HTTPS_PROXY=http://127.0.0.1:7890
```

也可以显式配置：

```rust
let config = BotConfig::new(token)
    .proxy_url_with_bypass("http://127.0.0.1:7890", "localhost");
let bot = Bot::new(config)?;
```

不需要绕过列表时使用 `proxy_url(...)`；需要禁用环境代理和系统代理时使用 `no_proxy()`。当前显式代理仅支持 HTTP/HTTPS，未启用 SOCKS。NO_PROXY 的匹配规则由各后端解释。

更完整的传输层说明见 [`crates/http/README.md`](https://github.com/Jixiangup/jingzhe/blob/main/crates/http/README.md)。

# jingzhe-http

惊蛰 0.1.0 的 HTTP 传输层，提供统一的异步请求、multipart 编码和分块响应读取接口。默认使用 reqwest 与 Rustls，可切换到 ureq 或 Native TLS。

## 安装

```toml
[dependencies]
jingzhe-http = "0.1.0"
```

使用惊蛰构建机器人时，通常只需依赖 `jingzhe`，由它转发传输层 feature。

## 后端选择

```rust
use jingzhe_http::{Client, HttpBackend};

fn main() -> jingzhe_http::Result<()> {
    let client = Client::with_backend(HttpBackend::Reqwest)?;
    Ok(())
}
```

`Client::new()` 仅在恰好启用一个 HTTP 后端时自动选择。没有启用后端或同时启用 reqwest 和 ureq 时返回配置错误，提示如何启用或显式选择后端。显式选择未编译的后端也返回错误。

同时启用两个后端并显式选择时，通过 `tracing::info!` 提示可以关闭未使用的后端 feature。改变代理配置不会重复记录该提示。

| Feature | 作用 | 默认启用 |
| --- | --- | --- |
| `reqwest` | Tokio 原生异步 HTTP 客户端 | 是 |
| `ureq` | 在 Tokio 阻塞任务中执行的 HTTP 客户端 | 否 |
| `rustls-tls` | 为已启用的 HTTP 后端启用 Rustls | 是 |
| `native-tls` | 为已启用的 HTTP 后端启用 Native TLS | 否 |

TLS feature 不会隐式启用 HTTP 后端。如果同时启用两种 TLS 实现，统一选择 Rustls。未启用 TLS 时仍可请求 HTTP 地址；HTTPS 请求返回配置错误。使用 ureq 与 Native TLS：

```toml
jingzhe-http = { version = "0.1.0", default-features = false, features = ["ureq", "native-tls"] }
```

## 传输行为

构造客户端不联网。请求总超时覆盖连接、发送和响应读取，连接超时上限为 10 秒。两个后端都禁用重定向和自动请求重试，并保留非成功 HTTP 响应供调用方解释。

`Response::chunk()` 返回分块响应数据，调用方负责累计大小上限。ureq 使用容量为一的通道传递数据，避免后台线程无界缓存响应。丢弃响应后，后台读取会在通道关闭或当前网络操作结束时停止；已开始的阻塞操作不能立即中断，但仍受请求超时限制。

代理支持 HTTP/HTTPS、代理认证和 NO_PROXY。默认按请求协议读取标准代理环境变量；`ProxyMode::Disabled` 禁用代理，`ProxyMode::Explicit` 指定统一代理及绕过列表。绕过规则由所选后端解释，具体匹配能力可能不同。ureq 对 HTTP 目标也使用 CONNECT 隧道，代理需要允许对应的目标端口。代理地址和凭据不写入本 crate 的日志或错误。

日志使用 `tracing`，订阅器和过滤器由应用安装。调用方可通过 `RUST_LOG=jingzhe_http=debug` 查看传输配置日志。

本 crate 为惊蛰调用 Telegram 提供传输支持；Telegram Bot API 官方文档：<https://core.telegram.org/bots/api>。

## 许可证

本 crate 使用 [MIT 许可证](LICENSE)。

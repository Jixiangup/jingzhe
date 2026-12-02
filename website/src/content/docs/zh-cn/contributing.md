---
title: 参与贡献
description: 本地开发、验证命令、问题反馈和文档维护方式。
---

## 反馈问题

请提供预期行为、实际行为、复现步骤，以及所用 Rust 版本和相关 feature。涉及 Telegram 接口时，请说明调用的方法。

日志和配置中的 Bot Token、Webhook Secret 及代理认证信息请先移除。

## 仓库结构

| 目录 | 包名 | 职责 |
| --- | --- | --- |
| `crates/jingzhe` | `jingzhe` | API 请求、数据模型、客户端、消息路由和运行器 |
| `crates/http` | `jingzhe-http` | HTTP 后端、TLS、代理、multipart 和分块响应 |
| `crates/macros` | `jingzhe-macros` | `command`、`event` 与 `CallbackData` 过程宏 |
| `examples` | - | 可运行的完整示例，包括路由、文件、Webhook、Axum 和 PostgreSQL |
| `website` | `jingzhe-docs` | Astro + Starlight 官网文档 |

## Rust 验证

在仓库根目录运行：

```sh title="终端"
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p jingzhe --no-default-features --features ureq,rustls-tls,webhook
cargo test -p jingzhe --no-default-features --features reqwest,native-tls
cargo test --workspace --no-default-features
RUSTDOCFLAGS='-D warnings' cargo doc --workspace --all-features --no-deps
```

## 文档验证

```sh title="终端"
cd website
bun install
bun run check
bun run build
```

本地预览：

```sh title="终端"
bun run dev
```

## 提交 Pull Request

在 Pull Request 中说明解决的问题、行为变化和验证结果。如果改动依赖真实 Telegram 账户的权限、额度或客户端行为，请注明实际验证范围。

命令、事件和回调宏的编译场景由 `trybuild` 覆盖；协议修改应补充对应回归测试。公共 API、配置或示例用法变化时，请同步更新 `website/` 中的文档。

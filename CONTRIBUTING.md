# 贡献指南

欢迎通过 Issue 反馈问题，或通过 Pull Request 提交修复和改进。

## 反馈问题

请提供预期行为、实际行为、复现步骤，以及所用 Rust 版本和相关 feature。涉及 Telegram 接口时，请说明调用的方法；日志和配置中的 Bot Token、Webhook Secret 及代理认证信息请先移除。

## 本地开发

项目使用 Rust 2024 edition，依赖通过 Cargo workspace 统一管理。在仓库根目录执行开发和验证命令。

| 目录 | 包名 | 职责 |
| --- | --- | --- |
| [`crates/jingzhe`](crates/jingzhe/README.md) | `jingzhe` | API 请求、数据模型、客户端、消息路由和运行器 |
| [`crates/http`](crates/http/README.md) | `jingzhe-http` | HTTP 后端、TLS、代理、multipart 编码和分块响应 |
| [`crates/macros`](crates/macros/README.md) | `jingzhe-macros` | `command`、`event` 属性宏和 `CallbackData` 派生宏 |
| [`examples`](examples/) | - | 可运行的完整示例，包括路由、文件、Webhook 和 PostgreSQL |

编码约定见 [`AGENTS.md`](AGENTS.md)。依赖在根 `Cargo.toml` 的 `[workspace.dependencies]` 中声明，成员通过 `workspace = true` 引用。crate 入口文件与目录同名，模块使用 `foo.rs` 配合 `foo/` 组织。

测试放在所属 crate 的 `tests/` 目录中。现有测试使用本地模拟服务、虚构 Update 和 Token，无需真实 Telegram 凭据。修改协议或运行行为时，请补充对应的回归测试；命令、事件和回调宏的编译场景由主库中的 trybuild 测试覆盖。

本地模拟测试不覆盖真实 Telegram 服务的端到端行为。线上权限、额度、支付资格和客户端兼容性需要使用实际账户验证。

Telegram 方法与类型的文档应链接到对应的[官方 API 文档](https://core.telegram.org/bots/api)。如果改动影响公共 API、配置或示例用法，请同步更新对应文档。

## 提交前验证

在仓库根目录运行：

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test -p jingzhe --no-default-features --features ureq,rustls-tls,webhook
cargo test -p jingzhe --no-default-features --features reqwest,native-tls
cargo test --workspace --no-default-features
RUSTDOCFLAGS='-D warnings' cargo doc --workspace --all-features --no-deps
```

在 Pull Request 中说明解决的问题、行为变化和验证结果。如果改动依赖真实 Telegram 账户的权限、额度或客户端行为，请注明实际验证的范围。

后端选择测试覆盖零个、单个和多个后端的构造行为。需要联网传输的测试显式选择后端；未启用 HTTP 后端时，这些测试不参与执行，配置错误和纯协议测试仍会运行。新增 HTTP 后端时应通过同一组请求、上传下载、代理和运行器回归测试。

三个 crate 的发布顺序为 `jingzhe-macros`、`jingzhe-http`、`jingzhe`；主库依赖的两个 crate 应先在 registry 中可用。

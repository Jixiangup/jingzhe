---
title: 长轮询
description: 运行顺序处理、可优雅退出的 Telegram 更新接收器。
---

## 启动

```rust
Bot::new(BotConfig::new(token))?.command(start).run_polling().await?;
```

`run_polling()` 监听 Ctrl-C。需要自定义退出信号时使用：

```rust
bot.run_polling_until(shutdown_future).await?;
```

仓库示例：

```sh title="终端"
cargo run -p jingzhe --example polling
```

## 配置

`PollingConfig` 支持：

- 等待时间
- 批量大小
- 非负恢复 offset
- `allowed_updates`

本库将等待时间限制为 0–50 秒，批量为 1–100。长轮询 HTTP 超时至少为等待时间加 10 秒，避免默认请求超时截断正常等待。

拉取更新前，运行器会校验已注册处理器并应用 `CommandMenuPolicy`。默认 `BestEffort` 会发布已注册命令、记录发布失败并继续运行；`Required` 会在失败时阻止启动，`Disabled` 会关闭自动发布。

## 处理顺序

更新按响应顺序处理，处理并发为 **1**，不会无限创建任务。

处理器失败时运行器停止，失败事件的 offset 不推进。已成功事件先推进内存 offset，下次 `getUpdates` 请求时才向 Telegram 确认。退出信号会停止拉取并完成已经收到的批次；尚未确认的更新在重启后可能再次投递。

## 错误与重试

- 仅对幂等的长轮询限流错误遵 `retry_after` 等待，并支持退出时取消等待。
- 其他失败传播给调用方，不统一自动重试。
- 发送和编辑请求不会隐式重发。

## 与 Webhook 切换

启动前会检查 Webhook 状态。如果已经设置 Webhook，长轮询会拒绝运行，并且不会自动删除 Webhook。

切换前由应用显式调用 `DeleteWebhook::new()`。默认保留待处理更新；只有显式设置 `drop_pending_updates(true)` 才丢弃。

:::caution
长轮询不承诺 exactly-once，也不默认去重。重启和失败可能造成重复投递，业务应保证幂等。
:::

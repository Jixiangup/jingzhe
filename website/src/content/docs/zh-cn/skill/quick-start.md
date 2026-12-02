---
title: 使用 Skill
description: 安装官方 skill，并让 AI 编码助手以先验证后交付的方式添加惊蛰 Bot 功能。
---

## 安装 skill

按照 [官方 AI Skill](/zh-cn/skill/overview/) 中的步骤安装。在助手修改项目之前，应能读取 `skills/jingzhe/SKILL.md`。

## 给出具体请求

最好的请求会明确说明 Telegram 行为，而不只是说“做一个 Bot”：

```text
使用 jingzhe skill。添加 /settings 命令，显示内联键盘，并用类型化回调数据
处理 Settings 回调。保留现有 AppState，并在修改后运行项目检查。
```

助手应当：

1. 检查 `Cargo.toml`、feature、状态类型和现有处理器。
2. 判断功能应该放在命令、类型化事件、回调还是消息兜底中。
3. 扩展现有 Bot，而不是再创建一套运行时。
4. 使用 crate 根导出的类型化请求和模型。
5. 运行格式检查、编译检查和测试。

## 最小结果

小型 Bot 应保持结构简单：

```rust
use anyhow::{Context as _, Result};
use jingzhe::{Bot, BotConfig, Context as BotContext, command};

#[command(description = "开始使用")]
async fn start(context: BotContext) -> Result<()> {
    context.reply("准备就绪").await?;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let token = std::env::var("TELEGRAM_BOT_TOKEN").context("请设置 TELEGRAM_BOT_TOKEN")?;
    let bot = Bot::new(BotConfig::new(token))?.command(start);

    bot.run_polling().await?;
    Ok(())
}
```

存在已注册命令时，`run_polling` 默认使用 `CommandMenuPolicy::BestEffort` 发布命令菜单；发布失败只记录日志并继续轮询。需要改变行为时使用 `CommandMenuPolicy::Required` 或 `CommandMenuPolicy::Disabled`。

不要因为使用了通用 AI 编码助手，就额外添加 LLM provider、会话运行时或无关抽象。这个 skill 的目标是正确使用 `jingzhe`。

## 验证结果

助手应如实说明实际运行了哪些检查：

```sh
cargo fmt --all -- --check
cargo check
cargo test
```

修改 Webhook 时还需要检查 feature：

```sh
cargo check --features webhook
cargo test --features webhook
```

接下来可以阅读[开发模式](/zh-cn/skill/patterns/)或使用[检查清单](/zh-cn/skill/checklist/)。

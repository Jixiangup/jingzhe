//! 启用 webhook feature 后运行，公开 HTTPS 通常由反向代理提供。

use std::{env, path::Path};

use jingzhe::{Bot, BotConfig, Context, WebhookConfig, command};

#[path = "get_me/config.rs"]
mod config;

#[command(description = "开始使用")]
async fn start(context: Context) -> anyhow::Result<()> {
    context.reply("惊蛰 Webhook 已收到命令。").await?;
    Ok(())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = config::Config::load(Path::new("config.toml"), Path::new(".env"), |name| {
        env::var(name)
    })?;
    let public_url = env::var("WEBHOOK_URL")
        .map_err(|_| anyhow::anyhow!("缺少 WEBHOOK_URL，请设置公开 HTTPS 回调地址"))?;
    let secret = env::var("WEBHOOK_SECRET")
        .map_err(|_| anyhow::anyhow!("缺少 WEBHOOK_SECRET，请设置 1–256 个合法字符的认证令牌"))?;

    tracing_subscriber::fmt()
        .with_env_filter(config.log_filter)
        .try_init()
        .map_err(|error| anyhow::anyhow!("初始化日志失败：{error}"))?;
    tracing::debug!(log_source = config.log_source, "Webhook 示例配置已加载");

    let mut bot_config = BotConfig::new(config.token).request_timeout(config.request_timeout);
    if let Some(proxy) = config.proxy_url {
        bot_config = match config.no_proxy {
            Some(bypass) => bot_config.proxy_url_with_bypass(proxy, bypass),
            None => bot_config.proxy_url(proxy),
        };
    }
    let bot = Bot::new(bot_config)?;

    bot.command(start)
        .run_webhook(
            WebhookConfig::new(public_url)
                .listen("127.0.0.1:3000")
                .secret_token(secret),
        )
        .await?;

    Ok(())
}

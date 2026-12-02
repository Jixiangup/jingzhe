//! 把惊蛰路由挂载到已有 Axum 服务，显式发布 Webhook。

use std::{env, path::Path};

use axum::{Router, routing::get};
use jingzhe::{Bot, BotConfig, Context, SetWebhook, WebhookConfig, command};

#[path = "get_me/config.rs"]
mod config;

#[command(description = "开始")]
async fn start(context: Context) -> anyhow::Result<()> {
    context.reply("这条消息由已有 Axum 服务处理。").await?;
    Ok(())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = config::Config::load(Path::new("config.toml"), Path::new(".env"), |name| {
        env::var(name)
    })?;
    let public_url = env::var("WEBHOOK_URL")
        .map_err(|_| anyhow::anyhow!("缺少 WEBHOOK_URL，请设置公开 HTTPS 地址"))?;
    let secret = env::var("WEBHOOK_SECRET")
        .map_err(|_| anyhow::anyhow!("缺少 WEBHOOK_SECRET，请设置 Webhook 认证令牌"))?;

    tracing_subscriber::fmt()
        .with_env_filter(config.log_filter)
        .try_init()
        .map_err(|error| anyhow::anyhow!("初始化日志失败：{error}"))?;
    tracing::debug!(log_source = config.log_source, "已有服务示例配置已加载");

    let mut bot_config = BotConfig::new(config.token).request_timeout(config.request_timeout);
    if let Some(proxy) = config.proxy_url {
        bot_config = match config.no_proxy {
            Some(bypass) => bot_config.proxy_url_with_bypass(proxy, bypass),
            None => bot_config.proxy_url(proxy),
        };
    }
    let bot = Bot::new(bot_config)?;
    let bot = bot.command(start);
    let webhook = WebhookConfig::new(public_url.clone()).secret_token(secret.clone());
    let app = Router::new()
        .route("/health", get(|| async { "ok" }))
        .merge(bot.webhook_router(&webhook)?);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;

    bot.request(
        SetWebhook::new(public_url)
            .secret_token(secret)
            .max_connections(1),
    )
    .await?;
    axum::serve(listener, app).await?;
    Ok(())
}

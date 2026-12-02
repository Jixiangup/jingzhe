//! 上传文件、获取下载路径、下载及复用 file_id；只在显式运行时联网。

use std::{env, path::Path};

use jingzhe::{Bot, BotConfig, GetFile, InputFile, SendDocument};

#[path = "get_me/config.rs"]
mod config;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = config::Config::load(Path::new("config.toml"), Path::new(".env"), |name| {
        env::var(name)
    })?;
    let chat_id: i64 = env::var("TELEGRAM_CHAT_ID")
        .map_err(|_| anyhow::anyhow!("缺少 TELEGRAM_CHAT_ID，请设置目标聊天数字 ID"))?
        .parse()
        .map_err(|_| anyhow::anyhow!("TELEGRAM_CHAT_ID 必须为有效的 64 位整数"))?;
    let path = env::var("UPLOAD_PATH")
        .map_err(|_| anyhow::anyhow!("缺少 UPLOAD_PATH，请指定要上传的本地文件"))?;

    tracing_subscriber::fmt()
        .with_env_filter(config.log_filter)
        .try_init()
        .map_err(|error| anyhow::anyhow!("初始化日志失败：{error}"))?;
    tracing::debug!(log_source = config.log_source, "文件示例配置已加载");

    let mut bot_config = BotConfig::new(config.token).request_timeout(config.request_timeout);
    if let Some(proxy) = config.proxy_url {
        bot_config = match config.no_proxy {
            Some(bypass) => bot_config.proxy_url_with_bypass(proxy, bypass),
            None => bot_config.proxy_url(proxy),
        };
    }
    let bot = Bot::new(bot_config)?;

    let message = bot
        .request(SendDocument::new(chat_id, InputFile::path(path)).caption("惊蛰文件示例"))
        .await?;
    let document = message
        .document
        .ok_or_else(|| anyhow::anyhow!("Telegram 返回的消息缺少 document 字段"))?;

    let file = bot.request(GetFile::new(&document.file_id)).await?;
    let bytes = bot.download(&file).await?;
    println!("已下载 {} 字节。", bytes.len());

    bot.request(
        SendDocument::new(chat_id, InputFile::file_id(document.file_id))
            .caption("复用 file_id，无需重复上传"),
    )
    .await?;
    Ok(())
}

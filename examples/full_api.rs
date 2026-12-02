//! 使用完整 Bot API 10.5 模型接收消息、发送富消息和回答 Inline Mode 查询。

use std::{env, path::Path};

use jingzhe::*;

#[path = "get_me/config.rs"]
mod config;

#[event(UpdateEvent::Message)]
async fn message_event(context: Context, message: Message) -> jingzhe::Result<()> {
    let chat_id = message.chat.id;
    match message.text.as_deref() {
        Some("/rich") => {
            let paragraph =
                InputRichBlockParagraph::new(RichTextBold::new("惊蛰 Bot API 10.5".to_owned()));
            let content = InputRichMessage::new().blocks(vec![paragraph.into()]);
            context
                .request(SendRichMessage::new(chat_id, content))
                .await?;
        }
        Some("/widget") => {
            context
                .request(SendWidget::new(chat_id, "<p>惊蛰 Widget</p>"))
                .await?;
        }
        _ => {
            context
                .request(SendMessage::new(chat_id, "/rich 发送富消息；/widget 发送 Widget。Inline Mode 需先在 BotFather 中启用。")
                    .link_preview_options(LinkPreviewOptions::new().is_disabled(true)))
                .await?;
        }
    }
    Ok(())
}

#[event(UpdateEvent::InlineQuery)]
async fn inline_query_event(context: Context, query: InlineQuery) -> jingzhe::Result<()> {
    let content = InputTextMessageContent::new(query.query);
    let result = InlineQueryResultArticle::new("query-result", "发送查询文字", content);
    context
        .request(AnswerInlineQuery::new(query.id, vec![result.into()]).cache_time(0))
        .await?;
    Ok(())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = config::Config::load(Path::new("config.toml"), Path::new(".env"), |name| {
        env::var(name)
    })?;
    tracing_subscriber::fmt()
        .with_env_filter(config.log_filter)
        .try_init()
        .map_err(|error| anyhow::anyhow!("初始化 tracing 日志失败：{error}"))?;
    tracing::debug!(log_source = config.log_source, "完整协议示例配置已加载");

    let mut bot_config = BotConfig::new(config.token).request_timeout(config.request_timeout);
    if let Some(proxy) = config.proxy_url {
        bot_config = match config.no_proxy {
            Some(bypass) => bot_config.proxy_url_with_bypass(proxy, bypass),
            None => bot_config.proxy_url(proxy),
        };
    }
    let bot = Bot::new(bot_config)?;

    bot.event(message_event)
        .event(inline_query_event)
        .run_polling()
        .await?;
    Ok(())
}

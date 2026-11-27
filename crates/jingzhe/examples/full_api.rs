//! 使用完整 Bot API 10.5 模型接收消息、发送富消息和回答 Inline Mode 查询。

use std::{env, path::Path};

use jingzhe::{Bot, Context, api};

#[path = "get_me/config.rs"]
mod config;

async fn message(context: Context, message: api::Message) -> jingzhe::Result<()> {
    let chat_id = message.chat.id;
    match message.text.as_deref() {
        Some("/rich") => {
            let paragraph = api::InputRichBlockParagraph::new(api::RichTextBold::new(
                "惊蛰 Bot API 10.5".to_owned(),
            ));
            let content = api::InputRichMessage::new().blocks(vec![paragraph.into()]);
            context
                .request(api::SendRichMessage::new(content).chat_id(chat_id))
                .await?;
        }
        Some("/widget") => {
            context
                .request(api::SendWidget::new(chat_id, "<p>惊蛰 Widget</p>"))
                .await?;
        }
        _ => {
            context
                .request(api::SendMessage::new("/rich 发送富消息；/widget 发送 Widget。Inline Mode 需先在 BotFather 中启用。")
                    .chat_id(chat_id)
                    .link_preview_options(api::LinkPreviewOptions::new().is_disabled(true)))
                .await?;
        }
    }
    Ok(())
}

async fn inline_query(context: Context, query: api::InlineQuery) -> jingzhe::Result<()> {
    let content = api::InputTextMessageContent::new(query.query);
    let result = api::InlineQueryResultArticle::new("query-result", "发送查询文字", content);
    context
        .request(api::AnswerInlineQuery::new(query.id, vec![result.into()]).cache_time(0))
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

    let mut bot = Bot::new(config.token)?.request_timeout(config.request_timeout)?;
    if let Some(proxy) = config.proxy_url {
        bot = match config.no_proxy {
            Some(bypass) => bot.proxy_url_with_bypass(proxy, bypass)?,
            None => bot.proxy_url(proxy)?,
        };
    }

    bot.on_event("message", message)
        .on_event("inline_query", inline_query)
        .run_polling()
        .await?;
    Ok(())
}

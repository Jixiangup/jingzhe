//! 使用类型化事件处理消息、内联查询和按钮回调。

use std::env;

use jingzhe::{
    AnswerCallbackQuery, AnswerInlineQuery, Bot, BotConfig, CallbackQuery, Context, InlineQuery,
    InlineQueryResultArticle, InputTextMessageContent, Message, UpdateEvent, event,
};

#[event(UpdateEvent::Message)]
async fn message_event(context: Context, message: Message) -> anyhow::Result<()> {
    if let Some(text) = message.text {
        context.reply(format!("收到消息：{text}")).await?;
    }
    Ok(())
}

#[event(UpdateEvent::InlineQuery)]
async fn inline_query_event(context: Context, query: InlineQuery) -> anyhow::Result<()> {
    let result = InlineQueryResultArticle::new(
        "echo-query",
        "发送查询内容",
        InputTextMessageContent::new(query.query.clone()),
    );
    context
        .request(AnswerInlineQuery::new(query.id, vec![result.into()]).cache_time(0))
        .await?;
    Ok(())
}

#[event(UpdateEvent::CallbackQuery)]
async fn callback_query_event(context: Context, query: CallbackQuery) -> anyhow::Result<()> {
    context
        .request(AnswerCallbackQuery::new(query.id).text("已收到按钮回调"))
        .await?;
    Ok(())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let token =
        env::var("TELEGRAM_BOT_TOKEN").map_err(|_| anyhow::anyhow!("请设置 TELEGRAM_BOT_TOKEN"))?;

    Bot::new(BotConfig::new(token))?
        .event(message_event)
        .event(inline_query_event)
        .event(callback_query_event)
        .run_polling()
        .await?;
    Ok(())
}

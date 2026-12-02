//! 将 PostgreSQL 连接池放入 Bot State，并在命令处理器中读写数据。

use std::env;

use anyhow::{Context as _, Result};
use jingzhe::{Bot, BotConfig, Context, command};
use sqlx::{PgPool, Row, postgres::PgPoolOptions};

struct AppState {
    pool: PgPool,
}

#[command(description = "开始使用")]
async fn start(context: Context<AppState>) -> Result<()> {
    context
        .reply("使用 /save 保存笔记，/notes 查看最近笔记，/count 查看数量。")
        .await?;
    Ok(())
}

#[command(name = "save", description = "保存一条笔记")]
async fn save_note(context: Context<AppState>) -> Result<()> {
    let message = context
        .message()
        .ok_or_else(|| anyhow::anyhow!("保存命令没有消息"))?;
    let text = message
        .text
        .as_deref()
        .ok_or_else(|| anyhow::anyhow!("保存命令只能处理文本消息"))?;
    let note = text
        .strip_prefix("/save")
        .map(str::trim)
        .filter(|note| !note.is_empty())
        .ok_or_else(|| anyhow::anyhow!("用法：/save 要保存的内容"))?;
    let chat = context
        .chat()
        .ok_or_else(|| anyhow::anyhow!("保存命令没有聊天目标"))?;
    let sender = context
        .sender()
        .ok_or_else(|| anyhow::anyhow!("保存命令没有发送者"))?;

    sqlx::query("INSERT INTO bot_notes (chat_id, user_id, note) VALUES ($1, $2, $3)")
        .bind(chat.id)
        .bind(sender.id)
        .bind(note)
        .execute(&context.state().pool)
        .await
        .context("写入 bot_notes 失败")?;

    context.reply("笔记已保存。").await?;
    Ok(())
}

#[command(name = "notes", description = "查看最近笔记")]
async fn list_notes(context: Context<AppState>) -> Result<()> {
    let chat = context
        .chat()
        .ok_or_else(|| anyhow::anyhow!("查看笔记命令没有聊天目标"))?;
    let rows = sqlx::query(
        "SELECT id, note, created_at::text AS created_at \
         FROM bot_notes WHERE chat_id = $1 ORDER BY id DESC LIMIT 5",
    )
    .bind(chat.id)
    .fetch_all(&context.state().pool)
    .await
    .context("读取 bot_notes 失败")?;

    if rows.is_empty() {
        context.reply("当前聊天还没有保存笔记。").await?;
        return Ok(());
    }

    let mut reply = String::from("最近的笔记：\n");
    for row in rows {
        let id: i64 = row.try_get("id")?;
        let note: String = row.try_get("note")?;
        let created_at: String = row.try_get("created_at")?;
        reply.push_str(&format!("{id}. {note} ({created_at})\n"));
    }

    context.reply(reply).await?;
    Ok(())
}

#[command(name = "count", description = "查看笔记数量")]
async fn count_notes(context: Context<AppState>) -> Result<()> {
    let chat = context
        .chat()
        .ok_or_else(|| anyhow::anyhow!("统计命令没有聊天目标"))?;
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM bot_notes WHERE chat_id = $1")
        .bind(chat.id)
        .fetch_one(&context.state().pool)
        .await
        .context("统计 bot_notes 失败")?;

    context
        .reply(format!("当前聊天共有 {count} 条笔记。"))
        .await?;
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(env::var("RUST_LOG").unwrap_or_else(|_| "info".into()))
        .try_init()
        .map_err(|error| anyhow::anyhow!("初始化 tracing 日志失败：{error}"))?;

    let token = env::var("TELEGRAM_BOT_TOKEN").context("请设置 TELEGRAM_BOT_TOKEN")?;
    let database_url = env::var("DATABASE_URL").context("请设置 DATABASE_URL")?;
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&database_url)
        .await
        .context("连接 PostgreSQL 失败")?;

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS bot_notes (
            id BIGSERIAL PRIMARY KEY,
            chat_id BIGINT NOT NULL,
            user_id BIGINT NOT NULL,
            note TEXT NOT NULL,
            created_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
        )",
    )
    .execute(&pool)
    .await
    .context("初始化 bot_notes 表失败")?;

    let bot = Bot::new(BotConfig::new(token))?
        .state(AppState { pool })
        .command(start)
        .command(save_note)
        .command(list_notes)
        .command(count_notes);

    bot.run_polling().await?;
    Ok(())
}

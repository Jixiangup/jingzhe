//! 带状态、逐个命令注册、普通消息和类型化回调的长轮询机器人。

use std::{env, path::Path};

use jingzhe::{
    Bot, Callback, CallbackData, Context, ForceReply, InlineButton, InlineKeyboard, KeyboardButton,
    ReplyKeyboardMarkup, ReplyKeyboardRemove, SendMessage, command,
};

#[path = "get_me/config.rs"]
mod config;

struct AppState {
    greeting: String,
}

#[derive(CallbackData)]
enum Action {
    ShowHelp,
    OpenPage { page: u32 },
}

#[command(description = "开始使用")]
async fn start(context: Context<AppState>) -> anyhow::Result<()> {
    context.reply(&context.state().greeting).await?;

    let chat = context
        .chat()
        .ok_or_else(|| anyhow::anyhow!("开始命令没有聊天目标"))?;
    let keyboard = InlineKeyboard::new().row([
        InlineButton::callback("帮助", Action::ShowHelp),
        InlineButton::callback("下一页", Action::OpenPage { page: 2 }),
    ]);

    context
        .request(SendMessage::new(chat.id, "请选择操作").reply_markup(keyboard))
        .await?;
    Ok(())
}

#[command(name = "help", description = "查看帮助")]
async fn help_command(context: Context<AppState>) -> anyhow::Result<()> {
    context
        .reply(
            "/start 展示内联按钮；/keyboard 展示回复键盘；/hide_keyboard 移除键盘；/ask 提示回复。",
        )
        .await?;
    Ok(())
}

async fn handle_message(context: Context<AppState>) -> anyhow::Result<()> {
    let Some(message) = context.message() else {
        return Ok(());
    };
    let text = match message.text.as_deref() {
        Some("帮助") => {
            "回复键盘文字按钮会发送普通消息；联系方式和位置会发送对应消息字段。".into()
        }
        Some(text) => format!("收到文字消息：{text}"),
        None if message.extra.contains_key("contact") => {
            "收到联系方式，请由业务校验并处理。".into()
        }
        None if message.extra.contains_key("location") => {
            "收到位置信息，请由业务校验并处理。".into()
        }
        None => "收到一条未被命令消费的新消息。".into(),
    };

    context.reply(text).await?;
    Ok(())
}

#[command(name = "keyboard", description = "显示回复键盘")]
async fn show_keyboard(context: Context<AppState>) -> anyhow::Result<()> {
    let chat = context
        .chat()
        .ok_or_else(|| anyhow::anyhow!("当前事件没有聊天目标"))?;
    let keyboard = ReplyKeyboardMarkup::new()
        .row(["帮助", "/hide_keyboard"])
        .row([
            KeyboardButton::request_contact("分享联系方式"),
            KeyboardButton::request_location("分享位置"),
        ])
        .resize_keyboard(true)
        .input_field_placeholder("请选择操作");

    context
        .request(SendMessage::new(chat.id, "请在私聊中体验回复键盘。").reply_markup(keyboard))
        .await?;
    Ok(())
}

#[command(description = "移除回复键盘")]
async fn hide_keyboard(context: Context<AppState>) -> anyhow::Result<()> {
    let chat = context
        .chat()
        .ok_or_else(|| anyhow::anyhow!("当前事件没有聊天目标"))?;

    context
        .request(
            SendMessage::new(chat.id, "回复键盘已移除。").reply_markup(ReplyKeyboardRemove::new()),
        )
        .await?;
    Ok(())
}

#[command(description = "提示用户回复消息")]
async fn ask(context: Context<AppState>) -> anyhow::Result<()> {
    let chat = context
        .chat()
        .ok_or_else(|| anyhow::anyhow!("当前事件没有聊天目标"))?;
    let prompt = ForceReply::new().input_field_placeholder("请输入你的问题");

    context
        .request(SendMessage::new(chat.id, "你想问什么？").reply_markup(prompt))
        .await?;
    Ok(())
}

async fn handle_action(
    context: Context<AppState>,
    callback: Callback<Action>,
) -> anyhow::Result<()> {
    callback.answer("正在处理").await?;

    let text = match callback.data() {
        Action::ShowHelp => "这是帮助说明。".into(),
        Action::OpenPage { page } => format!("当前页：{page}"),
    };

    context.reply(text).await?;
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
    tracing::debug!(log_source = config.log_source, "示例配置已加载");

    let mut bot = Bot::new(config.token)?.request_timeout(config.request_timeout)?;
    if let Some(proxy) = config.proxy_url {
        bot = match config.no_proxy {
            Some(bypass) => bot.proxy_url_with_bypass(proxy, bypass)?,
            None => bot.proxy_url(proxy)?,
        };
    }

    let bot = bot.state(AppState { greeting: "欢迎使用惊蛰".into() })
        .command(start)
        .command(help_command)
        .command(show_keyboard)
        .command(hide_keyboard)
        .command(ask)
        .on_message(handle_message)
        .callback::<Action>(handle_action)
        .on_callback(|context: Context<AppState>, callback: Callback<Option<String>>| async move {
            callback.answer("按钮已失效，请重新发送 /start。").await?;
            tracing::debug!(update_id = context.event().update_id, "已处理未匹配回调");
            Ok::<_, anyhow::Error>(())
        })
        .on_error(|context, failure| async move {
            tracing::error!(update_id = context.event().update_id, error = %failure, "业务处理失败");
        });

    bot.validate()?;
    bot.publish_commands().await?;
    bot.run_polling().await?;
    Ok(())
}

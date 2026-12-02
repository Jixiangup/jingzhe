//! 从 TOML、.env 和环境变量加载配置并调用 getMe。

use std::{env, error::Error, path::Path, process::ExitCode};

use jingzhe::{Bot, BotConfig, GetMe};
use tracing::debug;

#[path = "get_me/config.rs"]
mod config;

use config::Config;

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("错误：{error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn Error + Send + Sync>> {
    let config = Config::load(Path::new("config.toml"), Path::new(".env"), |name| {
        env::var(name)
    })?;

    tracing_subscriber::fmt()
        .with_env_filter(config.log_filter)
        .try_init()
        .map_err(|_| {
            "初始化日志失败：无法安装 tracing 日志订阅器，\
             请检查是否已设置全局订阅器。"
        })?;

    debug!(
        log_source = config.log_source,
        request_timeout_seconds = config.request_timeout.as_secs(),
        "示例配置加载完成，优先级为进程环境变量、.env、TOML、默认值"
    );

    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| format!("创建示例的 Tokio 运行时失败：{error}"))?;

    runtime.block_on(async move {
        let mut bot_config = BotConfig::new(config.token).request_timeout(config.request_timeout);

        if let Some(proxy) = config.proxy_url {
            bot_config = match config.no_proxy {
                Some(bypass) => bot_config.proxy_url_with_bypass(proxy, bypass),
                None => bot_config.proxy_url(proxy),
            };
        }

        let bot = Bot::new(bot_config)?;

        let me = bot.request(GetMe::new()).await?;

        println!("机器人：{}，ID：{}", me.first_name, me.id);

        if let Some(username) = me.username {
            println!("用户名：@{username}");
        }

        Ok(())
    })
}

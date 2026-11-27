use std::{
    collections::BTreeMap,
    env::VarError,
    fs,
    io::{self, ErrorKind},
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use serde::Deserialize;
use thiserror::Error;
use tracing_subscriber::{EnvFilter, filter::LevelFilter};

/// 示例解析后的配置；不实现 Debug，以免无意输出 Token。
pub(crate) struct Config {
    /// 从进程环境或 .env 取得的 Token。
    pub(crate) token: String,

    /// 完成校验的 tracing 日志过滤器。
    pub(crate) log_filter: EnvFilter,

    /// 当前生效日志配置的来源，不包含原始配置值。
    pub(crate) log_source: &'static str,

    /// 完整 API 请求的超时时间。
    pub(crate) request_timeout: Duration,

    /// 经过校验的 HTTP 代理地址，不打印认证信息。
    pub(crate) proxy_url: Option<String>,

    /// 标准 NO_PROXY 绕过列表。
    pub(crate) no_proxy: Option<String>,
}

impl Config {
    /// 读取可选配置文件，并按进程环境、.env、TOML、默认值的顺序覆盖。
    ///
    /// 同一来源中 RUST_LOG 优先于 LOG_LEVEL。文件无法读取、格式无效、
    /// 配置值不合法或缺少 Token 时，返回包含处理建议的错误，不输出原文。
    pub(crate) fn load(
        config_path: &Path,
        dotenv_path: &Path,
        environment: impl Fn(&str) -> Result<String, VarError>,
    ) -> Result<Self, ConfigError> {
        let file = read_config(config_path)?;
        let dotenv = read_dotenv(dotenv_path)?;

        let token = resolve_token(&environment, &dotenv)?;
        let (log_filter, log_source) = resolve_logging(&environment, &dotenv, &file.logging)?;
        let request_timeout = resolve_timeout(&environment, &dotenv, &file.telegram)?;
        let proxy_url = resolve_proxy(&environment, &dotenv, &file.telegram)?;
        let no_proxy = resolve_names(&environment, &dotenv, &["NO_PROXY", "no_proxy"])?
            .or(file.telegram.no_proxy);

        Ok(Self {
            token,
            log_filter,
            log_source,
            request_timeout,
            proxy_url,
            no_proxy,
        })
    }
}

/// 示例启动配置错误，诊断信息不包含配置原文或 Token。
#[derive(Debug, Error)]
pub(crate) enum ConfigError {
    #[error("读取配置文件 {path} 失败：{source}。请检查文件路径、读取权限和 UTF-8 编码。")]
    ReadFile { path: PathBuf, source: io::Error },

    #[error(
        "解析配置文件 {path} 失败（第 {line} 行）。请检查 TOML 格式及字段类型；logging 支持 level，telegram 支持 request_timeout_seconds、proxy_url 和 no_proxy，Token 请放在环境变量或 .env 中。"
    )]
    InvalidToml { path: PathBuf, line: usize },

    #[error("解析 {path} 失败。请检查 KEY=VALUE 格式和 UTF-8 编码；为保护凭据，不输出原始配置行。")]
    InvalidDotenv { path: PathBuf },

    #[error(
        "缺少 TELEGRAM_BOT_TOKEN。请在 .env 文件中填写从 @BotFather 获取的 Bot Token，或设置同名环境变量。可先执行 cp .env.example .env。"
    )]
    MissingToken,

    #[error(
        "TELEGRAM_BOT_TOKEN 为空。请在 .env 文件或同名环境变量中填写从 @BotFather 获取的 Bot Token；进程中已有的空环境变量也会覆盖 .env。"
    )]
    EmptyToken,

    #[error("读取环境变量 {variable} 失败：内容不是有效的 Unicode 文本，请重新设置该变量。")]
    InvalidEnvironment { variable: &'static str },

    #[error("日志等级 {setting} 无效。请使用 TRACE、DEBUG、INFO、WARN、ERROR 或 OFF，大小写均可。")]
    InvalidLogLevel { setting: &'static str },

    #[error(
        "日志过滤配置 RUST_LOG 无效。请使用 info 或 warn,jingzhe=trace 等过滤表达式；留空时请删除该配置，改用 LOG_LEVEL 或 TOML。"
    )]
    InvalidLogFilter,

    #[error("请求超时配置 {setting} 无效。请填写大于零且系统能够表示的整数秒数，例如 30。")]
    InvalidTimeout { setting: &'static str },

    #[error(
        "HTTP 代理配置无效。请使用 http://主机:端口 或 https://主机:端口；访问 Telegram HTTPS 服务时可设置 HTTPS_PROXY=http://127.0.0.1:7890。为保护认证信息，不输出代理地址原文。"
    )]
    InvalidProxy,
}

#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct FileConfig {
    logging: LoggingConfig,
    telegram: TelegramConfig,
}

#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct LoggingConfig {
    level: String,
}

impl Default for LoggingConfig {
    fn default() -> Self {
        Self {
            level: "info".into(),
        }
    }
}

#[derive(Deserialize)]
#[serde(default, deny_unknown_fields)]
struct TelegramConfig {
    request_timeout_seconds: u64,
    proxy_url: Option<String>,
    no_proxy: Option<String>,
}

impl Default for TelegramConfig {
    fn default() -> Self {
        Self {
            request_timeout_seconds: 30,
            proxy_url: None,
            no_proxy: None,
        }
    }
}

fn read_config(path: &Path) -> Result<FileConfig, ConfigError> {
    let content = match fs::read_to_string(path) {
        Ok(content) => content,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(FileConfig::default()),
        Err(source) => {
            return Err(ConfigError::ReadFile {
                path: path.into(),
                source,
            });
        }
    };

    toml::from_str(&content).map_err(|error: toml::de::Error| {
        // TOML 错误的 Display 包含原始内容，只保留位置，避免泄露误填的凭据。
        let line = error
            .span()
            .and_then(|span| content.get(..span.start))
            .map_or(1, |prefix| {
                prefix.bytes().filter(|byte| *byte == b'\n').count() + 1
            });

        ConfigError::InvalidToml {
            path: path.into(),
            line,
        }
    })
}

fn read_dotenv(path: &Path) -> Result<BTreeMap<String, String>, ConfigError> {
    let entries = match dotenvy::from_path_iter(path) {
        Ok(entries) => entries,
        Err(error) if error.not_found() => return Ok(BTreeMap::new()),
        Err(dotenvy::Error::Io(source)) => {
            return Err(ConfigError::ReadFile {
                path: path.into(),
                source,
            });
        }
        Err(_) => return Err(ConfigError::InvalidDotenv { path: path.into() }),
    };

    let mut variables = BTreeMap::new();

    for entry in entries {
        let (name, value) = entry.map_err(|_| ConfigError::InvalidDotenv { path: path.into() })?;
        // 保持原 dotenv 加载方式“先出现的值优先”的规则，但不修改进程环境。
        variables.entry(name).or_insert(value);
    }

    Ok(variables)
}

fn read_environment(
    environment: &impl Fn(&str) -> Result<String, VarError>,
    variable: &'static str,
) -> Result<Option<String>, ConfigError> {
    match environment(variable) {
        Ok(value) => Ok(Some(value)),
        Err(VarError::NotPresent) => Ok(None),
        Err(VarError::NotUnicode(_)) => Err(ConfigError::InvalidEnvironment { variable }),
    }
}

fn resolve_token(
    environment: &impl Fn(&str) -> Result<String, VarError>,
    dotenv: &BTreeMap<String, String>,
) -> Result<String, ConfigError> {
    let token = read_environment(environment, "TELEGRAM_BOT_TOKEN")?
        .or_else(|| dotenv.get("TELEGRAM_BOT_TOKEN").cloned())
        .ok_or(ConfigError::MissingToken)?;

    if token.trim().is_empty() {
        return Err(ConfigError::EmptyToken);
    }

    Ok(token)
}

fn resolve_timeout(
    environment: &impl Fn(&str) -> Result<String, VarError>,
    dotenv: &BTreeMap<String, String>,
    file: &TelegramConfig,
) -> Result<Duration, ConfigError> {
    let timeout = read_environment(environment, "TELEGRAM_REQUEST_TIMEOUT_SECONDS")?
        .or_else(|| dotenv.get("TELEGRAM_REQUEST_TIMEOUT_SECONDS").cloned());
    let setting = if timeout.is_some() {
        "TELEGRAM_REQUEST_TIMEOUT_SECONDS"
    } else {
        "telegram.request_timeout_seconds"
    };

    let timeout_seconds = match timeout.as_deref() {
        Some(value) => value
            .parse::<u64>()
            .map_err(|_| ConfigError::InvalidTimeout { setting })?,
        None => file.request_timeout_seconds,
    };
    let duration = Duration::from_secs(timeout_seconds);

    if timeout_seconds == 0 || Instant::now().checked_add(duration).is_none() {
        return Err(ConfigError::InvalidTimeout { setting });
    }

    Ok(duration)
}

fn resolve_logging(
    environment: &impl Fn(&str) -> Result<String, VarError>,
    dotenv: &BTreeMap<String, String>,
    file: &LoggingConfig,
) -> Result<(EnvFilter, &'static str), ConfigError> {
    for (name, source) in [
        ("RUST_LOG", "进程环境变量 RUST_LOG"),
        ("LOG_LEVEL", "进程环境变量 LOG_LEVEL"),
    ] {
        if let Some(value) = read_environment(environment, name)? {
            return Ok((parse_logging(name, &value)?, source));
        }
    }

    for (name, source) in [
        ("RUST_LOG", ".env RUST_LOG"),
        ("LOG_LEVEL", ".env LOG_LEVEL"),
    ] {
        if let Some(value) = dotenv.get(name) {
            return Ok((parse_logging(name, value)?, source));
        }
    }

    Ok((
        parse_logging("logging.level", &file.level)?,
        "TOML 或默认日志等级",
    ))
}

fn parse_logging(setting: &'static str, value: &str) -> Result<EnvFilter, ConfigError> {
    if setting == "RUST_LOG" {
        if value.trim().is_empty() {
            return Err(ConfigError::InvalidLogFilter);
        }

        EnvFilter::try_new(value).map_err(|_| ConfigError::InvalidLogFilter)
    } else {
        let value = value.trim();

        // 底层解析器也接受空串和数字；配置接口只允许文档列出的等级名称。
        if value.is_empty() || !value.bytes().all(|byte| byte.is_ascii_alphabetic()) {
            return Err(ConfigError::InvalidLogLevel { setting });
        }

        let level = value
            .parse::<LevelFilter>()
            .map_err(|_| ConfigError::InvalidLogLevel { setting })?;

        Ok(EnvFilter::default().add_directive(level.into()))
    }
}

fn resolve_names(
    environment: &impl Fn(&str) -> Result<String, VarError>,
    dotenv: &BTreeMap<String, String>,
    names: &[&'static str],
) -> Result<Option<String>, ConfigError> {
    for name in names {
        if let Some(value) = read_environment(environment, name)? {
            return Ok(Some(value));
        }
    }

    Ok(names.iter().find_map(|name| dotenv.get(*name).cloned()))
}

fn resolve_proxy(
    environment: &impl Fn(&str) -> Result<String, VarError>,
    dotenv: &BTreeMap<String, String>,
    file: &TelegramConfig,
) -> Result<Option<String>, ConfigError> {
    let value = resolve_names(
        environment,
        dotenv,
        &[
            "HTTPS_PROXY",
            "https_proxy",
            "ALL_PROXY",
            "all_proxy",
            "HTTP_PROXY",
            "http_proxy",
        ],
    )?
    .or_else(|| file.proxy_url.clone());

    if let Some(value) = &value {
        let url = reqwest::Url::parse(value).map_err(|_| ConfigError::InvalidProxy)?;
        if !matches!(url.scheme(), "http" | "https")
            || url.host_str().is_none()
            || url.query().is_some()
            || url.fragment().is_some()
        {
            return Err(ConfigError::InvalidProxy);
        }
    }

    Ok(value)
}

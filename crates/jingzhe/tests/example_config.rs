//! 验证示例的配置覆盖顺序、错误说明及凭据保护。

use std::{
    env::{self, VarError},
    error::Error,
    ffi::OsString,
    fs,
    time::Duration,
};

use tempfile::tempdir;

#[path = "../../../examples/get_me/config.rs"]
mod config;

use config::{Config, ConfigError};

type TestResult = Result<(), Box<dyn Error + Send + Sync>>;

const TOKEN: &str = "123456:TEST_TOKEN";
const TOKEN_ENVIRONMENT: [(&str, &str); 1] = [("TELEGRAM_BOT_TOKEN", TOKEN)];

fn load(
    toml: Option<&str>,
    dotenv: Option<&str>,
    environment: &[(&str, &str)],
) -> Result<Config, Box<dyn Error + Send + Sync>> {
    let directory = tempdir()?;
    let config_path = directory.path().join("config.toml");
    let dotenv_path = directory.path().join(".env");

    if let Some(content) = toml {
        fs::write(&config_path, content)?;
    }

    if let Some(content) = dotenv {
        fs::write(&dotenv_path, content)?;
    }

    Ok(Config::load(&config_path, &dotenv_path, |name| {
        environment
            .iter()
            .find(|(key, _)| *key == name)
            .map(|(_, value)| (*value).to_owned())
            .ok_or(VarError::NotPresent)
    })?)
}

#[test]
fn missing_optional_files_use_defaults() -> TestResult {
    let config = load(None, None, &TOKEN_ENVIRONMENT)?;

    assert_eq!(config.token, TOKEN);
    assert_eq!(config.log_filter.to_string(), "info");
    assert_eq!(config.request_timeout, Duration::from_secs(30));
    assert_eq!(config.log_source, "TOML 或默认日志等级");

    Ok(())
}

#[test]
fn toml_values_and_partial_sections_are_supported() -> TestResult {
    let config = load(
        Some("[logging]\nlevel = 'DEBUG'\n[telegram]\nrequest_timeout_seconds = 12\n"),
        None,
        &TOKEN_ENVIRONMENT,
    )?;

    assert_eq!(config.log_filter.to_string(), "debug");
    assert_eq!(config.request_timeout, Duration::from_secs(12));

    let config = load(Some("[logging]\nlevel = 'warn'"), None, &TOKEN_ENVIRONMENT)?;

    assert_eq!(config.request_timeout, Duration::from_secs(30));

    Ok(())
}

#[test]
fn dotenv_overrides_toml() -> TestResult {
    let config = load(
        Some("[logging]\nlevel = 'warn'\n[telegram]\nrequest_timeout_seconds = 12"),
        Some(
            "TELEGRAM_BOT_TOKEN=123456:FILE_TOKEN\nLOG_LEVEL=TRACE\nTELEGRAM_REQUEST_TIMEOUT_SECONDS=7",
        ),
        &[],
    )?;

    assert_eq!(config.token, "123456:FILE_TOKEN");
    assert_eq!(config.log_filter.to_string(), "trace");
    assert_eq!(config.log_source, ".env LOG_LEVEL");
    assert_eq!(config.request_timeout, Duration::from_secs(7));

    Ok(())
}

#[test]
fn process_environment_overrides_dotenv_including_its_advanced_filter() -> TestResult {
    let config = load(
        Some("[logging]\nlevel = 'info'\n[telegram]\nrequest_timeout_seconds = 30"),
        Some(
            "TELEGRAM_BOT_TOKEN=123456:FILE_TOKEN\nRUST_LOG=jingzhe=trace\nTELEGRAM_REQUEST_TIMEOUT_SECONDS=12",
        ),
        &[
            ("TELEGRAM_BOT_TOKEN", TOKEN),
            ("LOG_LEVEL", "WARN"),
            ("TELEGRAM_REQUEST_TIMEOUT_SECONDS", "3"),
        ],
    )?;

    assert_eq!(config.token, TOKEN);
    assert_eq!(config.log_filter.to_string(), "warn");
    assert_eq!(config.log_source, "进程环境变量 LOG_LEVEL");
    assert_eq!(config.request_timeout, Duration::from_secs(3));

    Ok(())
}

#[test]
fn advanced_filter_overrides_level_within_the_same_source() -> TestResult {
    let config = load(
        None,
        None,
        &[
            ("TELEGRAM_BOT_TOKEN", TOKEN),
            ("LOG_LEVEL", "ERROR"),
            ("RUST_LOG", "warn,jingzhe=trace"),
        ],
    )?;

    assert!(config.log_filter.to_string().contains("jingzhe=trace"));
    assert_eq!(config.log_source, "进程环境变量 RUST_LOG");

    let config = load(
        None,
        Some("LOG_LEVEL=ERROR\nRUST_LOG=jingzhe=debug"),
        &TOKEN_ENVIRONMENT,
    )?;

    assert_eq!(config.log_filter.to_string(), "jingzhe=debug");
    assert_eq!(config.log_source, ".env RUST_LOG");

    Ok(())
}

#[test]
fn missing_or_empty_tokens_have_actionable_messages() -> TestResult {
    let error = load(None, None, &[]).err().ok_or("缺少 Token 却加载成功")?;
    let message = error.to_string();

    assert!(message.contains("缺少 TELEGRAM_BOT_TOKEN"));
    assert!(message.contains("@BotFather"));
    assert!(message.contains(".env"));
    assert!(!message.contains("NotPresent"));

    let error = load(
        None,
        Some("TELEGRAM_BOT_TOKEN=123456:FILE_TOKEN"),
        &[("TELEGRAM_BOT_TOKEN", "")],
    )
    .err()
    .ok_or("空环境变量错误地回退到了 .env")?;

    assert!(error.to_string().contains("TELEGRAM_BOT_TOKEN 为空"));

    Ok(())
}

#[test]
fn invalid_levels_and_filters_do_not_silently_fall_back() -> TestResult {
    for (variable, value, expected) in [
        ("LOG_LEVEL", "not-a-level", "日志等级 LOG_LEVEL 无效"),
        ("LOG_LEVEL", "", "日志等级 LOG_LEVEL 无效"),
        ("LOG_LEVEL", "3", "日志等级 LOG_LEVEL 无效"),
        ("RUST_LOG", "[", "日志过滤配置 RUST_LOG 无效"),
        ("RUST_LOG", "", "日志过滤配置 RUST_LOG 无效"),
    ] {
        let error = load(
            None,
            None,
            &[("TELEGRAM_BOT_TOKEN", TOKEN), (variable, value)],
        )
        .err()
        .ok_or("非法日志配置被忽略")?;

        assert!(error.to_string().contains(expected), "{error}");
    }

    let error = load(
        Some("[logging]\nlevel = 'DO_NOT_PRINT_THIS_SECRET'"),
        None,
        &TOKEN_ENVIRONMENT,
    )
    .err()
    .ok_or("非法 TOML 日志等级被忽略")?;

    assert!(error.to_string().contains("logging.level"));
    assert!(!format!("{error:?} {error}").contains("DO_NOT_PRINT_THIS_SECRET"));

    Ok(())
}

#[test]
fn invalid_timeouts_are_rejected_with_the_setting_name() -> TestResult {
    for value in ["0", "-1", "1.5", "invalid", "18446744073709551615"] {
        let error = load(
            None,
            None,
            &[
                ("TELEGRAM_BOT_TOKEN", TOKEN),
                ("TELEGRAM_REQUEST_TIMEOUT_SECONDS", value),
            ],
        )
        .err()
        .ok_or("非法超时时间被接受")?;

        assert!(
            error
                .to_string()
                .contains("TELEGRAM_REQUEST_TIMEOUT_SECONDS")
        );
    }

    let error = load(
        Some("[telegram]\nrequest_timeout_seconds = 0"),
        None,
        &TOKEN_ENVIRONMENT,
    )
    .err()
    .ok_or("零秒超时被接受")?;

    assert!(
        error
            .to_string()
            .contains("telegram.request_timeout_seconds")
    );

    Ok(())
}

#[test]
fn invalid_files_do_not_expose_raw_contents() -> TestResult {
    for (toml, dotenv, expected) in [
        (
            Some("[logging]\nlevel = \"DO_NOT_PRINT_THIS_SECRET"),
            None,
            "第 2 行",
        ),
        (
            None,
            Some("TELEGRAM_BOT_TOKEN=\"DO_NOT_PRINT_THIS_SECRET"),
            "KEY=VALUE",
        ),
    ] {
        let error = load(toml, dotenv, &TOKEN_ENVIRONMENT)
            .err()
            .ok_or("配置解析错误被忽略")?;
        let message = format!("{error:?} {error}");

        assert!(message.contains(expected), "{message}");
        assert!(!message.contains("DO_NOT_PRINT_THIS_SECRET"));
    }

    Ok(())
}

#[test]
fn unknown_toml_fields_are_reported_instead_of_ignored() -> TestResult {
    for content in [
        "[logging]\nlevle = 'debug'",
        "[telegram]\ntoken = 'DO_NOT_PRINT_THIS_SECRET'",
    ] {
        let error = load(Some(content), None, &TOKEN_ENVIRONMENT)
            .err()
            .ok_or("未知字段被忽略")?;
        let message = format!("{error:?} {error}");

        assert!(message.contains("字段类型"));
        assert!(!message.contains("DO_NOT_PRINT_THIS_SECRET"));
    }

    Ok(())
}

#[test]
fn non_unicode_environment_errors_do_not_expose_the_value() -> TestResult {
    let directory = tempdir()?;
    let result = Config::load(
        &directory.path().join("config.toml"),
        &directory.path().join(".env"),
        |name| {
            if name == "TELEGRAM_BOT_TOKEN" {
                Err(VarError::NotUnicode(OsString::from(
                    "DO_NOT_PRINT_THIS_SECRET",
                )))
            } else {
                Err(VarError::NotPresent)
            }
        },
    );
    let error = result.err().ok_or("环境变量读取错误被忽略")?;

    assert!(matches!(
        error,
        ConfigError::InvalidEnvironment {
            variable: "TELEGRAM_BOT_TOKEN"
        }
    ));
    assert!(!format!("{error:?} {error}").contains("DO_NOT_PRINT_THIS_SECRET"));

    Ok(())
}

#[test]
fn dotenv_preserves_first_values_without_mutating_process_environment() -> TestResult {
    let before = env::var_os("JINGZHE_TEST_CONFIG_NO_MUTATION");
    let config = load(
        None,
        Some("JINGZHE_TEST_CONFIG_NO_MUTATION=test\nLOG_LEVEL=DEBUG\nLOG_LEVEL=ERROR"),
        &TOKEN_ENVIRONMENT,
    )?;

    assert_eq!(config.log_filter.to_string(), "debug");
    assert_eq!(env::var_os("JINGZHE_TEST_CONFIG_NO_MUTATION"), before);

    Ok(())
}

#[test]
fn proxy_settings_respect_source_priority_and_no_proxy() -> TestResult {
    let config = load(
        Some("[telegram]\nproxy_url='http://127.0.0.1:1000'\nno_proxy='localhost'"),
        Some("HTTPS_PROXY=http://127.0.0.1:2000\nNO_PROXY=example.com"),
        &[
            ("TELEGRAM_BOT_TOKEN", TOKEN),
            ("HTTP_PROXY", "http://127.0.0.1:3000"),
        ],
    )?;

    assert_eq!(config.proxy_url.as_deref(), Some("http://127.0.0.1:3000"));
    assert_eq!(config.no_proxy.as_deref(), Some("example.com"));

    let config = load(
        Some("[telegram]\nproxy_url='http://127.0.0.1:1000'"),
        None,
        &TOKEN_ENVIRONMENT,
    )?;
    assert_eq!(config.proxy_url.as_deref(), Some("http://127.0.0.1:1000"));
    Ok(())
}

#[test]
fn invalid_proxy_diagnostics_do_not_echo_authentication() -> TestResult {
    let error = load(
        None,
        None,
        &[
            ("TELEGRAM_BOT_TOKEN", TOKEN),
            (
                "HTTPS_PROXY",
                "socks5://user:DO_NOT_PRINT_THIS_SECRET@localhost:1080",
            ),
        ],
    )
    .err()
    .ok_or("错误代理未被拒绝")?;

    assert!(error.to_string().contains("HTTP 代理"));
    assert!(!format!("{error:?} {error}").contains("DO_NOT_PRINT_THIS_SECRET"));
    Ok(())
}

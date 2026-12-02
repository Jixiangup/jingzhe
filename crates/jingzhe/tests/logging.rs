//! 独立测试进程中的 tracing 日志与凭据脱敏验证。

#![cfg(any(feature = "reqwest", feature = "ureq"))]

#[path = "support/backend.rs"]
mod support;

#[path = "support/proxy.rs"]
mod proxy_support;

use std::{
    error::Error as StandardError,
    io::{self, Write},
    sync::{Arc, Mutex},
};

use jingzhe::{Bot, BotConfig, GetMe};
use serde_json::json;
use wiremock::{Mock, MockServer, ResponseTemplate, matchers::path};

type TestResult = Result<(), Box<dyn StandardError + Send + Sync>>;

const TOKEN: &str = "123456:TEST_TOKEN";

#[derive(Clone, Default)]
struct LogBuffer(Arc<Mutex<Vec<u8>>>);

impl Write for LogBuffer {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0
            .lock()
            .map_err(|_| io::Error::other("日志缓冲区锁已中毒"))?
            .extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

#[tokio::test]
async fn logs_include_request_context_and_redact_secrets() -> TestResult {
    let buffer = LogBuffer::default();
    let subscriber = tracing_subscriber::fmt()
        .with_env_filter(
            "jingzhe=trace,reqwest=trace,hyper=trace,hyper_util=trace,rustls=trace,h2=trace",
        )
        .with_ansi(false)
        .without_time()
        .with_writer({
            let buffer = buffer.clone();
            move || buffer.clone()
        })
        .finish();

    tracing::subscriber::set_global_default(subscriber)?;

    let server = MockServer::start().await;
    Mock::given(path("/bot123456:TEST_TOKEN/getMe"))
        .respond_with(ResponseTemplate::new(401).set_body_json(json!({
            "ok": false, "error_code": 401, "description": format!("Unauthorized: {TOKEN}")
        })))
        .expect(1)
        .mount(&server)
        .await;

    let bot = Bot::new(
        BotConfig::new(TOKEN)
            .api_url(server.uri())
            .backend(support::backend()),
    )?;
    let error = bot.request(GetMe::new()).await.err().ok_or("错误被忽略")?;

    assert!(!format!("{error:?} {error}").contains(TOKEN));

    let proxy = MockServer::start().await;
    let proxy_connection = proxy_support::ProxyAdapter::start(&proxy).await?;
    Mock::given(path("/bot123456:TEST_TOKEN/getMe"))
        .respond_with(
            ResponseTemplate::new(401).set_body_json(
                json!({"ok": false, "error_code": 401, "description": "Unauthorized"}),
            ),
        )
        .expect(1)
        .mount(&proxy)
        .await;
    let proxy_url = proxy_connection
        .uri()
        .replacen("http://", "http://user:proxy-secret@", 1);
    let proxied = Bot::new(
        BotConfig::new(TOKEN)
            .api_url("http://telegram.invalid")
            .backend(support::backend()),
    )?
    .proxy_url_with_bypass(proxy_url, "")?;
    assert!(proxied.request(GetMe::new()).await.is_err());

    let bytes = buffer
        .0
        .lock()
        .map_err(|_| io::Error::other("日志缓冲区锁已中毒"))?
        .clone();
    let logs = String::from_utf8(bytes)?;

    assert!(logs.contains("getMe"), "{logs}");
    assert!(logs.contains("http_status=401"), "{logs}");
    assert!(logs.contains("elapsed_ms"));
    assert!(logs.contains("response_bytes"));
    assert!(logs.contains("[REDACTED]"));
    assert!(!logs.contains(TOKEN));
    assert!(!logs.contains("proxy-secret"));
    assert!(!logs.contains("dXNlcjpwcm94eS1zZWNyZXQ="));
    assert!(logs.contains("proxy_mode=\"explicit\""));

    server.verify().await;
    proxy.verify().await;

    Ok(())
}

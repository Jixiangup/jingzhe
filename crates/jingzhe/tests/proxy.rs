//! 使用本地代理及隔离子进程验证默认代理、显式代理和禁用行为。

#![cfg(any(feature = "reqwest", feature = "ureq"))]

#[path = "support/backend.rs"]
mod support;

#[path = "support/proxy.rs"]
mod proxy_support;

use std::{env, process::Command, time::Duration};

use jingzhe::{Bot, BotConfig, Error, GetMe};
use serde_json::{Value, json};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{header, method, path},
};

const TOKEN: &str = "123456:PROXY_TEST_TOKEN";

async fn proxy_response(server: &MockServer) -> anyhow::Result<()> {
    let me: Value = serde_json::from_str(include_str!("fixtures/bot.json"))?;
    Mock::given(method("POST"))
        .and(path(format!("/bot{TOKEN}/getMe")))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok": true, "result": me})))
        .expect(1)
        .mount(server)
        .await;
    Ok(())
}

#[tokio::test]
async fn explicit_http_proxy_transports_the_request() -> anyhow::Result<()> {
    let proxy = MockServer::start().await;
    let proxy_connection = proxy_support::ProxyAdapter::start(&proxy).await?;
    proxy_response(&proxy).await?;

    let bot = Bot::new(
        BotConfig::new(TOKEN)
            .api_url("http://telegram.invalid")
            .backend(support::backend()),
    )?
    .proxy_url_with_bypass(proxy_connection.uri(), "")?;
    assert_eq!(bot.request(GetMe::new()).await?.id, 123456);

    let requests = proxy
        .received_requests()
        .await
        .ok_or_else(|| anyhow::anyhow!("代理请求记录缺失"))?;
    assert_eq!(
        requests
            .first()
            .and_then(|request| request.headers.get("host"))
            .and_then(|value| value.to_str().ok()),
        Some("telegram.invalid")
    );
    proxy.verify().await;
    Ok(())
}

#[tokio::test]
async fn proxy_authentication_and_debug_output_do_not_expose_credentials() -> anyhow::Result<()> {
    let proxy = MockServer::start().await;
    let proxy_connection = proxy_support::ProxyAdapter::start(&proxy).await?;
    let me: Value = serde_json::from_str(include_str!("fixtures/bot.json"))?;
    Mock::given(path(format!("/bot{TOKEN}/getMe")))
        .and(header(
            "proxy-authorization",
            "Basic dXNlcjpwcm94eS1zZWNyZXQ=",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok": true, "result": me})))
        .expect(1)
        .mount(&proxy)
        .await;
    let url = proxy_connection
        .uri()
        .replacen("http://", "http://user:proxy-secret@", 1);
    let bot = Bot::new(
        BotConfig::new(TOKEN)
            .api_url("http://telegram.invalid")
            .backend(support::backend()),
    )?
    .proxy_url_with_bypass(url, "")?;

    assert!(!format!("{bot:?}").contains("proxy-secret"));
    bot.request(GetMe::new()).await?;

    proxy.verify().await;
    Ok(())
}

#[tokio::test]
async fn no_proxy_disables_an_explicit_proxy() -> anyhow::Result<()> {
    let origin = MockServer::start().await;
    let proxy = MockServer::start().await;
    let proxy_connection = proxy_support::ProxyAdapter::start(&proxy).await?;
    proxy_response(&origin).await?;

    let bot = Bot::new(
        BotConfig::new(TOKEN)
            .api_url(origin.uri())
            .backend(support::backend()),
    )?
    .proxy_url_with_bypass(proxy_connection.uri(), "")?
    .no_proxy()?;
    bot.request(GetMe::new()).await?;

    assert!(
        proxy
            .received_requests()
            .await
            .ok_or_else(|| anyhow::anyhow!("代理请求记录缺失"))?
            .is_empty()
    );
    origin.verify().await;
    Ok(())
}

#[tokio::test]
async fn bypass_list_can_keep_local_targets_direct() -> anyhow::Result<()> {
    let origin = MockServer::start().await;
    let proxy = MockServer::start().await;
    let proxy_connection = proxy_support::ProxyAdapter::start(&proxy).await?;
    proxy_response(&origin).await?;

    let bot = Bot::new(
        BotConfig::new(TOKEN)
            .api_url(origin.uri())
            .backend(support::backend()),
    )?
    .proxy_url_with_bypass(proxy_connection.uri(), "127.0.0.1")?;
    bot.request(GetMe::new()).await?;

    assert!(
        proxy
            .received_requests()
            .await
            .ok_or_else(|| anyhow::anyhow!("代理请求记录缺失"))?
            .is_empty()
    );
    origin.verify().await;
    Ok(())
}

#[tokio::test]
async fn invalid_and_failing_proxy_errors_do_not_echo_the_token_or_password() -> anyhow::Result<()>
{
    for url in [
        "socks5://user:proxy-secret@127.0.0.1:1080",
        "http://user:proxy-secret@",
        "invalid proxy-secret",
    ] {
        let error = Bot::new(BotConfig::new(TOKEN).backend(support::backend()))?
            .proxy_url(url)
            .err()
            .ok_or_else(|| anyhow::anyhow!("无效代理地址未被拒绝"))?;
        assert!(!format!("{error:?} {error}").contains("proxy-secret"));
    }

    let reservation = std::net::TcpListener::bind("127.0.0.1:0")?;
    let address = reservation.local_addr()?;
    drop(reservation);
    let bot = Bot::new(
        BotConfig::new(TOKEN)
            .api_url("http://telegram.invalid")
            .backend(support::backend()),
    )?
    .proxy_url_with_bypass(format!("http://user:proxy-secret@{address}"), "")?;
    let error = bot
        .request(GetMe::new())
        .await
        .err()
        .ok_or_else(|| anyhow::anyhow!("连接失败未传播"))?;

    assert!(matches!(error, Error::Network { .. }));
    assert!(!format!("{error:?} {error}").contains("proxy-secret"));
    assert!(!format!("{error:?} {error}").contains(TOKEN));
    Ok(())
}

#[tokio::test]
async fn automatic_environment_proxy_child() -> anyhow::Result<()> {
    if env::var("JINGZHE_PROXY_TEST_CHILD").ok().as_deref() != Some("1") {
        return Ok(());
    }

    let bot = Bot::new(
        BotConfig::new(TOKEN)
            .api_url("http://telegram.invalid")
            .backend(support::backend()),
    )?
    .request_timeout(Duration::from_secs(2))?;
    assert_eq!(bot.request(GetMe::new()).await?.id, 123456);
    Ok(())
}

#[tokio::test]
async fn standard_proxy_environment_is_detected_without_mutating_this_process() -> anyhow::Result<()>
{
    let proxy = MockServer::start().await;
    let proxy_connection = proxy_support::ProxyAdapter::start(&proxy).await?;
    proxy_response(&proxy).await?;

    let mut command = Command::new(env::current_exe()?);
    command.args([
        "--exact",
        "automatic_environment_proxy_child",
        "--nocapture",
    ]);
    for name in [
        "HTTP_PROXY",
        "http_proxy",
        "HTTPS_PROXY",
        "https_proxy",
        "ALL_PROXY",
        "all_proxy",
        "NO_PROXY",
        "no_proxy",
    ] {
        command.env_remove(name);
    }
    command
        .env("JINGZHE_PROXY_TEST_CHILD", "1")
        .env("HTTP_PROXY", proxy_connection.uri())
        .env("NO_PROXY", "");
    let output = tokio::task::spawn_blocking(move || command.output()).await??;

    assert!(
        output.status.success(),
        "代理子进程失败：{}",
        String::from_utf8_lossy(&output.stderr)
    );
    proxy.verify().await;
    Ok(())
}

#[tokio::test]
async fn https_requests_use_an_http_connect_tunnel() -> anyhow::Result<()> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
    let address = listener.local_addr()?;
    let proxy = tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await?;
        let mut bytes = Vec::new();

        while !bytes.ends_with(b"\r\n\r\n") {
            if bytes.len() > 8192 {
                return Err(std::io::Error::other("代理请求头过大"));
            }
            let byte = socket.read_u8().await?;
            bytes.push(byte);
        }

        socket
            .write_all(b"HTTP/1.1 502 Bad Gateway\r\nContent-Length: 0\r\n\r\n")
            .await?;
        Ok::<_, std::io::Error>(String::from_utf8_lossy(&bytes).into_owned())
    });
    let bot = Bot::new(
        BotConfig::new(TOKEN)
            .api_url("https://telegram.invalid")
            .backend(support::backend()),
    )?
    .proxy_url_with_bypass(format!("http://{address}"), "")?
    .request_timeout(Duration::from_secs(2))?;

    let result = bot.request(GetMe::new()).await;
    assert!(matches!(result, Err(Error::Network { .. })));
    let header = tokio::time::timeout(Duration::from_secs(2), proxy).await???;
    assert!(header.starts_with("CONNECT telegram.invalid:443 HTTP/1.1\r\n"));
    assert!(!header.contains(TOKEN));
    Ok(())
}

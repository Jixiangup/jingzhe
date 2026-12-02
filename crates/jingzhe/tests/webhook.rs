//! 验证 Webhook 认证、响应时机、请求体上限、并发和退出。
#![cfg(any(feature = "reqwest", feature = "ureq"))]
#![cfg(feature = "webhook")]

#[path = "support/backend.rs"]
mod support;

use std::{
    future::pending,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

use axum::{
    body::Body,
    http::{Request, StatusCode},
};
use jingzhe::{Bot, BotConfig, Context, RunError, WebhookConfig};
use serde_json::{Value, json};
use tokio::sync::Notify;
use tower::ServiceExt;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_json, path},
};

const SECRET: &str = "test_webhook_secret";

fn config() -> WebhookConfig {
    WebhookConfig::new("https://example.com/telegram").secret_token(SECRET)
}

fn request(secret: Option<&str>, body: String) -> anyhow::Result<Request<Body>> {
    let mut builder = Request::builder()
        .method("POST")
        .uri("/telegram")
        .header("content-type", "application/json");
    if let Some(secret) = secret {
        builder = builder.header("x-telegram-bot-api-secret-token", secret);
    }
    Ok(builder.body(Body::from(body))?)
}

#[tokio::test]
async fn secret_is_required_and_duplicate_events_are_not_claimed_exactly_once() -> anyhow::Result<()>
{
    let count = Arc::new(AtomicUsize::new(0));
    let bot = Bot::new(BotConfig::new("123456:WEBHOOK_AUTH").backend(support::backend()))?
        .state(count.clone())
        .on_message(|context: Context<Arc<AtomicUsize>>| async move {
            context.state().fetch_add(1, Ordering::SeqCst);
            Ok::<_, anyhow::Error>(())
        });
    let router = bot.webhook_router(&config())?;
    let body = include_str!("fixtures/update.json");

    for secret in [None, Some("wrong-secret")] {
        let response = router
            .clone()
            .oneshot(request(secret, body.into())?)
            .await?;
        assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
    }
    assert_eq!(count.load(Ordering::SeqCst), 0);

    let response = router
        .clone()
        .oneshot(request(Some("wrong-secret"), "x".repeat(1024 * 1024 + 1))?)
        .await?;
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);

    for _ in 0..2 {
        let response = router
            .clone()
            .oneshot(request(Some(SECRET), body.into())?)
            .await?;
        assert_eq!(response.status(), StatusCode::OK);
    }
    assert_eq!(count.load(Ordering::SeqCst), 2);
    Ok(())
}

#[tokio::test]
async fn body_size_and_invalid_json_are_rejected() -> anyhow::Result<()> {
    let router = Bot::new(BotConfig::new("123456:WEBHOOK_BODY").backend(support::backend()))?
        .webhook_router(&config().max_body_bytes(64))?;

    let response = router
        .clone()
        .oneshot(request(Some(SECRET), "x".repeat(65))?)
        .await?;
    assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);

    let response = router
        .oneshot(request(Some(SECRET), "not json".into())?)
        .await?;
    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
    Ok(())
}

#[tokio::test]
async fn handler_failure_is_observed_and_returns_500() -> anyhow::Result<()> {
    let observed = Arc::new(AtomicUsize::new(0));
    let bot = Bot::new(BotConfig::new("123456:WEBHOOK_FAILURE").backend(support::backend()))?
        .state(observed.clone())
        .on_message(|_: Context<Arc<AtomicUsize>>| async {
            anyhow::bail!("business unavailable");
        })
        .on_error(|context, failure| async move {
            assert_eq!(failure.update_id(), 1);
            context.state().fetch_add(1, Ordering::SeqCst);
        });
    let router = bot.webhook_router(&config())?;

    let response = router
        .oneshot(request(
            Some(SECRET),
            include_str!("fixtures/update.json").into(),
        )?)
        .await?;

    assert_eq!(response.status(), StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(observed.load(Ordering::SeqCst), 1);
    Ok(())
}

struct Gate {
    entered: Arc<Notify>,
    release: Arc<Notify>,
}

#[tokio::test]
async fn success_waits_for_completion_and_overload_returns_503() -> anyhow::Result<()> {
    let entered = Arc::new(Notify::new());
    let release = Arc::new(Notify::new());
    let bot = Bot::new(BotConfig::new("123456:WEBHOOK_CONCURRENCY").backend(support::backend()))?
        .state(Gate {
            entered: entered.clone(),
            release: release.clone(),
        })
        .on_message(|context: Context<Gate>| async move {
            context.state().entered.notify_one();
            context.state().release.notified().await;
            Ok::<_, anyhow::Error>(())
        });
    let router = bot.webhook_router(&config().concurrency(1).max_body_bytes(1024))?;
    let first = tokio::spawn(router.clone().oneshot(request(
        Some(SECRET),
        include_str!("fixtures/update.json").into(),
    )?));
    tokio::time::timeout(Duration::from_secs(2), entered.notified()).await?;

    assert!(!first.is_finished());
    let overloaded = router
        .clone()
        .oneshot(request(
            Some(SECRET),
            include_str!("fixtures/update.json").into(),
        )?)
        .await?;
    assert_eq!(overloaded.status(), StatusCode::SERVICE_UNAVAILABLE);

    let oversized = router
        .oneshot(request(Some(SECRET), "x".repeat(1025))?)
        .await?;
    assert_eq!(oversized.status(), StatusCode::SERVICE_UNAVAILABLE);

    release.notify_one();
    let response = tokio::time::timeout(Duration::from_secs(2), first).await???;
    assert_eq!(response.status(), StatusCode::OK);
    Ok(())
}

#[tokio::test]
async fn polling_and_webhook_are_exclusive_and_released_when_router_is_dropped()
-> anyhow::Result<()> {
    let bot = Bot::new(BotConfig::new("123456:WEBHOOK_MODE").backend(support::backend()))?;
    let router = bot.webhook_router(&config())?;

    assert!(matches!(
        bot.clone().run_polling_until(pending()).await,
        Err(RunError::Runner { .. })
    ));
    assert!(bot.webhook_router(&config()).is_err());

    drop(router);
    assert!(bot.webhook_router(&config()).is_ok());
    Ok(())
}

#[tokio::test]
async fn invalid_configuration_is_reported_without_panicking_or_exposing_secrets()
-> anyhow::Result<()> {
    let bot = Bot::new(BotConfig::new("123456:WEBHOOK_INVALID").backend(support::backend()))?;
    for config in [
        WebhookConfig::new("http://example.com/telegram").secret_token(SECRET),
        WebhookConfig::new("https://example.com/telegram"),
        config().secret_token("DO NOT PRINT SECRET"),
        config().concurrency(0),
        config().max_body_bytes(0),
        WebhookConfig::new("https://example.com/:parameter").secret_token(SECRET),
    ] {
        let error = bot
            .webhook_router(&config)
            .err()
            .ok_or_else(|| anyhow::anyhow!("错误配置被接受"))?;
        assert!(!format!("{error:?} {error}").contains("DO NOT PRINT SECRET"));
    }
    Ok(())
}

#[tokio::test]
async fn local_http_webhook_can_be_published_with_explicit_opt_in() -> anyhow::Result<()> {
    let token = "123456:WEBHOOK_HTTP";
    let telegram = MockServer::start().await;
    let registered = Arc::new(Notify::new());
    Mock::given(path(format!("/bot{token}/setWebhook")))
        .and(body_json(json!({
            "url": "http://127.0.0.1:3000/telegram",
            "secret_token": SECRET,
            "max_connections": 1
        })))
        .respond_with({
            let registered = registered.clone();
            move |_: &wiremock::Request| {
                registered.notify_one();
                ResponseTemplate::new(200).set_body_json(json!({"ok": true, "result": true}))
            }
        })
        .expect(1)
        .mount(&telegram)
        .await;

    let reservation = std::net::TcpListener::bind("127.0.0.1:0")?;
    let address = reservation.local_addr()?;
    drop(reservation);
    let shutdown = Arc::new(Notify::new());
    let signal = shutdown.clone();
    let bot = Bot::new(
        BotConfig::new(token)
            .api_url(telegram.uri())
            .backend(support::backend()),
    )?;
    let config = WebhookConfig::new("http://127.0.0.1:3000/telegram")
        .allow_http()
        .secret_token(SECRET)
        .listen(address.to_string());
    let running = tokio::spawn(bot.run_webhook_until(config, async move {
        signal.notified().await;
    }));

    tokio::time::timeout(Duration::from_secs(2), registered.notified()).await?;
    shutdown.notify_one();
    tokio::time::timeout(Duration::from_secs(2), running).await???;
    telegram.verify().await;
    Ok(())
}

#[tokio::test]
async fn managed_server_sets_webhook_without_dropping_updates_and_drains_requests()
-> anyhow::Result<()> {
    let token = "123456:WEBHOOK_SERVER";
    let telegram = MockServer::start().await;
    let registered = Arc::new(Notify::new());
    Mock::given(path(format!("/bot{token}/setWebhook")))
        .and(body_json(
            json!({"url": "https://example.com/telegram", "secret_token": SECRET, "max_connections": 1}),
        ))
        .respond_with({
            let registered = registered.clone();
            move |_: &wiremock::Request| {
                registered.notify_one();
                ResponseTemplate::new(200).set_body_json(json!({"ok": true, "result": true}))
            }
        })
        .expect(1)
        .mount(&telegram)
        .await;

    let reservation = std::net::TcpListener::bind("127.0.0.1:0")?;
    let address = reservation.local_addr()?;
    drop(reservation);
    let entered = Arc::new(Notify::new());
    let release = Arc::new(Notify::new());
    let shutdown = Arc::new(Notify::new());
    let bot = Bot::new(
        BotConfig::new(token)
            .api_url(telegram.uri())
            .backend(support::backend()),
    )?
    .state(Gate {
        entered: entered.clone(),
        release: release.clone(),
    })
    .on_message(|context: Context<Gate>| async move {
        context.state().entered.notify_one();
        context.state().release.notified().await;
        Ok::<_, anyhow::Error>(())
    });
    let signal = shutdown.clone();
    let running = tokio::spawn(bot.run_webhook_until(
        config().listen(address.to_string()),
        async move {
            signal.notified().await;
        },
    ));
    tokio::time::timeout(Duration::from_secs(2), registered.notified()).await?;
    let client = reqwest::Client::builder().no_proxy().build()?;
    let update: Value = serde_json::from_str(include_str!("fixtures/update.json"))?;
    let request = tokio::spawn(async move {
        client
            .post(format!("http://{address}/telegram"))
            .header("x-telegram-bot-api-secret-token", SECRET)
            .json(&update)
            .send()
            .await
    });
    tokio::time::timeout(Duration::from_secs(2), entered.notified()).await?;

    shutdown.notify_one();
    tokio::task::yield_now().await;

    assert!(!running.is_finished());
    release.notify_one();
    assert_eq!(
        tokio::time::timeout(Duration::from_secs(2), request)
            .await???
            .status(),
        StatusCode::OK
    );

    tokio::time::timeout(Duration::from_secs(2), running).await???;
    telegram.verify().await;
    Ok(())
}

#[tokio::test]
async fn an_already_ready_shutdown_does_not_publish_webhook() -> anyhow::Result<()> {
    let telegram = MockServer::start().await;
    let bot = Bot::new(
        BotConfig::new("123456:WEBHOOK_ALREADY_STOPPED")
            .api_url(telegram.uri())
            .backend(support::backend()),
    )?;

    bot.run_webhook_until(config().listen("127.0.0.1:0"), async {})
        .await?;

    assert!(
        telegram
            .received_requests()
            .await
            .ok_or_else(|| anyhow::anyhow!("请求记录缺失"))?
            .is_empty()
    );
    Ok(())
}

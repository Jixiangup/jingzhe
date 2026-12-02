//! 验证长轮询 offset、失败策略、模式互斥及可取消的等待。

#![cfg(any(feature = "reqwest", feature = "ureq"))]

#[path = "support/backend.rs"]
mod support;

use std::{future::pending, sync::Arc, time::Duration};

use jingzhe::{
    Bot, BotConfig, CommandMenuPolicy, Context, PollingConfig, RunError, Update, command,
};
use serde_json::json;
use tokio::sync::{Mutex, Notify, oneshot};
use wiremock::{
    Mock, MockServer, Request, ResponseTemplate,
    matchers::{body_json, path},
};

async fn webhook_info(server: &MockServer, token: &str, url: &str) {
    Mock::given(path(format!("/bot{token}/getWebhookInfo")))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"ok": true, "result": {
                "url": url, "has_custom_certificate": false, "pending_update_count": 0
            }})),
        )
        .expect(1)
        .mount(server)
        .await;
}

fn updates() -> anyhow::Result<Vec<Update>> {
    let first: Update = serde_json::from_str(include_str!("fixtures/update.json"))?;
    let mut second = first.clone();
    second.update_id = 2;
    Ok(vec![first, second])
}

#[command(description = "开始")]
async fn start(_context: Context) -> anyhow::Result<()> {
    Ok(())
}

#[tokio::test]
async fn command_menu_is_published_before_polling() -> anyhow::Result<()> {
    let token = "123456:POLL_COMMANDS";
    let server = MockServer::start().await;
    let shutdown = Arc::new(Notify::new());

    Mock::given(path(format!("/bot{token}/setMyCommands")))
        .and(body_json(
            json!({"commands": [{"command": "start", "description": "开始"}]}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok": true, "result": true})))
        .expect(1)
        .mount(&server)
        .await;
    webhook_info(&server, token, "").await;
    Mock::given(path(format!("/bot{token}/getUpdates")))
        .respond_with({
            let shutdown = shutdown.clone();
            move |_: &Request| {
                shutdown.notify_one();
                ResponseTemplate::new(200).set_body_json(json!({"ok": true, "result": []}))
            }
        })
        .expect(1)
        .mount(&server)
        .await;

    let config = BotConfig::new(token)
        .api_url(server.uri())
        .backend(support::backend())
        .polling_config(PollingConfig::new().timeout(0));
    Bot::new(config)?
        .command(start)
        .run_polling_until(async move {
            shutdown.notified().await;
        })
        .await?;

    server.verify().await;
    Ok(())
}

#[tokio::test]
async fn best_effort_menu_failure_does_not_stop_polling() -> anyhow::Result<()> {
    let token = "123456:POLL_COMMANDS_BEST_EFFORT";
    let server = MockServer::start().await;
    let shutdown = Arc::new(Notify::new());

    Mock::given(path(format!("/bot{token}/setMyCommands")))
        .respond_with(ResponseTemplate::new(500))
        .expect(1)
        .mount(&server)
        .await;
    webhook_info(&server, token, "").await;
    Mock::given(path(format!("/bot{token}/getUpdates")))
        .respond_with({
            let shutdown = shutdown.clone();
            move |_: &Request| {
                shutdown.notify_one();
                ResponseTemplate::new(200).set_body_json(json!({"ok": true, "result": []}))
            }
        })
        .expect(1)
        .mount(&server)
        .await;

    let config = BotConfig::new(token)
        .api_url(server.uri())
        .backend(support::backend())
        .polling_config(PollingConfig::new().timeout(0));
    Bot::new(config)?
        .command(start)
        .run_polling_until(async move {
            shutdown.notified().await;
        })
        .await?;

    server.verify().await;
    Ok(())
}

#[tokio::test]
async fn required_menu_failure_stops_before_polling() -> anyhow::Result<()> {
    let token = "123456:POLL_COMMANDS_REQUIRED";
    let server = MockServer::start().await;

    Mock::given(path(format!("/bot{token}/setMyCommands")))
        .respond_with(ResponseTemplate::new(500))
        .expect(1)
        .mount(&server)
        .await;

    let config = BotConfig::new(token)
        .api_url(server.uri())
        .backend(support::backend())
        .command_menu_policy(CommandMenuPolicy::Required)
        .polling_config(PollingConfig::new().timeout(0));
    let error = Bot::new(config)?
        .command(start)
        .run_polling_until(pending())
        .await
        .err()
        .ok_or_else(|| anyhow::anyhow!("Required 菜单发布失败却继续启动"))?;

    assert!(matches!(error, RunError::Library(_)));
    server.verify().await;
    Ok(())
}

#[tokio::test]
async fn successful_handlers_advance_offset_and_keep_response_order() -> anyhow::Result<()> {
    let token = "123456:POLL_SUCCESS";
    let server = MockServer::start().await;
    webhook_info(&server, token, "").await;
    let calls = Arc::new(Mutex::new(Vec::new()));
    let shutdown = Arc::new(Notify::new());

    Mock::given(path(format!("/bot{token}/getUpdates")))
        .and(body_json(json!({"timeout": 0, "limit": 100})))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"ok": true, "result": updates()?})),
        )
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(path(format!("/bot{token}/getUpdates")))
        .and(body_json(json!({"timeout": 0, "limit": 100, "offset": 3})))
        .respond_with({
            let shutdown = shutdown.clone();
            move |_: &Request| {
                shutdown.notify_one();
                ResponseTemplate::new(200).set_body_json(json!({"ok": true, "result": []}))
            }
        })
        .expect(1)
        .mount(&server)
        .await;

    let bot = Bot::new(
        BotConfig::new(token)
            .api_url(server.uri())
            .backend(support::backend()),
    )?
    .state(calls.clone())
    .polling_config(PollingConfig::new().timeout(0))
    .on_message(|context: Context<Arc<Mutex<Vec<i64>>>>| async move {
        context.state().lock().await.push(context.event().update_id);
        Ok::<_, anyhow::Error>(())
    });

    tokio::time::timeout(
        Duration::from_secs(2),
        bot.run_polling_until(async move {
            shutdown.notified().await;
        }),
    )
    .await??;

    assert_eq!(*calls.lock().await, [1, 2]);
    server.verify().await;
    Ok(())
}

#[tokio::test]
async fn failed_handler_stops_before_confirming_the_failed_update() -> anyhow::Result<()> {
    let token = "123456:POLL_FAILURE";
    let server = MockServer::start().await;
    webhook_info(&server, token, "").await;
    Mock::given(path(format!("/bot{token}/getUpdates")))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"ok": true, "result": updates()?})),
        )
        .expect(1)
        .mount(&server)
        .await;

    let bot = Bot::new(
        BotConfig::new(token)
            .api_url(server.uri())
            .backend(support::backend()),
    )?
    .polling_config(PollingConfig::new().timeout(0))
    .on_message(|context: Context| async move {
        if context.event().update_id == 2 {
            anyhow::bail!("business failed");
        }
        Ok(())
    });
    let error = bot
        .run_polling_until(pending())
        .await
        .err()
        .ok_or_else(|| anyhow::anyhow!("运行器忽略了处理失败"))?;

    assert!(matches!(error, RunError::Handler(ref failure) if failure.update_id() == 2));
    assert_eq!(
        server
            .received_requests()
            .await
            .ok_or_else(|| anyhow::anyhow!("请求记录缺失"))?
            .len(),
        2
    );
    server.verify().await;
    Ok(())
}

#[tokio::test]
async fn existing_webhook_is_not_silently_deleted() -> anyhow::Result<()> {
    let token = "123456:POLL_WEBHOOK";
    let server = MockServer::start().await;
    webhook_info(&server, token, "https://example.com/telegram").await;

    let error = Bot::new(
        BotConfig::new(token)
            .api_url(server.uri())
            .backend(support::backend()),
    )?
    .run_polling_until(pending())
    .await
    .err()
    .ok_or_else(|| anyhow::anyhow!("已设置 Webhook 却启动了长轮询"))?;

    assert!(error.to_string().contains("DeleteWebhook"));
    assert_eq!(
        server
            .received_requests()
            .await
            .ok_or_else(|| anyhow::anyhow!("请求记录缺失"))?
            .len(),
        1
    );
    server.verify().await;
    Ok(())
}

#[tokio::test]
async fn retry_after_wait_is_cancelled_by_shutdown() -> anyhow::Result<()> {
    let token = "123456:POLL_RATE_LIMIT";
    let server = MockServer::start().await;
    webhook_info(&server, token, "").await;
    let limited = Arc::new(Notify::new());

    Mock::given(path(format!("/bot{token}/getUpdates")))
        .respond_with({ let limited = limited.clone(); move |_: &Request| {
            limited.notify_one();
            ResponseTemplate::new(429).set_body_json(json!({"ok": false, "error_code": 429, "description": "Too Many Requests", "parameters": {"retry_after": 3600}}))
        }}).expect(1).mount(&server).await;

    let bot = Bot::new(
        BotConfig::new(token)
            .api_url(server.uri())
            .backend(support::backend()),
    )?;
    tokio::time::timeout(
        Duration::from_secs(2),
        bot.run_polling_until(async move {
            limited.notified().await;
            tokio::time::sleep(Duration::from_millis(30)).await;
        }),
    )
    .await??;

    server.verify().await;
    Ok(())
}

#[tokio::test]
async fn the_same_token_cannot_start_two_receivers() -> anyhow::Result<()> {
    let token = "123456:POLL_EXCLUSIVE";
    let server = MockServer::start().await;
    webhook_info(&server, token, "").await;
    let started = Arc::new(Notify::new());
    let (shutdown, receiver) = oneshot::channel::<()>();

    Mock::given(path(format!("/bot{token}/getUpdates")))
        .respond_with({
            let started = started.clone();
            move |_: &Request| {
                started.notify_one();
                ResponseTemplate::new(200)
                    .set_delay(Duration::from_secs(10))
                    .set_body_json(json!({"ok": true, "result": []}))
            }
        })
        .expect(1)
        .mount(&server)
        .await;

    let first = Bot::new(
        BotConfig::new(token)
            .api_url(server.uri())
            .backend(support::backend()),
    )?;
    let task = tokio::spawn(first.run_polling_until(async move {
        if receiver.await.is_err() {
            tracing::warn!("测试退出通道已关闭");
        }
    }));
    tokio::time::timeout(Duration::from_secs(2), started.notified()).await?;

    let error = Bot::new(
        BotConfig::new(token)
            .api_url(server.uri())
            .backend(support::backend()),
    )?
    .run_polling_until(pending())
    .await
    .err()
    .ok_or_else(|| anyhow::anyhow!("同一个 Token 同时运行两个接收器"))?;
    assert!(matches!(error, RunError::Runner { .. }));

    shutdown
        .send(())
        .map_err(|_| anyhow::anyhow!("测试退出信号无法发送"))?;
    tokio::time::timeout(Duration::from_secs(2), task).await???;
    server.verify().await;
    Ok(())
}

#[tokio::test]
async fn an_already_ready_shutdown_does_not_send_new_requests_and_releases_the_mode()
-> anyhow::Result<()> {
    let server = MockServer::start().await;
    let bot = Bot::new(
        BotConfig::new("123456:POLL_ALREADY_STOPPED")
            .api_url(server.uri())
            .backend(support::backend()),
    )?;

    bot.clone().run_polling_until(async {}).await?;
    bot.run_polling_until(async {}).await?;

    assert!(
        server
            .received_requests()
            .await
            .ok_or_else(|| anyhow::anyhow!("请求记录缺失"))?
            .is_empty()
    );
    Ok(())
}

//! 使用虚构 Token 和本地 HTTP 服务验证 getMe。

#![cfg(any(feature = "reqwest", feature = "ureq"))]

#[path = "support/backend.rs"]
mod support;

use std::{error::Error as StandardError, time::Duration};

use jingzhe::{Bot, BotConfig, BotFullInfo, Error, GetMe, Method, Request};
use serde::{Serialize, Serializer};
use serde_json::{Value, json};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_json, header, method, path},
};

type TestResult = Result<(), Box<dyn StandardError + Send + Sync>>;

const TOKEN: &str = "123456:TEST_TOKEN";
const GET_ME_PATH: &str = "/bot123456:TEST_TOKEN/getMe";

fn bot_info() -> Value {
    json!({
        "id": 4503599627370495_i64,
        "is_bot": true,
        "first_name": "惊蛰",
        "can_join_groups": true,
        "can_read_all_group_messages": false,
        "supports_guest_queries": false,
        "supports_inline_queries": true,
        "needs_inline_query_location": false,
        "can_connect_to_business": false,
        "has_main_web_app": false,
        "has_topics_enabled": true,
        "allows_users_to_create_topics": false,
        "has_topic_sidebar": true,
        "can_manage_bots": false,
        "supports_join_request_queries": false
    })
}

async fn mock_response(response: ResponseTemplate) -> Result<(MockServer, Bot), Error> {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path(GET_ME_PATH))
        .and(header("content-type", "application/json"))
        .and(body_json(json!({})))
        .respond_with(response)
        .expect(1)
        .mount(&server)
        .await;
    let bot = Bot::new(
        BotConfig::new(TOKEN)
            .api_url(server.uri())
            .backend(support::backend()),
    )?;
    Ok((server, bot))
}

#[tokio::test]
async fn get_me_posts_empty_object_and_preserves_bot_full_info() -> TestResult {
    let mut expected = bot_info();
    let object = expected.as_object_mut().ok_or("机器人测试数据不是对象")?;
    object.insert("username".into(), json!("jingzhe_test_bot"));
    object.insert(
        "active_usernames".into(),
        json!(["jingzhe_test_bot", "jingzhe_test_ai"]),
    );
    object.insert("inline_query_placeholder".into(), json!("搜索"));
    object.insert("future_capability".into(), json!({"enabled": true}));
    let (server, bot) = mock_response(
        ResponseTemplate::new(200).set_body_json(json!({"ok": true, "result": expected})),
    )
    .await?;
    let request = GetMe::new();
    assert!(
        server
            .received_requests()
            .await
            .ok_or("请求记录不可用")?
            .is_empty()
    );
    let result = bot.request(request).await?;
    assert_eq!(result.id, 4503599627370495_i64);
    assert_eq!(result.username.as_deref(), Some("jingzhe_test_bot"));
    assert!(result.has_topic_sidebar);
    assert_eq!(
        result.extra.get("future_capability"),
        Some(&json!({"enabled": true}))
    );
    assert_eq!(serde_json::to_value(result)?, expected);
    server.verify().await;
    Ok(())
}

#[tokio::test]
async fn optional_bot_fields_can_be_absent() -> TestResult {
    let (server, bot) = mock_response(
        ResponseTemplate::new(200).set_body_json(json!({"ok": true, "result": bot_info()})),
    )
    .await?;
    let result = bot.request(GetMe::new()).await?;
    assert!(result.username.is_none());
    assert!(result.active_usernames.is_none());
    assert!(result.inline_query_placeholder.is_none());
    server.verify().await;
    Ok(())
}

#[tokio::test]
async fn telegram_errors_preserve_codes_and_recovery_parameters_without_retrying() -> TestResult {
    for (http_status, error_code, parameters) in [
        (401, 401, Value::Null),
        (429, 429, json!({"retry_after": 15})),
        (400, 400, json!({"migrate_to_chat_id": -1001234567890_i64})),
        (200, 403, Value::Null),
    ] {
        let (server, bot) = mock_response(ResponseTemplate::new(http_status).set_body_json(json!({
            "ok": false, "error_code": error_code, "description": "请求被拒绝", "parameters": parameters
        }))).await?;
        let error = bot
            .request(GetMe::new())
            .await
            .err()
            .ok_or("失败响应被当作成功")?;
        match error {
            Error::Telegram(api_error) => {
                assert_eq!(api_error.error_code, error_code);
                assert_eq!(api_error.description, "请求被拒绝");
                match parameters {
                    Value::Null => assert!(api_error.parameters.is_none()),
                    value => assert_eq!(serde_json::to_value(api_error.parameters)?, value),
                }
            }
            other => return Err(format!("错误类型不符：{other}").into()),
        }
        server.verify().await;
    }
    Ok(())
}

#[tokio::test]
async fn malformed_success_responses_are_errors() -> TestResult {
    for response in [
        json!({"ok": true}),
        json!({"ok": true, "result": null}),
        json!({"ok": true, "result": {"id": 123}}),
        json!({"ok": false}),
        json!({"result": bot_info()}),
    ] {
        let (server, bot) =
            mock_response(ResponseTemplate::new(200).set_body_json(response)).await?;
        assert!(matches!(
            bot.request(GetMe::new()).await,
            Err(Error::Decode { .. } | Error::InvalidResponse { .. })
        ));
        server.verify().await;
    }
    Ok(())
}

#[tokio::test]
async fn invalid_json_and_non_telegram_http_errors_are_distinct() -> TestResult {
    let (server, bot) =
        mock_response(ResponseTemplate::new(200).set_body_string("not json")).await?;
    assert!(matches!(
        bot.request(GetMe::new()).await,
        Err(Error::Decode { .. })
    ));
    server.verify().await;
    let (server, bot) =
        mock_response(ResponseTemplate::new(502).set_body_string("<html>bad gateway</html>"))
            .await?;
    assert!(matches!(
        bot.request(GetMe::new()).await,
        Err(Error::Http { status: 502 })
    ));
    server.verify().await;
    Ok(())
}

#[tokio::test]
async fn request_timeout_propagates_without_retrying() -> TestResult {
    let (server, bot) = mock_response(
        ResponseTemplate::new(200)
            .set_body_json(json!({"ok": true, "result": bot_info()}))
            .set_delay(Duration::from_millis(500)),
    )
    .await?;
    let bot = bot.request_timeout(Duration::from_millis(50))?;
    assert!(matches!(
        bot.request(GetMe::new()).await,
        Err(Error::Timeout)
    ));
    server.verify().await;
    Ok(())
}

#[tokio::test]
async fn redirects_are_not_followed() -> TestResult {
    let destination = MockServer::start().await;
    let (server, bot) =
        mock_response(ResponseTemplate::new(302).insert_header("location", destination.uri()))
            .await?;
    assert!(matches!(
        bot.request(GetMe::new()).await,
        Err(Error::Http { status: 302 })
    ));
    assert!(
        destination
            .received_requests()
            .await
            .ok_or("请求记录不可用")?
            .is_empty()
    );
    server.verify().await;
    Ok(())
}

#[tokio::test]
async fn oversized_response_is_rejected() -> TestResult {
    let (server, bot) =
        mock_response(ResponseTemplate::new(200).set_body_bytes(vec![b' '; 1024 * 1024 + 1]))
            .await?;
    assert!(matches!(
        bot.request(GetMe::new()).await,
        Err(Error::ResponseTooLarge { limit: 1048576 })
    ));
    server.verify().await;
    Ok(())
}

#[tokio::test]
async fn api_url_preserves_path_prefix() -> TestResult {
    let server = MockServer::start().await;
    Mock::given(path(format!("/telegram{GET_ME_PATH}")))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"ok": true, "result": bot_info()})),
        )
        .expect(2)
        .mount(&server)
        .await;
    for suffix in ["/telegram", "/telegram/"] {
        let bot = Bot::new(
            BotConfig::new(TOKEN)
                .api_url(format!("{}{suffix}", server.uri()))
                .backend(support::backend()),
        )?;
        bot.request(GetMe::new()).await?;
    }
    server.verify().await;
    Ok(())
}

#[test]
fn invalid_configuration_is_rejected_without_exposing_input() -> TestResult {
    for token in [
        "",
        "123456:",
        ":secret",
        "abc:secret",
        "123:invalid/secret",
        "123:invalid secret",
    ] {
        assert!(matches!(
            Bot::new(BotConfig::new(token).backend(support::backend())),
            Err(Error::InvalidParameter { .. })
        ));
    }
    for url in [
        "not a url",
        "ftp://localhost",
        "http://user:password@localhost",
        "http://localhost?token=secret",
        "http://localhost/#secret",
    ] {
        assert!(matches!(
            Bot::new(
                BotConfig::new(TOKEN)
                    .api_url(url)
                    .backend(support::backend())
            ),
            Err(Error::InvalidParameter { .. })
        ));
    }
    assert!(matches!(
        Bot::new(BotConfig::new(TOKEN).backend(support::backend()))?
            .request_timeout(Duration::ZERO),
        Err(Error::InvalidParameter { .. })
    ));
    assert!(
        !format!(
            "{:?}",
            Bot::new(BotConfig::new(TOKEN).backend(support::backend()))?
        )
        .contains(TOKEN)
    );
    Ok(())
}

#[tokio::test]
async fn custom_requests_reuse_the_client() -> TestResult {
    #[derive(Serialize)]
    struct CustomGetMe {}
    impl Request for CustomGetMe {
        type Response = BotFullInfo;
        const METHOD: Method = Method::Custom("getMe");
    }
    let (server, bot) = mock_response(
        ResponseTemplate::new(200).set_body_json(json!({"ok": true, "result": bot_info()})),
    )
    .await?;
    assert_eq!(bot.request(CustomGetMe {}).await?.first_name, "惊蛰");
    server.verify().await;
    Ok(())
}

#[tokio::test]
async fn encoding_errors_propagate_before_sending() -> TestResult {
    struct InvalidRequest;
    impl Serialize for InvalidRequest {
        fn serialize<SerializerType: Serializer>(
            &self,
            _serializer: SerializerType,
        ) -> Result<SerializerType::Ok, SerializerType::Error> {
            Err(serde::ser::Error::custom(format!("cannot encode {TOKEN}")))
        }
    }
    impl Request for InvalidRequest {
        type Response = BotFullInfo;
        const METHOD: Method = Method::GetMe;
    }
    let server = MockServer::start().await;
    let bot = Bot::new(
        BotConfig::new(TOKEN)
            .api_url(server.uri())
            .backend(support::backend()),
    )?;
    let error = bot
        .request(InvalidRequest)
        .await
        .err()
        .ok_or("编码错误被忽略")?;
    assert!(matches!(error, Error::Encode { .. }));
    assert!(!format!("{error:?} {error}").contains(TOKEN));
    assert!(
        server
            .received_requests()
            .await
            .ok_or("请求记录不可用")?
            .is_empty()
    );
    Ok(())
}

#[tokio::test]
async fn invalid_custom_method_is_rejected_before_sending() -> TestResult {
    #[derive(Serialize)]
    struct InvalidMethod {}
    impl Request for InvalidMethod {
        type Response = BotFullInfo;
        const METHOD: Method = Method::Custom("../getMe");
    }
    let server = MockServer::start().await;
    let bot = Bot::new(
        BotConfig::new(TOKEN)
            .api_url(server.uri())
            .backend(support::backend()),
    )?;
    assert!(matches!(
        bot.request(InvalidMethod {}).await,
        Err(Error::InvalidParameter { .. })
    ));
    assert!(
        server
            .received_requests()
            .await
            .ok_or("请求记录不可用")?
            .is_empty()
    );
    Ok(())
}

#[tokio::test]
async fn network_errors_do_not_retain_the_token_url() -> TestResult {
    let listener = std::net::TcpListener::bind("127.0.0.1:0")?;
    let address = listener.local_addr()?;
    drop(listener);
    let bot = Bot::new(
        BotConfig::new(TOKEN)
            .api_url(format!("http://{address}"))
            .backend(support::backend()),
    )?;
    let error = bot
        .request(GetMe::new())
        .await
        .err()
        .ok_or("连接失败被当作成功")?;
    assert!(matches!(error, Error::Network { .. }));
    assert!(!format!("{error:?} {error}").contains(TOKEN));
    Ok(())
}

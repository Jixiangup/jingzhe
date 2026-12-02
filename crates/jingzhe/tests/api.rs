//! 验证 JSON、multipart、文件下载、菜单和回调数据的线协议。

#![cfg_attr(
    not(any(feature = "reqwest", feature = "ureq")),
    allow(dead_code, unused_imports)
)]

#[path = "support/backend.rs"]
mod support;

use jingzhe::{
    AnswerCallbackQuery, Bot, BotConfig, CallbackData, Context, DeleteMessage, EditMessageResult,
    EditMessageText, Error, GetFile, InlineButton, InlineKeyboard, InputFile, MenuButton,
    ParseMode, SendAnimation, SendDocument, SendMessage, SendPhoto, SetChatMenuButton, Update,
    WebAppInfo, command, escape_html, escape_markdown_v2,
};
use serde_json::{Value, json};
use tempfile::tempdir;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_json, body_string_contains, method, path},
};

const TOKEN: &str = "123456:API_TOKEN";

fn message() -> anyhow::Result<Value> {
    let update: Value = serde_json::from_str(include_str!("fixtures/update.json"))?;
    update
        .get("message")
        .cloned()
        .ok_or_else(|| anyhow::anyhow!("消息 fixture 缺失"))
}

#[cfg(any(feature = "reqwest", feature = "ureq"))]
#[tokio::test]
async fn send_edit_delete_and_callback_requests_use_the_official_fields() -> anyhow::Result<()> {
    let server = MockServer::start().await;
    for (name, body, result) in [
        (
            "sendMessage",
            json!({"chat_id": 42, "text": "<b>hello</b>", "parse_mode": "HTML"}),
            message()?,
        ),
        (
            "editMessageText",
            json!({"chat_id": 42, "message_id": 7, "text": "edited"}),
            message()?,
        ),
        (
            "editMessageText",
            json!({"inline_message_id": "inline-1", "text": "edited"}),
            json!(true),
        ),
        (
            "deleteMessage",
            json!({"chat_id": 42, "message_id": 7}),
            json!(true),
        ),
        (
            "answerCallbackQuery",
            json!({"callback_query_id": "query", "text": "done", "show_alert": true}),
            json!(true),
        ),
    ] {
        Mock::given(method("POST"))
            .and(path(format!("/bot{TOKEN}/{name}")))
            .and(body_json(body))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({"ok": true, "result": result})),
            )
            .expect(1)
            .mount(&server)
            .await;
    }

    let bot = Bot::new(
        BotConfig::new(TOKEN)
            .api_url(server.uri())
            .backend(support::backend()),
    )?;
    assert_eq!(
        bot.request(SendMessage::new(42, "<b>hello</b>").parse_mode(ParseMode::Html))
            .await?
            .id,
        7
    );
    assert!(matches!(
        bot.request(EditMessageText::new(42, 7, "edited")).await?,
        EditMessageResult::Message(_)
    ));
    assert_eq!(
        bot.request(EditMessageText::inline("inline-1", "edited"))
            .await?,
        EditMessageResult::Success(true)
    );
    assert!(bot.request(DeleteMessage::new(42, 7)).await?);
    assert!(
        bot.request(
            AnswerCallbackQuery::new("query")
                .text("done")
                .show_alert(true)
        )
        .await?
    );

    server.verify().await;
    Ok(())
}

#[cfg(any(feature = "reqwest", feature = "ureq"))]
#[tokio::test]
async fn memory_upload_contains_file_bytes_and_json_parameters() -> anyhow::Result<()> {
    let server = MockServer::start().await;
    Mock::given(path(format!("/bot{TOKEN}/sendDocument")))
        .and(body_string_contains("name=\"document\""))
        .and(body_string_contains("attach://file"))
        .and(body_string_contains("filename=\"note.txt\""))
        .and(body_string_contains("fixture content"))
        .and(body_string_contains("HTML"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"ok": true, "result": message()?})),
        )
        .expect(1)
        .mount(&server)
        .await;

    let bot = Bot::new(
        BotConfig::new(TOKEN)
            .api_url(server.uri())
            .backend(support::backend()),
    )?;
    bot.request(
        SendDocument::new(
            42,
            InputFile::bytes("note.txt", b"fixture content".to_vec()),
        )
        .caption("<b>note</b>")
        .parse_mode(ParseMode::Html),
    )
    .await?;

    let requests = server
        .received_requests()
        .await
        .ok_or_else(|| anyhow::anyhow!("请求记录缺失"))?;
    assert!(
        requests
            .first()
            .and_then(|request| request.headers.get("content-type"))
            .and_then(|value| value.to_str().ok())
            .is_some_and(|value| value.starts_with("multipart/form-data; boundary="))
    );
    server.verify().await;
    Ok(())
}

#[cfg(any(feature = "reqwest", feature = "ureq"))]
#[tokio::test]
async fn path_upload_is_deferred_and_missing_files_are_reported_before_network_send()
-> anyhow::Result<()> {
    let server = MockServer::start().await;
    let directory = tempdir()?;
    let filename = directory.path().join("upload.txt");
    let request = SendDocument::new(42, InputFile::path(&filename));
    std::fs::write(&filename, "path fixture")?;

    Mock::given(path(format!("/bot{TOKEN}/sendDocument")))
        .and(body_string_contains("path fixture"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"ok": true, "result": message()?})),
        )
        .expect(1)
        .mount(&server)
        .await;

    let bot = Bot::new(
        BotConfig::new(TOKEN)
            .api_url(server.uri())
            .backend(support::backend()),
    )?;
    bot.request(request).await?;
    std::fs::remove_file(&filename)?;
    assert!(matches!(
        bot.request(SendDocument::new(42, InputFile::path(filename)))
            .await,
        Err(Error::Operation {
            operation: "读取上传文件",
            ..
        })
    ));

    server.verify().await;
    Ok(())
}

#[cfg(any(feature = "reqwest", feature = "ureq"))]
#[tokio::test]
async fn file_id_and_remote_url_reuse_stay_json_requests() -> anyhow::Result<()> {
    let server = MockServer::start().await;
    for (name, body) in [
        (
            "sendPhoto",
            json!({"chat_id": 42, "photo": "existing-file"}),
        ),
        (
            "sendAnimation",
            json!({"chat_id": 42, "animation": "https://example.com/animation.gif"}),
        ),
    ] {
        Mock::given(path(format!("/bot{TOKEN}/{name}")))
            .and(body_json(body))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({"ok": true, "result": message()?})),
            )
            .expect(1)
            .mount(&server)
            .await;
    }

    let bot = Bot::new(
        BotConfig::new(TOKEN)
            .api_url(server.uri())
            .backend(support::backend()),
    )?;
    bot.request(SendPhoto::new(42, "existing-file")).await?;
    bot.request(SendAnimation::new(
        42,
        InputFile::url("https://example.com/animation.gif"),
    ))
    .await?;

    server.verify().await;
    Ok(())
}

#[cfg(any(feature = "reqwest", feature = "ureq"))]
#[tokio::test]
async fn get_file_and_bounded_download_preserve_the_file_path() -> anyhow::Result<()> {
    let server = MockServer::start().await;
    Mock::given(path(format!("/api/bot{TOKEN}/getFile"))).and(body_json(json!({"file_id": "file-1"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok": true, "result": {
            "file_id": "file-1", "file_unique_id": "unique-1", "file_path": "documents/file.txt", "file_size": 7
        }}))).expect(1).mount(&server).await;
    Mock::given(method("GET"))
        .and(path(format!("/api/file/bot{TOKEN}/documents/file.txt")))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(b"content".to_vec()))
        .expect(1)
        .mount(&server)
        .await;

    let bot = Bot::new(
        BotConfig::new(TOKEN)
            .api_url(format!("{}/api", server.uri()))
            .backend(support::backend()),
    )?;
    let mut file = bot.request(GetFile::new("file-1")).await?;
    assert_eq!(bot.download(&file).await?, b"content");

    file.file_path = Some("../escape".into());
    assert!(matches!(
        bot.download(&file).await,
        Err(Error::InvalidParameter { .. })
    ));
    file.file_path = Some("documents/file.txt".into());
    file.file_size = Some(20 * 1024 * 1024 + 1);
    assert!(matches!(
        bot.download(&file).await,
        Err(Error::ResponseTooLarge { .. })
    ));

    server.verify().await;
    Ok(())
}

#[derive(Debug, PartialEq, CallbackData)]
enum C {
    Unit,
    Text(String),
    Open { page: u32 },
    Pair(String, u32),
}

#[test]
fn callback_encoding_is_versioned_stable_and_bounded_by_utf8_bytes() -> anyhow::Result<()> {
    assert_eq!(C::Unit.encode()?, "C:1:Unit:null");
    assert_eq!(C::Open { page: 2 }.encode()?, "C:1:Open:[2]");

    for value in [
        C::Unit,
        C::Text("中文".into()),
        C::Open { page: 2 },
        C::Pair("x".into(), 4),
    ] {
        assert_eq!(C::decode(&value.encode()?)?, Some(value));
    }

    let overhead = "C:1:Text:[\"\"]".len();
    let boundary = C::Text("x".repeat(64 - overhead)).encode()?;
    assert_eq!(boundary.len(), 64);
    assert!(C::Text("x".repeat(65 - overhead)).encode().is_err());
    assert_eq!(C::decode("Other:1:Unit:null")?, None);
    assert!(C::decode("C:2:Unit:null").is_err());
    assert!(C::decode("C:1:Unknown:null").is_err());
    assert!(C::decode("C:1:Open:[\"bad\"]").is_err());
    Ok(())
}

#[cfg(any(feature = "reqwest", feature = "ureq"))]
#[tokio::test]
async fn invalid_buttons_fail_before_network_and_plain_text_is_not_html() -> anyhow::Result<()> {
    let server = MockServer::start().await;
    let bot = Bot::new(
        BotConfig::new(TOKEN)
            .api_url(server.uri())
            .backend(support::backend()),
    )?;
    let keyboard = InlineKeyboard::new().row([InlineButton::callback("bad", "中".repeat(22))]);

    assert!(matches!(
        bot.request(SendMessage::new(42, "text").reply_markup(keyboard))
            .await,
        Err(Error::Encode { .. })
    ));
    assert!(
        server
            .received_requests()
            .await
            .ok_or_else(|| anyhow::anyhow!("请求记录缺失"))?
            .is_empty()
    );
    assert!(
        serde_json::to_value(SendMessage::new(42, "<b>external</b>"))?
            .get("parse_mode")
            .is_none()
    );
    assert_eq!(escape_html("<&>\""), "&lt;&amp;&gt;&quot;");
    assert_eq!(escape_markdown_v2("a_b.[x]\\"), "a\\_b\\.\\[x\\]\\\\");
    Ok(())
}

#[command(description = "开始使用")]
async fn start(_context: Context) -> anyhow::Result<()> {
    Ok(())
}

#[cfg(any(feature = "reqwest", feature = "ureq"))]
#[tokio::test]
async fn command_menu_publication_is_explicit_and_mini_app_buttons_are_typed() -> anyhow::Result<()>
{
    let server = MockServer::start().await;
    Mock::given(path(format!("/bot{TOKEN}/setMyCommands")))
        .and(body_json(
            json!({"commands": [{"command": "start", "description": "开始使用"}]}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok": true, "result": true})))
        .expect(1)
        .mount(&server)
        .await;

    let bot = Bot::new(
        BotConfig::new(TOKEN)
            .api_url(server.uri())
            .backend(support::backend()),
    )?
    .command(start);
    assert!(
        server
            .received_requests()
            .await
            .ok_or_else(|| anyhow::anyhow!("请求记录缺失"))?
            .is_empty()
    );
    bot.publish_commands().await?;

    let keyboard =
        InlineKeyboard::new().row([InlineButton::web_app("打开", "https://example.com/app")]);
    let value = serde_json::to_value(SendMessage::new(42, "Mini App").reply_markup(keyboard))?;
    assert!(value.to_string().contains("web_app"));
    let menu = serde_json::to_value(SetChatMenuButton::new(MenuButton::WebApp {
        text: "打开".into(),
        web_app: WebAppInfo {
            url: "https://example.com/app".into(),
        },
    }))?;
    assert!(menu.to_string().contains("web_app"));

    let update: Update = serde_json::from_value(json!({"update_id": 9, "message": {
        "message_id": 1, "date": 1, "chat": {"id": 42, "type": "private"}, "web_app_data": {"data": "untrusted", "button_text": "打开"}
    }}))?;
    assert_eq!(
        update
            .message
            .and_then(|message| message.web_app_data)
            .map(|data| data.data),
        Some("untrusted".into())
    );

    server.verify().await;
    Ok(())
}

#[derive(Debug, PartialEq, CallbackData)]
#[callback_data(namespace = "pages", version = 2)]
enum VersionedAction {
    Open { page: u32 },
}

#[test]
fn callback_namespace_and_version_can_be_fixed_across_type_renames() -> anyhow::Result<()> {
    let encoded = VersionedAction::Open { page: 2 }.encode()?;

    assert_eq!(encoded, "pages:2:Open:[2]");
    assert_eq!(
        VersionedAction::decode(&encoded)?,
        Some(VersionedAction::Open { page: 2 })
    );
    assert!(VersionedAction::decode("pages:1:Open:[2]").is_err());
    assert_eq!(VersionedAction::namespace(), "pages");
    assert_eq!(VersionedAction::version(), 2);
    Ok(())
}

#[cfg(any(feature = "reqwest", feature = "ureq"))]
#[tokio::test]
async fn oversized_photos_and_invalid_media_fail_before_sending() -> anyhow::Result<()> {
    let server = MockServer::start().await;
    let bot = Bot::new(
        BotConfig::new(TOKEN)
            .api_url(server.uri())
            .backend(support::backend()),
    )?;

    assert!(matches!(
        bot.request(SendPhoto::new(
            42,
            InputFile::bytes("image.jpg", vec![0; 10_000_001])
        ))
        .await,
        Err(Error::FileTooLarge { limit: 10_000_000 })
    ));
    assert!(matches!(
        bot.request(SendDocument::new(42, "")).await,
        Err(Error::InvalidParameter { .. })
    ));
    assert!(matches!(
        bot.request(SendAnimation::new(
            42,
            InputFile::url("file:///tmp/private")
        ))
        .await,
        Err(Error::InvalidParameter { .. })
    ));
    assert!(matches!(
        bot.request(SendPhoto::new(42, "file-id").caption("x".repeat(1025)))
            .await,
        Err(Error::InvalidParameter { .. })
    ));
    assert!(
        server
            .received_requests()
            .await
            .ok_or_else(|| anyhow::anyhow!("请求记录缺失"))?
            .is_empty()
    );
    Ok(())
}

//! 验证根入口的线协议、嵌套附件和类型化事件。

#![cfg_attr(
    not(any(feature = "reqwest", feature = "ureq")),
    allow(dead_code, unused_imports)
)]

#[path = "support/backend.rs"]
mod support;

use std::{
    io,
    pin::Pin,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    task::{Context as TaskContext, Poll as TaskPoll},
};

use jingzhe::*;
use serde::Serialize;
use serde_json::{Value, json};
use tokio::io::AsyncWrite;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_json, body_string_contains, method, path},
};

const TOKEN: &str = "123456:COMPLETE_PROTOCOL";

fn message() -> Value {
    json!({"message_id":7,"date":1,"chat":{"id":42,"type":"private"}})
}

#[test]
fn recursive_rich_text_and_all_input_union_variants_keep_wire_discriminators() -> anyhow::Result<()>
{
    let rich: RichText = vec![
        RichText::from("plain".to_owned()),
        RichTextBold::new(RichTextItalic::new("styled".to_owned())).into(),
    ]
    .into();
    let expected = json!(["plain", {"type":"bold", "text":{"type":"italic", "text":"styled"}}]);
    assert_eq!(serde_json::to_value(&rich)?, expected);
    assert_eq!(serde_json::from_value::<RichText>(expected)?, rich);
    assert!(serde_json::from_value::<RichText>(json!({"type":"bold", "text":17})).is_err());
    assert!(
        serde_json::from_value::<RichTextBold>(json!({"type":"italic", "text":"wrong"})).is_err()
    );
    assert!(
        serde_json::from_value::<ReplyKeyboardRemove>(json!({"remove_keyboard":false})).is_err()
    );

    let venue: InputMessageContent = serde_json::from_value(json!({
        "latitude":1.5,"longitude":2.5,"title":"venue","address":"address"
    }))?;
    assert!(matches!(
        venue,
        InputMessageContent::InputVenueMessageContent(_)
    ));

    let inaccessible: MaybeInaccessibleMessage = serde_json::from_value(json!({
        "message_id":7,"date":0,"chat":{"id":42,"type":"private"}
    }))?;
    assert!(matches!(
        inaccessible,
        MaybeInaccessibleMessage::InaccessibleMessage(_)
    ));
    Ok(())
}

#[test]
fn http_webhook_requires_explicit_local_opt_in() -> anyhow::Result<()> {
    let webhook = SetWebhook::new("http://127.0.0.1:8081/webhook").secret_token("secret");
    assert!(webhook.validate().is_err());

    let webhook = webhook.allow_http();
    webhook.validate()?;
    let encoded = serde_json::to_value(webhook)?;
    assert!(encoded.get("allow_http").is_none());

    SetWebhook::new("https://example.com/webhook")
        .allow_http()
        .validate()?;
    Ok(())
}

#[cfg(any(feature = "reqwest", feature = "ureq"))]
#[tokio::test]
async fn albums_use_distinct_references_for_media_thumbnails_and_covers() -> anyhow::Result<()> {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path(format!("/bot{TOKEN}/sendMediaGroup")))
        .and(body_string_contains(r#""media":"attach://file_0""#))
        .and(body_string_contains(r#""media":"attach://file_1""#))
        .and(body_string_contains(r#""thumbnail":"attach://file_2""#))
        .and(body_string_contains(r#""cover":"attach://file_3""#))
        .and(body_string_contains("filename=\"photo.jpg\""))
        .and(body_string_contains("filename=\"video.mp4\""))
        .and(body_string_contains("filename=\"thumb.jpg\""))
        .and(body_string_contains("filename=\"cover.jpg\""))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({"ok":true,"result":[message(),message()]})),
        )
        .expect(1)
        .mount(&server)
        .await;
    let bot = Bot::new(
        BotConfig::new(TOKEN)
            .api_url(server.uri())
            .backend(support::backend()),
    )?;
    let media = vec![
        InputMediaPhoto::new(InputFile::bytes("photo.jpg", b"photo".to_vec())).into(),
        InputMediaVideo::new(InputFile::bytes("video.mp4", b"video".to_vec()))
            .thumbnail(InputFile::bytes("thumb.jpg", b"thumbnail".to_vec()))
            .cover(InputFile::bytes("cover.jpg", b"cover".to_vec()))
            .into(),
    ];
    let result = bot.request(SendMediaGroup::new(42, media)).await?;
    assert_eq!(result.len(), 2);
    server.verify().await;
    Ok(())
}

#[cfg(any(feature = "reqwest", feature = "ureq"))]
#[tokio::test]
async fn rich_messages_upload_nested_media_and_webhooks_upload_certificates() -> anyhow::Result<()>
{
    let server = MockServer::start().await;
    Mock::given(path(format!("/bot{TOKEN}/sendRichMessage")))
        .and(body_string_contains(r#""animation":{"media":"attach://file_0","thumbnail":"attach://file_1","type":"animation"}"#))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok":true,"result":message()})))
        .expect(1).mount(&server).await;
    Mock::given(path(format!("/bot{TOKEN}/setWebhook")))
        .and(body_string_contains("name=\"certificate\""))
        .and(body_string_contains("attach://file_0"))
        .and(body_string_contains("filename=\"public.pem\""))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok":true,"result":true})))
        .expect(1)
        .mount(&server)
        .await;
    let bot = Bot::new(
        BotConfig::new(TOKEN)
            .api_url(server.uri())
            .backend(support::backend()),
    )?;
    let animation = InputMediaAnimation::new(InputFile::bytes("animation.mp4", vec![1, 2]))
        .thumbnail(InputFile::bytes("thumb.jpg", vec![3, 4]));
    let rich = InputRichMessage::new().blocks(vec![InputRichBlockAnimation::new(animation).into()]);
    bot.request(SendRichMessage::new(42, rich)).await?;
    bot.request(
        SetWebhook::new("https://example.com/webhook")
            .certificate(InputFile::bytes(
                "public.pem",
                b"PUBLIC CERTIFICATE".to_vec(),
            ))
            .secret_token("secret"),
    )
    .await?;
    server.verify().await;
    Ok(())
}

#[cfg(any(feature = "reqwest", feature = "ureq"))]
#[tokio::test]
async fn inline_mode_payments_and_settings_use_complete_parameters() -> anyhow::Result<()> {
    let server = MockServer::start().await;
    Mock::given(path(format!("/bot{TOKEN}/answerInlineQuery")))
        .and(body_json(json!({"inline_query_id":"query", "results":[{"type":"article", "id":"1", "title":"title", "input_message_content":{"message_text":"reply"}}],"is_personal":true,"next_offset":"next"})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok":true,"result":true})))
        .expect(1).mount(&server).await;
    Mock::given(path(format!("/bot{TOKEN}/createInvoiceLink")))
        .and(body_json(json!({"title":"subscription","description":"monthly","payload":"order-1","currency":"XTR","prices":[{"label":"month","amount":100}],"subscription_period":2592000})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok":true,"result":"https://t.me/$test-invoice"})))
        .expect(1).mount(&server).await;
    Mock::given(path(format!("/bot{TOKEN}/setMySettings")))
        .and(body_json(
            json!({"has_topic_sidebar":true,"callback_query_mode":"inline"}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok":true,"result":true})))
        .expect(1)
        .mount(&server)
        .await;
    let bot = Bot::new(
        BotConfig::new(TOKEN)
            .api_url(server.uri())
            .backend(support::backend()),
    )?;
    let result = InlineQueryResultArticle::new("1", "title", InputTextMessageContent::new("reply"));
    bot.request(
        AnswerInlineQuery::new("query", vec![result.into()])
            .is_personal(true)
            .next_offset("next"),
    )
    .await?;
    assert_eq!(
        bot.request(
            CreateInvoiceLink::new(
                "subscription",
                "monthly",
                "order-1",
                "XTR",
                vec![LabeledPrice::new("month", 100)]
            )
            .subscription_period(2592000)
        )
        .await?,
        "https://t.me/$test-invoice"
    );
    bot.request(
        SetMySettings::new()
            .has_topic_sidebar(true)
            .callback_query_mode("inline"),
    )
    .await?;
    server.verify().await;
    Ok(())
}

#[cfg(any(feature = "reqwest", feature = "ureq"))]
#[tokio::test]
async fn complete_updates_reach_typed_handlers_and_keep_unknown_fields() -> anyhow::Result<()> {
    let calls = Arc::new(AtomicUsize::new(0));
    let bot =
        Bot::new(BotConfig::new(TOKEN).backend(support::backend()))?.on_event("inline_query", {
            let calls = calls.clone();
            move |context: Context, query: InlineQuery| {
                let calls = calls.clone();
                async move {
                    assert_eq!(query.query, "search");
                    assert_eq!(query.extra.get("future_query"), Some(&json!(true)));
                    assert!(context.chat().is_none());
                    assert!(context.event().inline_query.is_some());
                    calls.fetch_add(1, Ordering::SeqCst);
                    Ok::<_, anyhow::Error>(())
                }
            }
        });
    let update: Update = serde_json::from_value(
        json!({"update_id":9,"future_update":42,"inline_query":{"id":"query","from":{"id":1,"is_bot":false,"first_name":"test"},"query":"search","offset":"","future_query":true}}),
    )?;
    assert_eq!(update.extra.get("future_update"), Some(&json!(42)));
    bot.process_update(update).await?;
    assert_eq!(calls.load(Ordering::SeqCst), 1);

    let bot = Bot::new(BotConfig::new(TOKEN).backend(support::backend()))?
        .on_event("inline_query", |_: Context, _: Poll| async {
            Ok::<_, anyhow::Error>(())
        });
    let update: Update = serde_json::from_value(
        json!({"update_id":10,"inline_query":{"id":"query","from":{"id":1,"is_bot":false,"first_name":"test"},"query":"search","offset":""}}),
    )?;
    let error = bot
        .process_update(update)
        .await
        .err()
        .ok_or_else(|| anyhow::anyhow!("事件类型不匹配却未返回错误"))?;
    assert_eq!(error.update_id(), 10);
    assert!(error.to_string().contains("inline_query"));
    Ok(())
}

#[derive(Serialize)]
struct InvalidAttachment {
    media: InputFile,
}

impl Request for InvalidAttachment {
    type Response = bool;
    const METHOD: Method = Method::SendPhoto;
    fn attachments(&self) -> Vec<Attachment<'_>> {
        vec![Attachment::at("/missing", &self.media)]
    }
}

#[cfg(any(feature = "reqwest", feature = "ureq"))]
#[tokio::test]
async fn file_limits_apply_before_network_to_nested_photos_and_thumbnails() -> anyhow::Result<()> {
    let server = MockServer::start().await;
    let bot = Bot::new(
        BotConfig::new(TOKEN)
            .api_url(server.uri())
            .backend(support::backend()),
    )?
    .file_limits(64, 64)?;
    let invalid = InvalidAttachment {
        media: InputFile::bytes("file.jpg", vec![1]),
    };
    assert!(matches!(
        bot.request(invalid).await,
        Err(Error::InvalidParameter { .. })
    ));
    let request = SendMediaGroup::new(
        42,
        vec![
            InputMediaPhoto::new(InputFile::bytes("large.jpg", vec![0; 65])).into(),
            InputMediaPhoto::new("existing-photo").into(),
        ],
    );
    assert!(matches!(
        bot.request(request).await,
        Err(Error::FileTooLarge { limit: 64 })
    ));
    assert!(matches!(
        bot.request(
            SendVideo::new(42, InputFile::bytes("small.mp4", vec![0; 1]))
                .thumbnail(InputFile::bytes("large.jpg", vec![0; 65]))
        )
        .await,
        Err(Error::FileTooLarge { limit: 64 })
    ));
    assert!(
        server
            .received_requests()
            .await
            .ok_or_else(|| anyhow::anyhow!("request log missing"))?
            .is_empty()
    );
    assert!(
        Bot::new(BotConfig::new(TOKEN).backend(support::backend()))?
            .file_limits(0, 1)
            .is_err()
    );
    Ok(())
}

struct BrokenWriter;

impl AsyncWrite for BrokenWriter {
    fn poll_write(
        self: Pin<&mut Self>,
        _: &mut TaskContext<'_>,
        _: &[u8],
    ) -> TaskPoll<io::Result<usize>> {
        TaskPoll::Ready(Err(io::Error::other("destination unavailable")))
    }
    fn poll_flush(self: Pin<&mut Self>, _: &mut TaskContext<'_>) -> TaskPoll<io::Result<()>> {
        TaskPoll::Ready(Ok(()))
    }
    fn poll_shutdown(self: Pin<&mut Self>, _: &mut TaskContext<'_>) -> TaskPoll<io::Result<()>> {
        TaskPoll::Ready(Ok(()))
    }
}

#[cfg(any(feature = "reqwest", feature = "ureq"))]
#[tokio::test]
async fn streaming_download_uses_complete_file_metadata_and_propagates_destination_errors()
-> anyhow::Result<()> {
    let server = MockServer::start().await;
    Mock::given(path(format!("/file/bot{TOKEN}/documents/file.txt")))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(b"content".to_vec()))
        .expect(2)
        .mount(&server)
        .await;
    let bot = Bot::new(
        BotConfig::new(TOKEN)
            .api_url(server.uri())
            .backend(support::backend()),
    )?;
    let file = File::new("id", "unique")
        .file_path("documents/file.txt")
        .file_size(7);
    let mut output = Vec::new();
    assert_eq!(bot.download_to(&file, &mut output).await?, 7);
    assert_eq!(output, b"content");
    let error = bot
        .download_to(&file, &mut BrokenWriter)
        .await
        .err()
        .ok_or_else(|| anyhow::anyhow!("write failure was swallowed"))?;
    assert!(error.to_string().contains("destination unavailable"));
    server.verify().await;
    Ok(())
}

#[test]
fn request_debug_never_exposes_sensitive_payloads() {
    assert!(
        !format!(
            "{:?}",
            SetWebhook::new("https://example.com").secret_token("private-secret")
        )
        .contains("private-secret")
    );
    assert!(!format!("{:?}", ReplaceManagedBotToken::new(42)).contains("42"));
}

#[test]
fn inline_button_actions_use_the_shared_keyboard_model() -> anyhow::Result<()> {
    let cases = [
        (
            InlineButton::login_url("登录", LoginUrl::new("https://example.com/login")),
            json!({"text":"登录","login_url":{"url":"https://example.com/login"}}),
        ),
        (
            InlineButton::switch_inline_query("查找", "query"),
            json!({"text":"查找","switch_inline_query":"query"}),
        ),
        (
            InlineButton::switch_inline_query_current_chat("查找", "query"),
            json!({"text":"查找","switch_inline_query_current_chat":"query"}),
        ),
        (
            InlineButton::switch_inline_query_chosen_chat(
                "查找",
                SwitchInlineQueryChosenChat::new().allow_user_chats(true),
            ),
            json!({"text":"查找","switch_inline_query_chosen_chat":{"allow_user_chats":true}}),
        ),
        (
            InlineButton::copy_text("复制", CopyTextButton::new("content")),
            json!({"text":"复制","copy_text":{"text":"content"}}),
        ),
        (
            InlineButton::game("游戏"),
            json!({"text":"游戏","callback_game":{}}),
        ),
        (InlineButton::pay("支付"), json!({"text":"支付","pay":true})),
        (
            InlineButton::disabled("禁用", DisabledButton::new()),
            json!({"text":"禁用","disabled":{}}),
        ),
    ];

    for (button, expected) in cases {
        assert_eq!(serde_json::to_value(&button)?, expected);
        assert_eq!(serde_json::from_value::<InlineButton>(expected)?, button);
    }
    assert!(
        serde_json::from_value::<InlineButton>(
            json!({"text":"无效","url":"https://example.com","callback_data":"help"})
        )
        .is_err()
    );
    Ok(())
}

#[cfg(any(feature = "reqwest", feature = "ureq"))]
#[tokio::test]
async fn rich_content_and_invalid_albums_fail_before_sending() -> anyhow::Result<()> {
    let server = MockServer::start().await;
    let bot = Bot::new(
        BotConfig::new(TOKEN)
            .api_url(server.uri())
            .backend(support::backend()),
    )?;
    let rich = InputRichMessage::new().html("<p>old</p>").markdown("new");
    assert_eq!(serde_json::to_value(&rich)?, json!({"markdown":"new"}));

    assert!(matches!(
        bot.request(SendRichMessage::new(42, InputRichMessage::new()))
            .await,
        Err(Error::InvalidParameter { .. })
    ));
    assert!(matches!(
        bot.request(SendMediaGroup::new(
            42,
            vec![InputMediaPhoto::new("photo").into()]
        ))
        .await,
        Err(Error::InvalidParameter { .. })
    ));
    assert!(matches!(
        bot.request(SendMediaGroup::new(
            42,
            vec![
                InputMediaAudio::new("audio").into(),
                InputMediaPhoto::new("photo").into()
            ]
        ))
        .await,
        Err(Error::InvalidParameter { .. })
    ));
    assert!(
        server
            .received_requests()
            .await
            .ok_or_else(|| anyhow::anyhow!("缺少请求记录"))?
            .is_empty()
    );
    Ok(())
}

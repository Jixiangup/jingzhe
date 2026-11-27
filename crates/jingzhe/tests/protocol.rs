//! End-to-end wire contracts for the complete protocol, attachments and typed events.

use std::{
    io,
    pin::Pin,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    task::{Context as TaskContext, Poll},
};

use jingzhe::{Attachment, Bot, Context, Error, InputFile, Method, Request, Update, api};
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
    let rich: api::RichText = vec![
        api::RichText::from("plain".to_owned()),
        api::RichTextBold::new(api::RichTextItalic::new("styled".to_owned())).into(),
    ]
    .into();
    let expected = json!(["plain", {"type":"bold", "text":{"type":"italic", "text":"styled"}}]);
    assert_eq!(serde_json::to_value(&rich)?, expected);
    assert_eq!(serde_json::from_value::<api::RichText>(expected)?, rich);
    assert!(serde_json::from_value::<api::RichText>(json!({"type":"bold", "text":17})).is_err());
    assert!(
        serde_json::from_value::<api::RichTextBold>(json!({"type":"italic", "text":"wrong"}))
            .is_err()
    );
    assert!(
        serde_json::from_value::<api::ReplyKeyboardRemove>(json!({"remove_keyboard":false}))
            .is_err()
    );
    assert!(serde_json::from_value::<api::True>(json!(false)).is_err());

    let venue: api::InputMessageContent = serde_json::from_value(json!({
        "latitude":1.5,"longitude":2.5,"title":"venue","address":"address"
    }))?;
    assert!(matches!(
        venue,
        api::InputMessageContent::InputVenueMessageContent(_)
    ));

    let inaccessible: api::MaybeInaccessibleMessage = serde_json::from_value(json!({
        "message_id":7,"date":0,"chat":{"id":42,"type":"private"}
    }))?;
    assert!(matches!(
        inaccessible,
        api::MaybeInaccessibleMessage::InaccessibleMessage(_)
    ));
    Ok(())
}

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
    let bot = Bot::with_api_url(TOKEN, &server.uri())?;
    let media = vec![
        api::InputMediaPhoto::new(InputFile::bytes("photo.jpg", b"photo".to_vec())).into(),
        api::InputMediaVideo::new(InputFile::bytes("video.mp4", b"video".to_vec()))
            .thumbnail(InputFile::bytes("thumb.jpg", b"thumbnail".to_vec()))
            .cover(InputFile::bytes("cover.jpg", b"cover".to_vec()))
            .into(),
    ];
    let result = bot.request(api::SendMediaGroup::new(42, media)).await?;
    assert_eq!(result.len(), 2);
    server.verify().await;
    Ok(())
}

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
    let bot = Bot::with_api_url(TOKEN, &server.uri())?;
    let animation = api::InputMediaAnimation::new(InputFile::bytes("animation.mp4", vec![1, 2]))
        .thumbnail(InputFile::bytes("thumb.jpg", vec![3, 4]));
    let rich = api::InputRichMessage::new()
        .blocks(vec![api::InputRichBlockAnimation::new(animation).into()]);
    bot.request(api::SendRichMessage::new(rich).chat_id(42))
        .await?;
    bot.request(
        api::SetWebhook::new("https://example.com/webhook")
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
    let bot = Bot::with_api_url(TOKEN, &server.uri())?;
    let result = api::InlineQueryResultArticle::new(
        "1",
        "title",
        api::InputTextMessageContent::new("reply"),
    );
    bot.request(
        api::AnswerInlineQuery::new("query", vec![result.into()])
            .is_personal(true)
            .next_offset("next"),
    )
    .await?;
    assert_eq!(
        bot.request(
            api::CreateInvoiceLink::new(
                "subscription",
                "monthly",
                "order-1",
                "XTR",
                vec![api::LabeledPrice::new("month", 100)]
            )
            .subscription_period(2592000)
        )
        .await?,
        "https://t.me/$test-invoice"
    );
    bot.request(
        api::SetMySettings::new()
            .has_topic_sidebar(true)
            .callback_query_mode("inline"),
    )
    .await?;
    server.verify().await;
    Ok(())
}

#[tokio::test]
async fn complete_updates_reach_typed_handlers_and_keep_unknown_fields() -> anyhow::Result<()> {
    let calls = Arc::new(AtomicUsize::new(0));
    let bot = Bot::new(TOKEN)?.on_event("inline_query", {
        let calls = calls.clone();
        move |context: Context, query: api::InlineQuery| {
            let calls = calls.clone();
            async move {
                assert_eq!(query.query, "search");
                assert_eq!(query.extra.get("future_query"), Some(&json!(true)));
                assert!(context.chat().is_none());
                assert!(context.api_event()?.inline_query.is_some());
                calls.fetch_add(1, Ordering::SeqCst);
                Ok::<_, anyhow::Error>(())
            }
        }
    });
    let update: api::Update = serde_json::from_value(
        json!({"update_id":9,"future_update":42,"inline_query":{"id":"query","from":{"id":1,"is_bot":false,"first_name":"test"},"query":"search","offset":"","future_query":true}}),
    )?;
    assert_eq!(update.extra.get("future_update"), Some(&json!(42)));
    bot.process_api_update(update).await?;
    assert_eq!(calls.load(Ordering::SeqCst), 1);

    let bot = Bot::new(TOKEN)?.on_event("inline_query", |_: Context, _: api::Poll| async {
        Ok::<_, anyhow::Error>(())
    });
    let update: Update =
        serde_json::from_value(json!({"update_id":10,"inline_query":{"id":"query"}}))?;
    let error = bot
        .process_update(update)
        .await
        .err()
        .ok_or_else(|| anyhow::anyhow!("wrong event type was accepted"))?;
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

#[tokio::test]
async fn file_limits_apply_before_network_to_nested_photos_and_thumbnails() -> anyhow::Result<()> {
    let server = MockServer::start().await;
    let bot = Bot::with_api_url(TOKEN, &server.uri())?.file_limits(64, 64)?;
    let invalid = InvalidAttachment {
        media: InputFile::bytes("file.jpg", vec![1]),
    };
    assert!(matches!(
        bot.request(invalid).await,
        Err(Error::InvalidParameter { .. })
    ));
    let request = api::SendMediaGroup::new(
        42,
        vec![api::InputMediaPhoto::new(InputFile::bytes("large.jpg", vec![0; 65])).into()],
    );
    assert!(matches!(
        bot.request(request).await,
        Err(Error::FileTooLarge { limit: 64 })
    ));
    assert!(matches!(
        bot.request(
            api::SendVideo::new(InputFile::bytes("small.mp4", vec![0; 1]))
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
    assert!(Bot::new(TOKEN)?.file_limits(0, 1).is_err());
    Ok(())
}

struct BrokenWriter;

impl AsyncWrite for BrokenWriter {
    fn poll_write(
        self: Pin<&mut Self>,
        _: &mut TaskContext<'_>,
        _: &[u8],
    ) -> Poll<io::Result<usize>> {
        Poll::Ready(Err(io::Error::other("destination unavailable")))
    }
    fn poll_flush(self: Pin<&mut Self>, _: &mut TaskContext<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
    }
    fn poll_shutdown(self: Pin<&mut Self>, _: &mut TaskContext<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
    }
}

#[tokio::test]
async fn streaming_download_uses_complete_file_metadata_and_propagates_destination_errors()
-> anyhow::Result<()> {
    let server = MockServer::start().await;
    Mock::given(path(format!("/file/bot{TOKEN}/documents/file.txt")))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(b"content".to_vec()))
        .expect(2)
        .mount(&server)
        .await;
    let bot = Bot::with_api_url(TOKEN, &server.uri())?;
    let file = api::File::new("id", "unique")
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
            api::SetWebhook::new("https://example.com").secret_token("private-secret")
        )
        .contains("private-secret")
    );
    assert!(!format!("{:?}", api::ReplaceManagedBotToken::new(42)).contains("42"));
}

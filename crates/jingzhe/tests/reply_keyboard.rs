//! 验证回复键盘、按钮互斥、客户端回复提示及 JSON/multipart 请求。

#![cfg_attr(
    not(any(feature = "reqwest", feature = "ureq")),
    allow(dead_code, unused_imports)
)]

#[path = "support/backend.rs"]
mod support;

use jingzhe::{
    Bot, BotConfig, ChatAdministratorRights, EditMessageText, Error, ForceReply, InlineButton,
    InlineKeyboard, InputFile, KeyboardButton, KeyboardButtonPollType, KeyboardButtonRequestChat,
    KeyboardButtonRequestManagedBot, KeyboardButtonRequestUsers, KeyboardButtonStyle,
    ReplyKeyboardMarkup, ReplyKeyboardRemove, ReplyMarkup, SendAnimation, SendDocument,
    SendMessage, SendPhoto,
};
use serde_json::{Value, json};
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_json, body_string_contains, method, path},
};

const TOKEN: &str = "123456:KEYBOARD_TEST";

fn response() -> anyhow::Result<ResponseTemplate> {
    let update: Value = serde_json::from_str(include_str!("fixtures/update.json"))?;
    Ok(ResponseTemplate::new(200)
        .set_body_json(json!({"ok": true, "result": update.get("message")})))
}

#[test]
fn all_reply_keyboard_options_match_official_json_without_an_enum_tag() -> anyhow::Result<()> {
    let keyboard = ReplyKeyboardMarkup::new()
        .row(["帮助", "设置"])
        .row([
            KeyboardButton::request_contact("分享联系方式"),
            KeyboardButton::request_location("分享位置"),
        ])
        .is_persistent(true)
        .resize_keyboard(true)
        .one_time_keyboard(false)
        .input_field_placeholder("请选择操作")
        .selective(false)
        .force_reply(true);

    let request = SendMessage::new(42, "菜单").reply_markup(keyboard);
    assert_eq!(
        serde_json::to_value(request)?,
        json!({
            "chat_id": 42,
            "text": "菜单",
            "reply_markup": {
                "keyboard": [
                    [{"text": "帮助"}, {"text": "设置"}],
                    [{"text": "分享联系方式", "request_contact": true}, {"text": "分享位置", "request_location": true}]
                ],
                "is_persistent": true,
                "resize_keyboard": true,
                "one_time_keyboard": false,
                "input_field_placeholder": "请选择操作",
                "selective": false,
                "force_reply": true
            }
        })
    );

    assert_eq!(
        serde_json::to_value(ReplyKeyboardMarkup::new().row([String::from("文本")]))?,
        json!({"keyboard": [[{"text": "文本"}]]})
    );
    Ok(())
}

#[test]
fn button_actions_are_mutually_exclusive_and_optional_fields_are_omitted() -> anyhow::Result<()> {
    for (button, expected) in [
        (KeyboardButton::new("text"), json!({"text": "text"})),
        (
            KeyboardButton::request_contact("contact"),
            json!({"text": "contact", "request_contact": true}),
        ),
        (
            KeyboardButton::request_location("location"),
            json!({"text": "location", "request_location": true}),
        ),
        (
            KeyboardButton::request_poll("poll", KeyboardButtonPollType::any()),
            json!({"text": "poll", "request_poll": {}}),
        ),
        (
            KeyboardButton::request_poll("quiz", KeyboardButtonPollType::quiz()),
            json!({"text": "quiz", "request_poll": {"type": "quiz"}}),
        ),
        (
            KeyboardButton::request_poll("regular", KeyboardButtonPollType::regular()),
            json!({"text": "regular", "request_poll": {"type": "regular"}}),
        ),
        (
            KeyboardButton::web_app("app", "https://example.com/app"),
            json!({"text": "app", "web_app": {"url": "https://example.com/app"}}),
        ),
    ] {
        assert_eq!(serde_json::to_value(button)?, expected);
    }

    for (style, expected) in [
        (KeyboardButtonStyle::Danger, "danger"),
        (KeyboardButtonStyle::Success, "success"),
        (KeyboardButtonStyle::Primary, "primary"),
    ] {
        assert_eq!(
            serde_json::to_value(
                KeyboardButton::new("menu")
                    .style(style)
                    .icon_custom_emoji_id("emoji-id")
            )?,
            json!({"text": "menu", "style": expected, "icon_custom_emoji_id": "emoji-id"})
        );
    }
    Ok(())
}

#[test]
fn selection_requests_encode_their_full_options() -> anyhow::Result<()> {
    let users = KeyboardButtonRequestUsers::new(-1)
        .user_is_bot(false)
        .user_is_premium(true)
        .max_quantity(10)
        .request_name(true)
        .request_username(true)
        .request_photo(false);
    let chat = KeyboardButtonRequestChat::new(2, false)
        .chat_is_forum(true)
        .chat_has_username(false)
        .chat_is_created(true)
        .user_administrator_rights(ChatAdministratorRights {
            can_manage_chat: true,
            ..Default::default()
        })
        .bot_administrator_rights(ChatAdministratorRights {
            can_manage_chat: true,
            ..Default::default()
        })
        .bot_is_member(true)
        .request_title(true)
        .request_username(false)
        .request_photo(true);
    let managed = KeyboardButtonRequestManagedBot::new(3)
        .suggested_name("惊蛰")
        .suggested_username("jingzhe_test_bot");

    let keyboard = ReplyKeyboardMarkup::new().row([
        KeyboardButton::request_users("users", users),
        KeyboardButton::request_chat("chat", chat),
        KeyboardButton::request_managed_bot("bot", managed),
    ]);
    assert_eq!(
        serde_json::to_value(keyboard)?,
        json!({"keyboard": [[
            {"text": "users", "request_users": {"request_id": -1, "user_is_bot": false, "user_is_premium": true, "max_quantity": 10, "request_name": true, "request_username": true, "request_photo": false}},
            {"text": "chat", "request_chat": {"request_id": 2, "chat_is_channel": false, "chat_is_forum": true, "chat_has_username": false, "chat_is_created": true, "user_administrator_rights": {"is_anonymous":false,"can_manage_chat":true,"can_delete_messages":false,"can_manage_video_chats":false,"can_restrict_members":false,"can_promote_members":false,"can_change_info":false,"can_invite_users":false,"can_post_stories":false,"can_edit_stories":false,"can_delete_stories":false,"can_send_welcome_messages":false}, "bot_administrator_rights": {"is_anonymous":false,"can_manage_chat":true,"can_delete_messages":false,"can_manage_video_chats":false,"can_restrict_members":false,"can_promote_members":false,"can_change_info":false,"can_invite_users":false,"can_post_stories":false,"can_edit_stories":false,"can_delete_stories":false,"can_send_welcome_messages":false}, "bot_is_member": true, "request_title": true, "request_username": false, "request_photo": true}},
            {"text": "bot", "request_managed_bot": {"request_id": 3, "suggested_name": "惊蛰", "suggested_username": "jingzhe_test_bot"}}
        ]]})
    );
    Ok(())
}

#[test]
fn remove_and_force_reply_keep_required_true_flags() -> anyhow::Result<()> {
    assert_eq!(
        serde_json::to_value(ReplyKeyboardRemove::default())?,
        json!({"remove_keyboard": true})
    );
    assert_eq!(
        serde_json::to_value(ReplyKeyboardRemove::new().selective(true))?,
        json!({"remove_keyboard": true, "selective": true})
    );
    assert_eq!(
        serde_json::to_value(ForceReply::default())?,
        json!({"force_reply": true})
    );
    assert_eq!(
        serde_json::to_value(
            ForceReply::new()
                .selective(false)
                .input_field_placeholder("请回复")
        )?,
        json!({"force_reply": true, "selective": false, "input_field_placeholder": "请回复"})
    );

    let keyboard = InlineKeyboard::new().row([InlineButton::callback("help", "help")]);
    assert_eq!(
        serde_json::to_value(SendMessage::new(42, "inline").reply_markup(keyboard))?,
        json!({"chat_id": 42, "text": "inline", "reply_markup": {"inline_keyboard": [[{"text": "help", "callback_data": "help"}]]}})
    );
    assert_eq!(
        serde_json::to_value(
            EditMessageText::new(42, 7, "edited").reply_markup(InlineKeyboard::new())
        )?,
        json!({"chat_id": 42, "message_id": 7, "text": "edited", "reply_markup": {"inline_keyboard": []}})
    );
    Ok(())
}

#[test]
fn placeholder_boundaries_count_unicode_characters_not_utf8_bytes() -> anyhow::Result<()> {
    for count in [1, 64] {
        let text = "中".repeat(count);
        serde_json::to_value(
            ReplyKeyboardMarkup::new()
                .row(["ok"])
                .input_field_placeholder(&text),
        )?;
        serde_json::to_value(ForceReply::new().input_field_placeholder(text))?;
    }

    for count in [0, 65] {
        assert!(
            serde_json::to_value(
                ReplyKeyboardMarkup::new()
                    .row(["ok"])
                    .input_field_placeholder("中".repeat(count))
            )
            .is_err()
        );
        assert!(
            serde_json::to_value(ForceReply::new().input_field_placeholder("中".repeat(count)))
                .is_err()
        );
    }
    Ok(())
}

#[cfg(any(feature = "reqwest", feature = "ureq"))]
#[tokio::test]
async fn all_markup_variants_are_sent_by_message_and_media_requests() -> anyhow::Result<()> {
    let server = MockServer::start().await;
    let bot = Bot::new(
        BotConfig::new(TOKEN)
            .api_url(server.uri())
            .backend(support::backend()),
    )?;
    let markups: Vec<ReplyMarkup> = vec![
        ReplyKeyboardMarkup::new().row(["menu"]).into(),
        ReplyKeyboardRemove::new().into(),
        ForceReply::new().into(),
        InlineKeyboard::new()
            .row([InlineButton::callback("callback", "raw")])
            .into(),
    ];

    for markup in markups {
        let value = serde_json::to_value(&markup)?;
        for (name, file_field) in [
            ("sendMessage", "text"),
            ("sendPhoto", "photo"),
            ("sendDocument", "document"),
            ("sendAnimation", "animation"),
        ] {
            let mut body = json!({"chat_id": 42, "reply_markup": value});
            body.as_object_mut()
                .ok_or_else(|| anyhow::anyhow!("测试对象缺失"))?
                .insert(file_field.into(), "value".into());
            Mock::given(method("POST"))
                .and(path(format!("/bot{TOKEN}/{name}")))
                .and(body_json(body))
                .respond_with(response()?)
                .expect(1)
                .mount(&server)
                .await;
        }

        let message = SendMessage::new(42, "value").reply_markup(markup);
        let keyboard: Value = serde_json::to_value(&message)?;
        bot.request(message).await?;

        let make_markup = || -> ReplyMarkup {
            if value.get("keyboard").is_some() {
                ReplyKeyboardMarkup::new().row(["menu"]).into()
            } else if value.get("remove_keyboard").is_some() {
                ReplyKeyboardRemove::new().into()
            } else if value.get("force_reply").is_some() {
                ForceReply::new().into()
            } else {
                InlineKeyboard::new()
                    .row([InlineButton::callback("callback", "raw")])
                    .into()
            }
        };
        assert_eq!(keyboard.get("reply_markup"), Some(&value));
        bot.request(SendPhoto::new(42, "value").reply_markup(make_markup()))
            .await?;
        bot.request(SendDocument::new(42, "value").reply_markup(make_markup()))
            .await?;
        bot.request(SendAnimation::new(42, "value").reply_markup(make_markup()))
            .await?;
    }

    server.verify().await;
    Ok(())
}

#[cfg(any(feature = "reqwest", feature = "ureq"))]
#[tokio::test]
async fn multipart_media_carries_the_reply_markup_as_json() -> anyhow::Result<()> {
    let server = MockServer::start().await;
    Mock::given(path(format!("/bot{TOKEN}/sendDocument")))
        .and(body_string_contains("name=\"reply_markup\""))
        .and(body_string_contains(
            "{\"keyboard\":[[{\"text\":\"menu\"}]],\"resize_keyboard\":true}",
        ))
        .and(body_string_contains("filename=\"note.txt\""))
        .respond_with(response()?)
        .expect(1)
        .mount(&server)
        .await;

    let bot = Bot::new(
        BotConfig::new(TOKEN)
            .api_url(server.uri())
            .backend(support::backend()),
    )?;
    bot.request(
        SendDocument::new(42, InputFile::bytes("note.txt", b"content".to_vec())).reply_markup(
            ReplyKeyboardMarkup::new()
                .row(["menu"])
                .resize_keyboard(true),
        ),
    )
    .await?;

    server.verify().await;
    Ok(())
}

#[cfg(any(feature = "reqwest", feature = "ureq"))]
#[tokio::test]
async fn invalid_keyboards_are_returned_as_errors_before_network_io() -> anyhow::Result<()> {
    let server = MockServer::start().await;
    let bot = Bot::new(
        BotConfig::new(TOKEN)
            .api_url(server.uri())
            .backend(support::backend()),
    )?;
    assert!(serde_json::from_value::<ChatAdministratorRights>(json!(true)).is_err());
    let invalid: Vec<ReplyMarkup> = vec![
        ReplyKeyboardMarkup::new().into(),
        ReplyKeyboardMarkup::new()
            .row(Vec::<KeyboardButton>::new())
            .into(),
        ReplyKeyboardMarkup::new().row([""]).into(),
        ReplyKeyboardMarkup::new()
            .row(["ok"])
            .input_field_placeholder("")
            .into(),
        ForceReply::new()
            .input_field_placeholder("x".repeat(65))
            .into(),
        ReplyKeyboardMarkup::new()
            .row([KeyboardButton::web_app("bad", "https://")])
            .into(),
        ReplyKeyboardMarkup::new()
            .row([KeyboardButton::web_app("bad", "http://example.com")])
            .into(),
        ReplyKeyboardMarkup::new()
            .row([KeyboardButton::request_users(
                "bad",
                KeyboardButtonRequestUsers::new(1).max_quantity(0),
            )])
            .into(),
        ReplyKeyboardMarkup::new()
            .row([KeyboardButton::request_users(
                "bad",
                KeyboardButtonRequestUsers::new(1).max_quantity(11),
            )])
            .into(),
        ReplyKeyboardMarkup::new()
            .row([
                KeyboardButton::request_users("users", KeyboardButtonRequestUsers::new(1)),
                KeyboardButton::request_chat("chat", KeyboardButtonRequestChat::new(1, true)),
            ])
            .into(),
    ];

    for markup in invalid {
        let error = bot
            .request(SendMessage::new(42, "invalid").reply_markup(markup))
            .await
            .err()
            .ok_or_else(|| anyhow::anyhow!("无效键盘未被拒绝"))?;
        assert!(matches!(error, Error::Encode { .. }), "{error}");
    }

    assert!(
        server
            .received_requests()
            .await
            .ok_or_else(|| anyhow::anyhow!("请求记录缺失"))?
            .is_empty()
    );
    Ok(())
}

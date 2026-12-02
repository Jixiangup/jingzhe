//! 使用虚构更新验证状态共享、命令消费、回调提取和回复语义。

#![cfg(any(feature = "reqwest", feature = "ureq"))]

#[path = "support/backend.rs"]
mod support;

use std::{error::Error as StandardError, fmt, sync::Arc};

use jingzhe::{
    Bot, BotConfig, Callback, CallbackData, Context, Error, InlineQuery, Message, Update,
    UpdateEvent, command, event,
};
use serde_json::{Value, json};
use tokio::sync::Mutex;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{body_json, path},
};

type Calls = Arc<Mutex<Vec<String>>>;

struct AppState {
    calls: Calls,
}

#[command(description = "开始")]
async fn start(context: Context<AppState>) -> anyhow::Result<()> {
    context.state().calls.lock().await.push("start".into());
    Ok(())
}

#[command(name = "settings", description = "设置")]
async fn open_settings(context: Context<AppState>) -> anyhow::Result<()> {
    context.state().calls.lock().await.push("settings".into());
    Ok(())
}

#[command(name = "start", description = "重复")]
async fn duplicate_start(_context: Context<AppState>) -> anyhow::Result<()> {
    Ok(())
}

#[command(description = "空状态")]
async fn bare(_context: Context) -> anyhow::Result<()> {
    Ok(())
}

#[event(UpdateEvent::InlineQuery)]
async fn typed_inline_query(context: Context<AppState>, query: InlineQuery) -> anyhow::Result<()> {
    context
        .state()
        .calls
        .lock()
        .await
        .push(format!("inline:{}", query.query));
    Ok(())
}

#[event(UpdateEvent::Message)]
async fn typed_message(context: Context<AppState>, message: Message) -> anyhow::Result<()> {
    context
        .state()
        .calls
        .lock()
        .await
        .push(format!("message:{}", message.text.unwrap_or_default()));
    Ok(())
}

async fn message(context: Context<AppState>) -> anyhow::Result<()> {
    context.state().calls.lock().await.push("message".into());
    Ok(())
}

fn bot() -> anyhow::Result<(Bot<AppState>, Calls)> {
    let calls = Arc::new(Mutex::new(Vec::new()));
    let bot = Bot::new(BotConfig::new("123456:ROUTING_TOKEN").backend(support::backend()))?.state(
        AppState {
            calls: calls.clone(),
        },
    );
    Ok((bot, calls))
}

fn update(text: &str) -> anyhow::Result<Update> {
    let mut update: Update = serde_json::from_str(include_str!("fixtures/update.json"))?;
    let message = update
        .message
        .as_mut()
        .ok_or_else(|| anyhow::anyhow!("测试消息缺失"))?;
    message.text = Some(text.into());

    if text.starts_with('/') {
        if let Some(entity) = message.entities.first_mut() {
            entity.length = text
                .split_whitespace()
                .next()
                .map_or(0, |value| value.encode_utf16().count());
        }
    } else {
        message.entities.clear();
    }

    Ok(update)
}

fn callback_update(data: &str, inline: bool) -> anyhow::Result<Update> {
    let mut query = json!({
        "id": "query-1", "from": {"id": 9, "is_bot": false, "first_name": "测试用户"},
        "chat_instance": "chat-instance", "data": data
    });
    let object = query
        .as_object_mut()
        .ok_or_else(|| anyhow::anyhow!("测试查询不是对象"))?;

    if inline {
        object.insert("inline_message_id".into(), "inline-1".into());
    } else {
        let fixture: Value = serde_json::from_str(include_str!("fixtures/update.json"))?;
        object.insert(
            "message".into(),
            fixture
                .get("message")
                .cloned()
                .ok_or_else(|| anyhow::anyhow!("测试消息缺失"))?,
        );
    }

    Ok(serde_json::from_value(
        json!({"update_id": 2, "callback_query": query}),
    )?)
}

fn inline_query_update(query: &str) -> anyhow::Result<Update> {
    Ok(serde_json::from_value(json!({
        "update_id": 3,
        "inline_query": {
            "id": "query-3",
            "from": {"id": 9, "is_bot": false, "first_name": "测试用户"},
            "query": query,
            "offset": ""
        }
    }))?)
}

#[tokio::test]
async fn commands_are_named_renamed_and_consumed_once() -> anyhow::Result<()> {
    let (bot, calls) = bot()?;
    let bot = bot
        .bot_username("jingzhe_test_bot")
        .command(start)
        .command(open_settings)
        .on_message(message);

    assert_eq!(start.name(), "start");
    assert_eq!(open_settings.name(), "settings");

    for text in [
        "/start",
        "/start@jingzhe_test_bot 参数",
        "/settings",
        "/start@other_bot",
        "普通消息",
    ] {
        bot.process_update(update(text)?).await?;
    }

    assert_eq!(
        *calls.lock().await,
        ["start", "start", "settings", "message", "message"]
    );
    Ok(())
}

#[tokio::test]
async fn typed_event_macro_dispatches_inline_query_and_rejects_duplicate_fields()
-> anyhow::Result<()> {
    let (initial_bot, calls) = bot()?;
    let registered_bot = initial_bot.event(typed_inline_query).event(typed_message);
    assert_eq!(typed_inline_query.event(), UpdateEvent::InlineQuery);

    registered_bot
        .process_update(inline_query_update("search")?)
        .await?;
    registered_bot.process_update(update("hello")?).await?;
    assert_eq!(*calls.lock().await, ["inline:search", "message:hello"]);

    let (bot, _calls) = bot()?;
    let bot = bot.event(typed_inline_query).on_event(
        "inline_query",
        |_context: Context<AppState>, _query: InlineQuery| async { Ok::<_, anyhow::Error>(()) },
    );
    assert!(bot.validate().is_err());
    Ok(())
}

#[test]
fn update_event_fields_match_telegram_json_names() {
    let events = [
        (UpdateEvent::Message, "message"),
        (UpdateEvent::EditedMessage, "edited_message"),
        (UpdateEvent::ChannelPost, "channel_post"),
        (UpdateEvent::EditedChannelPost, "edited_channel_post"),
        (UpdateEvent::CallbackQuery, "callback_query"),
        (UpdateEvent::BusinessConnection, "business_connection"),
        (UpdateEvent::BusinessMessage, "business_message"),
        (
            UpdateEvent::EditedBusinessMessage,
            "edited_business_message",
        ),
        (
            UpdateEvent::DeletedBusinessMessages,
            "deleted_business_messages",
        ),
        (UpdateEvent::GuestMessage, "guest_message"),
        (UpdateEvent::MessageReaction, "message_reaction"),
        (UpdateEvent::MessageReactionCount, "message_reaction_count"),
        (UpdateEvent::InlineQuery, "inline_query"),
        (UpdateEvent::ChosenInlineResult, "chosen_inline_result"),
        (UpdateEvent::WidgetQuery, "widget_query"),
        (UpdateEvent::SharedWidgetQuery, "shared_widget_query"),
        (UpdateEvent::ShippingQuery, "shipping_query"),
        (UpdateEvent::PreCheckoutQuery, "pre_checkout_query"),
        (UpdateEvent::PurchasedPaidMedia, "purchased_paid_media"),
        (UpdateEvent::Poll, "poll"),
        (UpdateEvent::PollAnswer, "poll_answer"),
        (UpdateEvent::MyChatMember, "my_chat_member"),
        (UpdateEvent::ChatMember, "chat_member"),
        (UpdateEvent::ChatJoinRequest, "chat_join_request"),
        (UpdateEvent::ChatBoost, "chat_boost"),
        (UpdateEvent::RemovedChatBoost, "removed_chat_boost"),
        (UpdateEvent::ManagedBot, "managed_bot"),
        (UpdateEvent::Subscription, "subscription"),
        (
            UpdateEvent::StoppedMessageGeneration,
            "stopped_message_generation",
        ),
    ];

    for (event, field) in events {
        assert_eq!(event.field(), field);
    }
}

#[tokio::test]
async fn username_is_loaded_once_only_when_addressed_commands_need_it() -> anyhow::Result<()> {
    let server = MockServer::start().await;
    let me: Value = serde_json::from_str(include_str!("fixtures/bot.json"))?;
    Mock::given(path("/bot123456:ROUTING_TOKEN/getMe"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok": true, "result": me})))
        .expect(1)
        .mount(&server)
        .await;

    let calls = Arc::new(Mutex::new(Vec::new()));
    let bot = Bot::new(
        BotConfig::new("123456:ROUTING_TOKEN")
            .api_url(server.uri())
            .backend(support::backend()),
    )?
    .state(AppState {
        calls: calls.clone(),
    })
    .command(start);

    bot.process_update(update("/start")?).await?;
    assert!(
        server
            .received_requests()
            .await
            .ok_or_else(|| anyhow::anyhow!("请求记录缺失"))?
            .is_empty()
    );

    bot.process_update(update("/start@jingzhe_test_bot")?)
        .await?;
    bot.process_update(update("/start@jingzhe_test_bot")?)
        .await?;

    assert_eq!(calls.lock().await.len(), 3);
    server.verify().await;
    Ok(())
}

#[tokio::test]
async fn duplicate_commands_and_late_state_are_rejected_locally() -> anyhow::Result<()> {
    let (bot, _) = bot()?;
    let error = bot
        .command(start)
        .command(duplicate_start)
        .validate()
        .err()
        .ok_or_else(|| anyhow::anyhow!("重复命令未被拒绝"))?;
    assert!(error.to_string().contains("start"));

    let bot = Bot::new(BotConfig::new("123456:ROUTING_TOKEN").backend(support::backend()))?
        .command(bare)
        .state(AppState {
            calls: Arc::new(Mutex::new(Vec::new())),
        });
    assert!(bot.validate().is_err());
    Ok(())
}

#[tokio::test]
async fn state_without_clone_is_shared_by_cloned_bots_and_new_contexts() -> anyhow::Result<()> {
    let (bot, calls) = bot()?;
    let bot = bot.on_message(message);

    bot.process_update(update("first")?).await?;
    bot.clone().process_update(update("second")?).await?;

    assert_eq!(calls.lock().await.len(), 2);
    Ok(())
}

#[tokio::test]
async fn edited_and_unknown_events_do_not_replay_commands() -> anyhow::Result<()> {
    let (bot, calls) = bot()?;
    let bot = bot.command(start).on_message(message);
    let mut edited = update("/start")?;
    edited.edited_message = edited.message.take();

    bot.process_update(edited).await?;
    let unknown: Update =
        serde_json::from_value(json!({"update_id": 8, "future_event": {"value": 123}}))?;
    assert!(unknown.extra.contains_key("future_event"));
    bot.process_update(unknown).await?;

    assert!(calls.lock().await.is_empty());
    Ok(())
}

#[derive(CallbackData)]
enum Action {
    Help,
    OpenPage { page: u32 },
}

async fn action(context: Context<AppState>, callback: Callback<Action>) -> anyhow::Result<()> {
    let value = match callback.data() {
        Action::Help => "help".into(),
        Action::OpenPage { page } => format!("page-{page}"),
    };
    context.state().calls.lock().await.push(value);
    Ok(())
}

#[tokio::test]
async fn typed_callbacks_match_and_invalid_or_expired_data_reaches_fallback() -> anyhow::Result<()>
{
    let (bot, calls) = bot()?;
    let bot = bot.callback::<Action>(action).on_callback(
        |context: Context<AppState>, callback: Callback<Option<String>>| async move {
            assert!(callback.data().is_some());
            context.state().calls.lock().await.push("fallback".into());
            Ok::<_, anyhow::Error>(())
        },
    );

    for data in [
        Action::Help.encode()?,
        Action::OpenPage { page: 2 }.encode()?,
        "Other:1:Help:null".into(),
        "Action:2:Help:null".into(),
        "Action:1:OpenPage:[\"invalid\"]".into(),
    ] {
        bot.process_update(callback_update(&data, false)?).await?;
    }

    assert_eq!(
        *calls.lock().await,
        ["help", "page-2", "fallback", "fallback", "fallback"]
    );
    Ok(())
}

#[derive(Debug)]
struct BusinessFailure;
impl fmt::Display for BusinessFailure {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("业务服务不可用")
    }
}
impl StandardError for BusinessFailure {}

#[tokio::test]
async fn business_errors_reach_the_observer_and_remain_errors() -> anyhow::Result<()> {
    let (bot, calls) = bot()?;
    let bot = bot
        .on_message(|_: Context<AppState>| async { Err::<(), _>(BusinessFailure) })
        .on_error(|context, failure| async move {
            assert!(failure.error().is::<BusinessFailure>());
            context.state().calls.lock().await.push("observed".into());
        });

    let error = bot
        .process_update(update("message")?)
        .await
        .err()
        .ok_or_else(|| anyhow::anyhow!("业务错误被吞掉"))?;

    assert_eq!(error.update_id(), 1);
    assert!(error.error().is::<BusinessFailure>());
    assert_eq!(*calls.lock().await, ["observed"]);
    Ok(())
}

#[tokio::test]
async fn replies_reference_only_accessible_messages() -> anyhow::Result<()> {
    for accessible in [true, false] {
        let server = MockServer::start().await;
        let mut body = json!({"chat_id": 42, "text": "reply"});
        if accessible {
            body.as_object_mut()
                .ok_or_else(|| anyhow::anyhow!("对象缺失"))?
                .insert("reply_parameters".into(), json!({"message_id": 7}));
        }
        let response: Value = serde_json::from_str(include_str!("fixtures/update.json"))?;
        Mock::given(path("/bot123456:REPLY_TOKEN/sendMessage"))
            .and(body_json(body))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({"ok": true, "result": response.get("message")})),
            )
            .expect(1)
            .mount(&server)
            .await;

        let bot = Bot::new(
            BotConfig::new("123456:REPLY_TOKEN")
                .api_url(server.uri())
                .backend(support::backend()),
        )?
        .on_message(|context: Context| async move {
            assert_eq!(context.sender().map(|user| user.id), Some(9));
            context.reply("reply").await?;
            Ok::<_, anyhow::Error>(())
        });
        let mut event = update("hello")?;
        if !accessible {
            event
                .message
                .as_mut()
                .ok_or_else(|| anyhow::anyhow!("消息缺失"))?
                .date = 0;
        }

        bot.process_update(event).await?;
        server.verify().await;
    }
    Ok(())
}

#[tokio::test]
async fn inline_callbacks_can_answer_without_fabricating_a_chat() -> anyhow::Result<()> {
    let server = MockServer::start().await;
    Mock::given(path("/bot123456:INLINE_TOKEN/answerCallbackQuery"))
        .and(body_json(
            json!({"callback_query_id": "query-1", "text": "done"}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok": true, "result": true})))
        .expect(1)
        .mount(&server)
        .await;

    let bot = Bot::new(
        BotConfig::new("123456:INLINE_TOKEN")
            .api_url(server.uri())
            .backend(support::backend()),
    )?
    .callback::<Action>(|context: Context, callback: Callback<Action>| async move {
        assert!(context.chat().is_none());
        assert_eq!(context.sender().map(|user| user.id), Some(9));
        callback.answer("done").await?;
        assert!(matches!(
            context.reply("no chat").await,
            Err(Error::InvalidParameter { .. })
        ));
        Ok::<_, anyhow::Error>(())
    });

    bot.process_update(callback_update(&Action::Help.encode()?, true)?)
        .await?;
    server.verify().await;
    Ok(())
}

#[test]
fn duplicate_callback_protocols_are_rejected_before_startup() -> anyhow::Result<()> {
    let (bot, _) = bot()?;
    let bot = bot.callback::<Action>(action).callback::<Action>(action);

    assert!(bot.validate().is_err());
    Ok(())
}

#[tokio::test]
async fn malformed_command_entity_boundaries_do_not_execute_partial_commands() -> anyhow::Result<()>
{
    let (bot, calls) = bot()?;
    let bot = bot
        .bot_username("jingzhe_test_bot")
        .command(start)
        .on_message(message);

    for (text, length) in [
        ("/start@other_bot", 6),
        ("/start🙂", 7),
        ("/start", usize::MAX),
    ] {
        let mut event = update(text)?;
        let message = event
            .message
            .as_mut()
            .ok_or_else(|| anyhow::anyhow!("消息缺失"))?;
        message
            .entities
            .first_mut()
            .ok_or_else(|| anyhow::anyhow!("实体缺失"))?
            .length = length;
        bot.process_update(event).await?;
    }

    assert_eq!(*calls.lock().await, ["message", "message", "message"]);
    Ok(())
}

#[tokio::test]
async fn unconsumed_events_can_be_observed_without_replaying_consumed_commands()
-> anyhow::Result<()> {
    let (bot, calls) = bot()?;
    let bot =
        bot.command(start)
            .on_message(message)
            .on_update(|context: Context<AppState>| async move {
                let name = if context.event().extra.contains_key("future_event") {
                    "future"
                } else {
                    "edited"
                };
                context.state().calls.lock().await.push(name.into());
                Ok::<_, anyhow::Error>(())
            });

    bot.process_update(update("/start")?).await?;
    let mut edited = update("/start")?;
    edited.edited_message = edited.message.take();
    bot.process_update(edited).await?;
    bot.process_update(serde_json::from_value(
        json!({"update_id": 3, "future_event": {"retained": true}}),
    )?)
    .await?;

    assert_eq!(*calls.lock().await, ["start", "edited", "future"]);
    Ok(())
}

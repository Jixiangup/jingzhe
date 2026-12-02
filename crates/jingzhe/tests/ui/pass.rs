use jingzhe::{Bot, BotConfig, Callback, CallbackData, Context, InlineQuery, Message, command, event};

struct State { greeting: String }

#[derive(CallbackData)]
enum Action { Help, Page { page: u32 }, Pair(String, bool) }

#[command(name = "start", description = "开始")]
async fn begin(context: Context<State>) -> anyhow::Result<()> {
    context.reply(&context.state().greeting).await?;
    Ok(())
}

#[command(description = "空状态")]
async fn empty(_context: Context) -> anyhow::Result<()> { Ok(()) }

#[event(jingzhe::UpdateEvent::InlineQuery)]
async fn inline_query(
    _context: Context<State>,
    query: InlineQuery,
) -> anyhow::Result<()> {
    assert_eq!(query.query, "search");
    Ok(())
}

#[event(jingzhe::UpdateEvent::Message)]
async fn message_event(
    _context: Context<State>,
    event: Message,
) -> anyhow::Result<()> {
    assert_eq!(event.id, 1);
    Ok(())
}

fn main() -> anyhow::Result<()> {
    let backend = if jingzhe::HttpBackend::Reqwest.is_enabled() {
        jingzhe::HttpBackend::Reqwest
    } else {
        jingzhe::HttpBackend::Ureq
    };
    let bot = Bot::new(BotConfig::new("123456:COMPILE_TEST").backend(backend))?
        .state(State { greeting: "hello".into() })
        .command(begin)
        .event(inline_query)
        .event(message_event)
        .callback::<Action>(|context: Context<State>, callback: Callback<Action>| async move {
            callback.answer("done").await?;
            context.reply("done").await?;
            Ok::<_, anyhow::Error>(())
        });

    bot.clone().validate()?;
    Bot::new(BotConfig::new("123456:COMPILE_TEST").backend(backend))?.command(empty).validate()?;
    let data = Action::Page { page: 2 }.encode()?;
    assert!(Action::decode(&data)?.is_some());
    Ok(())
}

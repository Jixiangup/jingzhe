use jingzhe::{Bot, Callback, CallbackData, Context, command};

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

fn main() -> anyhow::Result<()> {
    let backend = if jingzhe::HttpBackend::Reqwest.is_enabled() {
        jingzhe::HttpBackend::Reqwest
    } else {
        jingzhe::HttpBackend::Ureq
    };
    let bot = Bot::with_backend("123456:COMPILE_TEST", backend)?
        .state(State { greeting: "hello".into() })
        .command(begin)
        .callback::<Action>(|context: Context<State>, callback: Callback<Action>| async move {
            callback.answer("done").await?;
            context.reply("done").await?;
            Ok::<_, anyhow::Error>(())
        });

    bot.clone().validate()?;
    Bot::with_backend("123456:COMPILE_TEST", backend)?.command(empty).validate()?;
    let data = Action::Page { page: 2 }.encode()?;
    assert!(Action::decode(&data)?.is_some());
    Ok(())
}

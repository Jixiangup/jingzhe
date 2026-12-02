use jingzhe::event;

#[event(jingzhe::UpdateEvent::InlineQuery)]
async fn handle(_context: jingzhe::Context) -> anyhow::Result<()> {
    Ok(())
}

fn main() {}

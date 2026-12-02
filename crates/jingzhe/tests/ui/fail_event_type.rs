use jingzhe::event;

#[event(jingzhe::UpdateEvent::InlineQuery)]
async fn handle(_context: jingzhe::Context, _event: jingzhe::Poll) -> anyhow::Result<()> {
    Ok(())
}

fn main() {}

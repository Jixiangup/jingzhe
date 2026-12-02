use jingzhe::event;

#[event(jingzhe::UpdateEvent::Unknown)]
async fn handle(_context: jingzhe::Context, _event: ()) -> anyhow::Result<()> {
    Ok(())
}

fn main() {}

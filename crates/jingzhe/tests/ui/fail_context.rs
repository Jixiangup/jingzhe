use jingzhe::command;

#[command]
async fn start(_context: String) -> anyhow::Result<()> { Ok(()) }

fn main() {}

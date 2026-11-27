use jingzhe::{Context, command};

#[command(name = "Invalid-Name")]
async fn start(_context: Context) -> anyhow::Result<()> { Ok(()) }

fn main() {}

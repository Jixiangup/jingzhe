use jingzhe::{Context, command};

#[command]
fn start(_context: Context) -> Result<(), std::io::Error> { Ok(()) }

fn main() {}

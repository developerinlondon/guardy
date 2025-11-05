use anyhow::Result;

mod cli;
mod config;
mod git;
mod hooks;
mod scan;
mod shared;
mod sync;

#[tokio::main]
async fn main() -> Result<()> {
    cli::init().run().await
}
// Test
// Test

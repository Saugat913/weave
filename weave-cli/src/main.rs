use clap::Parser;
mod auth_token;
mod cli;
mod daemon;


#[tokio::main]
async fn main() {
    let cli = cli::Cli::parse();
    cli.run().await.unwrap();
}

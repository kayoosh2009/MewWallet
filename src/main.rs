mod blockchain;
mod telegram;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt::init();

    tracing::info!("MewChain запущен");
}
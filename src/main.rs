use axum::{routing::get, Router};
use tracing::info;

mod blockchain;
mod wallet;
mod token;
mod api;

#[tokio::main]
async fn main() {
    // Загружаем .env
    dotenvy::dotenv().ok();

    // Логирование
    tracing_subscriber::fmt::init();

    info!("🐱 MewChain запускается...");

    // Роутер (пока просто healthcheck)
    let app = Router::new()
        .route("/health", get(health));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    info!("Сервер запущен на http://0.0.0.0:3000");

    axum::serve(listener, app).await.unwrap();
}

async fn health() -> &'static str {
    "MewChain OK"
}
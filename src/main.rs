mod config;
mod error;
mod llm;
mod models;
mod routes;
mod store;

use std::net::SocketAddr;
use tower_http::{cors::CorsLayer, services::ServeDir, trace::TraceLayer};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    let config = match config::Config::from_env() {
        Ok(cfg) => cfg,
        Err(err) => {
            eprintln!("Failed to load configuration: {}", err);
            std::process::exit(1);
        }
    };

    let store = store::Store::load(&config.data_file.clone()).await;
    let llm = llm::LlmClient::new(config.clone());

    let state = routes::AppState { store, llm };

    let app = routes::router(state)
        .fallback_service(ServeDir::new("./static"))
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http());

    let addr = SocketAddr::from(([127, 0, 0, 1], config.port));
    println!("Listening on: http://localhost:3000/api/v1/health");
    println!("Listening on: http://127.0.0.1:3000/api/v1/health");

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Could not bind to port is soething else using it?...");

    tracing::info!("Chatbot is running at http://{}", addr);

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("Server crashed");

    async fn shutdown_signal() {
        tokio::signal::ctrl_c()
            .await
            .expect("Failed to receive shutdowm signal");
        tracing::info!("Shutting dowm server");
    }
}

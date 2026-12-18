//! Composition root for the `accounting` Actix Web server.

use accounting::{config::AppConfig, health};
use actix_web::{App, HttpServer};
use tracing_subscriber::{EnvFilter, fmt};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let _ = dotenvy::dotenv();
    fmt().with_env_filter(EnvFilter::from_default_env()).init();

    let cfg = AppConfig::from_env();
    tracing::info!(bind_addr = %cfg.bind_addr, "starting accounting server");

    HttpServer::new(|| App::new().service(health))
        .bind(&cfg.bind_addr)?
        .run()
        .await
}

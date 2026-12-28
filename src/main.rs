//! Composition root for the `accounting` Actix Web server.

use accounting::{
    config::AppConfig,
    configure_routes,
    firm::db::{connect_control_pool, run_control_migrations},
};
use actix_web::{App, HttpServer, web};
use tracing_subscriber::{EnvFilter, fmt};

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    let _ = dotenvy::dotenv();
    fmt().with_env_filter(EnvFilter::from_default_env()).init();

    let cfg = AppConfig::from_env();
    let pool = connect_control_pool(&cfg)
        .await
        .map_err(std::io::Error::other)?;
    run_control_migrations(&pool)
        .await
        .map_err(std::io::Error::other)?;

    tracing::info!(bind_addr = %cfg.bind_addr, "starting accounting server");

    let pool_data = web::Data::new(pool);
    let cfg_data = web::Data::new(cfg.clone());
    HttpServer::new(move || {
        App::new()
            .app_data(web::JsonConfig::default().limit(16 * 1024 * 1024))
            .app_data(pool_data.clone())
            .app_data(cfg_data.clone())
            .configure(configure_routes)
    })
    .bind(&cfg.bind_addr)?
    .run()
    .await
}

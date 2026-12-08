//! Binary entrypoint for the `money-flow` HTTP server (`apps/server`).

use server::{ServerConfig, ServerError, build_app_router};
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), ServerError> {
    let cfg = ServerConfig::from_env()?;
    let filter = EnvFilter::try_new(&cfg.log_level).unwrap_or_else(|_| EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt().with_env_filter(filter).try_init();

    tracing::info!(
        data_dir = %cfg.data_dir,
        registry_db_path = %cfg.registry_db_path,
        client_db_dir = %cfg.client_db_dir,
        backup_dir = %cfg.backup_dir,
        session_ttl = cfg.session_ttl,
        encryption_key_path = %cfg.encryption_key_path,
        busy_timeout_ms = cfg.busy_timeout_ms,
        log_dir = %cfg.log_dir,
        log_format = %cfg.log_format,
        fiscal_year_start_month = cfg.fiscal_year_start_month,
        "server configuration loaded"
    );

    let router = build_app_router(&cfg)?;
    let addr = cfg.socket_addr()?;
    let listener = TcpListener::bind(addr).await?;
    tracing::info!(%addr, "money-flow server listening");
    axum::serve(listener, router).await?;
    Ok(())
}

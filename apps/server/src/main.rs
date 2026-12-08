//! Binary entrypoint for the `money-flow` HTTP server (`apps/server`).

use std::env;
use std::path::Path;

use server::{
    ServerConfig, ServerError, build_app_router, dpapi::load_or_init_master_key,
    win_service::run_windows_service,
};
use tokio::net::TcpListener;
use tokio::sync::watch;
use tracing_subscriber::EnvFilter;

fn main() -> Result<(), ServerError> {
    let cfg = ServerConfig::from_env()?;
    let filter = EnvFilter::try_new(&cfg.log_level).unwrap_or_else(|_| EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt().with_env_filter(filter).try_init();

    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "--init-key") {
        load_or_init_master_key(Path::new(&cfg.encryption_key_path))?;
        tracing::info!(path = %cfg.encryption_key_path, "master key initialized/verified via DPAPI");
        return Ok(());
    }

    if args.iter().any(|a| a == "--service") {
        return run_windows_service("money-flow", move |shutdown_rx| {
            serve_with_shutdown(cfg, shutdown_rx)
        });
    }

    let (_tx, rx) = watch::channel(false);
    serve_with_shutdown(cfg, rx)
}

fn serve_with_shutdown(
    cfg: ServerConfig,
    mut shutdown_rx: watch::Receiver<bool>,
) -> Result<(), ServerError> {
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

    let rt = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?;
    rt.block_on(async move {
        let router = build_app_router(&cfg)?;
        let addr = cfg.socket_addr()?;
        let listener = TcpListener::bind(addr).await?;
        tracing::info!(%addr, "money-flow server listening");
        axum::serve(listener, router)
            .with_graceful_shutdown(async move {
                while !*shutdown_rx.borrow_and_update() {
                    if shutdown_rx.changed().await.is_err() {
                        std::future::pending::<()>().await;
                    }
                }
            })
            .await?;
        Ok(())
    })
}

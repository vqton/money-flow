//! Composition root for the `money-flow` HTTP server (`apps/server`).

use std::env;
use std::net::SocketAddr;

use thiserror::Error;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

/// Startup and configuration errors for `apps/server`.
#[derive(Debug, Error)]
enum ServerError {
    #[error("configuration error: {0}")]
    Config(String),
    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),
}

/// 12-factor environment configuration matching `.env.example`.
#[derive(Debug, Clone)]
struct ServerConfig {
    host: String,
    port: u16,
    data_dir: String,
    registry_db_path: String,
    client_db_dir: String,
    backup_dir: String,
    session_ttl: u64,
    encryption_key_path: String,
    busy_timeout_ms: u64,
    log_level: String,
    log_dir: String,
    log_format: String,
    fiscal_year_start_month: u8,
}

impl ServerConfig {
    fn from_env() -> Result<Self, ServerError> {
        let host = env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_owned());
        let port = parse_env("PORT", 3000_u16)?;
        let data_dir = env::var("DATA_DIR").unwrap_or_else(|_| "./data".to_owned());
        let registry_db_path =
            env::var("REGISTRY_DB_PATH").unwrap_or_else(|_| "./data/registry.db".to_owned());
        let client_db_dir =
            env::var("CLIENT_DB_DIR").unwrap_or_else(|_| "./data/clients".to_owned());
        let backup_dir = env::var("BACKUP_DIR").unwrap_or_else(|_| "./backups".to_owned());
        let session_ttl = parse_env("SESSION_TTL", 28_800_u64)?;
        let encryption_key_path =
            env::var("ENCRYPTION_KEY_PATH").unwrap_or_else(|_| "./secrets/master.key".to_owned());
        let busy_timeout_ms = parse_env("BUSY_TIMEOUT_MS", 5_000_u64)?;
        let log_level = env::var("LOG_LEVEL").unwrap_or_else(|_| "info".to_owned());
        let log_dir = env::var("LOG_DIR").unwrap_or_else(|_| "./logs".to_owned());
        let log_format = env::var("LOG_FORMAT").unwrap_or_else(|_| "pretty".to_owned());
        let fiscal_year_start_month = parse_env("FISCAL_YEAR_START_MONTH", 1_u8)?;

        if !(1..=12).contains(&fiscal_year_start_month) {
            return Err(ServerError::Config(
                "FISCAL_YEAR_START_MONTH must be between 1 and 12".to_owned(),
            ));
        }

        Ok(Self {
            host,
            port,
            data_dir,
            registry_db_path,
            client_db_dir,
            backup_dir,
            session_ttl,
            encryption_key_path,
            busy_timeout_ms,
            log_level,
            log_dir,
            log_format,
            fiscal_year_start_month,
        })
    }

    fn socket_addr(&self) -> Result<SocketAddr, ServerError> {
        format!("{}:{}", self.host, self.port)
            .parse()
            .map_err(|e| ServerError::Config(format!("invalid bind address: {e}")))
    }
}

fn parse_env<T>(key: &str, default: T) -> Result<T, ServerError>
where
    T: std::str::FromStr,
    T::Err: std::fmt::Display,
{
    match env::var(key) {
        Ok(raw) => raw
            .parse::<T>()
            .map_err(|e| ServerError::Config(format!("invalid {key}='{raw}': {e}"))),
        Err(_) => Ok(default),
    }
}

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

    let addr = cfg.socket_addr()?;
    let listener = TcpListener::bind(addr).await?;
    tracing::info!(%addr, "money-flow server listening");
    axum::serve(listener, api::router()).await?;
    Ok(())
}

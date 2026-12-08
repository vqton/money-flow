//! Composition root for the `money-flow` HTTP server (`apps/server`).

mod auth_store;

use std::env;
use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use store_sqlite::connection::SqliteConfig;
use store_sqlite::pool::ClientPool;
use store_sqlite::registry::RegistryStore;
use thiserror::Error;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

use crate::auth_store::RegistryAuthBackend;

/// Startup and configuration errors for `apps/server`.
#[derive(Debug, Error)]
enum ServerError {
    #[error("configuration error: {0}")]
    Config(String),
    #[error("i/o error: {0}")]
    Io(#[from] std::io::Error),
    #[error("storage error: {0}")]
    Store(#[from] store_sqlite::StoreError),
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
        Self::from_lookup(|key| env::var(key).ok())
    }

    fn from_lookup<F>(get: F) -> Result<Self, ServerError>
    where
        F: Fn(&str) -> Option<String>,
    {
        let host = get("HOST").unwrap_or_else(|| "127.0.0.1".to_owned());
        let port = parse_lookup(&get, "PORT", 3000_u16)?;
        let data_dir = get("DATA_DIR").unwrap_or_else(|| "./data".to_owned());
        let registry_db_path =
            get("REGISTRY_DB_PATH").unwrap_or_else(|| "./data/registry.db".to_owned());
        let client_db_dir = get("CLIENT_DB_DIR").unwrap_or_else(|| "./data/clients".to_owned());
        let backup_dir = get("BACKUP_DIR").unwrap_or_else(|| "./backups".to_owned());
        let session_ttl = parse_lookup(&get, "SESSION_TTL", 28_800_u64)?;
        let encryption_key_path =
            get("ENCRYPTION_KEY_PATH").unwrap_or_else(|| "./secrets/master.key".to_owned());
        let busy_timeout_ms = parse_lookup(&get, "BUSY_TIMEOUT_MS", 5_000_u64)?;
        let log_level = get("LOG_LEVEL").unwrap_or_else(|| "info".to_owned());
        let log_dir = get("LOG_DIR").unwrap_or_else(|| "./logs".to_owned());
        let log_format = get("LOG_FORMAT").unwrap_or_else(|| "pretty".to_owned());
        let fiscal_year_start_month = parse_lookup(&get, "FISCAL_YEAR_START_MONTH", 1_u8)?;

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

fn parse_lookup<F, T>(get: &F, key: &str, default: T) -> Result<T, ServerError>
where
    F: Fn(&str) -> Option<String>,
    T: std::str::FromStr,
    T::Err: std::fmt::Display,
{
    match get(key) {
        Some(raw) => raw
            .parse::<T>()
            .map_err(|e| ServerError::Config(format!("invalid {key}='{raw}': {e}"))),
        None => Ok(default),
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

    let sqlite_cfg = SqliteConfig {
        busy_timeout_ms: cfg.busy_timeout_ms,
    };
    let registry = RegistryStore::open(Path::new(&cfg.registry_db_path), &sqlite_cfg)?;
    let client_pool = Arc::new(ClientPool::new(
        Path::new(&cfg.client_db_dir),
        32,
        sqlite_cfg,
    )?);
    let auth_backend: Arc<dyn api::auth::AuthBackend> =
        Arc::new(RegistryAuthBackend::new(registry, cfg.session_ttl));
    let clock: Arc<dyn app::ports::Clock> = Arc::new(SystemClock);
    let gl_uow =
        store_sqlite::gl::SqliteGlUnitOfWork::new(Arc::clone(&client_pool), Arc::clone(&clock));
    let gl_service: Arc<dyn app::gl::GlUseCases> = Arc::new(app::gl::GlService::new(gl_uow, clock));

    let addr = cfg.socket_addr()?;
    let listener = TcpListener::bind(addr).await?;
    tracing::info!(%addr, "money-flow server listening");
    axum::serve(listener, api::router_with_gl(auth_backend, gl_service)).await?;
    Ok(())
}

struct SystemClock;

impl app::ports::Clock for SystemClock {
    fn now_rfc3339(&self) -> String {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        format!("{secs}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn from_lookup_uses_defaults_when_unset() {
        let cfg = ServerConfig::from_lookup(|_| None).expect("default config");
        assert_eq!(cfg.host, "127.0.0.1");
        assert_eq!(cfg.port, 3000);
        assert_eq!(cfg.fiscal_year_start_month, 1);
    }

    #[test]
    fn from_lookup_rejects_invalid_port_and_fiscal_month() {
        let bad_port = BTreeMap::from([("PORT", "not_a_number")]);
        assert!(ServerConfig::from_lookup(|k| bad_port.get(k).map(|v| (*v).to_owned())).is_err());

        let bad_month = BTreeMap::from([("FISCAL_YEAR_START_MONTH", "13")]);
        assert!(ServerConfig::from_lookup(|k| bad_month.get(k).map(|v| (*v).to_owned())).is_err());
    }
}

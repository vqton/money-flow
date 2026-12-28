//! 12-Factor application configuration loaded from environment variables.

use std::env;

/// Runtime configuration for the `accounting` modular monolith.
#[derive(Debug, Clone)]
pub struct AppConfig {
    /// HTTP bind address (e.g., `127.0.0.1:8080`).
    pub bind_addr: String,
    /// PostgreSQL connection URL for the Firm Control Plane database.
    pub control_database_url: String,
    /// Whether the session cookie requires HTTPS (`COOKIE_SECURE=true`).
    pub cookie_secure: bool,
    /// Local directory for tenant-isolated uploaded document binaries.
    pub document_storage_dir: String,
}

impl AppConfig {
    /// Loads configuration from environment variables with safe local defaults.
    pub fn from_env() -> Self {
        let bind_addr = env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".to_string());
        let control_database_url = env::var("CONTROL_DATABASE_URL").unwrap_or_else(|_| {
            "postgres://dev:123456@127.0.0.1:5432/accounting_control".to_string()
        });
        let cookie_secure = env::var("COOKIE_SECURE")
            .map(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "1" | "true" | "yes"))
            .unwrap_or(false);
        let document_storage_dir =
            env::var("DOCUMENT_STORAGE_DIR").unwrap_or_else(|_| "./data/documents".to_string());
        Self {
            bind_addr,
            control_database_url,
            cookie_secure,
            document_storage_dir,
        }
    }
}

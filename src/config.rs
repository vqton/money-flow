//! 12-Factor application configuration loaded from environment variables.

use std::env;

/// Runtime configuration for the `accounting` modular monolith.
#[derive(Debug, Clone)]
pub struct AppConfig {
    /// HTTP bind address (e.g., `127.0.0.1:8080`).
    pub bind_addr: String,
    /// PostgreSQL connection URL for the Firm Control Plane database.
    pub control_database_url: String,
}

impl AppConfig {
    /// Loads configuration from environment variables with safe local defaults.
    pub fn from_env() -> Self {
        let bind_addr = env::var("BIND_ADDR").unwrap_or_else(|_| "127.0.0.1:8080".to_string());
        let control_database_url = env::var("CONTROL_DATABASE_URL").unwrap_or_else(|_| {
            "postgres://dev:123456@127.0.0.1:5432/accounting_control".to_string()
        });
        Self {
            bind_addr,
            control_database_url,
        }
    }
}

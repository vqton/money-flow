//! Firm Control Plane MariaDB connection pool and migrations.

use crate::config::AppConfig;
use sqlx::{MySqlPool, mysql::MySqlPoolOptions};

/// Connects to the Firm Control Plane MariaDB database.
pub async fn connect_control_pool(cfg: &AppConfig) -> Result<MySqlPool, sqlx::Error> {
    MySqlPoolOptions::new()
        .max_connections(10)
        .connect(&cfg.control_database_url)
        .await
}

/// Runs embedded Firm Control Plane migrations (`migrations/control`).
pub async fn run_control_migrations(pool: &MySqlPool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("./migrations/control").run(pool).await
}

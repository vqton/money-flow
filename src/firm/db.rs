//! Firm Control Plane PostgreSQL connection pool and migrations.

use crate::config::AppConfig;
use sqlx::{PgPool, postgres::PgPoolOptions};

/// Connects to the Firm Control Plane PostgreSQL database.
pub async fn connect_control_pool(cfg: &AppConfig) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(10)
        .connect(&cfg.control_database_url)
        .await
}

/// Runs embedded Firm Control Plane migrations (`migrations/control`).
pub async fn run_control_migrations(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    sqlx::migrate!("./migrations/control").run(pool).await
}

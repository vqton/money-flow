//! Active client database context resolver for client-plane endpoints.

use crate::{config::AppConfig, error::ApiError, firm::auth::AuthenticatedUser};
use sqlx::{MySqlPool, mysql::MySqlPoolOptions};
use std::{collections::HashMap, sync::OnceLock};
use tokio::sync::RwLock;

static CLIENT_POOLS: OnceLock<RwLock<HashMap<String, MySqlPool>>> = OnceLock::new();

/// Resolved active client database connection for the current provider session.
pub struct ActiveClient {
    /// Active client MST (`company_id`).
    pub company_id: String,
    /// Connection pool to `accounting_client_<mst>`.
    pub pool: MySqlPool,
}

impl ActiveClient {
    /// Resolves the active client from the authenticated session and connects to its MariaDB database.
    pub async fn resolve(
        control_pool: &MySqlPool,
        cfg: &AppConfig,
        user: &AuthenticatedUser,
    ) -> Result<Self, ApiError> {
        let company_id = user.active_company_id.clone().ok_or_else(|| {
            ApiError::UnprocessableEntity("no active client selected".to_string())
        })?;

        let row = sqlx::query_as::<_, (String, String)>(
            "SELECT status, database_name FROM client_companies WHERE company_id = ?",
        )
        .bind(&company_id)
        .fetch_optional(control_pool)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

        let (status, db_name) =
            row.ok_or_else(|| ApiError::NotFound(format!("client {company_id} not found")))?;

        if status != "ACTIVE" {
            return Err(ApiError::UnprocessableEntity(format!(
                "client {company_id} is not active (status: {status})"
            )));
        }

        let cache = CLIENT_POOLS.get_or_init(|| RwLock::new(HashMap::new()));
        if let Some(pool) = cache.read().await.get(&db_name).cloned() {
            return Ok(Self { company_id, pool });
        }

        let mut guard = cache.write().await;
        if let Some(pool) = guard.get(&db_name).cloned() {
            return Ok(Self { company_id, pool });
        }

        let base = cfg
            .control_database_url
            .rsplit_once('/')
            .map(|(prefix, _)| prefix)
            .ok_or_else(|| ApiError::Internal("invalid control_database_url".to_string()))?;
        let client_url = format!("{base}/{db_name}");

        let pool = MySqlPoolOptions::new()
            .max_connections(5)
            .connect(&client_url)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;

        guard.insert(db_name, pool.clone());

        Ok(Self { company_id, pool })
    }
}

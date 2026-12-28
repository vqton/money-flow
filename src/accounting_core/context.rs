//! Active client database context resolver for client-plane endpoints.

use crate::{config::AppConfig, error::ApiError, firm::auth::AuthenticatedUser};
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::{collections::HashMap, sync::OnceLock};
use tokio::sync::RwLock;

static CLIENT_POOLS: OnceLock<RwLock<HashMap<String, PgPool>>> = OnceLock::new();

/// Resolved active client database connection for the current provider session.
pub struct ActiveClient {
    /// Active client MST (`company_id`).
    pub company_id: String,
    /// Connection pool to `accounting_client_<mst>`.
    pub pool: PgPool,
}

impl ActiveClient {
    /// Resolves the active client from the authenticated session and connects to its PostgreSQL database.
    pub async fn resolve(
        control_pool: &PgPool,
        cfg: &AppConfig,
        user: &AuthenticatedUser,
    ) -> Result<Self, ApiError> {
        let company_id = user.active_company_id.clone().ok_or_else(|| {
            ApiError::UnprocessableEntity("no active client selected".to_string())
        })?;

        if let Some(expected) = user.expected_company_id.as_deref()
            && expected != company_id
        {
            return Err(ApiError::Conflict(
                "CLIENT_CONTEXT_MISMATCH: active client changed in another tab; please reload"
                    .to_string(),
            ));
        }

        let row = sqlx::query_as::<_, (String, String)>(
            "SELECT status, database_name FROM client_companies WHERE company_id = $1",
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

        let base = cfg
            .control_database_url
            .rsplit_once('/')
            .map(|(prefix, _)| prefix)
            .ok_or_else(|| ApiError::Internal("invalid control_database_url".to_string()))?;
        let client_url = format!("{base}/{db_name}");

        // Connect and ensure pending client migrations are applied outside the global write lock.
        let new_pool = PgPoolOptions::new()
            .max_connections(5)
            .connect(&client_url)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;

        sqlx::migrate!("./migrations/client")
            .run(&new_pool)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;

        let mut guard = cache.write().await;
        if let Some(existing) = guard.get(&db_name).cloned() {
            drop(guard);
            new_pool.close().await;
            return Ok(Self {
                company_id,
                pool: existing,
            });
        }
        guard.insert(db_name, new_pool.clone());

        Ok(Self {
            company_id,
            pool: new_pool,
        })
    }
}

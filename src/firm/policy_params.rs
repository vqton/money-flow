//! Effective-dated Vietnamese Statutory Policy Parameters (`statutory_policy_params`).

use crate::{
    error::ApiError,
    firm::auth::{AuthenticatedUser, require_admin},
};
use actix_web::{HttpResponse, get, post, web};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

/// Statutory policy parameter DTO.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct StatutoryPolicyParamDto {
    /// Internal ID.
    pub id: i64,
    /// Parameter key (e.g. `PIT_PERSONAL_DEDUCTION`, `VAT_REDUCED_RATE`).
    pub param_key: String,
    /// Exact decimal value.
    pub param_value: Decimal,
    /// Effective start date (inclusive).
    pub effective_from: NaiveDate,
    /// Optional effective end date (inclusive; `None` = open-ended).
    pub effective_to: Option<NaiveDate>,
    /// Legal basis reference.
    pub legal_basis: String,
    /// Human-readable Vietnamese description.
    pub description: String,
}

/// Query parameter for `GET /api/v1/firm/policy-params`.
#[derive(Debug, Deserialize)]
pub struct ListPolicyParamsQuery {
    /// Optional cut-off date (`YYYY-MM-DD`) to filter active rules.
    #[serde(default)]
    pub as_of: Option<NaiveDate>,
}

/// Request payload to create an effective-dated statutory policy parameter (`ADMIN` only).
#[derive(Debug, Deserialize)]
pub struct CreatePolicyParamRequest {
    /// Parameter key.
    pub param_key: String,
    /// Non-negative decimal value.
    pub param_value: Decimal,
    /// Effective start date.
    pub effective_from: NaiveDate,
    /// Optional effective end date (`>= effective_from`).
    #[serde(default)]
    pub effective_to: Option<NaiveDate>,
    /// Legal basis citation.
    pub legal_basis: String,
    /// Description.
    pub description: String,
}

/// Returns `true` if inclusive date ranges `[a_from, a_to]` and `[b_from, b_to]` overlap.
pub fn ranges_overlap(
    a_from: NaiveDate,
    a_to: Option<NaiveDate>,
    b_from: NaiveDate,
    b_to: Option<NaiveDate>,
) -> bool {
    let a_end = a_to.unwrap_or(NaiveDate::MAX);
    let b_end = b_to.unwrap_or(NaiveDate::MAX);
    a_from <= b_end && b_from <= a_end
}

/// Resolves the active `param_value` for `(param_key, as_of)` from `statutory_policy_params`.
pub async fn resolve_policy_value(
    control_pool: &PgPool,
    param_key: &str,
    as_of: NaiveDate,
) -> Result<Decimal, ApiError> {
    sqlx::query_scalar::<_, Decimal>(
        "SELECT param_value
         FROM statutory_policy_params
         WHERE param_key = $1
           AND effective_from <= $2
           AND (effective_to IS NULL OR effective_to >= $2)
         ORDER BY effective_from DESC
         LIMIT 1",
    )
    .bind(param_key)
    .bind(as_of)
    .fetch_optional(control_pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    .ok_or_else(|| {
        ApiError::UnprocessableEntity(format!(
            "no statutory policy parameter '{param_key}' active on {as_of}"
        ))
    })
}

/// Returns `true` when `vat_rate` represents the reduced 8% VAT tier (either `8` or `0.08`).
pub fn is_reduced_eight_percent_vat(vat_rate: Decimal) -> bool {
    vat_rate == Decimal::new(8, 0) || vat_rate == Decimal::new(8, 2)
}

/// Validates reduced 8% VAT against effective-dated `VAT_REDUCED_RATE` on `posting_date`.
pub async fn validate_vat_rate_for_date(
    control_pool: &PgPool,
    vat_rate: Decimal,
    posting_date: NaiveDate,
) -> Result<(), ApiError> {
    if !is_reduced_eight_percent_vat(vat_rate) {
        return Ok(());
    }
    let active_rate = resolve_policy_value(control_pool, "VAT_REDUCED_RATE", posting_date)
        .await
        .map_err(|_| {
            ApiError::UnprocessableEntity(format!(
                "VAT 8% is not effective on {posting_date} (no active VAT_REDUCED_RATE policy)"
            ))
        })?;
    if active_rate != Decimal::new(8, 2) {
        return Err(ApiError::UnprocessableEntity(format!(
            "VAT 8% does not match active VAT_REDUCED_RATE ({active_rate}) on {posting_date}"
        )));
    }
    Ok(())
}

/// Lists statutory policy parameters (all or active on `as_of`).
#[get("/api/v1/firm/policy-params")]
pub async fn list_policy_params(
    pool: web::Data<PgPool>,
    _user: AuthenticatedUser,
    query: web::Query<ListPolicyParamsQuery>,
) -> Result<HttpResponse, ApiError> {
    let rows = if let Some(as_of) = query.as_of {
        sqlx::query_as::<_, StatutoryPolicyParamDto>(
            "SELECT id, param_key, param_value, effective_from, effective_to, legal_basis, description
             FROM statutory_policy_params
             WHERE effective_from <= $1 AND (effective_to IS NULL OR effective_to >= $1)
             ORDER BY param_key ASC, effective_from DESC",
        )
        .bind(as_of)
        .fetch_all(pool.get_ref())
        .await
    } else {
        sqlx::query_as::<_, StatutoryPolicyParamDto>(
            "SELECT id, param_key, param_value, effective_from, effective_to, legal_basis, description
             FROM statutory_policy_params
             ORDER BY param_key ASC, effective_from DESC",
        )
        .fetch_all(pool.get_ref())
        .await
    }
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(rows))
}

/// Creates a new non-overlapping effective-dated statutory policy parameter (`ADMIN` only).
#[post("/api/v1/firm/policy-params")]
pub async fn create_policy_param(
    pool: web::Data<PgPool>,
    user: AuthenticatedUser,
    body: web::Json<CreatePolicyParamRequest>,
) -> Result<HttpResponse, ApiError> {
    require_admin(&user)?;
    let key = body.param_key.trim().to_ascii_uppercase();
    let legal = body.legal_basis.trim();
    let desc = body.description.trim();
    if key.is_empty() || legal.is_empty() || desc.is_empty() || body.param_value < Decimal::ZERO {
        return Err(ApiError::UnprocessableEntity(
            "param_key, legal_basis, description required and param_value >= 0".to_string(),
        ));
    }
    if let Some(end) = body.effective_to
        && end < body.effective_from
    {
        return Err(ApiError::UnprocessableEntity(
            "effective_to must be >= effective_from".to_string(),
        ));
    }

    let mut tx = pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
        .bind(&key)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let existing = sqlx::query_as::<_, (NaiveDate, Option<NaiveDate>)>(
        "SELECT effective_from, effective_to
         FROM statutory_policy_params
         WHERE param_key = $1 FOR UPDATE",
    )
    .bind(&key)
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    for (ex_from, ex_to) in existing {
        if ranges_overlap(body.effective_from, body.effective_to, ex_from, ex_to) {
            return Err(ApiError::UnprocessableEntity(format!(
                "effective date range overlaps existing rule for '{key}'"
            )));
        }
    }

    let created = sqlx::query_as::<_, StatutoryPolicyParamDto>(
        "INSERT INTO statutory_policy_params (param_key, param_value, effective_from, effective_to, legal_basis, description)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING id, param_key, param_value, effective_from, effective_to, legal_basis, description",
    )
    .bind(&key)
    .bind(body.param_value)
    .bind(body.effective_from)
    .bind(body.effective_to)
    .bind(legal)
    .bind(desc)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO operational_audit_logs (actor_user_id, action, details)
         VALUES ($1, 'CREATE_POLICY_PARAM', $2::jsonb)",
    )
    .bind(user.user_id)
    .bind(
        serde_json::json!({
            "param_key": created.param_key,
            "param_value": created.param_value,
            "effective_from": created.effective_from,
            "effective_to": created.effective_to
        })
        .to_string(),
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(created))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_overlapping_and_disjoint_effective_ranges() {
        let d = |y, m, day| NaiveDate::from_ymd_opt(y, m, day).expect("date");
        assert!(ranges_overlap(
            d(2026, 1, 1),
            None,
            d(2025, 1, 1),
            Some(d(2026, 1, 1))
        ));
        assert!(!ranges_overlap(
            d(2020, 7, 1),
            Some(d(2025, 12, 31)),
            d(2026, 1, 1),
            None
        ));
        assert!(ranges_overlap(d(2026, 6, 1), None, d(2026, 1, 1), None));
    }
}

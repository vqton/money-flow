//! Fixed Asset (`211`/`213`/`214`) master data CRUD, opening accumulated validation, detail card, and metadata updates.

use crate::{
    accounting_core::context::ActiveClient,
    assets::{depreciation::DepreciationScheduleLineDto, disposal::FixedAssetDisposalDto},
    config::AppConfig,
    error::ApiError,
    firm::auth::AuthenticatedUser,
};
use actix_web::{HttpResponse, get, patch, post, web};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

/// Fixed Asset (TSCĐ) DTO.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct FixedAssetDto {
    /// Internal ID.
    pub id: i64,
    /// Asset code.
    pub code: String,
    /// Asset name.
    pub name: String,
    /// Asset GL account (`211`, `212`, `213`).
    pub asset_account: String,
    /// Accumulated depreciation GL account (`214`).
    pub accum_account: String,
    /// Depreciation expense GL account (`627`, `641`, `642`).
    pub expense_account: String,
    /// Original historical cost.
    pub original_cost: Decimal,
    /// Accumulated depreciation to date.
    pub accumulated_depreciation: Decimal,
    /// Remaining net book value (`original_cost - accumulated_depreciation`).
    pub remaining_nbv: Decimal,
    /// Useful life in months.
    pub useful_life_months: i32,
    /// Depreciation start date.
    pub start_date: NaiveDate,
    /// Active flag.
    pub is_active: bool,
}

/// Request payload to register a Fixed Asset (`211`/`214`), optionally carrying over prior accumulated depreciation.
#[derive(Debug, Deserialize)]
pub struct CreateFixedAssetRequest {
    /// Unique asset code within the client.
    pub code: String,
    /// Asset name.
    pub name: String,
    /// Asset GL account (defaults to `211`).
    #[serde(default)]
    pub asset_account: Option<String>,
    /// Accumulated depreciation account (defaults to `214`).
    #[serde(default)]
    pub accum_account: Option<String>,
    /// Expense account (defaults to `642`).
    #[serde(default)]
    pub expense_account: Option<String>,
    /// Original cost (`> 0`).
    pub original_cost: Decimal,
    /// Optional opening accumulated depreciation carried over from prior periods (`0 <= x <= original_cost`).
    #[serde(default)]
    pub opening_accumulated_depreciation: Option<Decimal>,
    /// Useful life in months (`> 0`).
    pub useful_life_months: i32,
    /// Depreciation start date (`YYYY-MM-DD`).
    pub start_date: NaiveDate,
}

/// Request payload to update non-financial Fixed Asset metadata (`name`, `expense_account`, `is_active`).
#[derive(Debug, Deserialize)]
pub struct PatchFixedAssetRequest {
    /// Updated asset name (`1..=255` chars).
    #[serde(default)]
    pub name: Option<String>,
    /// Updated depreciation expense GL account (`627`, `641`, `642`, etc.).
    #[serde(default)]
    pub expense_account: Option<String>,
    /// Active flag (`false` pauses future depreciation runs).
    #[serde(default)]
    pub is_active: Option<bool>,
}

/// Detailed Asset Card (`Thẻ TSCĐ`) response combining asset metadata, depreciation history, and disposal info.
#[derive(Debug, Serialize)]
pub struct FixedAssetDetailDto {
    /// Core asset record.
    pub asset: FixedAssetDto,
    /// Per-period depreciation history ordered newest first.
    pub depreciation_history: Vec<DepreciationScheduleLineDto>,
    /// Optional disposal record if the asset was retired or sold.
    pub disposal: Option<FixedAssetDisposalDto>,
}

/// Validates optional `opening_accumulated_depreciation` against `original_cost`.
pub fn validate_opening_accumulated(
    original_cost: Decimal,
    opening: Option<Decimal>,
) -> Result<Decimal, ApiError> {
    let val = opening.unwrap_or(Decimal::ZERO);
    if val < Decimal::ZERO {
        return Err(ApiError::UnprocessableEntity(
            "opening_accumulated_depreciation must be >= 0".to_string(),
        ));
    }
    if val > original_cost {
        return Err(ApiError::UnprocessableEntity(
            "opening_accumulated_depreciation must not exceed original_cost".to_string(),
        ));
    }
    Ok(val)
}

/// Validated fields extracted from a [`PatchFixedAssetRequest`].
#[derive(Debug, PartialEq, Eq)]
pub struct ValidatedPatchFixedAsset {
    /// Trimmed asset name if provided.
    pub name: Option<String>,
    /// Trimmed expense GL account if provided.
    pub expense_account: Option<String>,
    /// Active flag if provided.
    pub is_active: Option<bool>,
}

/// Validates and normalizes a [`PatchFixedAssetRequest`].
pub fn validate_patch_fixed_asset(
    req: &PatchFixedAssetRequest,
) -> Result<ValidatedPatchFixedAsset, ApiError> {
    if req.name.is_none() && req.expense_account.is_none() && req.is_active.is_none() {
        return Err(ApiError::UnprocessableEntity(
            "at least one of name, expense_account, or is_active must be provided".to_string(),
        ));
    }
    let clean_name = match &req.name {
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() || trimmed.chars().count() > 255 {
                return Err(ApiError::UnprocessableEntity(
                    "asset name must be 1..=255 characters".to_string(),
                ));
            }
            Some(trimmed.to_string())
        }
        None => None,
    };
    let clean_exp = match &req.expense_account {
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() || trimmed.len() > 32 {
                return Err(ApiError::UnprocessableEntity(
                    "expense_account must be 1..=32 characters".to_string(),
                ));
            }
            Some(trimmed.to_string())
        }
        None => None,
    };
    Ok(ValidatedPatchFixedAsset {
        name: clean_name,
        expense_account: clean_exp,
        is_active: req.is_active,
    })
}

/// Lists all fixed assets for the active client.
#[get("/api/v1/assets/fixed-assets")]
pub async fn list_fixed_assets(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let rows = sqlx::query_as::<_, FixedAssetDto>(
        "SELECT id, code, name, asset_account, accum_account, expense_account,
                original_cost, accumulated_depreciation, remaining_nbv,
                useful_life_months, start_date, is_active
         FROM fixed_assets
         WHERE company_id = $1
         ORDER BY code ASC",
    )
    .bind(&client.company_id)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(rows))
}

/// Registers a fixed asset (`211`/`214`), optionally carrying over prior accumulated depreciation.
#[post("/api/v1/assets/fixed-assets")]
pub async fn create_fixed_asset(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<CreateFixedAssetRequest>,
) -> Result<HttpResponse, ApiError> {
    let code = body.code.trim().to_uppercase();
    let name = body.name.trim();
    if code.is_empty() || name.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "asset code and name must not be empty".to_string(),
        ));
    }
    if body.original_cost <= Decimal::ZERO || body.useful_life_months <= 0 {
        return Err(ApiError::UnprocessableEntity(
            "original_cost and useful_life_months must be > 0".to_string(),
        ));
    }
    let opening_accum =
        validate_opening_accumulated(body.original_cost, body.opening_accumulated_depreciation)?;

    let asset_account = body
        .asset_account
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("211");
    let accum_account = body
        .accum_account
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("214");
    let expense_account = body
        .expense_account
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("642");

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let row = sqlx::query_as::<_, FixedAssetDto>(
        "INSERT INTO fixed_assets (company_id, code, name, asset_account, accum_account, expense_account, original_cost, accumulated_depreciation, useful_life_months, start_date)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
         RETURNING id, code, name, asset_account, accum_account, expense_account,
                   original_cost, accumulated_depreciation, remaining_nbv,
                   useful_life_months, start_date, is_active",
    )
    .bind(&client.company_id)
    .bind(&code)
    .bind(name)
    .bind(asset_account)
    .bind(accum_account)
    .bind(expense_account)
    .bind(body.original_cost)
    .bind(opening_accum)
    .bind(body.useful_life_months)
    .bind(body.start_date)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| match &e {
        sqlx::Error::Database(db) if db.code().as_deref() == Some("23505") => {
            ApiError::UnprocessableEntity(format!("fixed asset code '{code}' already exists"))
        }
        _ => ApiError::Internal(e.to_string()),
    })?;

    Ok(HttpResponse::Created().json(row))
}

/// Returns a single Fixed Asset Card (`Thẻ TSCĐ`) with per-period depreciation history and optional disposal record.
#[get("/api/v1/assets/fixed-assets/{id}")]
pub async fn get_fixed_asset_detail(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    path: web::Path<i64>,
) -> Result<HttpResponse, ApiError> {
    let asset_id = path.into_inner();
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    let asset = sqlx::query_as::<_, FixedAssetDto>(
        "SELECT id, code, name, asset_account, accum_account, expense_account,
                original_cost, accumulated_depreciation, remaining_nbv,
                useful_life_months, start_date, is_active
         FROM fixed_assets
         WHERE company_id = $1 AND id = $2",
    )
    .bind(&client.company_id)
    .bind(asset_id)
    .fetch_optional(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    .ok_or_else(|| ApiError::NotFound(format!("fixed asset {asset_id} not found")))?;

    let depreciation_history = sqlx::query_as::<_, DepreciationScheduleLineDto>(
        "SELECT l.id, l.run_id, l.asset_id, a.code AS asset_code, a.name AS asset_name,
                a.original_cost, l.period_code, l.expense_account,
                l.opening_accumulated, l.depreciation_amount, l.closing_accumulated,
                l.remaining_nbv, r.voucher_id, v.voucher_number
         FROM asset_depreciation_lines l
         JOIN fixed_assets a ON a.company_id = l.company_id AND a.id = l.asset_id
         JOIN asset_depreciation_runs r ON r.company_id = l.company_id AND r.id = l.run_id
         LEFT JOIN vouchers v ON v.company_id = r.company_id AND v.id = r.voucher_id
         WHERE l.company_id = $1 AND l.asset_id = $2
         ORDER BY l.period_code DESC, l.id DESC",
    )
    .bind(&client.company_id)
    .bind(asset_id)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let disposal = sqlx::query_as::<_, FixedAssetDisposalDto>(
        "SELECT id, asset_id, disposal_date, period_code, reason,
                original_cost, accumulated_depreciation, net_book_value,
                proceeds_amount, vat_rate, vat_amount, settlement_account,
                voucher_id, created_at
         FROM fixed_asset_disposals
         WHERE company_id = $1 AND asset_id = $2",
    )
    .bind(&client.company_id)
    .bind(asset_id)
    .fetch_optional(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(FixedAssetDetailDto {
        asset,
        depreciation_history,
        disposal,
    }))
}

/// Updates non-financial metadata (`name`, `expense_account`, `is_active`) of a non-disposed Fixed Asset atomically with `audit_logs`.
#[patch("/api/v1/assets/fixed-assets/{id}")]
pub async fn update_fixed_asset(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    path: web::Path<i64>,
    body: web::Json<PatchFixedAssetRequest>,
) -> Result<HttpResponse, ApiError> {
    let patched = validate_patch_fixed_asset(&body)?;
    let asset_id = path.into_inner();
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let locked: Option<i64> = sqlx::query_scalar(
        "SELECT id FROM fixed_assets WHERE company_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(&client.company_id)
    .bind(asset_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;
    if locked.is_none() {
        return Err(ApiError::NotFound(format!(
            "fixed asset {asset_id} not found"
        )));
    }

    let exists: Option<bool> = sqlx::query_scalar(
        "SELECT EXISTS(SELECT 1 FROM fixed_asset_disposals WHERE company_id = $1 AND asset_id = $2)",
    )
    .bind(&client.company_id)
    .bind(asset_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    if exists == Some(true) {
        return Err(ApiError::UnprocessableEntity(
            "ASSET_ALREADY_DISPOSED: cannot edit a disposed fixed asset".to_string(),
        ));
    }

    let updated = sqlx::query_as::<_, FixedAssetDto>(
        "UPDATE fixed_assets
         SET name = COALESCE($3, name),
             expense_account = COALESCE($4, expense_account),
             is_active = COALESCE($5, is_active)
         WHERE company_id = $1 AND id = $2
         RETURNING id, code, name, asset_account, accum_account, expense_account,
                   original_cost, accumulated_depreciation, remaining_nbv,
                   useful_life_months, start_date, is_active",
    )
    .bind(&client.company_id)
    .bind(asset_id)
    .bind(patched.name)
    .bind(patched.expense_account)
    .bind(patched.is_active)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    .ok_or_else(|| ApiError::NotFound(format!("fixed asset {asset_id} not found")))?;

    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id, details)
         VALUES ($1, $2, 'UPDATE_FIXED_ASSET', 'fixed_assets', $3, $4::jsonb)",
    )
    .bind(&client.company_id)
    .bind(user.user_id)
    .bind(asset_id.to_string())
    .bind(
        serde_json::json!({
            "code": updated.code,
            "name": updated.name,
            "expense_account": updated.expense_account,
            "is_active": updated.is_active,
        })
        .to_string(),
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(updated))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_opening_accumulated_enforces_bounds() {
        let cost = Decimal::new(100_000_000, 0);
        assert_eq!(
            validate_opening_accumulated(cost, None).unwrap(),
            Decimal::ZERO
        );
        assert_eq!(
            validate_opening_accumulated(cost, Some(Decimal::new(40_000_000, 0))).unwrap(),
            Decimal::new(40_000_000, 0)
        );
        assert_eq!(
            validate_opening_accumulated(cost, Some(cost)).unwrap(),
            cost
        );
        assert!(matches!(
            validate_opening_accumulated(cost, Some(Decimal::new(-1, 0))),
            Err(ApiError::UnprocessableEntity(_))
        ));
        assert!(matches!(
            validate_opening_accumulated(cost, Some(Decimal::new(100_000_001, 0))),
            Err(ApiError::UnprocessableEntity(_))
        ));
    }

    #[test]
    fn validate_patch_fixed_asset_rejects_empty_and_blank_fields() {
        let empty = PatchFixedAssetRequest {
            name: None,
            expense_account: None,
            is_active: None,
        };
        assert!(matches!(
            validate_patch_fixed_asset(&empty),
            Err(ApiError::UnprocessableEntity(_))
        ));

        let blank_name = PatchFixedAssetRequest {
            name: Some("   ".to_string()),
            expense_account: None,
            is_active: None,
        };
        assert!(matches!(
            validate_patch_fixed_asset(&blank_name),
            Err(ApiError::UnprocessableEntity(_))
        ));

        let valid = PatchFixedAssetRequest {
            name: Some("  Máy in Canon  ".to_string()),
            expense_account: Some(" 641 ".to_string()),
            is_active: Some(true),
        };
        let patched = validate_patch_fixed_asset(&valid).unwrap();
        assert_eq!(patched.name.as_deref(), Some("Máy in Canon"));
        assert_eq!(patched.expense_account.as_deref(), Some("641"));
        assert_eq!(patched.is_active, Some(true));
    }
}

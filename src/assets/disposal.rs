//! Fixed Asset Disposal / Liquidation (`Nhượng bán / Thanh lý TSCĐ`).

use crate::{
    accounting_core::{
        VoucherLineInput, context::ActiveClient, foundation::ensure_open_period,
        vouchers::post_voucher_in_tx,
    },
    config::AppConfig,
    error::ApiError,
    firm::{auth::AuthenticatedUser, policy_params::validate_vat_rate_for_date},
};
use actix_web::{HttpResponse, get, post, web};
use chrono::{DateTime, Datelike, NaiveDate, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

/// Request payload to dispose or liquidate an active fixed asset.
#[derive(Debug, Deserialize)]
pub struct DisposeAssetRequest {
    /// Disposal posting date.
    pub disposal_date: NaiveDate,
    /// Business reason for disposal/liquidation.
    pub reason: String,
    /// Optional sale proceeds before VAT (`>= 0`, defaults to `0`).
    #[serde(default)]
    pub proceeds_amount: Decimal,
    /// Optional output VAT rate (`0`, `0.05`, `0.08`, `0.10`; defaults to `0`).
    #[serde(default)]
    pub vat_rate: Decimal,
    /// Settlement account (`1111`, `1121`, `131`) required when `proceeds_amount > 0`.
    pub settlement_account: Option<String>,
    /// Customer ID required when `settlement_account` starts with `131`.
    #[serde(default)]
    pub customer_id: Option<i64>,
    /// Client-supplied idempotency key.
    pub idempotency_key: String,
}

/// Fixed asset disposal response DTO.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct FixedAssetDisposalDto {
    /// Internal disposal ID.
    pub id: i64,
    /// Disposed asset ID.
    pub asset_id: i64,
    /// Disposal date.
    pub disposal_date: NaiveDate,
    /// Accounting period code (`YYYY-MM`).
    pub period_code: String,
    /// Disposal reason.
    pub reason: String,
    /// Original historical cost derecognized.
    pub original_cost: Decimal,
    /// Accumulated depreciation derecognized.
    pub accumulated_depreciation: Decimal,
    /// Net book value expensed to `811`.
    pub net_book_value: Decimal,
    /// Sale proceeds before VAT (`711`).
    pub proceeds_amount: Decimal,
    /// Applied VAT rate.
    pub vat_rate: Decimal,
    /// Output VAT amount (`3331`).
    pub vat_amount: Decimal,
    /// Settlement GL account if proceeds > 0.
    pub settlement_account: Option<String>,
    /// Linked GL voucher ID.
    pub voucher_id: i64,
    /// Creation timestamp.
    pub created_at: DateTime<Utc>,
}

/// Pure domain builder for fixed asset disposal GL lines (`211`/`213`, `214`, `811`, optional `1111`/`1121`/`131`, `711`, `3331`).
pub fn build_asset_disposal_lines(
    asset_account: &str,
    accum_account: &str,
    original_cost: Decimal,
    accumulated_depreciation: Decimal,
    proceeds_amount: Decimal,
    vat_rate: Decimal,
    settlement_account: Option<&str>,
) -> Result<(Decimal, Decimal, Option<String>, Vec<VoucherLineInput>), ApiError> {
    if original_cost <= Decimal::ZERO
        || accumulated_depreciation < Decimal::ZERO
        || accumulated_depreciation > original_cost
    {
        return Err(ApiError::UnprocessableEntity(
            "invalid asset cost or accumulated depreciation for disposal".to_string(),
        ));
    }
    if proceeds_amount < Decimal::ZERO || vat_rate < Decimal::ZERO {
        return Err(ApiError::UnprocessableEntity(
            "proceeds_amount and vat_rate must be non-negative".to_string(),
        ));
    }

    let nbv = original_cost - accumulated_depreciation;
    let mut lines = Vec::new();
    if accumulated_depreciation > Decimal::ZERO {
        lines.push(VoucherLineInput {
            account_code: accum_account.to_string(),
            debit: accumulated_depreciation,
            credit: Decimal::ZERO,
        });
    }
    if nbv > Decimal::ZERO {
        lines.push(VoucherLineInput {
            account_code: "811".to_string(),
            debit: nbv,
            credit: Decimal::ZERO,
        });
    }
    lines.push(VoucherLineInput {
        account_code: asset_account.to_string(),
        debit: Decimal::ZERO,
        credit: original_cost,
    });

    let (vat_amount, resolved_settlement) = if proceeds_amount > Decimal::ZERO {
        let acct = settlement_account
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| {
                ApiError::UnprocessableEntity(
                    "settlement_account (1111, 1121, or 131) is required when proceeds_amount > 0"
                        .to_string(),
                )
            })?;
        if !acct.starts_with("111") && !acct.starts_with("112") && !acct.starts_with("131") {
            return Err(ApiError::UnprocessableEntity(format!(
                "settlement_account must be cash (111x), bank (112x), or receivable (131), got {acct}"
            )));
        }
        let vat = (proceeds_amount * vat_rate).round_dp(4);
        lines.push(VoucherLineInput {
            account_code: acct.to_string(),
            debit: proceeds_amount + vat,
            credit: Decimal::ZERO,
        });
        lines.push(VoucherLineInput {
            account_code: "711".to_string(),
            debit: Decimal::ZERO,
            credit: proceeds_amount,
        });
        if vat > Decimal::ZERO {
            lines.push(VoucherLineInput {
                account_code: "3331".to_string(),
                debit: Decimal::ZERO,
                credit: vat,
            });
        }
        (vat, Some(acct.to_string()))
    } else {
        (Decimal::ZERO, None)
    };

    Ok((nbv, vat_amount, resolved_settlement, lines))
}

#[derive(sqlx::FromRow)]
struct DisposalCheckRow {
    id: i64,
    asset_id: i64,
    disposal_date: NaiveDate,
    period_code: String,
    reason: String,
    original_cost: Decimal,
    accumulated_depreciation: Decimal,
    net_book_value: Decimal,
    proceeds_amount: Decimal,
    vat_rate: Decimal,
    vat_amount: Decimal,
    settlement_account: Option<String>,
    voucher_id: i64,
    created_at: DateTime<Utc>,
}

impl DisposalCheckRow {
    fn into_dto(self) -> FixedAssetDisposalDto {
        FixedAssetDisposalDto {
            id: self.id,
            asset_id: self.asset_id,
            disposal_date: self.disposal_date,
            period_code: self.period_code,
            reason: self.reason,
            original_cost: self.original_cost,
            accumulated_depreciation: self.accumulated_depreciation,
            net_book_value: self.net_book_value,
            proceeds_amount: self.proceeds_amount,
            vat_rate: self.vat_rate,
            vat_amount: self.vat_amount,
            settlement_account: self.settlement_account,
            voucher_id: self.voucher_id,
            created_at: self.created_at,
        }
    }

    fn matches(&self, asset_id: i64, body: &DisposeAssetRequest, acct: &Option<String>) -> bool {
        self.asset_id == asset_id
            && self.disposal_date == body.disposal_date
            && self.reason == body.reason.trim()
            && self.proceeds_amount.normalize() == body.proceeds_amount.normalize()
            && self.vat_rate.normalize() == body.vat_rate.normalize()
            && self.settlement_account == *acct
    }
}

/// Disposes or liquidates an active fixed asset atomically in an open period.
#[post("/api/v1/assets/{id}/dispose")]
pub async fn dispose_fixed_asset(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    path: web::Path<i64>,
    body: web::Json<DisposeAssetRequest>,
) -> Result<HttpResponse, ApiError> {
    let asset_id = path.into_inner();
    let reason = body.reason.trim();
    let idem_key = body.idempotency_key.trim();
    if reason.is_empty() || idem_key.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "reason and idempotency_key must not be empty".to_string(),
        ));
    }

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    if body.proceeds_amount > Decimal::ZERO {
        validate_vat_rate_for_date(control_pool.get_ref(), body.vat_rate, body.disposal_date)
            .await?;
    }

    let (effective_vat_rate, normalized_acct) = if body.proceeds_amount > Decimal::ZERO {
        (
            body.vat_rate,
            body.settlement_account
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string),
        )
    } else {
        (Decimal::ZERO, None)
    };

    // Fast-path idempotent replay check before period lock so retries replay 200 OK even if period later closes.
    if let Some(existing) = sqlx::query_as::<_, DisposalCheckRow>(
        "SELECT id, asset_id, disposal_date, period_code, reason, original_cost,
                accumulated_depreciation, net_book_value, proceeds_amount, vat_rate,
                vat_amount, settlement_account, voucher_id, created_at
         FROM fixed_asset_disposals
         WHERE company_id = $1 AND idempotency_key = $2",
    )
    .bind(&client.company_id)
    .bind(idem_key)
    .fetch_optional(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    {
        if existing.matches(asset_id, &body, &normalized_acct) {
            return Ok(HttpResponse::Ok().json(existing.into_dto()));
        }
        return Err(ApiError::Conflict(
            "IDEMPOTENCY_CONFLICT: idempotency_key already used with different disposal payload"
                .to_string(),
        ));
    }

    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let period_code = format!(
        "{:04}-{:02}",
        body.disposal_date.year(),
        body.disposal_date.month()
    );
    ensure_open_period(&mut tx, &client.company_id, body.disposal_date).await?;

    // Re-check idempotency inside the transaction before checking `is_active` so concurrent retries replay 200 OK.
    if let Some(existing) = sqlx::query_as::<_, DisposalCheckRow>(
        "SELECT id, asset_id, disposal_date, period_code, reason, original_cost,
                accumulated_depreciation, net_book_value, proceeds_amount, vat_rate,
                vat_amount, settlement_account, voucher_id, created_at
         FROM fixed_asset_disposals
         WHERE company_id = $1 AND idempotency_key = $2",
    )
    .bind(&client.company_id)
    .bind(idem_key)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    {
        let _ = tx.rollback().await;
        if existing.matches(asset_id, &body, &normalized_acct) {
            return Ok(HttpResponse::Ok().json(existing.into_dto()));
        }
        return Err(ApiError::Conflict(
            "IDEMPOTENCY_CONFLICT: idempotency_key already used with different disposal payload"
                .to_string(),
        ));
    }

    let asset = sqlx::query_as::<_, (String, String, String, Decimal, Decimal, bool)>(
        "SELECT code, asset_account, accum_account, original_cost, accumulated_depreciation, is_active
         FROM fixed_assets
         WHERE company_id = $1 AND id = $2
         FOR UPDATE",
    )
    .bind(&client.company_id)
    .bind(asset_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    .ok_or_else(|| ApiError::NotFound(format!("fixed asset {asset_id} not found")))?;

    let (asset_code, asset_account, accum_account, original_cost, accum_dep, is_active) = asset;
    if !is_active {
        return Err(ApiError::UnprocessableEntity(format!(
            "ASSET_ALREADY_DISPOSED: fixed asset {asset_code} is already inactive/disposed"
        )));
    }

    let (nbv, vat_amount, resolved_settlement, lines) = build_asset_disposal_lines(
        &asset_account,
        &accum_account,
        original_cost,
        accum_dep,
        body.proceeds_amount,
        effective_vat_rate,
        normalized_acct.as_deref(),
    )?;

    if resolved_settlement
        .as_deref()
        .is_some_and(|a| a.starts_with("131"))
    {
        let cust_id = body.customer_id.ok_or_else(|| {
            ApiError::UnprocessableEntity(
                "customer_id is required when settlement_account is 131".to_string(),
            )
        })?;
        let exists = sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM customers WHERE company_id = $1 AND id = $2",
        )
        .bind(&client.company_id)
        .bind(cust_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
        if exists == 0 {
            return Err(ApiError::NotFound(format!("customer {cust_id} not found")));
        }
    }

    let voucher_idem = format!("asset-dispose-{idem_key}");
    let desc = format!("Thanh lý/Nhượng bán TSCĐ {asset_code}: {reason}");
    let (voucher, _) = post_voucher_in_tx(
        &client.pool,
        &mut tx,
        &client.company_id,
        user.user_id,
        body.disposal_date,
        &desc,
        &voucher_idem,
        &lines,
    )
    .await?;

    if resolved_settlement
        .as_deref()
        .is_some_and(|a| a.starts_with("131"))
        && let Some(cust_id) = body.customer_id
    {
        sqlx::query(
            "INSERT INTO ar_ap_ledger (company_id, partner_type, partner_id, voucher_id, posting_date, amount, direction)
             VALUES ($1, 'CUSTOMER', $2, $3, $4, $5, 'INCREASE')",
        )
        .bind(&client.company_id)
        .bind(cust_id)
        .bind(voucher.id)
        .bind(body.disposal_date)
        .bind(body.proceeds_amount + vat_amount)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    sqlx::query(
        "UPDATE fixed_assets
         SET is_active = FALSE, disposed_at = $3
         WHERE company_id = $1 AND id = $2",
    )
    .bind(&client.company_id)
    .bind(asset_id)
    .bind(body.disposal_date)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let insert_res = sqlx::query_as::<_, DisposalCheckRow>(
        "INSERT INTO fixed_asset_disposals (
             company_id, asset_id, disposal_date, period_code, reason,
             original_cost, accumulated_depreciation, net_book_value,
             proceeds_amount, vat_rate, vat_amount, settlement_account,
             voucher_id, idempotency_key, created_by
         )
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
         RETURNING id, asset_id, disposal_date, period_code, reason, original_cost,
                   accumulated_depreciation, net_book_value, proceeds_amount, vat_rate,
                   vat_amount, settlement_account, voucher_id, created_at",
    )
    .bind(&client.company_id)
    .bind(asset_id)
    .bind(body.disposal_date)
    .bind(&period_code)
    .bind(reason)
    .bind(original_cost)
    .bind(accum_dep)
    .bind(nbv)
    .bind(body.proceeds_amount)
    .bind(effective_vat_rate)
    .bind(vat_amount)
    .bind(&resolved_settlement)
    .bind(voucher.id)
    .bind(idem_key)
    .bind(user.user_id)
    .fetch_one(&mut *tx)
    .await;

    let created = match insert_res {
        Ok(row) => row,
        Err(sqlx::Error::Database(db_err)) if db_err.code().as_deref() == Some("23505") => {
            let _ = tx.rollback().await;
            if let Some(existing) = sqlx::query_as::<_, DisposalCheckRow>(
                "SELECT id, asset_id, disposal_date, period_code, reason, original_cost,
                        accumulated_depreciation, net_book_value, proceeds_amount, vat_rate,
                        vat_amount, settlement_account, voucher_id, created_at
                 FROM fixed_asset_disposals
                 WHERE company_id = $1 AND idempotency_key = $2",
            )
            .bind(&client.company_id)
            .bind(idem_key)
            .fetch_optional(&client.pool)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?
            {
                if existing.matches(asset_id, &body, &normalized_acct) {
                    return Ok(HttpResponse::Ok().json(existing.into_dto()));
                }
                return Err(ApiError::Conflict(
                    "IDEMPOTENCY_CONFLICT: idempotency_key already used with different disposal payload"
                        .to_string(),
                ));
            }
            return Err(ApiError::UnprocessableEntity(format!(
                "ASSET_ALREADY_DISPOSED: fixed asset {asset_code} was already disposed"
            )));
        }
        Err(e) => return Err(ApiError::Internal(e.to_string())),
    };

    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id, details)
         VALUES ($1, $2, 'DISPOSE_FIXED_ASSET', 'fixed_asset', $3, $4::jsonb)",
    )
    .bind(&client.company_id)
    .bind(user.user_id)
    .bind(asset_id.to_string())
    .bind(
        serde_json::json!({
            "voucher_id": voucher.id,
            "net_book_value": nbv,
            "proceeds_amount": body.proceeds_amount,
            "vat_amount": vat_amount
        })
        .to_string(),
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(created.into_dto()))
}

/// Lists all fixed asset disposals for the active client.
#[get("/api/v1/assets/disposals")]
pub async fn list_asset_disposals(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let rows = sqlx::query_as::<_, FixedAssetDisposalDto>(
        "SELECT id, asset_id, disposal_date, period_code, reason, original_cost,
                accumulated_depreciation, net_book_value, proceeds_amount, vat_rate,
                vat_amount, settlement_account, voucher_id, created_at
         FROM fixed_asset_disposals
         WHERE company_id = $1
         ORDER BY disposal_date DESC, id DESC",
    )
    .bind(&client.company_id)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;
    Ok(HttpResponse::Ok().json(rows))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disposal_lines_scrap_and_sale_with_vat_balance() {
        // Scrap with NBV > 0, zero proceeds
        let (nbv, vat, acct, lines) = build_asset_disposal_lines(
            "211",
            "214",
            Decimal::new(30_000_000, 0),
            Decimal::new(10_000_000, 0),
            Decimal::ZERO,
            Decimal::ZERO,
            None,
        )
        .unwrap();
        assert_eq!(nbv, Decimal::new(20_000_000, 0));
        assert_eq!(vat, Decimal::ZERO);
        assert!(acct.is_none());
        let dr: Decimal = lines.iter().map(|l| l.debit).sum();
        let cr: Decimal = lines.iter().map(|l| l.credit).sum();
        assert_eq!(dr, cr);
        assert_eq!(dr, Decimal::new(30_000_000, 0));

        // Sale with zero NBV + 10% VAT
        let (nbv2, vat2, acct2, lines2) = build_asset_disposal_lines(
            "211",
            "214",
            Decimal::new(12_000_000, 0),
            Decimal::new(12_000_000, 0),
            Decimal::new(5_000_000, 0),
            Decimal::new(10, 2),
            Some("1121"),
        )
        .unwrap();
        assert_eq!(nbv2, Decimal::ZERO);
        assert_eq!(vat2, Decimal::new(500_000, 0));
        assert_eq!(acct2.as_deref(), Some("1121"));
        assert!(!lines2.iter().any(|l| l.account_code == "811"));
        let dr2: Decimal = lines2.iter().map(|l| l.debit).sum();
        let cr2: Decimal = lines2.iter().map(|l| l.credit).sum();
        assert_eq!(dr2, cr2);
        assert_eq!(dr2, Decimal::new(17_500_000, 0));
    }
}

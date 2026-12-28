//! Foreign Exchange Rates & Period-End Monetary FX Revaluation (`413`) per VAS 10 (Chặn 2C).

use crate::{
    accounting_core::{
        VoucherLineInput, context::ActiveClient, foundation::ensure_open_period,
        vouchers::post_voucher_in_tx,
    },
    config::AppConfig,
    error::ApiError,
    firm::auth::AuthenticatedUser,
};
use actix_web::{HttpResponse, get, post, web};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

/// Exchange rate DTO.
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct ExchangeRateDto {
    /// Internal ID.
    pub id: i64,
    /// ISO currency code (e.g. `USD`, `EUR`).
    pub currency_code: String,
    /// Effective date (`YYYY-MM-DD`).
    pub rate_date: NaiveDate,
    /// VND per 1 unit of foreign currency (`> 0`).
    pub rate: Decimal,
}

/// Request payload to upsert an exchange rate.
#[derive(Debug, Deserialize)]
pub struct UpsertExchangeRateRequest {
    /// ISO currency code (e.g. `USD`).
    pub currency_code: String,
    /// Rate date (`YYYY-MM-DD`).
    pub rate_date: NaiveDate,
    /// VND rate (`> 0`).
    pub rate: Decimal,
}

/// Lists exchange rates for the active client.
#[get("/api/v1/accounting/exchange-rates")]
pub async fn list_exchange_rates(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let rows = sqlx::query_as::<_, ExchangeRateDto>(
        "SELECT id, currency_code, rate_date, rate
         FROM exchange_rates
         WHERE company_id = $1
         ORDER BY rate_date DESC, currency_code ASC",
    )
    .bind(&client.company_id)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(rows))
}

/// Creates or updates an exchange rate for `(currency_code, rate_date)`.
#[post("/api/v1/accounting/exchange-rates")]
pub async fn upsert_exchange_rate(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<UpsertExchangeRateRequest>,
) -> Result<HttpResponse, ApiError> {
    let currency = body.currency_code.trim().to_uppercase();
    if currency.is_empty() || body.rate <= Decimal::ZERO {
        return Err(ApiError::UnprocessableEntity(
            "currency_code must not be empty and rate must be > 0".to_string(),
        ));
    }

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let row = sqlx::query_as::<_, ExchangeRateDto>(
        "INSERT INTO exchange_rates (company_id, currency_code, rate_date, rate)
         VALUES ($1, $2, $3, $4)
         ON CONFLICT (company_id, currency_code, rate_date)
         DO UPDATE SET rate = EXCLUDED.rate
         RETURNING id, currency_code, rate_date, rate",
    )
    .bind(&client.company_id)
    .bind(&currency)
    .bind(body.rate_date)
    .bind(body.rate)
    .fetch_one(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(row))
}

/// One monetary foreign-currency item to revalue at period end (VAS 10).
#[derive(Debug, Deserialize)]
pub struct FxMonetaryItem {
    /// GL account code (e.g. `1122`, `131`, `331`).
    pub account_code: String,
    /// `true` for asset accounts (`1112`, `1122`, `131`), `false` for liabilities (`331`, `341`).
    pub is_asset: bool,
    /// Ending foreign-currency balance (`>= 0`).
    pub foreign_amount: Decimal,
    /// Current VND book balance (`>= 0`).
    pub book_vnd_amount: Decimal,
}

/// Request payload to run period-end FX revaluation (`413`).
#[derive(Debug, Deserialize)]
pub struct FxRevaluationRequest {
    /// ISO currency code (e.g. `USD`).
    pub currency_code: String,
    /// Closing exchange rate (`> 0`).
    pub closing_rate: Decimal,
    /// Monetary items to revalue.
    pub monetary_items: Vec<FxMonetaryItem>,
    /// Client-supplied idempotency key.
    pub idempotency_key: String,
}

/// Response DTO for period-end FX revaluation (`413`).
#[derive(Debug, Serialize)]
pub struct FxRevaluationDto {
    /// Period code.
    pub period_code: String,
    /// Currency code.
    pub currency_code: String,
    /// Closing rate used.
    pub closing_rate: Decimal,
    /// Net FX gain (`> 0`) or loss (`< 0`).
    pub net_fx_diff: Decimal,
    /// Posted voucher ID (`None` if zero diff).
    pub voucher_id: Option<i64>,
    /// Whether this was an idempotent replay.
    pub replayed: bool,
}

/// Computes `(gl_lines, net_fx_diff)` for monetary FX revaluation (`413`).
pub fn build_fx_revaluation_lines(
    items: &[FxMonetaryItem],
    closing_rate: Decimal,
) -> Result<(Vec<VoucherLineInput>, Decimal), ApiError> {
    if closing_rate <= Decimal::ZERO {
        return Err(ApiError::UnprocessableEntity(
            "closing_rate must be > 0".to_string(),
        ));
    }
    let mut lines = Vec::new();
    let mut net_diff = Decimal::ZERO;

    for item in items {
        if item.foreign_amount < Decimal::ZERO || item.book_vnd_amount < Decimal::ZERO {
            return Err(ApiError::UnprocessableEntity(
                "foreign_amount and book_vnd_amount must be >= 0".to_string(),
            ));
        }
        let acc = item.account_code.trim();
        if acc.is_empty() {
            return Err(ApiError::UnprocessableEntity(
                "account_code must not be empty".to_string(),
            ));
        }
        let revalued_vnd = (item.foreign_amount * closing_rate).round_dp(0);
        let raw_diff = revalued_vnd - item.book_vnd_amount;
        if raw_diff == Decimal::ZERO {
            continue;
        }
        // Asset: positive diff = gain (Dr asset / Cr 413). Liability: positive diff = loss (Dr 413 / Cr liability).
        let signed_gain = if item.is_asset { raw_diff } else { -raw_diff };
        net_diff += signed_gain;

        let abs_diff = raw_diff.abs();
        if (item.is_asset && raw_diff > Decimal::ZERO)
            || (!item.is_asset && raw_diff < Decimal::ZERO)
        {
            lines.push(VoucherLineInput {
                account_code: acc.to_string(),
                debit: abs_diff,
                credit: Decimal::ZERO,
            });
            lines.push(VoucherLineInput {
                account_code: "413".to_string(),
                debit: Decimal::ZERO,
                credit: abs_diff,
            });
        } else {
            lines.push(VoucherLineInput {
                account_code: "413".to_string(),
                debit: abs_diff,
                credit: Decimal::ZERO,
            });
            lines.push(VoucherLineInput {
                account_code: acc.to_string(),
                debit: Decimal::ZERO,
                credit: abs_diff,
            });
        }
    }

    Ok((lines, net_diff))
}

/// Runs idempotent period-end FX revaluation (`413` per VAS 10).
#[post("/api/v1/accounting/periods/{period_code}/fx-revaluation")]
pub async fn revalue_period_fx(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    path: web::Path<String>,
    body: web::Json<FxRevaluationRequest>,
) -> Result<HttpResponse, ApiError> {
    let period_code = path.into_inner();
    let currency = body.currency_code.trim().to_uppercase();
    let key = body.idempotency_key.trim();
    if period_code.trim().is_empty() || currency.is_empty() || key.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "period_code, currency_code, and idempotency_key must not be empty".to_string(),
        ));
    }

    let (lines, net_fx_diff) = build_fx_revaluation_lines(&body.monetary_items, body.closing_rate)?;

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let period_end: NaiveDate = sqlx::query_scalar(
        "SELECT end_date FROM accounting_periods WHERE company_id = $1 AND period_code = $2 FOR UPDATE",
    )
    .bind(&client.company_id)
    .bind(period_code.trim())
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    .ok_or_else(|| ApiError::NotFound(format!("period {period_code} not found")))?;

    if let Some((voucher_id, existing_rate, existing_diff, existing_key)) =
        sqlx::query_as::<_, (Option<i64>, Decimal, Decimal, String)>(
            "SELECT voucher_id, closing_rate, net_fx_diff, idempotency_key
             FROM fx_revaluation_runs
             WHERE company_id = $1 AND period_code = $2 AND currency_code = $3",
        )
        .bind(&client.company_id)
        .bind(period_code.trim())
        .bind(&currency)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?
    {
        let _ = tx.rollback().await;
        if existing_key != key {
            return Err(ApiError::Conflict(format!(
                "FX revaluation for {currency} in period {period_code} already ran with a different idempotency_key"
            )));
        }
        return Ok(HttpResponse::Ok().json(FxRevaluationDto {
            period_code,
            currency_code: currency,
            closing_rate: existing_rate,
            net_fx_diff: existing_diff,
            voucher_id,
            replayed: true,
        }));
    }

    ensure_open_period(&mut tx, &client.company_id, period_end).await?;

    let voucher_id = if !lines.is_empty() {
        let (voucher, _) = post_voucher_in_tx(
            &client.pool,
            &mut tx,
            &client.company_id,
            user.user_id,
            period_end,
            &format!("Đánh giá lại chênh lệch tỷ giá {currency} kỳ {period_code}"),
            &body.idempotency_key,
            &lines,
        )
        .await?;
        Some(voucher.id)
    } else {
        None
    };

    sqlx::query(
        "INSERT INTO fx_revaluation_runs (company_id, period_code, voucher_id, idempotency_key, currency_code, closing_rate, net_fx_diff)
         VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(&client.company_id)
    .bind(period_code.trim())
    .bind(voucher_id)
    .bind(key)
    .bind(&currency)
    .bind(body.closing_rate)
    .bind(net_fx_diff)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(FxRevaluationDto {
        period_code,
        currency_code: currency,
        closing_rate: body.closing_rate,
        net_fx_diff,
        voucher_id,
        replayed: false,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fx_revaluation_asset_gain_and_liability_loss_balance() {
        let items = vec![
            FxMonetaryItem {
                account_code: "1122".to_string(),
                is_asset: true,
                foreign_amount: Decimal::new(1_000, 0),
                book_vnd_amount: Decimal::new(25_000_000, 0),
            },
            FxMonetaryItem {
                account_code: "331".to_string(),
                is_asset: false,
                foreign_amount: Decimal::new(400, 0),
                book_vnd_amount: Decimal::new(10_000_000, 0),
            },
        ];
        // Closing rate = 25,500 -> 1122 gain +500,000; 331 loss -200,000; net = +300,000
        let (lines, net) = build_fx_revaluation_lines(&items, Decimal::new(25_500, 0)).unwrap();
        assert_eq!(net, Decimal::new(300_000, 0));
        let debits: Decimal = lines.iter().map(|l| l.debit).sum();
        let credits: Decimal = lines.iter().map(|l| l.credit).sum();
        assert_eq!(debits, credits);
        assert_eq!(debits, Decimal::new(700_000, 0));
    }
}

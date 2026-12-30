//! Invoice-level AR/AP Clearing Allocations & Aging (Wave 10.16, UC-11).

use crate::{
    accounting_core::context::ActiveClient, config::AppConfig, error::ApiError,
    firm::auth::AuthenticatedUser,
};
use actix_web::{HttpResponse, get, web};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use std::collections::{BTreeMap, BTreeSet};

/// One invoice allocation item supplied on a customer receipt or supplier payment.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AllocationInput {
    /// Target open invoice voucher ID (`ar_ap_ledger.voucher_id` with `direction = 'INCREASE'`).
    pub invoice_voucher_id: i64,
    /// Amount allocated to this invoice (`> 0`; VND for VND settlements, or foreign amount if `foreign_amount` omitted).
    pub amount: Decimal,
    /// Optional explicit foreign-currency amount allocated to this invoice (`> 0`).
    #[serde(default)]
    pub foreign_amount: Option<Decimal>,
}

/// Planned invoice clearing item including booked VND and realized FX difference.
#[derive(Debug, Clone)]
pub struct PlannedFxAllocation {
    /// Target invoice voucher ID.
    pub invoice_voucher_id: i64,
    /// Booked VND amount cleared on `131`/`331`.
    pub booked_vnd: Decimal,
    /// Foreign-currency amount cleared (if non-VND).
    pub foreign_amount: Option<Decimal>,
    /// Signed realized FX difference (`settled_vnd - booked_vnd`).
    pub realized_fx_diff: Decimal,
}

/// Aggregated FX clearing plan for a receipt or payment.
#[derive(Debug, Clone)]
pub struct PlannedSettlementAllocations {
    /// Total booked VND cleared across allocated invoices (`131`/`331`).
    pub total_booked_vnd: Decimal,
    /// Total realized FX gain (`515`, `>= 0`).
    pub fx_gain_515: Decimal,
    /// Total realized FX loss (`635`, `>= 0`).
    pub fx_loss_635: Decimal,
    /// Per-invoice clearing items.
    pub items: Vec<PlannedFxAllocation>,
}

/// Pure calculation of VND clearing and realized FX difference (`515`/`635`) for one invoice allocation.
#[allow(clippy::too_many_arguments)]
pub fn compute_fx_allocation_item(
    partner_type: &str,
    settlement_currency: &str,
    settlement_rate: Decimal,
    inv_currency: &str,
    inv_open_vnd: Decimal,
    inv_open_foreign: Option<Decimal>,
    inv_rate: Decimal,
    alloc_vnd: Decimal,
    alloc_foreign_opt: Option<Decimal>,
) -> Result<(Decimal, Option<Decimal>, Decimal, Decimal, Decimal), ApiError> {
    if !inv_currency.eq_ignore_ascii_case(settlement_currency) {
        return Err(ApiError::UnprocessableEntity(format!(
            "CURRENCY_MISMATCH: invoice currency {inv_currency} does not match settlement currency {settlement_currency}"
        )));
    }
    if settlement_currency.eq_ignore_ascii_case("VND") {
        if alloc_vnd <= Decimal::ZERO || alloc_vnd > inv_open_vnd {
            return Err(ApiError::UnprocessableEntity(format!(
                "ALLOCATION_EXCEEDS_OPEN_BALANCE: open {inv_open_vnd}, requested {alloc_vnd}"
            )));
        }
        return Ok((alloc_vnd, None, Decimal::ZERO, Decimal::ZERO, Decimal::ZERO));
    }

    let alloc_foreign = alloc_foreign_opt.unwrap_or(alloc_vnd);
    if alloc_foreign <= Decimal::ZERO {
        return Err(ApiError::UnprocessableEntity(
            "foreign allocation amount must be > 0".to_string(),
        ));
    }
    let open_fx = inv_open_foreign.ok_or_else(|| {
        ApiError::UnprocessableEntity("invoice is missing foreign_amount".to_string())
    })?;
    if alloc_foreign > open_fx {
        return Err(ApiError::UnprocessableEntity(format!(
            "ALLOCATION_EXCEEDS_OPEN_BALANCE: open foreign {open_fx}, requested {alloc_foreign}"
        )));
    }
    let booked_vnd = if alloc_foreign == open_fx {
        inv_open_vnd
    } else {
        (alloc_foreign * inv_rate).round_dp(4).min(inv_open_vnd)
    };
    let settled_vnd = (alloc_foreign * settlement_rate).round_dp(4);
    let diff = settled_vnd - booked_vnd;
    let (gain_515, loss_635) = match partner_type {
        "CUSTOMER" => {
            if diff > Decimal::ZERO {
                (diff, Decimal::ZERO)
            } else {
                (Decimal::ZERO, -diff)
            }
        }
        "SUPPLIER" => {
            if diff < Decimal::ZERO {
                (-diff, Decimal::ZERO)
            } else {
                (Decimal::ZERO, diff)
            }
        }
        _ => (Decimal::ZERO, Decimal::ZERO),
    };
    Ok((booked_vnd, Some(alloc_foreign), diff, gain_515, loss_635))
}

/// Aging bucket classification (`0-30`, `31-60`, `61-90`, `>90`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum AgeBucket {
    /// 0 to 30 days (including future-dated invoices).
    Days0To30,
    /// 31 to 60 days.
    Days31To60,
    /// 61 to 90 days.
    Days61To90,
    /// Over 90 days.
    Over90,
}

/// Classifies invoice age `(as_of - invoice_date).num_days()` into standard aging buckets.
pub fn age_bucket(invoice_date: NaiveDate, as_of: NaiveDate) -> AgeBucket {
    let days = (as_of - invoice_date).num_days();
    if days <= 30 {
        AgeBucket::Days0To30
    } else if days <= 60 {
        AgeBucket::Days31To60
    } else if days <= 90 {
        AgeBucket::Days61To90
    } else {
        AgeBucket::Over90
    }
}

/// Validates invoice allocations: positive amounts, no duplicates, `sum <= total_amount`,
/// and each `alloc <= open_balance`.
pub fn validate_allocations(
    total_amount: Decimal,
    items: &[(i64, Decimal, Decimal)],
) -> Result<(), ApiError> {
    let mut seen = BTreeSet::new();
    let mut sum = Decimal::ZERO;
    for &(inv_id, alloc, open_bal) in items {
        if !seen.insert(inv_id) {
            return Err(ApiError::UnprocessableEntity(format!(
                "duplicate allocation for invoice_voucher_id {inv_id}"
            )));
        }
        if alloc <= Decimal::ZERO {
            return Err(ApiError::UnprocessableEntity(
                "allocation amount must be > 0".to_string(),
            ));
        }
        if alloc > open_bal {
            return Err(ApiError::UnprocessableEntity(format!(
                "ALLOCATION_EXCEEDS_OPEN_BALANCE: invoice {inv_id} open {open_bal}, requested {alloc}"
            )));
        }
        sum += alloc;
    }
    if sum > total_amount {
        return Err(ApiError::UnprocessableEntity(format!(
            "sum of allocations ({sum}) exceeds settlement amount ({total_amount})"
        )));
    }
    Ok(())
}

/// Locks target invoice `ar_ap_ledger` rows, validates open balances & currency,
/// and computes booked VND clearing plus realized FX gain (`515`) / loss (`635`).
#[allow(clippy::too_many_arguments)]
pub async fn plan_fx_allocations_in_tx(
    tx: &mut sqlx::PgConnection,
    company_id: &str,
    partner_type: &str,
    partner_id: i64,
    settlement_currency: &str,
    settlement_foreign_total: Option<Decimal>,
    settlement_vnd_total: Decimal,
    settlement_rate: Decimal,
    allocations: &[AllocationInput],
) -> Result<PlannedSettlementAllocations, ApiError> {
    if allocations.is_empty() {
        return Ok(PlannedSettlementAllocations {
            total_booked_vnd: Decimal::ZERO,
            fx_gain_515: Decimal::ZERO,
            fx_loss_635: Decimal::ZERO,
            items: Vec::new(),
        });
    }
    let mut sorted = allocations.to_vec();
    sorted.sort_by_key(|a| a.invoice_voucher_id);

    let mut seen = BTreeSet::new();
    let mut total_booked_vnd = Decimal::ZERO;
    let mut total_gain_515 = Decimal::ZERO;
    let mut total_loss_635 = Decimal::ZERO;
    let mut sum_alloc_fx = Decimal::ZERO;
    let mut sum_alloc_vnd = Decimal::ZERO;
    let mut items = Vec::with_capacity(sorted.len());

    for item in &sorted {
        if !seen.insert(item.invoice_voucher_id) {
            return Err(ApiError::UnprocessableEntity(format!(
                "duplicate allocation for invoice_voucher_id {}",
                item.invoice_voucher_id
            )));
        }
        let inv = sqlx::query_as::<_, (Decimal, String, Option<Decimal>, Decimal)>(
            "SELECT l.amount, l.currency_code, l.foreign_amount, l.exchange_rate
             FROM ar_ap_ledger l
             JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
             WHERE l.company_id = $1
               AND l.partner_type = $2
               AND l.partner_id = $3
               AND l.voucher_id = $4
               AND l.direction = 'INCREASE'
               AND v.status = 'POSTED'
               AND v.correction_type IS DISTINCT FROM 'FULL_REVERSAL'
             FOR UPDATE OF l",
        )
        .bind(company_id)
        .bind(partner_type)
        .bind(partner_id)
        .bind(item.invoice_voucher_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

        let (orig_vnd, inv_currency, orig_fx, inv_rate) = inv.ok_or_else(|| {
            ApiError::UnprocessableEntity(format!(
                "open invoice voucher {} not found for partner {}",
                item.invoice_voucher_id, partner_id
            ))
        })?;

        let (already_vnd, already_fx): (Decimal, Decimal) = sqlx::query_as(
            "SELECT COALESCE(SUM(a.amount), 0), COALESCE(SUM(COALESCE(a.foreign_amount, 0)), 0)
             FROM ar_ap_allocations a
             JOIN vouchers sv ON sv.id = a.settlement_voucher_id AND sv.company_id = a.company_id
             WHERE a.company_id = $1
               AND a.invoice_voucher_id = $2
               AND a.partner_type = $3
               AND a.partner_id = $4
               AND sv.status = 'POSTED'",
        )
        .bind(company_id)
        .bind(item.invoice_voucher_id)
        .bind(partner_type)
        .bind(partner_id)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

        let open_vnd = orig_vnd - already_vnd;
        let open_fx = orig_fx.map(|f| f - already_fx);

        let (booked_vnd, fx_opt, diff, gain, loss) = compute_fx_allocation_item(
            partner_type,
            settlement_currency,
            settlement_rate,
            &inv_currency,
            open_vnd,
            open_fx,
            inv_rate,
            item.amount,
            item.foreign_amount,
        )?;
        total_booked_vnd += booked_vnd;
        total_gain_515 += gain;
        total_loss_635 += loss;
        if let Some(fx) = fx_opt {
            sum_alloc_fx += fx;
        } else {
            sum_alloc_vnd += booked_vnd;
        }
        items.push(PlannedFxAllocation {
            invoice_voucher_id: item.invoice_voucher_id,
            booked_vnd,
            foreign_amount: fx_opt,
            realized_fx_diff: diff,
        });
    }

    if let Some(fx_total) = settlement_foreign_total {
        if sum_alloc_fx > fx_total {
            return Err(ApiError::UnprocessableEntity(format!(
                "sum of foreign allocations ({sum_alloc_fx}) exceeds settlement foreign_amount ({fx_total})"
            )));
        }
    } else if sum_alloc_vnd > settlement_vnd_total {
        return Err(ApiError::UnprocessableEntity(format!(
            "sum of allocations ({sum_alloc_vnd}) exceeds settlement amount ({settlement_vnd_total})"
        )));
    }

    Ok(PlannedSettlementAllocations {
        total_booked_vnd,
        fx_gain_515: total_gain_515,
        fx_loss_635: total_loss_635,
        items,
    })
}

/// Inserts planned `ar_ap_allocations` rows after the settlement voucher is created.
pub async fn insert_planned_allocations_in_tx(
    tx: &mut sqlx::PgConnection,
    company_id: &str,
    partner_type: &str,
    partner_id: i64,
    settlement_voucher_id: i64,
    items: &[PlannedFxAllocation],
) -> Result<(), ApiError> {
    for item in items {
        sqlx::query(
            "INSERT INTO ar_ap_allocations
                (company_id, partner_type, partner_id, invoice_voucher_id, settlement_voucher_id, amount, foreign_amount, realized_fx_diff)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(company_id)
        .bind(partner_type)
        .bind(partner_id)
        .bind(item.invoice_voucher_id)
        .bind(settlement_voucher_id)
        .bind(item.booked_vnd)
        .bind(item.foreign_amount)
        .bind(item.realized_fx_diff)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    }
    Ok(())
}

/// Locks target invoice `ar_ap_ledger` rows in ascending `invoice_voucher_id` order,
/// validates open balances, and inserts `ar_ap_allocations` rows atomically.
pub async fn apply_allocations_in_tx(
    tx: &mut sqlx::PgConnection,
    company_id: &str,
    partner_type: &str,
    partner_id: i64,
    settlement_voucher_id: i64,
    total_amount: Decimal,
    allocations: &[AllocationInput],
) -> Result<(), ApiError> {
    let plan = plan_fx_allocations_in_tx(
        tx,
        company_id,
        partner_type,
        partner_id,
        "VND",
        None,
        total_amount,
        Decimal::ONE,
        allocations,
    )
    .await?;
    insert_planned_allocations_in_tx(
        tx,
        company_id,
        partner_type,
        partner_id,
        settlement_voucher_id,
        &plan.items,
    )
    .await
}

/// Query parameters for open invoices.
#[derive(Debug, Deserialize)]
pub struct OpenInvoicesQuery {
    /// `CUSTOMER` or `SUPPLIER`.
    pub partner_type: String,
    /// Optional partner ID filter.
    pub partner_id: Option<i64>,
}

/// Open invoice DTO.
#[derive(Debug, Serialize)]
pub struct OpenInvoiceDto {
    /// Invoice voucher ID.
    pub voucher_id: i64,
    /// Voucher number.
    pub voucher_number: String,
    /// Partner ID.
    pub partner_id: i64,
    /// Posting date (`YYYY-MM-DD`).
    pub posting_date: NaiveDate,
    /// Original invoice amount (VND).
    pub original_amount: Decimal,
    /// Allocated/settled amount so far (VND).
    pub allocated_amount: Decimal,
    /// Remaining open amount (VND).
    pub open_amount: Decimal,
    /// Invoice currency code (`VND`, `USD`, etc.).
    pub currency_code: String,
    /// Invoice booked exchange rate to VND.
    pub exchange_rate: Decimal,
    /// Original foreign-currency amount (when `currency_code != 'VND'`).
    pub original_foreign_amount: Option<Decimal>,
    /// Allocated foreign-currency amount so far.
    pub allocated_foreign_amount: Decimal,
    /// Remaining open foreign-currency amount.
    pub open_foreign_amount: Option<Decimal>,
}

fn validate_partner_type(raw: &str) -> Result<&str, ApiError> {
    match raw {
        "CUSTOMER" | "SUPPLIER" => Ok(raw),
        _ => Err(ApiError::UnprocessableEntity(
            "partner_type must be CUSTOMER or SUPPLIER".to_string(),
        )),
    }
}

/// Lists open invoices with remaining unallocated balances for AR (`CUSTOMER`) or AP (`SUPPLIER`).
#[get("/api/v1/treasury/ar-ap/open-invoices")]
pub async fn list_open_invoices(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    query: web::Query<OpenInvoicesQuery>,
) -> Result<HttpResponse, ApiError> {
    let partner_type = validate_partner_type(query.partner_type.trim())?;
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    let rows = sqlx::query_as::<
        _,
        (
            i64,
            String,
            i64,
            NaiveDate,
            Decimal,
            Decimal,
            String,
            Decimal,
            Option<Decimal>,
            Decimal,
        ),
    >(
        "SELECT l.voucher_id,
                v.voucher_number,
                l.partner_id,
                l.posting_date,
                l.amount,
                COALESCE(SUM(CASE WHEN sv.id IS NOT NULL THEN a.amount ELSE 0 END), 0) AS allocated_amount,
                l.currency_code,
                l.exchange_rate,
                l.foreign_amount,
                COALESCE(SUM(CASE WHEN sv.id IS NOT NULL THEN COALESCE(a.foreign_amount, 0) ELSE 0 END), 0) AS allocated_foreign_amount
         FROM ar_ap_ledger l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         LEFT JOIN ar_ap_allocations a
           ON a.company_id = l.company_id
          AND a.invoice_voucher_id = l.voucher_id
          AND a.partner_type = l.partner_type
          AND a.partner_id = l.partner_id
         LEFT JOIN vouchers sv
           ON sv.id = a.settlement_voucher_id
          AND sv.company_id = a.company_id
          AND sv.status = 'POSTED'
         WHERE l.company_id = $1
           AND l.partner_type = $2
           AND ($3::bigint IS NULL OR l.partner_id = $3)
           AND l.direction = 'INCREASE'
           AND v.status = 'POSTED'
           AND v.correction_type IS DISTINCT FROM 'FULL_REVERSAL'
         GROUP BY l.voucher_id, v.voucher_number, l.partner_id, l.posting_date, l.amount,
                  l.currency_code, l.exchange_rate, l.foreign_amount
         HAVING l.amount - COALESCE(SUM(CASE WHEN sv.id IS NOT NULL THEN a.amount ELSE 0 END), 0) > 0
         ORDER BY l.posting_date ASC, l.voucher_id ASC",
    )
    .bind(&client.company_id)
    .bind(partner_type)
    .bind(query.partner_id)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let items: Vec<OpenInvoiceDto> = rows
        .into_iter()
        .map(
            |(
                voucher_id,
                voucher_number,
                partner_id,
                posting_date,
                original_amount,
                allocated_amount,
                currency_code,
                exchange_rate,
                original_foreign_amount,
                allocated_foreign_amount,
            )| {
                let open_foreign_amount =
                    original_foreign_amount.map(|fx| fx - allocated_foreign_amount);
                OpenInvoiceDto {
                    voucher_id,
                    voucher_number,
                    partner_id,
                    posting_date,
                    original_amount,
                    allocated_amount,
                    open_amount: original_amount - allocated_amount,
                    currency_code,
                    exchange_rate,
                    original_foreign_amount,
                    allocated_foreign_amount,
                    open_foreign_amount,
                }
            },
        )
        .collect();

    Ok(HttpResponse::Ok().json(items))
}

/// Query parameters for AR/AP aging report.
#[derive(Debug, Deserialize)]
pub struct AgingQuery {
    /// `CUSTOMER` or `SUPPLIER`.
    pub partner_type: String,
    /// Cut-off date (`YYYY-MM-DD`).
    pub as_of: NaiveDate,
}

/// Per-partner aging row.
#[derive(Debug, Serialize)]
pub struct PartnerAgingRow {
    /// Partner ID.
    pub partner_id: i64,
    /// 0–30 days.
    pub bucket_0_30: Decimal,
    /// 31–60 days.
    pub bucket_31_60: Decimal,
    /// 61–90 days.
    pub bucket_61_90: Decimal,
    /// Over 90 days.
    pub bucket_over_90: Decimal,
    /// Unapplied receipts/payments/returns (`DECREASE` not allocated to an invoice).
    pub unapplied_credits: Decimal,
    /// Net balance (`sum(buckets) - unapplied_credits`, matching `ar-ap/summary`).
    pub net_balance: Decimal,
}

/// Returns AR/AP aging buckets (`0-30`, `31-60`, `61-90`, `>90`) + unapplied credits as of `as_of`.
#[get("/api/v1/treasury/ar-ap/aging")]
pub async fn ar_ap_aging(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    query: web::Query<AgingQuery>,
) -> Result<HttpResponse, ApiError> {
    let partner_type = validate_partner_type(query.partner_type.trim())?;
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    let inv_rows = sqlx::query_as::<_, (i64, NaiveDate, Decimal, Decimal)>(
        "SELECT l.partner_id,
                l.posting_date,
                l.amount,
                COALESCE(SUM(CASE WHEN sv.posting_date <= $3 AND sv.status = 'POSTED' THEN a.amount ELSE 0 END), 0) AS allocated
         FROM ar_ap_ledger l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         LEFT JOIN ar_ap_allocations a
           ON a.company_id = l.company_id
          AND a.invoice_voucher_id = l.voucher_id
          AND a.partner_type = l.partner_type
          AND a.partner_id = l.partner_id
         LEFT JOIN vouchers sv
           ON sv.id = a.settlement_voucher_id AND sv.company_id = a.company_id
         WHERE l.company_id = $1
           AND l.partner_type = $2
           AND l.direction = 'INCREASE'
           AND l.posting_date <= $3
           AND v.status = 'POSTED'
           AND v.correction_type IS DISTINCT FROM 'FULL_REVERSAL'
         GROUP BY l.partner_id, l.voucher_id, l.posting_date, l.amount",
    )
    .bind(&client.company_id)
    .bind(partner_type)
    .bind(query.as_of)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let unapplied_rows = sqlx::query_as::<_, (i64, Decimal)>(
        "SELECT d.partner_id,
                COALESCE(SUM(d.amount), 0) - COALESCE(SUM(a.alloc_sum), 0) AS unapplied
         FROM ar_ap_ledger d
         JOIN vouchers v ON v.id = d.voucher_id AND v.company_id = d.company_id
         LEFT JOIN (
             SELECT a.company_id, a.settlement_voucher_id, SUM(a.amount) AS alloc_sum
             FROM ar_ap_allocations a
             JOIN vouchers iv
               ON iv.id = a.invoice_voucher_id AND iv.company_id = a.company_id
             WHERE iv.posting_date <= $3
               AND iv.status = 'POSTED'
               AND iv.correction_type IS DISTINCT FROM 'FULL_REVERSAL'
             GROUP BY a.company_id, a.settlement_voucher_id
         ) a ON a.company_id = d.company_id AND a.settlement_voucher_id = d.voucher_id
         WHERE d.company_id = $1
           AND d.partner_type = $2
           AND d.direction = 'DECREASE'
           AND d.posting_date <= $3
           AND v.status = 'POSTED'
         GROUP BY d.partner_id",
    )
    .bind(&client.company_id)
    .bind(partner_type)
    .bind(query.as_of)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let mut by_partner: BTreeMap<i64, PartnerAgingRow> = BTreeMap::new();
    fn entry_for(map: &mut BTreeMap<i64, PartnerAgingRow>, pid: i64) -> &mut PartnerAgingRow {
        map.entry(pid).or_insert(PartnerAgingRow {
            partner_id: pid,
            bucket_0_30: Decimal::ZERO,
            bucket_31_60: Decimal::ZERO,
            bucket_61_90: Decimal::ZERO,
            bucket_over_90: Decimal::ZERO,
            unapplied_credits: Decimal::ZERO,
            net_balance: Decimal::ZERO,
        })
    }

    for (pid, pdate, orig, alloc) in inv_rows {
        let open = orig - alloc;
        if open <= Decimal::ZERO {
            continue;
        }
        let row = entry_for(&mut by_partner, pid);
        match age_bucket(pdate, query.as_of) {
            AgeBucket::Days0To30 => row.bucket_0_30 += open,
            AgeBucket::Days31To60 => row.bucket_31_60 += open,
            AgeBucket::Days61To90 => row.bucket_61_90 += open,
            AgeBucket::Over90 => row.bucket_over_90 += open,
        }
    }

    for (pid, unapplied) in unapplied_rows {
        if unapplied != Decimal::ZERO {
            let row = entry_for(&mut by_partner, pid);
            row.unapplied_credits += unapplied;
        }
    }

    for row in by_partner.values_mut() {
        row.net_balance =
            row.bucket_0_30 + row.bucket_31_60 + row.bucket_61_90 + row.bucket_over_90
                - row.unapplied_credits;
    }

    let rows: Vec<PartnerAgingRow> = by_partner.into_values().collect();
    let total_net: Decimal = rows.iter().map(|r| r.net_balance).sum();
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "partner_type": partner_type,
        "as_of": query.as_of,
        "total_net_balance": total_net,
        "partners": rows
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn age_bucket_boundaries_are_exact() {
        let as_of = NaiveDate::from_ymd_opt(2026, 3, 31).unwrap();
        assert_eq!(
            age_bucket(NaiveDate::from_ymd_opt(2026, 3, 1).unwrap(), as_of),
            AgeBucket::Days0To30
        );
        assert_eq!(
            age_bucket(NaiveDate::from_ymd_opt(2026, 2, 28).unwrap(), as_of),
            AgeBucket::Days31To60
        );
        assert_eq!(
            age_bucket(NaiveDate::from_ymd_opt(2026, 1, 15).unwrap(), as_of),
            AgeBucket::Days61To90
        );
        assert_eq!(
            age_bucket(NaiveDate::from_ymd_opt(2025, 10, 1).unwrap(), as_of),
            AgeBucket::Over90
        );
        // Future-dated invoice -> 0-30
        assert_eq!(
            age_bucket(NaiveDate::from_ymd_opt(2026, 4, 5).unwrap(), as_of),
            AgeBucket::Days0To30
        );
    }

    #[test]
    fn validate_allocations_enforces_sum_open_and_uniqueness() {
        assert!(
            validate_allocations(
                Decimal::new(150, 0),
                &[
                    (1, Decimal::new(100, 0), Decimal::new(100, 0)),
                    (2, Decimal::new(50, 0), Decimal::new(200, 0)),
                ]
            )
            .is_ok()
        );
        assert!(
            validate_allocations(
                Decimal::new(150, 0),
                &[(1, Decimal::new(101, 0), Decimal::new(100, 0))]
            )
            .is_err()
        );
        assert!(
            validate_allocations(
                Decimal::new(100, 0),
                &[
                    (1, Decimal::new(60, 0), Decimal::new(100, 0)),
                    (2, Decimal::new(50, 0), Decimal::new(100, 0)),
                ]
            )
            .is_err()
        );
        assert!(
            validate_allocations(
                Decimal::new(100, 0),
                &[
                    (1, Decimal::new(50, 0), Decimal::new(100, 0)),
                    (1, Decimal::new(50, 0), Decimal::new(100, 0)),
                ]
            )
            .is_err()
        );
    }

    #[test]
    fn compute_fx_allocation_calculates_515_gain_and_635_loss_and_blocks_mismatch() {
        // Customer USD receipt at higher rate -> 515 gain
        let (booked, fx, diff, gain, loss) = compute_fx_allocation_item(
            "CUSTOMER",
            "USD",
            Decimal::new(25_500, 0),
            "USD",
            Decimal::new(25_000_000, 0),
            Some(Decimal::new(1_000, 0)),
            Decimal::new(25_000, 0),
            Decimal::new(1_000, 0),
            Some(Decimal::new(1_000, 0)),
        )
        .unwrap();
        assert_eq!(booked, Decimal::new(25_000_000, 0));
        assert_eq!(fx, Some(Decimal::new(1_000, 0)));
        assert_eq!(diff, Decimal::new(500_000, 0));
        assert_eq!(gain, Decimal::new(500_000, 0));
        assert_eq!(loss, Decimal::ZERO);

        // Supplier partial USD payment at higher rate -> 635 loss
        let (booked2, fx2, diff2, gain2, loss2) = compute_fx_allocation_item(
            "SUPPLIER",
            "USD",
            Decimal::new(25_200, 0),
            "USD",
            Decimal::new(25_000_000, 0),
            Some(Decimal::new(1_000, 0)),
            Decimal::new(25_000, 0),
            Decimal::new(400, 0),
            Some(Decimal::new(400, 0)),
        )
        .unwrap();
        assert_eq!(booked2, Decimal::new(10_000_000, 0));
        assert_eq!(fx2, Some(Decimal::new(400, 0)));
        assert_eq!(diff2, Decimal::new(80_000, 0));
        assert_eq!(gain2, Decimal::ZERO);
        assert_eq!(loss2, Decimal::new(80_000, 0));

        // Currency mismatch rejected
        assert!(
            compute_fx_allocation_item(
                "CUSTOMER",
                "VND",
                Decimal::ONE,
                "USD",
                Decimal::new(25_000_000, 0),
                Some(Decimal::new(1_000, 0)),
                Decimal::new(25_000, 0),
                Decimal::new(25_000_000, 0),
                None,
            )
            .is_err()
        );
    }
}

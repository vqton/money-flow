//! Financial Statement Notes (`B 09-DN` — Thuyết minh BCTC) per Circular 99/2025/TT-BTC.

use crate::{
    accounting_core::context::ActiveClient, config::AppConfig, error::ApiError,
    firm::auth::AuthenticatedUser, reporting::compute_income_statement_for_period,
};
use actix_web::{HttpResponse, get, web};
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

/// Query parameters for `GET /api/v1/reports/financial-notes`.
#[derive(Debug, Deserialize)]
pub struct FinancialNotesQuery {
    /// Cut-off date (`YYYY-MM-DD`).
    pub as_of: NaiveDate,
    /// Period code for P&L notes (e.g. `2026-12`).
    pub period_code: String,
}

/// Account balance breakdown item for `B 09-DN`.
#[derive(Debug, Serialize)]
pub struct NoteAccountBalance {
    /// Account code.
    pub account_code: String,
    /// Vietnamese account name.
    pub name_vi: String,
    /// Net balance (`debit - credit` for Asset/Expense; `credit - debit` for Liability/Equity/Revenue).
    pub balance: Decimal,
}

/// Returns structured `B 09-DN` Financial Statement Notes reconciling with `B 01-DN` & `B 02-DN`.
#[get("/api/v1/reports/financial-notes")]
pub async fn financial_notes(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    query: web::Query<FinancialNotesQuery>,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    let profile = sqlx::query_as::<_, (String, String, i16, String)>(
        "SELECT legal_name, regime_code, fiscal_year_start_month, functional_currency
         FROM company_profile WHERE company_id = $1",
    )
    .bind(&client.company_id)
    .fetch_optional(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let gl_balances = sqlx::query_as::<_, (String, String, Decimal)>(
        "SELECT l.account_code,
                COALESCE(c.name_vi, l.account_code) AS name_vi,
                COALESCE(SUM(l.debit - l.credit), 0) AS net_dr
         FROM voucher_lines l
         JOIN vouchers v ON v.id = l.voucher_id AND v.company_id = l.company_id
         LEFT JOIN chart_of_accounts c
           ON c.company_id = l.company_id AND c.account_code = l.account_code
         WHERE l.company_id = $1 AND v.status IN ('POSTED', 'REVERSED') AND v.posting_date <= $2
         GROUP BY l.account_code, c.name_vi
         HAVING COALESCE(SUM(l.debit - l.credit), 0) != 0
         ORDER BY l.account_code ASC",
    )
    .bind(&client.company_id)
    .bind(query.as_of)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let mut cash = Vec::new();
    let mut fixed_assets = Vec::new();
    let mut taxes = Vec::new();
    let mut equity = Vec::new();

    for (code, name_vi, net_dr) in gl_balances {
        if code.starts_with("111") || code.starts_with("112") || code.starts_with("113") {
            cash.push(NoteAccountBalance {
                account_code: code,
                name_vi,
                balance: net_dr,
            });
        } else if code.starts_with("211")
            || code.starts_with("212")
            || code.starts_with("213")
            || code.starts_with("214")
        {
            fixed_assets.push(NoteAccountBalance {
                account_code: code,
                name_vi,
                balance: net_dr,
            });
        } else if code.starts_with("133") || code.starts_with("333") {
            taxes.push(NoteAccountBalance {
                account_code: code.clone(),
                name_vi,
                balance: if code.starts_with("333") {
                    -net_dr
                } else {
                    net_dr
                },
            });
        } else if code.starts_with("411") || code.starts_with("421") {
            equity.push(NoteAccountBalance {
                account_code: code,
                name_vi,
                balance: -net_dr,
            });
        }
    }

    let inv_items = sqlx::query_as::<_, (String, String, Decimal, Decimal)>(
        "SELECT i.sku,
                i.name,
                COALESCE(SUM(CASE
                    WHEN m.movement_type IN ('OPENING', 'RECEIPT', 'RETURN_IN', 'TRANSFER_IN') THEN m.qty
                    ELSE -m.qty
                END), 0) AS qty_on_hand,
                COALESCE(SUM(CASE
                    WHEN m.movement_type IN ('OPENING', 'RECEIPT', 'RETURN_IN') THEN m.total_cost
                    WHEN m.movement_type IN ('ISSUE', 'RETURN_OUT') THEN -m.total_cost
                    ELSE 0
                END), 0) AS total_value
         FROM inventory_movements m
         JOIN items i ON i.company_id = m.company_id AND i.id = m.item_id
         LEFT JOIN vouchers v ON v.id = m.voucher_id AND v.company_id = m.company_id
         WHERE m.company_id = $1
           AND m.movement_date <= $2
           AND (m.voucher_id IS NULL OR v.status IN ('POSTED', 'REVERSED'))
         GROUP BY i.sku, i.name
         HAVING COALESCE(SUM(CASE
                    WHEN m.movement_type IN ('OPENING', 'RECEIPT', 'RETURN_IN', 'TRANSFER_IN') THEN m.qty
                    ELSE -m.qty
                END), 0) != 0
             OR COALESCE(SUM(CASE
                    WHEN m.movement_type IN ('OPENING', 'RECEIPT', 'RETURN_IN') THEN m.total_cost
                    WHEN m.movement_type IN ('ISSUE', 'RETURN_OUT') THEN -m.total_cost
                    ELSE 0
                END), 0) != 0
         ORDER BY i.sku ASC",
    )
    .bind(&client.company_id)
    .bind(query.as_of)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let inventory_summary: Vec<serde_json::Value> = inv_items
        .into_iter()
        .map(|(sku, name, qty, value)| {
            serde_json::json!({ "sku": sku, "name": name, "qty_on_hand": qty, "total_value": value })
        })
        .collect();

    let pnl =
        compute_income_statement_for_period(&client.pool, &client.company_id, &query.period_code)
            .await?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "as_of": query.as_of,
        "period_code": query.period_code,
        "company": profile.map(|(legal_name, regime_code, fiscal_year_start_month, functional_currency)| {
            serde_json::json!({
                "company_id": client.company_id,
                "legal_name": legal_name,
                "regime_code": regime_code,
                "fiscal_year_start_month": fiscal_year_start_month,
                "functional_currency": functional_currency
            })
        }),
        "cash_breakdown": cash,
        "fixed_assets": fixed_assets,
        "inventory_summary": inventory_summary,
        "taxes": taxes,
        "equity": equity,
        "pnl_breakdown": pnl
    })))
}

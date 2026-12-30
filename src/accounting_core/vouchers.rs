//! Core Accounting: atomic voucher posting, voiding, listing, and GL trial balance.

use crate::{
    accounting_core::{
        VoucherLineInput, context::ActiveClient, foundation::ensure_open_period,
        validate_voucher_lines,
    },
    config::AppConfig,
    error::ApiError,
    firm::auth::AuthenticatedUser,
};
use actix_web::{HttpResponse, get, post, web};
use chrono::{Datelike, NaiveDate};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

/// Computes the contra movement type and signed `(qty_delta, cost_delta)` on `inventory_balances`
/// when reversing an existing `inventory_movements` row.
pub fn compute_inventory_reversal_delta(
    movement_type: &str,
    qty: Decimal,
    total_cost: Decimal,
) -> Result<(&'static str, Decimal, Decimal), ApiError> {
    match movement_type {
        "RECEIPT" | "RETURN_IN" | "TRANSFER_IN" => Ok(("ISSUE", -qty, -total_cost)),
        "ISSUE" | "RETURN_OUT" | "TRANSFER_OUT" => Ok(("RECEIPT", qty, total_cost)),
        other => Err(ApiError::UnprocessableEntity(format!(
            "UNSUPPORTED_REVERSAL_INVENTORY: unknown movement_type {other}"
        ))),
    }
}

/// Classifies GL account codes that belong to subledgers without automated full reversal support.
pub fn classify_unsupported_reversal_account(
    account_code: &str,
    custom_inventory_accounts: &[String],
) -> Option<&'static str> {
    if account_code.starts_with("151")
        || account_code.starts_with("152")
        || account_code.starts_with("153")
        || account_code.starts_with("155")
        || account_code.starts_with("156")
        || account_code.starts_with("157")
        || account_code.starts_with("158")
        || custom_inventory_accounts
            .iter()
            .any(|a| !a.is_empty() && account_code.starts_with(a.as_str()))
    {
        return Some("INVENTORY");
    }
    if account_code.starts_with("154")
        || account_code.starts_with("621")
        || account_code.starts_with("622")
        || account_code.starts_with("623")
        || account_code.starts_with("627")
    {
        return Some("PROJECT_COST");
    }
    None
}

/// Formats a gapless voucher number (`JV-YYYYMM-NNNNNN`).
pub fn format_voucher_number(posting_date: NaiveDate, seq: u64) -> String {
    format!(
        "JV-{:04}{:02}-{seq:06}",
        posting_date.year(),
        posting_date.month()
    )
}

/// Request line item for posting a voucher.
#[derive(Debug, Deserialize)]
pub struct PostVoucherLineRequest {
    /// Account code in `chart_of_accounts`.
    pub account_code: String,
    /// Debit amount (`>= 0`).
    pub debit: Decimal,
    /// Credit amount (`>= 0`).
    pub credit: Decimal,
}

/// Optional statutory e-invoice metadata (ND 123/2020/ND-CP & TT 78/2021/TT-BTC).
#[derive(Debug, Clone, Default, Deserialize)]
pub struct EInvoiceMeta {
    /// E-invoice serial (e.g. `1C26TAA`).
    #[serde(default)]
    pub invoice_serial: Option<String>,
    /// E-invoice number (e.g. `0000123`).
    #[serde(default)]
    pub invoice_no: Option<String>,
    /// E-invoice issue date (`YYYY-MM-DD`).
    #[serde(default)]
    pub invoice_date: Option<NaiveDate>,
    /// Counterparty tax code (MST).
    #[serde(default)]
    pub partner_tax_code: Option<String>,
}

/// Optional AR/AP subledger entry attached to a manual voucher (`131`/`331`, VND or FX).
#[derive(Debug, Deserialize)]
pub struct VoucherArApSubledgerInput {
    /// `CUSTOMER` or `SUPPLIER`.
    pub partner_type: String,
    /// Partner ID (`customers.id` or `suppliers.id`).
    pub partner_id: i64,
    /// `INCREASE` or `DECREASE`.
    pub direction: String,
    /// Functional VND amount (`> 0`).
    pub amount: Decimal,
    /// Currency code (defaults to `VND`).
    #[serde(default)]
    pub currency_code: Option<String>,
    /// Foreign-currency amount (`> 0` when `currency_code != 'VND'`).
    #[serde(default)]
    pub foreign_amount: Option<Decimal>,
    /// Exchange rate to VND (defaults to `1.0`).
    #[serde(default)]
    pub exchange_rate: Option<Decimal>,
}

/// Request payload to post a balanced double-entry voucher.
#[derive(Debug, Deserialize)]
pub struct PostVoucherRequest {
    /// Posting date (`YYYY-MM-DD`).
    pub posting_date: NaiveDate,
    /// Voucher description.
    pub description: String,
    /// Client-supplied idempotency key.
    pub idempotency_key: String,
    /// Journal lines (`>= 2`).
    pub lines: Vec<PostVoucherLineRequest>,
    /// Optional e-invoice serial.
    #[serde(default)]
    pub invoice_serial: Option<String>,
    /// Optional e-invoice number.
    #[serde(default)]
    pub invoice_no: Option<String>,
    /// Optional e-invoice date.
    #[serde(default)]
    pub invoice_date: Option<NaiveDate>,
    /// Optional counterparty tax code (MST).
    #[serde(default)]
    pub partner_tax_code: Option<String>,
    /// Optional AR/AP subledger entry (supports foreign-currency invoices).
    #[serde(default)]
    pub ar_ap_subledger: Option<VoucherArApSubledgerInput>,
}

/// Voucher summary DTO.
#[derive(Debug, Serialize)]
pub struct VoucherDto {
    /// Internal voucher ID.
    pub id: i64,
    /// Server-assigned gapless voucher number.
    pub voucher_number: String,
    /// Posting date.
    pub posting_date: NaiveDate,
    /// Accounting period code.
    pub period_code: String,
    /// Description.
    pub description: String,
    /// `POSTED` or `VOIDED`.
    pub status: String,
}

/// Checks whether a persisted voucher and its lines match a normalized request payload.
pub fn voucher_payload_matches(
    existing_date: NaiveDate,
    existing_description: &str,
    existing_lines: &[(String, Decimal, Decimal)],
    req_date: NaiveDate,
    req_description: &str,
    req_lines: &[VoucherLineInput],
) -> bool {
    if existing_date != req_date
        || existing_description != req_description.trim()
        || existing_lines.len() != req_lines.len()
    {
        return false;
    }
    existing_lines
        .iter()
        .zip(req_lines.iter())
        .all(|((acc, dr, cr), req)| {
            *acc == req.account_code && *dr == req.debit && *cr == req.credit
        })
}

async fn resolve_idempotent_voucher_dto(
    conn: &mut sqlx::PgConnection,
    company_id: &str,
    idempotency_key: &str,
    req_date: NaiveDate,
    req_description: &str,
    req_lines: &[VoucherLineInput],
) -> Result<Option<VoucherDto>, ApiError> {
    let Some((id, voucher_number, posting_date, period_code, description, status)) =
        sqlx::query_as::<_, (i64, String, NaiveDate, String, String, String)>(
            "SELECT id, voucher_number, posting_date, period_code, description, status
             FROM vouchers WHERE company_id = $1 AND idempotency_key = $2",
        )
        .bind(company_id)
        .bind(idempotency_key)
        .fetch_optional(&mut *conn)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?
    else {
        return Ok(None);
    };

    let existing_lines = sqlx::query_as::<_, (String, Decimal, Decimal)>(
        "SELECT account_code, debit, credit
         FROM voucher_lines
         WHERE company_id = $1 AND voucher_id = $2
         ORDER BY line_no",
    )
    .bind(company_id)
    .bind(id)
    .fetch_all(&mut *conn)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    if !voucher_payload_matches(
        posting_date,
        &description,
        &existing_lines,
        req_date,
        req_description,
        req_lines,
    ) {
        return Err(ApiError::Conflict(
            "idempotency_key already used with a different payload".to_string(),
        ));
    }

    Ok(Some(VoucherDto {
        id,
        voucher_number,
        posting_date,
        period_code,
        description,
        status,
    }))
}

async fn resolve_idempotent_voucher(
    conn: &mut sqlx::PgConnection,
    company_id: &str,
    idempotency_key: &str,
    req_date: NaiveDate,
    req_description: &str,
    req_lines: &[VoucherLineInput],
) -> Result<Option<HttpResponse>, ApiError> {
    Ok(resolve_idempotent_voucher_dto(
        conn,
        company_id,
        idempotency_key,
        req_date,
        req_description,
        req_lines,
    )
    .await?
    .map(|dto| HttpResponse::Ok().json(dto)))
}

/// Shared transactional journal posting helper reused by core GL, Treasury, and Trading modules.
/// Returns `(VoucherDto, created: bool)` where `created == false` indicates an idempotent replay.
#[allow(clippy::too_many_arguments)]
pub async fn post_voucher_in_tx(
    pool: &PgPool,
    tx: &mut sqlx::PgConnection,
    company_id: &str,
    user_id: i64,
    posting_date: NaiveDate,
    description: &str,
    idempotency_key: &str,
    lines: &[VoucherLineInput],
) -> Result<(VoucherDto, bool), ApiError> {
    post_voucher_with_correction_in_tx(
        pool,
        tx,
        company_id,
        user_id,
        posting_date,
        description,
        idempotency_key,
        lines,
        None,
    )
    .await
}

/// Shared transactional journal posting helper with optional `correction_type` (`FULL_REVERSAL` or `ADJUSTMENT`).
#[allow(clippy::too_many_arguments)]
pub async fn post_voucher_with_correction_in_tx(
    pool: &PgPool,
    tx: &mut sqlx::PgConnection,
    company_id: &str,
    user_id: i64,
    posting_date: NaiveDate,
    description: &str,
    idempotency_key: &str,
    lines: &[VoucherLineInput],
    correction_type: Option<&str>,
) -> Result<(VoucherDto, bool), ApiError> {
    post_voucher_core_in_tx(
        pool,
        tx,
        company_id,
        user_id,
        posting_date,
        description,
        idempotency_key,
        lines,
        correction_type,
        None,
    )
    .await
}

/// Shared transactional journal posting helper with optional statutory e-invoice metadata.
#[allow(clippy::too_many_arguments)]
pub async fn post_voucher_with_einvoice_in_tx(
    pool: &PgPool,
    tx: &mut sqlx::PgConnection,
    company_id: &str,
    user_id: i64,
    posting_date: NaiveDate,
    description: &str,
    idempotency_key: &str,
    lines: &[VoucherLineInput],
    einvoice: Option<&EInvoiceMeta>,
) -> Result<(VoucherDto, bool), ApiError> {
    post_voucher_core_in_tx(
        pool,
        tx,
        company_id,
        user_id,
        posting_date,
        description,
        idempotency_key,
        lines,
        None,
        einvoice,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
async fn post_voucher_core_in_tx(
    pool: &PgPool,
    tx: &mut sqlx::PgConnection,
    company_id: &str,
    user_id: i64,
    posting_date: NaiveDate,
    description: &str,
    idempotency_key: &str,
    lines: &[VoucherLineInput],
    correction_type: Option<&str>,
    einvoice: Option<&EInvoiceMeta>,
) -> Result<(VoucherDto, bool), ApiError> {
    let key = idempotency_key.trim();
    if key.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "idempotency_key must not be empty".to_string(),
        ));
    }
    validate_voucher_lines(lines).map_err(|e| ApiError::UnprocessableEntity(e.to_string()))?;

    if let Some(dto) =
        resolve_idempotent_voucher_dto(tx, company_id, key, posting_date, description, lines)
            .await?
    {
        return Ok((dto, false));
    }

    let period_code = ensure_open_period(tx, company_id, posting_date).await?;

    for line in lines {
        let is_detail = sqlx::query_scalar::<_, bool>(
            "SELECT is_detail FROM chart_of_accounts
             WHERE company_id = $1 AND account_code = $2 AND is_active = TRUE",
        )
        .bind(company_id)
        .bind(&line.account_code)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

        match is_detail {
            None => {
                return Err(ApiError::UnprocessableEntity(format!(
                    "inactive or missing account_code: {}",
                    line.account_code
                )));
            }
            Some(false) => {
                return Err(ApiError::UnprocessableEntity(format!(
                    "DETAIL_ACCOUNT_REQUIRED: summary account {} cannot be posted directly",
                    line.account_code
                )));
            }
            Some(true) => {}
        }
    }

    let count = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM vouchers WHERE company_id = $1 AND period_code = $2",
    )
    .bind(company_id)
    .bind(&period_code)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;
    let voucher_number = format_voucher_number(posting_date, (count + 1) as u64);

    let invoice_serial = einvoice
        .and_then(|e| e.invoice_serial.as_deref())
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let invoice_no = einvoice
        .and_then(|e| e.invoice_no.as_deref())
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let invoice_date = einvoice.and_then(|e| e.invoice_date);
    let partner_tax_code = einvoice
        .and_then(|e| e.partner_tax_code.as_deref())
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let voucher_id = match sqlx::query_scalar::<_, i64>(
        "INSERT INTO vouchers (company_id, voucher_number, posting_date, period_code, description, status, idempotency_key, created_by, correction_type, invoice_serial, invoice_no, invoice_date, partner_tax_code)
         VALUES ($1, $2, $3, $4, $5, 'POSTED', $6, $7, $8, $9, $10, $11, $12)
         RETURNING id",
    )
    .bind(company_id)
    .bind(&voucher_number)
    .bind(posting_date)
    .bind(&period_code)
    .bind(description.trim())
    .bind(key)
    .bind(user_id)
    .bind(correction_type)
    .bind(invoice_serial)
    .bind(invoice_no)
    .bind(invoice_date)
    .bind(partner_tax_code)
    .fetch_one(&mut *tx)
    .await
    {
        Ok(id) => id,
        Err(sqlx::Error::Database(db_err)) if db_err.code().as_deref() == Some("23505") => {
            if db_err.constraint() == Some("vouchers_company_id_voucher_number_key") {
                return Err(ApiError::Conflict(
                    "voucher_number sequence conflict; please retry".to_string(),
                ));
            }
            let mut conn = pool
                .acquire()
                .await
                .map_err(|e| ApiError::Internal(e.to_string()))?;
            if let Some(dto) = resolve_idempotent_voucher_dto(
                &mut conn,
                company_id,
                key,
                posting_date,
                description,
                lines,
            )
            .await?
            {
                return Ok((dto, false));
            }
            return Err(ApiError::Conflict(
                "idempotency_key already used with a different payload".to_string(),
            ));
        }
        Err(e) => return Err(ApiError::Internal(e.to_string())),
    };

    for (idx, line) in lines.iter().enumerate() {
        sqlx::query(
            "INSERT INTO voucher_lines (voucher_id, company_id, line_no, account_code, debit, credit)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(voucher_id)
        .bind(company_id)
        .bind((idx + 1) as i32)
        .bind(&line.account_code)
        .bind(line.debit)
        .bind(line.credit)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id)
         VALUES ($1, $2, 'CREATE_VOUCHER', 'voucher', $3)",
    )
    .bind(company_id)
    .bind(user_id)
    .bind(voucher_id.to_string())
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok((
        VoucherDto {
            id: voucher_id,
            voucher_number,
            posting_date,
            period_code,
            description: description.trim().to_string(),
            status: "POSTED".to_string(),
        },
        true,
    ))
}

/// Posts a balanced voucher atomically with period lock, COA check, idempotency, and audit log.
#[post("/api/v1/accounting/vouchers")]
pub async fn post_voucher(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<PostVoucherRequest>,
) -> Result<HttpResponse, ApiError> {
    let domain_lines: Vec<VoucherLineInput> = body
        .lines
        .iter()
        .map(|l| VoucherLineInput {
            account_code: l.account_code.trim().to_string(),
            debit: l.debit,
            credit: l.credit,
        })
        .collect();
    validate_voucher_lines(&domain_lines)
        .map_err(|e| ApiError::UnprocessableEntity(e.to_string()))?;

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let einvoice = EInvoiceMeta {
        invoice_serial: body.invoice_serial.clone(),
        invoice_no: body.invoice_no.clone(),
        invoice_date: body.invoice_date,
        partner_tax_code: body.partner_tax_code.clone(),
    };
    let (dto, created) = post_voucher_with_einvoice_in_tx(
        &client.pool,
        &mut tx,
        &client.company_id,
        user.user_id,
        body.posting_date,
        &body.description,
        &body.idempotency_key,
        &domain_lines,
        Some(&einvoice),
    )
    .await?;

    if !created {
        let _ = tx.rollback().await;
        return Ok(HttpResponse::Ok().json(dto));
    }

    if let Some(sub) = &body.ar_ap_subledger {
        let partner_type = sub.partner_type.trim();
        let direction = sub.direction.trim();
        if !matches!(partner_type, "CUSTOMER" | "SUPPLIER")
            || !matches!(direction, "INCREASE" | "DECREASE")
            || sub.amount <= Decimal::ZERO
        {
            return Err(ApiError::UnprocessableEntity(
                "invalid ar_ap_subledger partner_type, direction, or amount".to_string(),
            ));
        }
        let currency = sub
            .currency_code
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("VND")
            .to_ascii_uppercase();
        let rate = sub.exchange_rate.unwrap_or(Decimal::ONE);
        if rate <= Decimal::ZERO {
            return Err(ApiError::UnprocessableEntity(
                "ar_ap_subledger.exchange_rate must be > 0".to_string(),
            ));
        }
        if currency != "VND" && sub.foreign_amount.is_none_or(|f| f <= Decimal::ZERO) {
            return Err(ApiError::UnprocessableEntity(
                "ar_ap_subledger.foreign_amount must be > 0 for non-VND currency".to_string(),
            ));
        }
        sqlx::query(
            "INSERT INTO ar_ap_ledger (
                 company_id, partner_type, partner_id, voucher_id, posting_date,
                 amount, direction, currency_code, foreign_amount, exchange_rate
             )
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(&client.company_id)
        .bind(partner_type)
        .bind(sub.partner_id)
        .bind(dto.id)
        .bind(body.posting_date)
        .bind(sub.amount)
        .bind(direction)
        .bind(&currency)
        .bind(sub.foreign_amount)
        .bind(rate)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(dto))
}

/// Request payload to void a posted voucher.
#[derive(Debug, Deserialize)]
pub struct VoidVoucherRequest {
    /// Reason for voiding.
    pub reason: String,
}

/// Reverses a posted voucher atomically by creating a linked contra `POSTED` reversal voucher,
/// reversing linked `ar_ap_ledger` entries, and marking the original voucher `REVERSED`.
#[post("/api/v1/accounting/vouchers/{id}/void")]
pub async fn void_voucher(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    path: web::Path<i64>,
    body: web::Json<VoidVoucherRequest>,
) -> Result<HttpResponse, ApiError> {
    let voucher_id = path.into_inner();
    crate::firm::auth::require_chief_or_admin(&user)?;
    let reason = body.reason.trim();
    if reason.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "void reason must not be empty".to_string(),
        ));
    }

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    let orig = sqlx::query_as::<_, (String, NaiveDate, String, String, Option<String>)>(
        "SELECT voucher_number, posting_date, period_code, status, correction_type
         FROM vouchers
         WHERE company_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(&client.company_id)
    .bind(voucher_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let (orig_voucher_number, orig_posting_date, orig_period_code, status, correction_type) =
        orig.ok_or_else(|| ApiError::NotFound(format!("voucher {voucher_id} not found")))?;

    if status != "POSTED" {
        return Err(ApiError::UnprocessableEntity(
            "voucher already reversed or voided".to_string(),
        ));
    }
    if correction_type.as_deref() == Some("FULL_REVERSAL") {
        return Err(ApiError::UnprocessableEntity(
            "CANNOT_REVERSE_REVERSAL_VOUCHER: cannot reverse a FULL_REVERSAL voucher".to_string(),
        ));
    }

    ensure_open_period(&mut tx, &client.company_id, orig_posting_date)
        .await
        .map_err(|e| match e {
            ApiError::UnprocessableEntity(ref m) if m == "PERIOD_CLOSED" => {
                ApiError::UnprocessableEntity("CANNOT_VOID_IN_CLOSED_PERIOD".to_string())
            }
            other => other,
        })?;

    let has_active_alloc = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(
             SELECT 1 FROM ar_ap_allocations a
             JOIN vouchers sv
               ON sv.id = a.settlement_voucher_id AND sv.company_id = a.company_id
             WHERE a.company_id = $1
               AND a.invoice_voucher_id = $2
               AND sv.status = 'POSTED'
         )",
    )
    .bind(&client.company_id)
    .bind(voucher_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;
    if has_active_alloc {
        return Err(ApiError::UnprocessableEntity(
            "ACTIVE_ALLOCATION_EXISTS: cannot void voucher with active AR/AP settlement allocations"
                .to_string(),
        ));
    }

    let orig_lines = sqlx::query_as::<_, (String, Decimal, Decimal)>(
        "SELECT account_code, debit, credit
         FROM voucher_lines
         WHERE company_id = $1 AND voucher_id = $2
         ORDER BY line_no",
    )
    .bind(&client.company_id)
    .bind(voucher_id)
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let inv_movements = sqlx::query_as::<_, (i64, i64, String, Decimal, Decimal, Decimal)>(
        "SELECT warehouse_id, item_id, movement_type, qty, unit_cost, total_cost
         FROM inventory_movements
         WHERE company_id = $1 AND voucher_id = $2
         ORDER BY id",
    )
    .bind(&client.company_id)
    .bind(voucher_id)
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let wip_costs = sqlx::query_as::<_, (i64, String, Decimal)>(
        "SELECT project_id, cost_type, amount
         FROM project_costs
         WHERE company_id = $1 AND voucher_id = $2
         ORDER BY id",
    )
    .bind(&client.company_id)
    .bind(voucher_id)
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    if inv_movements.is_empty() && wip_costs.is_empty() {
        let custom_inventory_accounts = sqlx::query_scalar::<_, String>(
            "SELECT DISTINCT gl_inventory_account FROM items WHERE company_id = $1",
        )
        .bind(&client.company_id)
        .fetch_all(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

        for (account_code, _, _) in &orig_lines {
            match classify_unsupported_reversal_account(account_code, &custom_inventory_accounts) {
                Some("INVENTORY") => {
                    return Err(ApiError::UnprocessableEntity(format!(
                        "UNSUPPORTED_REVERSAL_INVENTORY: full reversal of inventory-linked voucher (account {account_code}) is not supported because inventory subledger and weighted-average cost reversal is not implemented; use /adjust or a supported inventory correction workflow"
                    )));
                }
                Some("PROJECT_COST") => {
                    return Err(ApiError::UnprocessableEntity(format!(
                        "UNSUPPORTED_REVERSAL_PROJECT_COST: full reversal of project-cost/WIP-linked voucher (account {account_code}) is not supported because construction WIP subledger reversal is not implemented; use /adjust or a supported project-cost correction workflow"
                    )));
                }
                _ => {}
            }
        }
    }

    // Reject voiding inventory-linked vouchers if periodic costing has already been run for this or a later period.
    if !inv_movements.is_empty() {
        let has_costing_run = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(
                 SELECT 1 FROM inventory_cost_recalculations
                 WHERE company_id = $1 AND period_code >= $2
             )",
        )
        .bind(&client.company_id)
        .bind(&orig_period_code)
        .fetch_one(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
        if has_costing_run {
            return Err(ApiError::UnprocessableEntity(format!(
                "COSTING_RUN_EXISTS: cannot void inventory voucher in period {orig_period_code} because periodic weighted-average costing has already been run"
            )));
        }
    }

    // Validate inventory balance deltas under deterministic lock order before inserting reversal voucher.
    let mut inv_deltas: std::collections::BTreeMap<(i64, i64), (Decimal, Decimal)> =
        std::collections::BTreeMap::new();
    let mut contra_movements: Vec<(i64, i64, &'static str, Decimal, Decimal, Decimal)> =
        Vec::with_capacity(inv_movements.len());
    for (wh_id, item_id, mtype, qty, unit_cost, total_cost) in &inv_movements {
        let (contra_type, qd, cd) = compute_inventory_reversal_delta(mtype, *qty, *total_cost)?;
        let entry = inv_deltas
            .entry((*wh_id, *item_id))
            .or_insert((Decimal::ZERO, Decimal::ZERO));
        entry.0 += qd;
        entry.1 += cd;
        contra_movements.push((*wh_id, *item_id, contra_type, *qty, *unit_cost, *total_cost));
    }
    for ((wh_id, item_id), (qty_delta, cost_delta)) in &inv_deltas {
        let bal = sqlx::query_as::<_, (Decimal, Decimal)>(
            "SELECT qty_on_hand, total_value
             FROM inventory_balances
             WHERE company_id = $1 AND warehouse_id = $2 AND item_id = $3
             FOR UPDATE",
        )
        .bind(&client.company_id)
        .bind(wh_id)
        .bind(item_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

        let (cur_qty, cur_val) = bal.unwrap_or((Decimal::ZERO, Decimal::ZERO));
        let new_qty = cur_qty + *qty_delta;
        let new_val = cur_val + *cost_delta;
        if new_qty < Decimal::ZERO || new_val < Decimal::ZERO {
            return Err(ApiError::UnprocessableEntity(format!(
                "NEGATIVE_STOCK_ON_REVERSAL: reversing voucher {voucher_id} would drop warehouse {wh_id} item {item_id} stock/value below zero (qty={new_qty}, value={new_val})"
            )));
        }
        if bal.is_some() {
            sqlx::query(
                "UPDATE inventory_balances
                 SET qty_on_hand = $4, total_value = $5
                 WHERE company_id = $1 AND warehouse_id = $2 AND item_id = $3",
            )
            .bind(&client.company_id)
            .bind(wh_id)
            .bind(item_id)
            .bind(new_qty)
            .bind(new_val)
            .execute(&mut *tx)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;
        } else {
            sqlx::query(
                "INSERT INTO inventory_balances (company_id, warehouse_id, item_id, qty_on_hand, total_value)
                 VALUES ($1, $2, $3, $4, $5)",
            )
            .bind(&client.company_id)
            .bind(wh_id)
            .bind(item_id)
            .bind(new_qty)
            .bind(new_val)
            .execute(&mut *tx)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;
        }
    }

    let count = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM vouchers WHERE company_id = $1 AND period_code = $2",
    )
    .bind(&client.company_id)
    .bind(&orig_period_code)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;
    let rev_voucher_number = format_voucher_number(orig_posting_date, (count + 1) as u64);
    let rev_description = format!("Huy/Dao chung tu {orig_voucher_number}: {reason}");
    let rev_idem_key = format!("REV-{voucher_id}");

    let rev_id = sqlx::query_scalar::<_, i64>(
        "INSERT INTO vouchers (
             company_id, voucher_number, posting_date, period_code, description,
             status, idempotency_key, created_by, reversal_of_voucher_id, correction_type
         )
         VALUES ($1, $2, $3, $4, $5, 'POSTED', $6, $7, $8, 'FULL_REVERSAL')
         RETURNING id",
    )
    .bind(&client.company_id)
    .bind(&rev_voucher_number)
    .bind(orig_posting_date)
    .bind(&orig_period_code)
    .bind(&rev_description)
    .bind(&rev_idem_key)
    .bind(user.user_id)
    .bind(voucher_id)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| match e {
        sqlx::Error::Database(ref db_err) if db_err.code().as_deref() == Some("23505") => {
            ApiError::Conflict(
                "VOUCHER_NUMBER_CONFLICT: concurrent voucher numbering conflict; please retry"
                    .to_string(),
            )
        }
        other => ApiError::Internal(other.to_string()),
    })?;

    for (idx, (account_code, debit, credit)) in orig_lines.iter().enumerate() {
        sqlx::query(
            "INSERT INTO voucher_lines (voucher_id, company_id, line_no, account_code, debit, credit)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(rev_id)
        .bind(&client.company_id)
        .bind((idx + 1) as i32)
        .bind(account_code)
        .bind(*credit)
        .bind(*debit)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    // Reverse any linked AR/AP subledger rows atomically (preserving multi-currency metadata)
    let linked_ar_ap = sqlx::query_as::<_, (String, i64, Decimal, String, String, Option<Decimal>, Decimal)>(
        "SELECT partner_type, partner_id, amount, direction, currency_code, foreign_amount, exchange_rate
         FROM ar_ap_ledger
         WHERE company_id = $1 AND voucher_id = $2",
    )
    .bind(&client.company_id)
    .bind(voucher_id)
    .fetch_all(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    for (
        partner_type,
        partner_id,
        amount,
        direction,
        currency_code,
        foreign_amount,
        exchange_rate,
    ) in linked_ar_ap
    {
        let rev_dir = if direction == "INCREASE" {
            "DECREASE"
        } else {
            "INCREASE"
        };
        sqlx::query(
            "INSERT INTO ar_ap_ledger (
                 company_id, partner_type, partner_id, voucher_id, posting_date,
                 amount, direction, currency_code, foreign_amount, exchange_rate
             )
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(&client.company_id)
        .bind(partner_type)
        .bind(partner_id)
        .bind(rev_id)
        .bind(orig_posting_date)
        .bind(amount)
        .bind(rev_dir)
        .bind(currency_code)
        .bind(foreign_amount)
        .bind(exchange_rate)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    let rev_source_ref = format!("REV-{orig_voucher_number}");
    for (wh_id, item_id, contra_type, qty, unit_cost, total_cost) in contra_movements {
        sqlx::query(
            "INSERT INTO inventory_movements (company_id, warehouse_id, item_id, movement_type, movement_date, qty, unit_cost, total_cost, voucher_id, source_ref)
             VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)",
        )
        .bind(&client.company_id)
        .bind(wh_id)
        .bind(item_id)
        .bind(contra_type)
        .bind(orig_posting_date)
        .bind(qty)
        .bind(unit_cost)
        .bind(total_cost)
        .bind(rev_id)
        .bind(&rev_source_ref)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    for (project_id, cost_type, amount) in wip_costs {
        sqlx::query(
            "INSERT INTO project_costs (company_id, project_id, cost_type, amount, cost_date, voucher_id)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(&client.company_id)
        .bind(project_id)
        .bind(cost_type)
        .bind(-amount)
        .bind(orig_posting_date)
        .bind(rev_id)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    sqlx::query(
        "UPDATE vouchers SET status = 'REVERSED', voided_by = $1, voided_at = NOW(), void_reason = $2
         WHERE company_id = $3 AND id = $4",
    )
    .bind(user.user_id)
    .bind(reason)
    .bind(&client.company_id)
    .bind(voucher_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id, details)
         VALUES ($1, $2, 'REVERSE_VOUCHER', 'voucher', $3, $4::jsonb)",
    )
    .bind(&client.company_id)
    .bind(user.user_id)
    .bind(voucher_id.to_string())
    .bind(serde_json::json!({ "reversal_voucher_id": rev_id, "reason": reason }).to_string())
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "id": voucher_id,
        "status": "REVERSED",
        "reversal_voucher_id": rev_id,
        "reversal_voucher_number": rev_voucher_number
    })))
}

/// Request payload for a partial adjustment voucher linked to an existing posted voucher.
#[derive(Debug, Deserialize)]
pub struct AdjustVoucherRequest {
    /// Posting date (`YYYY-MM-DD`).
    pub posting_date: NaiveDate,
    /// Adjustment description.
    pub description: String,
    /// Reason for adjustment.
    pub reason: String,
    /// Client-supplied idempotency key.
    pub idempotency_key: String,
    /// Balanced adjustment lines (`>= 2`).
    pub lines: Vec<PostVoucherLineRequest>,
}

/// Creates a separate linked adjustment voucher (`correction_type = 'ADJUSTMENT'`) without altering the original.
#[post("/api/v1/accounting/vouchers/{id}/adjust")]
pub async fn adjust_voucher(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    path: web::Path<i64>,
    body: web::Json<AdjustVoucherRequest>,
) -> Result<HttpResponse, ApiError> {
    let orig_id = path.into_inner();
    crate::firm::auth::require_chief_or_admin(&user)?;
    let idempotency_key = body.idempotency_key.trim();
    let reason = body.reason.trim();
    if idempotency_key.is_empty() || reason.is_empty() {
        return Err(ApiError::UnprocessableEntity(
            "idempotency_key and reason must not be empty".to_string(),
        ));
    }
    let domain_lines: Vec<VoucherLineInput> = body
        .lines
        .iter()
        .map(|l| VoucherLineInput {
            account_code: l.account_code.trim().to_string(),
            debit: l.debit,
            credit: l.credit,
        })
        .collect();
    validate_voucher_lines(&domain_lines)
        .map_err(|e| ApiError::UnprocessableEntity(e.to_string()))?;

    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    if let Some(resp) = resolve_idempotent_voucher(
        &mut tx,
        &client.company_id,
        idempotency_key,
        body.posting_date,
        &body.description,
        &domain_lines,
    )
    .await?
    {
        return Ok(resp);
    }

    let orig_status = sqlx::query_scalar::<_, String>(
        "SELECT status FROM vouchers WHERE company_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(&client.company_id)
    .bind(orig_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    .ok_or_else(|| ApiError::NotFound(format!("voucher {orig_id} not found")))?;

    if orig_status != "POSTED" {
        return Err(ApiError::UnprocessableEntity(
            "can only adjust a POSTED voucher".to_string(),
        ));
    }

    let period_code = ensure_open_period(&mut tx, &client.company_id, body.posting_date).await?;

    for line in &domain_lines {
        let is_detail = sqlx::query_scalar::<_, bool>(
            "SELECT is_detail FROM chart_of_accounts
             WHERE company_id = $1 AND account_code = $2 AND is_active = TRUE",
        )
        .bind(&client.company_id)
        .bind(&line.account_code)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
        match is_detail {
            None => {
                return Err(ApiError::UnprocessableEntity(format!(
                    "inactive or missing account_code: {}",
                    line.account_code
                )));
            }
            Some(false) => {
                return Err(ApiError::UnprocessableEntity(format!(
                    "DETAIL_ACCOUNT_REQUIRED: summary account {} cannot be posted directly",
                    line.account_code
                )));
            }
            Some(true) => {}
        }
    }

    let count = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM vouchers WHERE company_id = $1 AND period_code = $2",
    )
    .bind(&client.company_id)
    .bind(&period_code)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;
    let voucher_number = format_voucher_number(body.posting_date, (count + 1) as u64);

    let adj_id = match sqlx::query_scalar::<_, i64>(
        "INSERT INTO vouchers (
             company_id, voucher_number, posting_date, period_code, description,
             status, idempotency_key, created_by, reversal_of_voucher_id, correction_type
         )
         VALUES ($1, $2, $3, $4, $5, 'POSTED', $6, $7, $8, 'ADJUSTMENT')
         RETURNING id",
    )
    .bind(&client.company_id)
    .bind(&voucher_number)
    .bind(body.posting_date)
    .bind(&period_code)
    .bind(body.description.trim())
    .bind(idempotency_key)
    .bind(user.user_id)
    .bind(orig_id)
    .fetch_one(&mut *tx)
    .await
    {
        Ok(id) => id,
        Err(sqlx::Error::Database(db_err)) if db_err.code().as_deref() == Some("23505") => {
            let _ = tx.rollback().await;
            let mut conn = client
                .pool
                .acquire()
                .await
                .map_err(|e| ApiError::Internal(e.to_string()))?;
            if let Some(resp) = resolve_idempotent_voucher(
                &mut conn,
                &client.company_id,
                idempotency_key,
                body.posting_date,
                &body.description,
                &domain_lines,
            )
            .await?
            {
                return Ok(resp);
            }
            return Err(ApiError::Conflict(
                "idempotency_key already used with a different payload".to_string(),
            ));
        }
        Err(e) => return Err(ApiError::Internal(e.to_string())),
    };

    for (idx, line) in domain_lines.iter().enumerate() {
        sqlx::query(
            "INSERT INTO voucher_lines (voucher_id, company_id, line_no, account_code, debit, credit)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(adj_id)
        .bind(&client.company_id)
        .bind((idx + 1) as i32)
        .bind(&line.account_code)
        .bind(line.debit)
        .bind(line.credit)
        .execute(&mut *tx)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id, details)
         VALUES ($1, $2, 'ADJUST_VOUCHER', 'voucher', $3, $4::jsonb)",
    )
    .bind(&client.company_id)
    .bind(user.user_id)
    .bind(adj_id.to_string())
    .bind(serde_json::json!({ "original_voucher_id": orig_id, "reason": reason }).to_string())
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Created().json(VoucherDto {
        id: adj_id,
        voucher_number,
        posting_date: body.posting_date,
        period_code,
        description: body.description.trim().to_string(),
        status: "POSTED".to_string(),
    }))
}

/// Lists vouchers for the active client.
/// Pagination query for `GET /api/v1/accounting/vouchers`.
#[derive(Debug, Deserialize)]
pub struct ListVouchersQuery {
    /// Page size (`1..=500`, defaults to `50`).
    #[serde(default)]
    pub limit: Option<i64>,
    /// Row offset (`>= 0`, defaults to `0`).
    #[serde(default)]
    pub offset: Option<i64>,
}

/// Validates and resolves `(limit, offset)` pagination bounds (`limit` in `1..=500`, `offset >= 0`).
pub fn parse_voucher_pagination(
    limit: Option<i64>,
    offset: Option<i64>,
) -> Result<(i64, i64), ApiError> {
    let lim = limit.unwrap_or(50);
    let off = offset.unwrap_or(0);
    if !(1..=500).contains(&lim) || off < 0 {
        return Err(ApiError::UnprocessableEntity(
            "limit must be 1..=500 and offset must be >= 0".to_string(),
        ));
    }
    Ok((lim, off))
}

#[get("/api/v1/accounting/vouchers")]
pub async fn list_vouchers(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    query: web::Query<ListVouchersQuery>,
) -> Result<HttpResponse, ApiError> {
    let (limit, offset) = parse_voucher_pagination(query.limit, query.offset)?;
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    let total_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM vouchers WHERE company_id = $1")
            .bind(&client.company_id)
            .fetch_one(&client.pool)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;

    let rows = sqlx::query_as::<_, (i64, String, NaiveDate, String, String, String)>(
        "SELECT id, voucher_number, posting_date, period_code, description, status
         FROM vouchers WHERE company_id = $1
         ORDER BY posting_date DESC, id DESC
         LIMIT $2 OFFSET $3",
    )
    .bind(&client.company_id)
    .bind(limit)
    .bind(offset)
    .fetch_all(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let vouchers: Vec<VoucherDto> = rows
        .into_iter()
        .map(
            |(id, voucher_number, posting_date, period_code, description, status)| VoucherDto {
                id,
                voucher_number,
                posting_date,
                period_code,
                description,
                status,
            },
        )
        .collect();

    Ok(HttpResponse::Ok()
        .insert_header(("X-Total-Count", total_count.to_string()))
        .insert_header(("Access-Control-Expose-Headers", "X-Total-Count"))
        .json(vouchers))
}

/// Trial balance row DTO.
#[derive(Debug, Serialize)]
pub struct TrialBalanceRow {
    /// Account code.
    pub account_code: String,
    /// Total posted debit.
    pub total_debit: Decimal,
    /// Total posted credit.
    pub total_credit: Decimal,
}

/// Optional query filter for GL trial balance.
#[derive(Debug, Deserialize)]
pub struct TrialBalanceQuery {
    /// Optional accounting period code (e.g. `2026-12`).
    pub period_code: Option<String>,
}

/// Computes exact `Decimal` trial balance from `POSTED` voucher lines.
#[get("/api/v1/accounting/gl/trial-balance")]
pub async fn trial_balance(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    query: web::Query<TrialBalanceQuery>,
) -> Result<HttpResponse, ApiError> {
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;
    let period_filter = query
        .period_code
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let rows = match period_filter {
        Some(period_code) => {
            sqlx::query_as::<_, (String, Decimal, Decimal)>(
                "SELECT l.account_code, COALESCE(SUM(l.debit), 0), COALESCE(SUM(l.credit), 0)
                 FROM voucher_lines l
                 JOIN vouchers v ON v.id = l.voucher_id
                 WHERE l.company_id = $1 AND v.status IN ('POSTED', 'REVERSED') AND v.period_code = $2
                 GROUP BY l.account_code
                 ORDER BY l.account_code",
            )
            .bind(&client.company_id)
            .bind(period_code)
            .fetch_all(&client.pool)
            .await
        }
        None => {
            sqlx::query_as::<_, (String, Decimal, Decimal)>(
                "SELECT l.account_code, COALESCE(SUM(l.debit), 0), COALESCE(SUM(l.credit), 0)
                 FROM voucher_lines l
                 JOIN vouchers v ON v.id = l.voucher_id
                 WHERE l.company_id = $1 AND v.status IN ('POSTED', 'REVERSED')
                 GROUP BY l.account_code
                 ORDER BY l.account_code",
            )
            .bind(&client.company_id)
            .fetch_all(&client.pool)
            .await
        }
    }
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    let result: Vec<TrialBalanceRow> = rows
        .into_iter()
        .map(
            |(account_code, total_debit, total_credit)| TrialBalanceRow {
                account_code,
                total_debit,
                total_credit,
            },
        )
        .collect();

    Ok(HttpResponse::Ok().json(result))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn voucher_number_format_is_gapless_and_padded() {
        let d = NaiveDate::from_ymd_opt(2026, 12, 18).unwrap();
        assert_eq!(format_voucher_number(d, 1), "JV-202612-000001");
        assert_eq!(format_voucher_number(d, 42), "JV-202612-000042");
    }

    #[test]
    fn voucher_payload_matches_ignores_decimal_scale_and_detects_diff() {
        let d = NaiveDate::from_ymd_opt(2026, 12, 18).unwrap();
        let existing_lines = vec![
            (
                "642".to_string(),
                Decimal::new(10000000000, 4),
                Decimal::ZERO,
            ),
            (
                "1111".to_string(),
                Decimal::ZERO,
                Decimal::new(10000000000, 4),
            ),
        ];
        let req_lines = vec![
            VoucherLineInput {
                account_code: "642".to_string(),
                debit: Decimal::new(1000000, 0),
                credit: Decimal::ZERO,
            },
            VoucherLineInput {
                account_code: "1111".to_string(),
                debit: Decimal::ZERO,
                credit: Decimal::new(1000000, 0),
            },
        ];
        assert!(voucher_payload_matches(
            d,
            "Chi phi",
            &existing_lines,
            d,
            "  Chi phi  ",
            &req_lines
        ));
        assert!(!voucher_payload_matches(
            d,
            "Chi phi",
            &existing_lines,
            d,
            "Other",
            &req_lines
        ));
    }

    #[test]
    fn classify_unsupported_reversal_account_detects_inventory_and_wip() {
        let custom = vec!["1599".to_string()];
        assert_eq!(
            classify_unsupported_reversal_account("156", &custom),
            Some("INVENTORY")
        );
        assert_eq!(
            classify_unsupported_reversal_account("1521", &custom),
            Some("INVENTORY")
        );
        assert_eq!(
            classify_unsupported_reversal_account("1599", &custom),
            Some("INVENTORY")
        );
        assert_eq!(
            classify_unsupported_reversal_account("154", &custom),
            Some("PROJECT_COST")
        );
        assert_eq!(
            classify_unsupported_reversal_account("621", &custom),
            Some("PROJECT_COST")
        );
        assert_eq!(classify_unsupported_reversal_account("131", &custom), None);
        assert_eq!(classify_unsupported_reversal_account("642", &custom), None);
    }

    #[test]
    fn compute_inventory_reversal_delta_handles_receipt_and_issue() {
        let (ct, q, c) = compute_inventory_reversal_delta(
            "RECEIPT",
            Decimal::new(10, 0),
            Decimal::new(1_000_000, 0),
        )
        .unwrap();
        assert_eq!(ct, "ISSUE");
        assert_eq!(q, Decimal::new(-10, 0));
        assert_eq!(c, Decimal::new(-1_000_000, 0));

        let (ct2, q2, c2) =
            compute_inventory_reversal_delta("ISSUE", Decimal::new(4, 0), Decimal::new(400_000, 0))
                .unwrap();
        assert_eq!(ct2, "RECEIPT");
        assert_eq!(q2, Decimal::new(4, 0));
        assert_eq!(c2, Decimal::new(400_000, 0));
    }

    #[test]
    fn voucher_pagination_bounds_validate() {
        assert_eq!(parse_voucher_pagination(None, None).unwrap(), (50, 0));
        assert_eq!(
            parse_voucher_pagination(Some(100), Some(20)).unwrap(),
            (100, 20)
        );
        assert!(parse_voucher_pagination(Some(0), None).is_err());
        assert!(parse_voucher_pagination(Some(501), None).is_err());
        assert!(parse_voucher_pagination(Some(50), Some(-1)).is_err());
    }
}

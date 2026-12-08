//! SQLite bank account and bank statement reconciliation persistence helpers.

use app::cash::dto::BankStatementLineStatus;
use app::cash::ports::{StoredBankAccount, StoredBankStatementLine, StoredCashVoucher};
use app::error::AppError;
use domain::{BankAccountId, BankStatementLineId, CashVoucherId, CompanyId};
use rusqlite::{OptionalExtension, Row, Transaction, params};

use super::vouchers::{CASH_VOUCHER_COLUMNS, decode_cash_voucher_row};
use super::{constraint_or_storage_err, parse_money, parse_uuid, storage_err};

pub(super) fn insert_bank_account(
    tx: &Transaction<'_>,
    account: &StoredBankAccount,
) -> Result<(), AppError> {
    tx.execute(
        "INSERT INTO bank_accounts (
             id, company_id, bank_acc_no, bank_name, currency_code,
             gl_account_code, overdraft_limit, is_active, created_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            account.id.0.to_string(),
            account.company_id.0.to_string(),
            account.bank_acc_no,
            account.bank_name,
            account.currency_code,
            account.gl_account_code,
            account.overdraft_limit.to_string(),
            i64::from(account.is_active),
            account.created_at,
        ],
    )
    .map_err(constraint_or_storage_err)?;
    Ok(())
}

pub(super) fn get_bank_account(
    tx: &Transaction<'_>,
    company_id: CompanyId,
    bank_account_id: BankAccountId,
) -> Result<Option<StoredBankAccount>, AppError> {
    let raw = tx
        .query_row(
            "SELECT id, company_id, bank_acc_no, bank_name, currency_code,
                    gl_account_code, overdraft_limit, is_active, created_at
             FROM bank_accounts
             WHERE id = ?1 AND company_id = ?2",
            params![bank_account_id.0.to_string(), company_id.0.to_string()],
            read_bank_account_raw,
        )
        .optional()
        .map_err(storage_err)?;

    raw.map(decode_bank_account).transpose()
}

pub(super) fn list_bank_accounts(
    tx: &Transaction<'_>,
    company_id: CompanyId,
) -> Result<Vec<StoredBankAccount>, AppError> {
    let mut stmt = tx
        .prepare(
            "SELECT id, company_id, bank_acc_no, bank_name, currency_code,
                    gl_account_code, overdraft_limit, is_active, created_at
             FROM bank_accounts
             WHERE company_id = ?1
             ORDER BY created_at ASC, bank_acc_no ASC",
        )
        .map_err(storage_err)?;

    let rows = stmt
        .query_map(params![company_id.0.to_string()], read_bank_account_raw)
        .map_err(storage_err)?;

    let mut out = Vec::new();
    for row in rows {
        out.push(decode_bank_account(row.map_err(storage_err)?)?);
    }
    Ok(out)
}

pub(super) fn insert_statement_lines(
    tx: &Transaction<'_>,
    lines: &[StoredBankStatementLine],
) -> Result<(), AppError> {
    for line in lines {
        tx.execute(
            "INSERT INTO bank_statement_lines (
                 id, company_id, bank_account_id, tx_date, is_credit, amount,
                 description, reference, status, matched_cash_voucher_id, imported_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                line.id.0.to_string(),
                line.company_id.0.to_string(),
                line.bank_account_id.0.to_string(),
                line.tx_date,
                i64::from(line.is_credit),
                line.amount.to_string(),
                line.description,
                line.reference,
                line.status.as_str(),
                line.matched_cash_voucher_id.map(|id| id.0.to_string()),
                line.imported_at,
            ],
        )
        .map_err(constraint_or_storage_err)?;
    }
    Ok(())
}

pub(super) fn list_unmatched_statement_lines(
    tx: &Transaction<'_>,
    company_id: CompanyId,
    bank_account_id: BankAccountId,
) -> Result<Vec<StoredBankStatementLine>, AppError> {
    let mut stmt = tx
        .prepare(
            "SELECT id, company_id, bank_account_id, tx_date, is_credit, amount,
                    description, reference, status, matched_cash_voucher_id, imported_at
             FROM bank_statement_lines
             WHERE company_id = ?1
               AND bank_account_id = ?2
               AND status = 'UNMATCHED'
             ORDER BY tx_date ASC, id ASC",
        )
        .map_err(storage_err)?;

    let rows = stmt
        .query_map(
            params![company_id.0.to_string(), bank_account_id.0.to_string()],
            read_statement_line_raw,
        )
        .map_err(storage_err)?;

    let mut out = Vec::new();
    for row in rows {
        out.push(decode_statement_line(row.map_err(storage_err)?)?);
    }
    Ok(out)
}

pub(super) fn list_unmatched_posted_bank_vouchers(
    tx: &Transaction<'_>,
    company_id: CompanyId,
    bank_account_id: BankAccountId,
) -> Result<Vec<StoredCashVoucher>, AppError> {
    let sql = format!(
        "SELECT {CASH_VOUCHER_COLUMNS}
         FROM cash_vouchers
         WHERE company_id = ?1
           AND bank_account_id = ?2
           AND payment_method = 'BANK'
           AND status = 'POSTED'
           AND NOT EXISTS (
               SELECT 1 FROM bank_statement_lines bsl
               WHERE bsl.company_id = cash_vouchers.company_id
                 AND bsl.status = 'MATCHED'
                 AND bsl.matched_cash_voucher_id = cash_vouchers.id
           )
         ORDER BY posting_date ASC, id ASC"
    );
    let mut stmt = tx.prepare(&sql).map_err(storage_err)?;
    let rows = stmt
        .query_map(
            params![company_id.0.to_string(), bank_account_id.0.to_string()],
            |r| Ok(decode_cash_voucher_row(r)),
        )
        .map_err(storage_err)?;

    let mut out = Vec::new();
    for row in rows {
        out.push(row.map_err(storage_err)??);
    }
    Ok(out)
}

pub(super) fn mark_statement_matched(
    tx: &Transaction<'_>,
    company_id: CompanyId,
    statement_line_id: BankStatementLineId,
    cash_voucher_id: CashVoucherId,
) -> Result<(), AppError> {
    let line_id_str = statement_line_id.0.to_string();
    let cid_str = company_id.0.to_string();
    let rows = tx
        .execute(
            "UPDATE bank_statement_lines
             SET status = 'MATCHED', matched_cash_voucher_id = ?3
             WHERE id = ?1 AND company_id = ?2 AND status = 'UNMATCHED'",
            params![line_id_str, cid_str, cash_voucher_id.0.to_string()],
        )
        .map_err(storage_err)?;

    if rows == 0 {
        let exists: Option<i64> = tx
            .query_row(
                "SELECT 1 FROM bank_statement_lines WHERE id = ?1 AND company_id = ?2",
                params![line_id_str, cid_str],
                |r| r.get(0),
            )
            .optional()
            .map_err(storage_err)?;
        return Err(if exists.is_some() {
            AppError::Conflict("bank statement line is already matched".to_owned())
        } else {
            AppError::NotFound(format!("bank_statement_line {statement_line_id}"))
        });
    }
    Ok(())
}

struct RawBankAccountRow {
    id: String,
    company_id: String,
    bank_acc_no: String,
    bank_name: String,
    currency_code: String,
    gl_account_code: String,
    overdraft_limit: String,
    is_active: i64,
    created_at: String,
}

fn read_bank_account_raw(r: &Row<'_>) -> rusqlite::Result<RawBankAccountRow> {
    Ok(RawBankAccountRow {
        id: r.get(0)?,
        company_id: r.get(1)?,
        bank_acc_no: r.get(2)?,
        bank_name: r.get(3)?,
        currency_code: r.get(4)?,
        gl_account_code: r.get(5)?,
        overdraft_limit: r.get(6)?,
        is_active: r.get(7)?,
        created_at: r.get(8)?,
    })
}

fn decode_bank_account(raw: RawBankAccountRow) -> Result<StoredBankAccount, AppError> {
    Ok(StoredBankAccount {
        id: BankAccountId(parse_uuid(&raw.id)?),
        company_id: CompanyId(parse_uuid(&raw.company_id)?),
        bank_acc_no: raw.bank_acc_no,
        bank_name: raw.bank_name,
        currency_code: raw.currency_code,
        gl_account_code: raw.gl_account_code,
        overdraft_limit: parse_money(&raw.overdraft_limit)?,
        is_active: raw.is_active == 1,
        created_at: raw.created_at,
    })
}

struct RawStatementLineRow {
    id: String,
    company_id: String,
    bank_account_id: String,
    tx_date: String,
    is_credit: i64,
    amount: String,
    description: String,
    reference: Option<String>,
    status: String,
    matched_cash_voucher_id: Option<String>,
    imported_at: String,
}

fn read_statement_line_raw(r: &Row<'_>) -> rusqlite::Result<RawStatementLineRow> {
    Ok(RawStatementLineRow {
        id: r.get(0)?,
        company_id: r.get(1)?,
        bank_account_id: r.get(2)?,
        tx_date: r.get(3)?,
        is_credit: r.get(4)?,
        amount: r.get(5)?,
        description: r.get(6)?,
        reference: r.get(7)?,
        status: r.get(8)?,
        matched_cash_voucher_id: r.get(9)?,
        imported_at: r.get(10)?,
    })
}

fn decode_statement_line(raw: RawStatementLineRow) -> Result<StoredBankStatementLine, AppError> {
    let status: BankStatementLineStatus = raw.status.parse()?;
    Ok(StoredBankStatementLine {
        id: BankStatementLineId(parse_uuid(&raw.id)?),
        company_id: CompanyId(parse_uuid(&raw.company_id)?),
        bank_account_id: BankAccountId(parse_uuid(&raw.bank_account_id)?),
        tx_date: raw.tx_date,
        is_credit: raw.is_credit == 1,
        amount: parse_money(&raw.amount)?,
        description: raw.description,
        reference: raw.reference,
        status,
        matched_cash_voucher_id: raw
            .matched_cash_voucher_id
            .as_deref()
            .map(parse_uuid)
            .transpose()?
            .map(CashVoucherId),
        imported_at: raw.imported_at,
    })
}

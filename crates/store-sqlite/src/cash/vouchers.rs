//! SQLite Cash & Bank voucher and GL voucher persistence helpers.

use app::cash::ports::StoredCashVoucher;
use app::error::AppError;
use app::gl::ports::StoredVoucher;
use domain::cash::{CashVoucherKind, PaymentMethod};
use domain::gl::VoucherStatus;
use domain::{BankAccountId, CashVoucherId, CompanyId, Money, UserId, VoucherId};
use rusqlite::{OptionalExtension, Row, Transaction, params};

use super::{constraint_or_storage_err, parse_money, parse_uuid, storage_err};

pub(super) const CASH_VOUCHER_COLUMNS: &str = "id, company_id, kind, payment_method, bank_account_id, cash_account_code, counterpart_account_code, currency_code, orig_amount, fx_rate, amount_vnd, posting_date, period_year, period_month, description, supplier_tax_code, invoice_ref, vat_deductible, cit_deductible, compliance_reason, status, gl_voucher_id, voucher_number, maker_id, checker_id, voided_by, void_reason, created_at, posted_at, voided_at";

pub(super) fn get_gl_account_balance(
    tx: &Transaction<'_>,
    company_id: CompanyId,
    account_code: &str,
) -> Result<Money, AppError> {
    let mut stmt = tx
        .prepare(
            "SELECT vl.debit, vl.credit
             FROM voucher_lines vl
             INNER JOIN vouchers v ON v.id = vl.voucher_id AND v.company_id = vl.company_id
             WHERE vl.company_id = ?1
               AND vl.account_code = ?2
               AND v.status = 'POSTED'",
        )
        .map_err(storage_err)?;

    let rows = stmt
        .query_map(params![company_id.0.to_string(), account_code], |r| {
            Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?))
        })
        .map_err(storage_err)?;

    let mut net = Money::ZERO;
    for row in rows {
        let (debit_s, credit_s) = row.map_err(storage_err)?;
        net = net.checked_add(parse_money(&debit_s)?)?;
        net = net.checked_sub(parse_money(&credit_s)?)?;
    }
    Ok(net)
}

pub(super) fn sum_posted_cash_to_supplier_on_date(
    tx: &Transaction<'_>,
    company_id: CompanyId,
    supplier_tax_code: &str,
    posting_date: &str,
) -> Result<Money, AppError> {
    let mut stmt = tx
        .prepare(
            "SELECT amount_vnd
             FROM cash_vouchers
             WHERE company_id = ?1
               AND supplier_tax_code = ?2
               AND posting_date = ?3
               AND kind = 'PC'
               AND payment_method = 'CASH'
               AND status = 'POSTED'",
        )
        .map_err(storage_err)?;

    let rows = stmt
        .query_map(
            params![company_id.0.to_string(), supplier_tax_code, posting_date],
            |r| r.get::<_, String>(0),
        )
        .map_err(storage_err)?;

    let mut total = Money::ZERO;
    for row in rows {
        total = total.checked_add(parse_money(&row.map_err(storage_err)?)?)?;
    }
    Ok(total)
}

pub(super) fn is_voucher_matched(
    tx: &Transaction<'_>,
    company_id: CompanyId,
    cash_voucher_id: CashVoucherId,
) -> Result<bool, AppError> {
    let matched: Option<i64> = tx
        .query_row(
            "SELECT 1 FROM bank_statement_lines
             WHERE company_id = ?1
               AND matched_cash_voucher_id = ?2
               AND status = 'MATCHED'
             LIMIT 1",
            params![company_id.0.to_string(), cash_voucher_id.0.to_string()],
            |r| r.get(0),
        )
        .optional()
        .map_err(storage_err)?;
    Ok(matched.is_some())
}

pub(super) fn insert_cash_voucher(
    tx: &Transaction<'_>,
    voucher: &StoredCashVoucher,
) -> Result<(), AppError> {
    let (status_str, voucher_number, void_reason) = match &voucher.status {
        VoucherStatus::Draft => ("DRAFT", None, None),
        VoucherStatus::Posted { voucher_number } => ("POSTED", Some(voucher_number.as_str()), None),
        VoucherStatus::Voided {
            voucher_number,
            reason,
        } => (
            "VOIDED",
            Some(voucher_number.as_str()),
            Some(reason.as_str()),
        ),
    };

    tx.execute(
        "INSERT INTO cash_vouchers (
             id, company_id, kind, payment_method, bank_account_id,
             cash_account_code, counterpart_account_code, currency_code,
             orig_amount, fx_rate, amount_vnd, posting_date, period_year, period_month,
             description, supplier_tax_code, invoice_ref,
             vat_deductible, cit_deductible, compliance_reason,
             status, gl_voucher_id, voucher_number, maker_id, checker_id, voided_by,
             void_reason, created_at, posted_at, voided_at
         ) VALUES (
             ?1, ?2, ?3, ?4, ?5,
             ?6, ?7, ?8,
             ?9, ?10, ?11, ?12, ?13, ?14,
             ?15, ?16, ?17,
             ?18, ?19, ?20,
             ?21, ?22, ?23, ?24, ?25, ?26,
             ?27, ?28, ?29, ?30
         )",
        params![
            voucher.id.0.to_string(),
            voucher.company_id.0.to_string(),
            voucher.kind.voucher_type_code(),
            voucher.payment_method.as_str(),
            voucher.bank_account_id.map(|id| id.0.to_string()),
            voucher.cash_account_code,
            voucher.counterpart_account_code,
            voucher.currency_code,
            voucher.orig_amount.to_string(),
            voucher.fx_rate.to_string(),
            voucher.amount_vnd.to_string(),
            voucher.posting_date,
            voucher.period_year,
            i64::from(voucher.period_month),
            voucher.description,
            voucher.supplier_tax_code,
            voucher.invoice_ref,
            i64::from(voucher.vat_deductible),
            i64::from(voucher.cit_deductible),
            voucher.compliance_reason,
            status_str,
            voucher.gl_voucher_id.map(|id| id.0.to_string()),
            voucher_number,
            voucher.maker_id.0.to_string(),
            voucher.checker_id.map(|id| id.0.to_string()),
            voucher.voided_by.map(|id| id.0.to_string()),
            void_reason,
            voucher.created_at,
            voucher.posted_at,
            voucher.voided_at,
        ],
    )
    .map_err(constraint_or_storage_err)?;
    Ok(())
}

pub(super) fn get_cash_voucher(
    tx: &Transaction<'_>,
    company_id: CompanyId,
    cash_voucher_id: CashVoucherId,
) -> Result<Option<StoredCashVoucher>, AppError> {
    let sql = format!(
        "SELECT {CASH_VOUCHER_COLUMNS} FROM cash_vouchers WHERE id = ?1 AND company_id = ?2"
    );
    let row = tx
        .query_row(
            &sql,
            params![cash_voucher_id.0.to_string(), company_id.0.to_string()],
            |r| Ok(decode_cash_voucher_row(r)),
        )
        .optional()
        .map_err(storage_err)?;
    row.transpose()
}

#[allow(clippy::too_many_arguments)]
pub(super) fn update_cash_voucher_posted(
    tx: &Transaction<'_>,
    company_id: CompanyId,
    cash_voucher_id: CashVoucherId,
    gl_voucher_id: VoucherId,
    voucher_number: &str,
    checker_id: UserId,
    posted_at: &str,
    vat_deductible: bool,
    cit_deductible: bool,
    compliance_reason: Option<&str>,
) -> Result<(), AppError> {
    let rows = tx
        .execute(
            "UPDATE cash_vouchers
             SET status = 'POSTED',
                 gl_voucher_id = ?3,
                 voucher_number = ?4,
                 checker_id = ?5,
                 posted_at = ?6,
                 vat_deductible = ?7,
                 cit_deductible = ?8,
                 compliance_reason = ?9
             WHERE id = ?1 AND company_id = ?2 AND status = 'DRAFT'",
            params![
                cash_voucher_id.0.to_string(),
                company_id.0.to_string(),
                gl_voucher_id.0.to_string(),
                voucher_number,
                checker_id.0.to_string(),
                posted_at,
                i64::from(vat_deductible),
                i64::from(cit_deductible),
                compliance_reason,
            ],
        )
        .map_err(storage_err)?;

    if rows == 0 {
        return Err(missing_or_conflict_cash_voucher(
            tx,
            company_id,
            cash_voucher_id,
            "cash voucher is not in DRAFT status",
        )?);
    }
    Ok(())
}

pub(super) fn update_cash_voucher_voided(
    tx: &Transaction<'_>,
    company_id: CompanyId,
    cash_voucher_id: CashVoucherId,
    voided_by: UserId,
    reason: &str,
    voided_at: &str,
) -> Result<(), AppError> {
    let rows = tx
        .execute(
            "UPDATE cash_vouchers
             SET status = 'VOIDED',
                 voided_by = ?3,
                 void_reason = ?4,
                 voided_at = ?5
             WHERE id = ?1 AND company_id = ?2 AND status = 'POSTED'",
            params![
                cash_voucher_id.0.to_string(),
                company_id.0.to_string(),
                voided_by.0.to_string(),
                reason,
                voided_at,
            ],
        )
        .map_err(storage_err)?;

    if rows == 0 {
        return Err(missing_or_conflict_cash_voucher(
            tx,
            company_id,
            cash_voucher_id,
            "cash voucher is not in POSTED status",
        )?);
    }
    Ok(())
}

pub(super) fn insert_posted_gl_voucher(
    tx: &Transaction<'_>,
    voucher: &StoredVoucher,
) -> Result<(), AppError> {
    let VoucherStatus::Posted { voucher_number } = &voucher.status else {
        return Err(AppError::Validation(
            "insert_posted_gl_voucher requires POSTED status".to_owned(),
        ));
    };
    let vid = voucher.id.0.to_string();
    let cid = voucher.company_id.0.to_string();

    tx.execute(
        "INSERT INTO vouchers (
             id, company_id, voucher_type, voucher_number, period_year, period_month,
             posting_date, description, status, intercompany, maker_id, checker_id,
             created_at, posted_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'POSTED', ?9, ?10, ?11, ?12, ?13)",
        params![
            vid,
            cid,
            voucher.voucher_type,
            voucher_number,
            voucher.period_year,
            i64::from(voucher.period_month),
            voucher.posting_date,
            voucher.description,
            i64::from(voucher.intercompany),
            voucher.maker_id.0.to_string(),
            voucher.checker_id.map(|u| u.0.to_string()),
            voucher.created_at,
            voucher.posted_at,
        ],
    )
    .map_err(constraint_or_storage_err)?;

    for line in &voucher.lines {
        tx.execute(
            "INSERT INTO voucher_lines (
                 voucher_id, company_id, line_no, account_code, currency_code,
                 orig_amount, fx_rate, debit, credit, dim_dept, dim_project, branch_id
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                vid,
                cid,
                i64::from(line.line_no),
                line.account_code,
                line.currency_code,
                line.orig_amount.to_string(),
                line.fx_rate.to_string(),
                line.debit.to_string(),
                line.credit.to_string(),
                line.dim_dept,
                line.dim_project,
                line.branch_id,
            ],
        )
        .map_err(storage_err)?;
    }

    Ok(())
}

pub(super) fn mark_gl_voucher_voided(
    tx: &Transaction<'_>,
    company_id: CompanyId,
    voucher_id: VoucherId,
    voided_by: UserId,
    reason: &str,
    voided_at: &str,
) -> Result<(), AppError> {
    let vid = voucher_id.0.to_string();
    let cid = company_id.0.to_string();
    let rows = tx
        .execute(
            "UPDATE vouchers
             SET status = 'VOIDED', voided_by = ?3, void_reason = ?4, voided_at = ?5
             WHERE id = ?1 AND company_id = ?2 AND status = 'POSTED'",
            params![vid, cid, voided_by.0.to_string(), reason, voided_at],
        )
        .map_err(storage_err)?;

    if rows == 0 {
        let exists: Option<i64> = tx
            .query_row(
                "SELECT 1 FROM vouchers WHERE id = ?1 AND company_id = ?2",
                params![vid, cid],
                |r| r.get(0),
            )
            .optional()
            .map_err(storage_err)?;
        return Err(if exists.is_some() {
            AppError::Conflict("linked GL voucher is not in POSTED status".to_owned())
        } else {
            AppError::NotFound(format!("gl_voucher {voucher_id}"))
        });
    }
    Ok(())
}

fn missing_or_conflict_cash_voucher(
    tx: &Transaction<'_>,
    company_id: CompanyId,
    cash_voucher_id: CashVoucherId,
    conflict_msg: &str,
) -> Result<AppError, AppError> {
    let exists: Option<i64> = tx
        .query_row(
            "SELECT 1 FROM cash_vouchers WHERE id = ?1 AND company_id = ?2",
            params![cash_voucher_id.0.to_string(), company_id.0.to_string()],
            |r| r.get(0),
        )
        .optional()
        .map_err(storage_err)?;
    Ok(if exists.is_some() {
        AppError::Conflict(conflict_msg.to_owned())
    } else {
        AppError::NotFound(format!("cash_voucher {cash_voucher_id}"))
    })
}

fn col<T: rusqlite::types::FromSql>(r: &Row<'_>, idx: usize) -> Result<T, AppError> {
    r.get(idx).map_err(storage_err)
}

pub(super) fn decode_cash_voucher_row(r: &Row<'_>) -> Result<StoredCashVoucher, AppError> {
    let kind: CashVoucherKind = col::<String>(r, 2)?.parse()?;
    let payment_method: PaymentMethod = col::<String>(r, 3)?.parse()?;
    let status_str: String = col(r, 20)?;
    let voucher_number: Option<String> = col(r, 22)?;
    let void_reason: Option<String> = col(r, 26)?;
    let status = match status_str.as_str() {
        "DRAFT" => VoucherStatus::Draft,
        "POSTED" => VoucherStatus::Posted {
            voucher_number: voucher_number.unwrap_or_default(),
        },
        "VOIDED" => VoucherStatus::Voided {
            voucher_number: voucher_number.unwrap_or_default(),
            reason: void_reason.unwrap_or_default(),
        },
        other => {
            return Err(AppError::Storage(format!(
                "unknown cash_voucher status: {other}"
            )));
        }
    };

    Ok(StoredCashVoucher {
        id: CashVoucherId(parse_uuid(&col::<String>(r, 0)?)?),
        company_id: CompanyId(parse_uuid(&col::<String>(r, 1)?)?),
        kind,
        payment_method,
        bank_account_id: col::<Option<String>>(r, 4)?
            .as_deref()
            .map(parse_uuid)
            .transpose()?
            .map(BankAccountId),
        cash_account_code: col(r, 5)?,
        counterpart_account_code: col(r, 6)?,
        currency_code: col(r, 7)?,
        orig_amount: parse_money(&col::<String>(r, 8)?)?,
        fx_rate: parse_money(&col::<String>(r, 9)?)?,
        amount_vnd: parse_money(&col::<String>(r, 10)?)?,
        posting_date: col(r, 11)?,
        period_year: col(r, 12)?,
        period_month: u8::try_from(col::<i64>(r, 13)?).map_err(storage_err)?,
        description: col(r, 14)?,
        supplier_tax_code: col(r, 15)?,
        invoice_ref: col(r, 16)?,
        vat_deductible: col::<i64>(r, 17)? == 1,
        cit_deductible: col::<i64>(r, 18)? == 1,
        compliance_reason: col(r, 19)?,
        status,
        gl_voucher_id: col::<Option<String>>(r, 21)?
            .as_deref()
            .map(parse_uuid)
            .transpose()?
            .map(VoucherId),
        maker_id: UserId(parse_uuid(&col::<String>(r, 23)?)?),
        checker_id: col::<Option<String>>(r, 24)?
            .as_deref()
            .map(parse_uuid)
            .transpose()?
            .map(UserId),
        voided_by: col::<Option<String>>(r, 25)?
            .as_deref()
            .map(parse_uuid)
            .transpose()?
            .map(UserId),
        created_at: col(r, 27)?,
        posted_at: col(r, 28)?,
        voided_at: col(r, 29)?,
    })
}

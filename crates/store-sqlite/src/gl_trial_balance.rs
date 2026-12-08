//! Trial balance query and default Vietnamese COA seeds (`TT 99/2025` & `TT 133/2016`).

use app::error::AppError;
use domain::CompanyId;
use domain::Money;
use domain::gl::account::AccountingRegime;
use domain::gl::trial_balance::{TrialBalanceRow, compute_trial_balance};
use rusqlite::params;

use crate::pool::ClientPool;

const TT99_2025_COA: &[(&str, &str, &str)] = &[
    ("1111", "Tien Viet Nam", "Debit"),
    ("1121", "Tien gui ngan hang VND", "Debit"),
    ("131", "Phai thu cua khach hang", "Debit"),
    ("1331", "Thue GTGT duoc khau tru", "Debit"),
    ("141", "Tam ung", "Debit"),
    ("156", "Hang hoa", "Debit"),
    ("211", "Tai san co dinh huu hinh", "Debit"),
    ("331", "Phai tra cho nguoi ban", "Credit"),
    ("3331", "Thue GTGT phai nop", "Credit"),
    ("4111", "Von gop cua chu so huu", "Credit"),
    (
        "4211",
        "Loi nhuan sau thue chua phan phoi nam truoc",
        "Credit",
    ),
    ("5111", "Doanh thu ban hang hoa", "Credit"),
    ("632", "Gia von hang ban", "Debit"),
    ("641", "Chi phi ban hang", "Debit"),
    ("642", "Chi phi quan ly doanh nghiep", "Debit"),
    ("911", "Xac dinh ket qua kinh doanh", "Debit"),
];

const TT133_2016_COA: &[(&str, &str, &str)] = &[
    ("1111", "Tien Viet Nam", "Debit"),
    ("1121", "Tien gui ngan hang VND", "Debit"),
    ("131", "Phai thu cua khach hang", "Debit"),
    ("1331", "Thue GTGT duoc khau tru", "Debit"),
    ("141", "Tam ung", "Debit"),
    ("156", "Hang hoa", "Debit"),
    ("211", "Tai san co dinh", "Debit"),
    ("331", "Phai tra cho nguoi ban", "Credit"),
    ("3331", "Thue GTGT phai nop", "Credit"),
    ("4111", "Von gop cua chu so huu", "Credit"),
    (
        "4211",
        "Loi nhuan sau thue chua phan phoi nam truoc",
        "Credit",
    ),
    ("5111", "Doanh thu ban hang hoa", "Credit"),
    ("632", "Gia von hang ban", "Debit"),
    ("6421", "Chi phi ban hang", "Debit"),
    ("6422", "Chi phi quan ly doanh nghiep", "Debit"),
    ("911", "Xac dinh ket qua kinh doanh", "Debit"),
];

/// Returns the default Chart of Accounts seed for the given [`AccountingRegime`].
#[must_use]
pub fn default_coa_seed(
    regime: AccountingRegime,
) -> &'static [(&'static str, &'static str, &'static str)] {
    match regime {
        AccountingRegime::Tt99_2025 => TT99_2025_COA,
        AccountingRegime::Tt133_2016 => TT133_2016_COA,
    }
}

/// Reads all `POSTED` voucher lines for `company_id` in `(year, month)` and aggregates them
/// into a sorted trial balance using [`compute_trial_balance`].
pub fn read_trial_balance(
    pool: &ClientPool,
    company_id: CompanyId,
    year: i32,
    month: u8,
) -> Result<Vec<TrialBalanceRow>, AppError> {
    let cid = company_id.0.to_string();
    let reader = pool
        .reader(&cid)
        .map_err(|e| AppError::Storage(e.to_string()))?;
    let conn = reader
        .lock()
        .map_err(|_| AppError::Storage("reader lock poisoned".to_owned()))?;

    let mut stmt = conn
        .prepare(
            "SELECT vl.account_code, vl.debit, vl.credit
             FROM voucher_lines vl
             INNER JOIN vouchers v ON v.id = vl.voucher_id AND v.company_id = vl.company_id
             WHERE vl.company_id = ?1
               AND v.period_year = ?2
               AND v.period_month = ?3
               AND v.status = 'POSTED'",
        )
        .map_err(|e| AppError::Storage(e.to_string()))?;

    let mut raw_rows: Vec<(String, Money, Money)> = Vec::new();
    let rows = stmt
        .query_map(params![cid, year, i32::from(month)], |row| {
            let code: String = row.get(0)?;
            let debit_str: String = row.get(1)?;
            let credit_str: String = row.get(2)?;
            Ok((code, debit_str, credit_str))
        })
        .map_err(|e| AppError::Storage(e.to_string()))?;

    for row in rows {
        let (code, debit_str, credit_str) = row.map_err(|e| AppError::Storage(e.to_string()))?;
        let debit = Money::parse_exact(&debit_str)?;
        let credit = Money::parse_exact(&credit_str)?;
        raw_rows.push((code, debit, credit));
    }

    let borrowed: Vec<(&str, Money, Money)> = raw_rows
        .iter()
        .map(|(code, d, c)| (code.as_str(), *d, *c))
        .collect();

    Ok(compute_trial_balance(&borrowed)?)
}

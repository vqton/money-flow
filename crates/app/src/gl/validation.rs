//! Pure validation, FX rounding, and JSON escaping helpers for General Ledger (`GL`) use-cases.

use std::fmt::Write as _;

use domain::gl::period::AccountingPeriod;
use domain::gl::{VoucherLine, validate_voucher};
use domain::{AccountingError, Money};

use crate::error::AppError;
use crate::gl::dto::CreateDraftLineInput;
use crate::gl::ports::StoredVoucherLine;

const MIN_YEAR: i32 = 1900;
const MAX_YEAR: i32 = 9999;

/// Parses and validates a `YYYY-MM-DD` posting date, returning `(normalized_date, year, month)`.
///
/// Enforces Gregorian calendar day bounds including leap-year rules.
///
/// # Errors
///
/// Returns [`AppError::Validation`] if `raw` does not match `YYYY-MM-DD` or represents an invalid date.
pub fn parse_posting_date(raw: &str) -> Result<(String, i32, u8), AppError> {
    let trimmed = raw.trim();
    let bytes = trimmed.as_bytes();
    if bytes.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return Err(AppError::Validation(
            "posting_date must match YYYY-MM-DD".to_owned(),
        ));
    }

    let year_str = &trimmed[0..4];
    let month_str = &trimmed[5..7];
    let day_str = &trimmed[8..10];

    if !year_str.bytes().all(|b| b.is_ascii_digit())
        || !month_str.bytes().all(|b| b.is_ascii_digit())
        || !day_str.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(AppError::Validation(
            "posting_date must contain ASCII digits in YYYY-MM-DD".to_owned(),
        ));
    }

    let year: i32 = year_str
        .parse()
        .map_err(|_| AppError::Validation("invalid posting_date year".to_owned()))?;
    let month: u8 = month_str
        .parse()
        .map_err(|_| AppError::Validation("invalid posting_date month".to_owned()))?;
    let day: u8 = day_str
        .parse()
        .map_err(|_| AppError::Validation("invalid posting_date day".to_owned()))?;

    if !(MIN_YEAR..=MAX_YEAR).contains(&year) {
        return Err(AppError::Validation(format!(
            "posting_date year {year} must be in {MIN_YEAR}..={MAX_YEAR}"
        )));
    }
    if !(1..=12).contains(&month) {
        return Err(AppError::Validation(format!(
            "posting_date month {month} must be in 1..=12"
        )));
    }

    let max_day = days_in_month(year, month);
    if !(1..=max_day).contains(&day) {
        return Err(AppError::Validation(format!(
            "posting_date day {day} is invalid for {year:04}-{month:02}"
        )));
    }

    Ok((trimmed.to_owned(), year, month))
}

/// Validates an accounting period `(year, month)` pair.
///
/// # Errors
///
/// Returns [`AppError::Validation`] if `year` is outside `1900..=9999`, or
/// [`AppError::Domain`] with [`AccountingError::InvalidAmount`] if `month` is outside `1..=12`.
pub fn validate_period_ym(year: i32, month: u8) -> Result<(), AppError> {
    if !(MIN_YEAR..=MAX_YEAR).contains(&year) {
        return Err(AppError::Validation(format!(
            "period year {year} must be in {MIN_YEAR}..={MAX_YEAR}"
        )));
    }
    AccountingPeriod::open(year, month)?;
    Ok(())
}

/// Trims and uppercases a voucher type code, enforcing 1..=16 ASCII alphanumeric characters.
///
/// # Errors
///
/// Returns [`AppError::Validation`] if `raw` is empty, longer than 16 characters, or contains non-alphanumeric bytes.
pub fn normalize_voucher_type(raw: &str) -> Result<String, AppError> {
    let trimmed = raw.trim();
    if trimmed.is_empty()
        || trimmed.len() > 16
        || !trimmed.bytes().all(|b| b.is_ascii_alphanumeric())
    {
        return Err(AppError::Validation(
            "voucher_type must be 1..=16 ASCII alphanumeric characters".to_owned(),
        ));
    }
    Ok(trimmed.to_ascii_uppercase())
}

/// Rounds a non-negative monetary amount half-up to 0 decimal places (VND).
///
/// # Errors
///
/// Returns [`AppError::Domain`] with [`AccountingError::NegativeAmount`] if `amount` is negative,
/// or [`AccountingError::ArithmeticOverflow`] if rounding overflows decimal bounds.
pub fn round_half_up_0(amount: Money) -> Result<Money, AppError> {
    if amount.is_negative() {
        return Err(AppError::Domain(AccountingError::NegativeAmount));
    }
    let half = Money::parse_exact("0.5")?.as_decimal();
    let one = Money::parse_exact("1")?.as_decimal();
    let dec = amount.as_decimal();
    let rounded = if dec.fract() >= half {
        dec.trunc()
            .checked_add(one)
            .ok_or(AccountingError::ArithmeticOverflow)?
    } else {
        dec.trunc()
    };
    Ok(Money::from_decimal(rounded))
}

/// Validates persisted/normalized voucher lines for double-entry equilibrium (`INV-02`),
/// ISO 4217 currency format, FX positivity, VND precision (`INV-01`), and half-up translation (`INV-03`).
///
/// # Errors
///
/// Returns [`AppError::Domain`] for domain invariant violations or [`AppError::Validation`] for
/// currency/FX/VND-precision mismatches.
pub fn validate_stored_lines(lines: &[StoredVoucherLine]) -> Result<Money, AppError> {
    let domain_lines: Vec<VoucherLine> = lines
        .iter()
        .map(|line| VoucherLine::new(&line.account_code, line.debit, line.credit))
        .collect();
    let total_amount = validate_voucher(&domain_lines)?;
    let one = Money::parse_exact("1")?;

    for line in lines {
        if line.orig_amount.is_negative() {
            return Err(AppError::Domain(AccountingError::NegativeAmount));
        }
        if line.currency_code.len() != 3
            || !line.currency_code.bytes().all(|b| b.is_ascii_uppercase())
        {
            return Err(AppError::Validation(format!(
                "line {}: currency_code '{}' must be 3 uppercase ASCII letters",
                line.line_no, line.currency_code
            )));
        }
        if line.fx_rate.is_negative() || line.fx_rate.is_zero() {
            return Err(AppError::Validation(format!(
                "line {}: fx_rate must be > 0",
                line.line_no
            )));
        }
        if line.currency_code == "VND" && line.fx_rate != one {
            return Err(AppError::Validation(format!(
                "line {}: VND lines must have fx_rate == 1",
                line.line_no
            )));
        }
        if !line.debit.as_decimal().fract().is_zero() || !line.credit.as_decimal().fract().is_zero()
        {
            return Err(AppError::Validation(format!(
                "line {}: functional VND debit and credit must have 0 fractional digits",
                line.line_no
            )));
        }

        let raw_vnd = line
            .orig_amount
            .as_decimal()
            .checked_mul(line.fx_rate.as_decimal())
            .ok_or(AccountingError::ArithmeticOverflow)?;
        let expected_vnd = round_half_up_0(Money::from_decimal(raw_vnd))?;
        let active_side = if !line.debit.is_zero() {
            line.debit
        } else {
            line.credit
        };
        if active_side != expected_vnd {
            return Err(AppError::Validation(format!(
                "line {}: translated VND amount {} does not match expected {}",
                line.line_no, active_side, expected_vnd
            )));
        }
    }

    Ok(total_amount)
}

/// Normalizes `CreateDraftLineInput` values and validates all GL line invariants.
///
/// # Errors
///
/// Returns [`AppError`] if line normalization overflows `u32` or any line fails [`validate_stored_lines`].
pub fn normalize_and_validate_lines(
    lines: &[CreateDraftLineInput],
) -> Result<(Vec<StoredVoucherLine>, Money), AppError> {
    let mut stored = Vec::with_capacity(lines.len());
    for (idx, line) in lines.iter().enumerate() {
        let line_no = u32::try_from(idx + 1)
            .map_err(|_| AppError::Validation("too many voucher lines".to_owned()))?;
        stored.push(StoredVoucherLine {
            line_no,
            account_code: line.account_code.trim().to_owned(),
            currency_code: line.currency_code.trim().to_ascii_uppercase(),
            orig_amount: line.orig_amount,
            fx_rate: line.fx_rate,
            debit: line.debit,
            credit: line.credit,
            dim_dept: line.dim_dept.clone(),
            dim_project: line.dim_project.clone(),
            branch_id: line.branch_id.clone(),
        });
    }
    let total_amount = validate_stored_lines(&stored)?;
    Ok((stored, total_amount))
}

/// Escapes a string for safe inclusion inside an RFC 8259 JSON string literal.
#[must_use]
pub fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out
}

const fn is_leap_year(year: i32) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}

const fn days_in_month(year: i32, month: u8) -> u8 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn money(raw: &str) -> Money {
        Money::parse_exact(raw).expect("valid test decimal")
    }

    #[test]
    fn parse_posting_date_valid_and_leap_years() {
        assert_eq!(
            parse_posting_date(" 2024-02-29 ").expect("2024 is leap"),
            ("2024-02-29".to_owned(), 2024, 2)
        );
        assert_eq!(
            parse_posting_date("2000-02-29").expect("2000 is leap"),
            ("2000-02-29".to_owned(), 2000, 2)
        );
        assert!(matches!(
            parse_posting_date("1900-02-29"),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            parse_posting_date("2027-02-29"),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            parse_posting_date("2027-04-31"),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            parse_posting_date("2027-13-01"),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            parse_posting_date("1899-12-31"),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            parse_posting_date("2027/07/01"),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            parse_posting_date("+027-07-01"),
            Err(AppError::Validation(_))
        ));
    }

    #[test]
    fn validate_period_ym_bounds() {
        assert!(validate_period_ym(2027, 1).is_ok());
        assert!(validate_period_ym(2027, 12).is_ok());
        assert!(matches!(
            validate_period_ym(1899, 7),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            validate_period_ym(10000, 7),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            validate_period_ym(2027, 0),
            Err(AppError::Domain(AccountingError::InvalidAmount))
        ));
        assert!(matches!(
            validate_period_ym(2027, 13),
            Err(AppError::Domain(AccountingError::InvalidAmount))
        ));
    }

    #[test]
    fn normalize_voucher_type_rules() {
        assert_eq!(
            normalize_voucher_type(" pkt ").expect("valid"),
            "PKT".to_owned()
        );
        assert_eq!(
            normalize_voucher_type("PC01").expect("valid"),
            "PC01".to_owned()
        );
        assert!(matches!(
            normalize_voucher_type("  "),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            normalize_voucher_type("PKT-01"),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            normalize_voucher_type("12345678901234567"),
            Err(AppError::Validation(_))
        ));
    }

    #[test]
    fn round_half_up_0_rounds_as_expected() {
        assert_eq!(round_half_up_0(money("100.49")).expect("ok"), money("100"));
        assert_eq!(round_half_up_0(money("100.5")).expect("ok"), money("101"));
        assert_eq!(round_half_up_0(money("100.51")).expect("ok"), money("101"));
        assert_eq!(round_half_up_0(money("0")).expect("ok"), money("0"));
        assert!(matches!(
            round_half_up_0(money("-0.1")),
            Err(AppError::Domain(AccountingError::NegativeAmount))
        ));
    }

    #[test]
    fn json_escape_handles_special_and_control_chars() {
        let input = "a\"b\\c\nd\re\tf\x01\x1f";
        assert_eq!(json_escape(input), "a\\\"b\\\\c\\nd\\re\\tf\\u0001\\u001f");
    }

    #[test]
    fn normalize_and_validate_lines_nominal_and_fx() {
        let lines = vec![
            CreateDraftLineInput::fx_debit(
                " 1122 ",
                " usd ",
                money("10000"),
                money("25400"),
                money("254000000"),
            ),
            CreateDraftLineInput::vnd_credit("5111", money("254000000")).expect("vnd credit"),
        ];
        let (stored, total) = normalize_and_validate_lines(&lines).expect("valid lines");
        assert_eq!(total, money("254000000"));
        assert_eq!(stored[0].line_no, 1);
        assert_eq!(stored[0].account_code, "1122");
        assert_eq!(stored[0].currency_code, "USD");
        assert_eq!(stored[1].line_no, 2);
        assert_eq!(stored[1].currency_code, "VND");
    }

    #[test]
    fn validate_stored_lines_rejects_invalid_fx_and_precision() {
        let bad_vnd_rate = vec![
            StoredVoucherLine {
                line_no: 1,
                account_code: "1111".to_owned(),
                currency_code: "VND".to_owned(),
                orig_amount: money("1000"),
                fx_rate: money("2"),
                debit: money("2000"),
                credit: Money::ZERO,
                dim_dept: None,
                dim_project: None,
                branch_id: None,
            },
            StoredVoucherLine {
                line_no: 2,
                account_code: "5111".to_owned(),
                currency_code: "VND".to_owned(),
                orig_amount: money("2000"),
                fx_rate: money("1"),
                debit: Money::ZERO,
                credit: money("2000"),
                dim_dept: None,
                dim_project: None,
                branch_id: None,
            },
        ];
        assert!(matches!(
            validate_stored_lines(&bad_vnd_rate),
            Err(AppError::Validation(_))
        ));

        let fractional_vnd = vec![
            StoredVoucherLine {
                line_no: 1,
                account_code: "1111".to_owned(),
                currency_code: "USD".to_owned(),
                orig_amount: money("1"),
                fx_rate: money("25400.5"),
                debit: money("25400.5"),
                credit: Money::ZERO,
                dim_dept: None,
                dim_project: None,
                branch_id: None,
            },
            StoredVoucherLine {
                line_no: 2,
                account_code: "5111".to_owned(),
                currency_code: "VND".to_owned(),
                orig_amount: money("25400.5"),
                fx_rate: money("1"),
                debit: Money::ZERO,
                credit: money("25400.5"),
                dim_dept: None,
                dim_project: None,
                branch_id: None,
            },
        ];
        assert!(matches!(
            validate_stored_lines(&fractional_vnd),
            Err(AppError::Validation(_))
        ));

        let neg_orig = vec![
            StoredVoucherLine {
                line_no: 1,
                account_code: "1111".to_owned(),
                currency_code: "USD".to_owned(),
                orig_amount: money("-10"),
                fx_rate: money("25400"),
                debit: money("254000"),
                credit: Money::ZERO,
                dim_dept: None,
                dim_project: None,
                branch_id: None,
            },
            StoredVoucherLine {
                line_no: 2,
                account_code: "5111".to_owned(),
                currency_code: "VND".to_owned(),
                orig_amount: money("254000"),
                fx_rate: money("1"),
                debit: Money::ZERO,
                credit: money("254000"),
                dim_dept: None,
                dim_project: None,
                branch_id: None,
            },
        ];
        assert!(matches!(
            validate_stored_lines(&neg_orig),
            Err(AppError::Domain(AccountingError::NegativeAmount))
        ));
    }
}

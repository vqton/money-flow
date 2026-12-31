//! Core Accounting module: pure double-entry invariants and posting primitives.

pub mod books;
pub mod closing_entries;
pub mod coa;
pub mod coa_seed;
pub mod context;
pub mod foundation;
pub mod fx;
pub mod opening_subledger;
pub mod period_closing;
pub mod vcb_fx;
pub mod voucher_detail;
pub mod vouchers;

use rust_decimal::Decimal;
use thiserror::Error;

/// Domain errors for core accounting invariants.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum AccountingError {
    /// Voucher must contain at least 2 lines.
    #[error("voucher must contain at least 2 lines")]
    InsufficientLines,
    /// Line amounts must be non-negative.
    #[error("line amounts must be >= 0")]
    NegativeAmount,
    /// A single line cannot have both debit and credit > 0.
    #[error("a single line cannot have both debit and credit > 0")]
    DualDebitCredit,
    /// A line cannot have both debit == 0 and credit == 0.
    #[error("zero-amount line is not allowed")]
    ZeroLine,
    /// Total debits must equal total credits and be > 0.
    #[error("voucher is unbalanced: total debit {debit} != total credit {credit}")]
    Unbalanced {
        /// Total debit amount.
        debit: Decimal,
        /// Total credit amount.
        credit: Decimal,
    },
    /// Total voucher amount must be > 0.
    #[error("voucher total must be > 0")]
    ZeroTotal,
}

/// A single journal/voucher line with exact `Decimal` amounts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoucherLineInput {
    /// Account code (e.g., `1111`, `131`, `5111`).
    pub account_code: String,
    /// Debit amount (>= 0).
    pub debit: Decimal,
    /// Credit amount (>= 0).
    pub credit: Decimal,
}

/// Validates double-entry accounting invariants for a voucher.
pub fn validate_voucher_lines(lines: &[VoucherLineInput]) -> Result<Decimal, AccountingError> {
    if lines.len() < 2 {
        return Err(AccountingError::InsufficientLines);
    }

    let mut total_debit = Decimal::ZERO;
    let mut total_credit = Decimal::ZERO;

    for line in lines {
        if line.debit < Decimal::ZERO || line.credit < Decimal::ZERO {
            return Err(AccountingError::NegativeAmount);
        }
        if line.debit > Decimal::ZERO && line.credit > Decimal::ZERO {
            return Err(AccountingError::DualDebitCredit);
        }
        if line.debit == Decimal::ZERO && line.credit == Decimal::ZERO {
            return Err(AccountingError::ZeroLine);
        }
        total_debit += line.debit;
        total_credit += line.credit;
    }

    if total_debit != total_credit {
        return Err(AccountingError::Unbalanced {
            debit: total_debit,
            credit: total_credit,
        });
    }
    if total_debit == Decimal::ZERO {
        return Err(AccountingError::ZeroTotal);
    }

    Ok(total_debit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_balanced_voucher_passes() {
        let lines = vec![
            VoucherLineInput {
                account_code: "1111".to_string(),
                debit: Decimal::new(1_000_000, 0),
                credit: Decimal::ZERO,
            },
            VoucherLineInput {
                account_code: "5111".to_string(),
                debit: Decimal::ZERO,
                credit: Decimal::new(1_000_000, 0),
            },
        ];
        assert_eq!(
            validate_voucher_lines(&lines),
            Ok(Decimal::new(1_000_000, 0))
        );
    }

    #[test]
    fn unbalanced_voucher_fails() {
        let lines = vec![
            VoucherLineInput {
                account_code: "1111".to_string(),
                debit: Decimal::new(100, 0),
                credit: Decimal::ZERO,
            },
            VoucherLineInput {
                account_code: "5111".to_string(),
                debit: Decimal::ZERO,
                credit: Decimal::new(99, 0),
            },
        ];
        assert!(matches!(
            validate_voucher_lines(&lines),
            Err(AccountingError::Unbalanced { .. })
        ));
    }
}

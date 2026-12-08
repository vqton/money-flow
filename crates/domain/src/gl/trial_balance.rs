//! Pure Trial Balance calculation (`SPEC-GL-001` §6.3, `BTreeMap` deterministic ordering).

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{AccountingError, Money};

/// Single account row in a Trial Balance report.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrialBalanceRow {
    /// Chart of Accounts code.
    pub account_code: String,
    /// Total debit turnover.
    pub debit_total: Money,
    /// Total credit turnover.
    pub credit_total: Money,
}

/// Aggregates posted `(account_code, debit, credit)` lines into a deterministic
/// sorted Trial Balance and verifies `Σ(Debit) == Σ(Credit)`.
///
/// # Errors
///
/// Returns [`AccountingError::ArithmeticOverflow`] on overflow or
/// [`AccountingError::Unbalanced`] if total debits do not equal total credits.
pub fn compute_trial_balance(
    lines: &[(&str, Money, Money)],
) -> Result<Vec<TrialBalanceRow>, AccountingError> {
    let mut acc: BTreeMap<&str, (Money, Money)> = BTreeMap::new();
    let mut grand_dr = Money::ZERO;
    let mut grand_cr = Money::ZERO;

    for &(code, dr, cr) in lines {
        let entry = acc.entry(code).or_insert((Money::ZERO, Money::ZERO));
        entry.0 = entry.0.checked_add(dr)?;
        entry.1 = entry.1.checked_add(cr)?;
        grand_dr = grand_dr.checked_add(dr)?;
        grand_cr = grand_cr.checked_add(cr)?;
    }

    if grand_dr != grand_cr {
        return Err(AccountingError::Unbalanced);
    }

    Ok(acc
        .into_iter()
        .map(|(code, (debit_total, credit_total))| TrialBalanceRow {
            account_code: code.to_owned(),
            debit_total,
            credit_total,
        })
        .collect())
}

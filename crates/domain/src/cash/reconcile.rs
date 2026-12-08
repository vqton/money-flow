//! Deterministic 1-to-1 bank statement auto-matching (`BR-CASH-003`).

use std::collections::{BTreeMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::{BankStatementLineId, CashVoucherId, Money};

/// Imported bank statement candidate line awaiting reconciliation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatementCandidate {
    /// Bank statement line identifier.
    pub statement_line_id: BankStatementLineId,
    /// Bank transaction date (`YYYY-MM-DD`).
    pub tx_date: String,
    /// Positive transaction amount in `VND`.
    pub amount: Money,
    /// `true` for bank credit/inflow (`BC`), `false` for bank debit/outflow (`BN`).
    pub is_credit: bool,
    /// Optional bank reference / invoice reference.
    pub reference: Option<String>,
}

/// Unmatched posted bank voucher candidate (`BC` or `BN`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoucherMatchCandidate {
    /// Cash/bank voucher identifier.
    pub cash_voucher_id: CashVoucherId,
    /// Voucher posting date (`YYYY-MM-DD`).
    pub posting_date: String,
    /// Positive voucher amount in `VND`.
    pub amount_vnd: Money,
    /// `true` for inflow (`BC`), `false` for outflow (`BN`).
    pub is_credit: bool,
    /// Optional invoice / bank reference on the voucher.
    pub reference: Option<String>,
}

/// Confidence tier of an automated statement match.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MatchConfidence {
    /// Matched on `(is_credit, date, amount)` and equal trimmed non-empty `reference`.
    ExactWithRef,
    /// Unambiguous 1-to-1 match on `(is_credit, date, amount)` without matching `reference`.
    ExactAmountAndDate,
}

/// Deterministic 1-to-1 match between a statement line and a posted bank voucher.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatementMatch {
    /// Matched bank statement line identifier.
    pub statement_line_id: BankStatementLineId,
    /// Matched posted bank voucher identifier.
    pub cash_voucher_id: CashVoucherId,
    /// Match confidence level.
    pub confidence: MatchConfidence,
}

/// Deterministically pairs unmatched statement lines with unmatched posted bank vouchers (`BR-CASH-003`).
///
/// - **Pass 1 (`ExactWithRef`):** Matches items sharing `(is_credit, date, amount, trimmed_non_empty_ref)`
///   sorted by ID for determinism.
/// - **Pass 2 (`ExactAmountAndDate`):** Buckets remaining unmatched items by `(is_credit, date, amount)`
///   and emits a match only when the bucket has exactly 1 line and 1 voucher (never guesses on duplicates).
#[must_use]
pub fn auto_match_statements(
    lines: &[StatementCandidate],
    vouchers: &[VoucherMatchCandidate],
) -> Vec<StatementMatch> {
    let mut sorted_lines: Vec<&StatementCandidate> = lines
        .iter()
        .filter(|l| !l.amount.is_negative() && !l.amount.is_zero() && !l.tx_date.trim().is_empty())
        .collect();
    sorted_lines.sort_by_key(|l| l.statement_line_id.0);

    let mut sorted_vouchers: Vec<&VoucherMatchCandidate> = vouchers
        .iter()
        .filter(|v| {
            !v.amount_vnd.is_negative()
                && !v.amount_vnd.is_zero()
                && !v.posting_date.trim().is_empty()
        })
        .collect();
    sorted_vouchers.sort_by_key(|v| v.cash_voucher_id.0);

    let mut used_lines: HashSet<BankStatementLineId> = HashSet::new();
    let mut used_vouchers: HashSet<CashVoucherId> = HashSet::new();
    let mut matches = Vec::new();

    // Pass 1: ExactWithRef
    type RefKey<'a> = (&'a str, Money, bool, &'a str);
    let mut ref_lines: BTreeMap<RefKey<'_>, Vec<BankStatementLineId>> = BTreeMap::new();
    for line in &sorted_lines {
        if let Some(norm_ref) = normalized_ref(line.reference.as_deref()) {
            ref_lines
                .entry((line.tx_date.trim(), line.amount, line.is_credit, norm_ref))
                .or_default()
                .push(line.statement_line_id);
        }
    }
    let mut ref_vouchers: BTreeMap<RefKey<'_>, Vec<CashVoucherId>> = BTreeMap::new();
    for voucher in &sorted_vouchers {
        if let Some(norm_ref) = normalized_ref(voucher.reference.as_deref()) {
            ref_vouchers
                .entry((
                    voucher.posting_date.trim(),
                    voucher.amount_vnd,
                    voucher.is_credit,
                    norm_ref,
                ))
                .or_default()
                .push(voucher.cash_voucher_id);
        }
    }

    for (key, line_ids) in ref_lines {
        if let Some(voucher_ids) = ref_vouchers.get(&key) {
            for (line_id, voucher_id) in line_ids.into_iter().zip(voucher_ids.iter().copied()) {
                used_lines.insert(line_id);
                used_vouchers.insert(voucher_id);
                matches.push(StatementMatch {
                    statement_line_id: line_id,
                    cash_voucher_id: voucher_id,
                    confidence: MatchConfidence::ExactWithRef,
                });
            }
        }
    }

    // Pass 2: ExactAmountAndDate (strictly 1-to-1 unambiguous buckets only)
    type BucketKey<'a> = (&'a str, Money, bool);
    let mut rem_lines: BTreeMap<BucketKey<'_>, Vec<BankStatementLineId>> = BTreeMap::new();
    for line in sorted_lines {
        if !used_lines.contains(&line.statement_line_id) {
            rem_lines
                .entry((line.tx_date.trim(), line.amount, line.is_credit))
                .or_default()
                .push(line.statement_line_id);
        }
    }
    let mut rem_vouchers: BTreeMap<BucketKey<'_>, Vec<CashVoucherId>> = BTreeMap::new();
    for voucher in sorted_vouchers {
        if !used_vouchers.contains(&voucher.cash_voucher_id) {
            rem_vouchers
                .entry((
                    voucher.posting_date.trim(),
                    voucher.amount_vnd,
                    voucher.is_credit,
                ))
                .or_default()
                .push(voucher.cash_voucher_id);
        }
    }

    for (key, line_ids) in rem_lines {
        if line_ids.len() != 1 {
            continue;
        }
        if let Some(voucher_ids) = rem_vouchers.get(&key)
            && voucher_ids.len() == 1
        {
            matches.push(StatementMatch {
                statement_line_id: line_ids[0],
                cash_voucher_id: voucher_ids[0],
                confidence: MatchConfidence::ExactAmountAndDate,
            });
        }
    }

    matches.sort_by_key(|m| (m.statement_line_id.0, m.cash_voucher_id.0));
    matches
}

fn normalized_ref(raw: Option<&str>) -> Option<&str> {
    raw.map(str::trim).filter(|s| !s.is_empty())
}

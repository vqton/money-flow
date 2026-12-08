//! Cash & Bank (`CASH`) pure domain types, compliance rules, and bank reconciliation (`SPEC-CASH-001`).

pub mod compliance;
pub mod reconcile;
pub mod voucher;

pub use compliance::{
    ComplianceAssessment, DeferredPaymentStatus, NON_CASH_THRESHOLD_VND, evaluate_deferred_overdue,
    evaluate_non_cash_compliance, validate_sufficient_balance,
};
pub use reconcile::{
    MatchConfidence, StatementCandidate, StatementMatch, VoucherMatchCandidate,
    auto_match_statements,
};
pub use voucher::{CashVoucherKind, CashVoucherLines, PaymentMethod, round_half_up_0};

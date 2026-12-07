//! Pure domain entities (zero I/O).

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Supported Vietnamese statutory accounting regimes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AccountingRegime {
    /// Circular 99/2025/TT-BTC (effective 01/01/2026).
    Tt99_2025,
    /// Circular 133/2016/TT-BTC (SMEs).
    Tt133_2016,
}

/// Monetary amount wrapper enforcing `rust_decimal::Decimal`.
pub type Money = Decimal;

/// Double-entry voucher line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VoucherLine {
    /// Unique line identifier.
    pub id: Uuid,
    /// Account code (e.g., `111`, `131`, `511`).
    pub account_code: String,
    /// Debit amount in functional currency (non-negative).
    pub debit: Money,
    /// Credit amount in functional currency (non-negative).
    pub credit: Money,
}

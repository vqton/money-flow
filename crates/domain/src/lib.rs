//! Pure accounting domain crate (zero I/O, zero clock, zero async).

pub mod ap;
pub mod ar;
pub mod auth;
pub mod cash;
pub mod close;
pub mod cost;
pub mod einv;
pub mod error;
pub mod fa;
pub mod gl;
pub mod ids;
pub mod inv;
pub mod mig;
pub mod money;
pub mod pay;
pub mod practice;
pub mod regime;
pub mod tax;
pub mod vn_words;

pub use error::AccountingError;
pub use ids::{BankAccountId, BankStatementLineId, CashVoucherId, CompanyId, UserId, VoucherId};
pub use money::Money;

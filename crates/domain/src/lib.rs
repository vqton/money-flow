//! Pure accounting domain crate (zero I/O, zero clock, zero async).

pub mod ap;
pub mod ar;
pub mod auth;
pub mod cash;
pub mod error;
pub mod gl;
pub mod ids;
pub mod money;

pub use error::AccountingError;
pub use ids::{BankAccountId, BankStatementLineId, CashVoucherId, CompanyId, UserId, VoucherId};
pub use money::Money;

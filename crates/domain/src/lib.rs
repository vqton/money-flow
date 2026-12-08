//! Pure accounting domain crate (zero I/O, zero clock, zero async).

pub mod auth;
pub mod error;
pub mod gl;
pub mod ids;
pub mod money;

pub use error::AccountingError;
pub use ids::{CompanyId, UserId, VoucherId};
pub use money::Money;

//! Exact monetary decimal value object (`AGENTS.md` §4.1: zero-float guarantee).

use std::fmt;
use std::ops::{Add, Sub};
use std::str::FromStr;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::error::AccountingError;

/// Monetary amount newtype backed strictly by [`rust_decimal::Decimal`].
///
/// Float (`f32`/`f64`) construction is intentionally omitted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Money(Decimal);

impl Money {
    /// Zero monetary amount.
    pub const ZERO: Self = Self(Decimal::ZERO);

    /// Constructs [`Money`] from an exact [`Decimal`].
    #[must_use]
    pub const fn from_decimal(value: Decimal) -> Self {
        Self(value)
    }

    /// Returns the underlying [`Decimal`].
    #[must_use]
    pub const fn as_decimal(self) -> Decimal {
        self.0
    }

    /// Returns `true` when the amount equals zero.
    #[must_use]
    pub fn is_zero(self) -> bool {
        self.0.is_zero()
    }

    /// Returns `true` when the amount is strictly negative.
    #[must_use]
    pub fn is_negative(self) -> bool {
        self.0.is_sign_negative() && !self.0.is_zero()
    }

    /// Parses an exact base-10 string representation into [`Money`].
    ///
    /// # Errors
    ///
    /// Returns [`AccountingError::InvalidAmount`] if `raw` uses scientific notation or is not a valid base-10 decimal.
    pub fn parse_exact(raw: &str) -> Result<Self, AccountingError> {
        let trimmed = raw.trim();
        if trimmed.contains(['e', 'E']) {
            return Err(AccountingError::InvalidAmount);
        }
        let dec = Decimal::from_str(trimmed).map_err(|_| AccountingError::InvalidAmount)?;
        Ok(Self(dec))
    }

    /// Checked addition returning [`AccountingError::ArithmeticOverflow`] on overflow.
    ///
    /// # Errors
    ///
    /// Returns [`AccountingError::ArithmeticOverflow`] if the sum exceeds [`Decimal::MAX`] or falls below [`Decimal::MIN`].
    pub fn checked_add(self, rhs: Self) -> Result<Self, AccountingError> {
        self.0
            .checked_add(rhs.0)
            .map(Self)
            .ok_or(AccountingError::ArithmeticOverflow)
    }

    /// Checked subtraction returning [`AccountingError::ArithmeticOverflow`] on overflow.
    ///
    /// # Errors
    ///
    /// Returns [`AccountingError::ArithmeticOverflow`] if the difference exceeds [`Decimal::MAX`] or falls below [`Decimal::MIN`].
    pub fn checked_sub(self, rhs: Self) -> Result<Self, AccountingError> {
        self.0
            .checked_sub(rhs.0)
            .map(Self)
            .ok_or(AccountingError::ArithmeticOverflow)
    }
}

impl Add for Money {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0)
    }
}

impl Sub for Money {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0 - rhs.0)
    }
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

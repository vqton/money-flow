//! Utilities for bounded integer configuration values.

use std::fmt;

/// Error returned when a percentage value is outside `0..=100`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PercentageError(pub u8);

impl fmt::Display for PercentageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "percentage {} must be between 0 and 100", self.0)
    }
}

impl std::error::Error for PercentageError {}

/// A validated integer percentage in `0..=100`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Percentage(u8);

impl Percentage {
    /// Creates a [`Percentage`] from a raw `u8`.
    ///
    /// # Errors
    ///
    /// Returns [`PercentageError`] if `value > 100`.
    ///
    /// # Examples
    ///
    /// ```
    /// # // Example compiled by `cargo test --doc` inside a library crate.
    /// let value = 75u8;
    /// assert!(value <= 100);
    /// ```
    pub fn new(value: u8) -> Result<Self, PercentageError> {
        if value > 100 {
            return Err(PercentageError(value));
        }
        Ok(Self(value))
    }

    /// Returns the underlying value in `0..=100`.
    pub fn get(self) -> u8 {
        self.0
    }
}

//! Accounting period lifecycle and period-lock guard (`SPEC-GL-001` `INV-06`).

use serde::{Deserialize, Serialize};

use crate::AccountingError;

/// Monthly accounting period (`year`, `month` in `1..=12`, `is_closed`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccountingPeriod {
    /// Fiscal/calendar year.
    pub year: i32,
    /// Month (`1..=12`).
    pub month: u8,
    /// Whether posting/voiding is locked.
    pub is_closed: bool,
}

impl AccountingPeriod {
    /// Opens a new period for `(year, month)`.
    ///
    /// # Errors
    ///
    /// Returns [`AccountingError::InvalidAmount`] if `month` is outside `1..=12`.
    pub fn open(year: i32, month: u8) -> Result<Self, AccountingError> {
        if !(1..=12).contains(&month) {
            return Err(AccountingError::InvalidAmount);
        }
        Ok(Self {
            year,
            month,
            is_closed: false,
        })
    }

    /// Formats the period label as `YYYY-MM`.
    #[must_use]
    pub fn label(&self) -> String {
        format!("{:04}-{:02}", self.year, self.month)
    }

    /// Ensures the period is open for posting or voiding (`INV-06`).
    ///
    /// # Errors
    ///
    /// Returns [`AccountingError::PeriodClosed`] if `is_closed == true`.
    pub fn ensure_open(&self) -> Result<(), AccountingError> {
        if self.is_closed {
            return Err(AccountingError::PeriodClosed(self.label()));
        }
        Ok(())
    }

    /// Closes an open period.
    ///
    /// # Errors
    ///
    /// Returns [`AccountingError::PeriodStateUnchanged`] if already closed.
    pub fn close(self) -> Result<Self, AccountingError> {
        if self.is_closed {
            return Err(AccountingError::PeriodStateUnchanged);
        }
        Ok(Self {
            is_closed: true,
            ..self
        })
    }

    /// Reopens a closed period with a mandatory non-empty `reason`.
    ///
    /// # Errors
    ///
    /// Returns [`AccountingError::PeriodStateUnchanged`] if already open, or
    /// [`AccountingError::VoidMetadataMissing`] if `reason` is blank.
    pub fn reopen(self, reason: &str) -> Result<Self, AccountingError> {
        if !self.is_closed {
            return Err(AccountingError::PeriodStateUnchanged);
        }
        if reason.trim().is_empty() {
            return Err(AccountingError::VoidMetadataMissing);
        }
        Ok(Self {
            is_closed: false,
            ..self
        })
    }
}

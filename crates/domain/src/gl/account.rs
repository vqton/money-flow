//! Chart of Accounts (`COA`) entities and Circular 99/2025 custom-account policy guard (`INV-04`).

use serde::{Deserialize, Serialize};

use crate::AccountingError;

/// Vietnamese statutory accounting regime.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AccountingRegime {
    /// Circular 99/2025/TT-BTC (General Enterprises).
    Tt99_2025,
    /// Circular 133/2016/TT-BTC (SMEs).
    Tt133_2016,
}

/// Normal balance side of an account.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NormalBalance {
    /// Asset / Expense accounts.
    Debit,
    /// Liability / Equity / Revenue accounts.
    Credit,
    /// Clearing / Summary accounts (e.g., `911`).
    Both,
}

/// Chart of Accounts entry.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Account {
    /// Account code (e.g., `1111`, `511`).
    pub code: String,
    /// Account name.
    pub name: String,
    /// Normal balance side.
    pub normal_balance: NormalBalance,
    /// Applicable statutory regime.
    pub regime: AccountingRegime,
    /// Whether this is a company-customized account.
    pub is_custom: bool,
    /// Mandatory Internal Accounting Policy reference for custom accounts under TT 99/2025 Đ11.2.
    pub policy_doc_ref: Option<String>,
}

impl Account {
    /// Constructs a validated [`Account`], enforcing `INV-04` (`TT 99/2025 Đ11.2`).
    ///
    /// # Errors
    ///
    /// Returns [`AccountingError::EmptyAccount`] if `code` or `name` is blank, or
    /// [`AccountingError::VoidMetadataMissing`] if `is_custom` under `Tt99_2025` lacks `policy_doc_ref`.
    pub fn new(
        code: impl Into<String>,
        name: impl Into<String>,
        normal_balance: NormalBalance,
        regime: AccountingRegime,
        is_custom: bool,
        policy_doc_ref: Option<String>,
    ) -> Result<Self, AccountingError> {
        let code = code.into();
        let name = name.into();
        if code.trim().is_empty() || name.trim().is_empty() {
            return Err(AccountingError::EmptyAccount);
        }
        if is_custom
            && regime == AccountingRegime::Tt99_2025
            && policy_doc_ref
                .as_deref()
                .map(str::trim)
                .is_none_or(str::is_empty)
        {
            return Err(AccountingError::VoidMetadataMissing);
        }
        Ok(Self {
            code: code.trim().to_owned(),
            name: name.trim().to_owned(),
            normal_balance,
            regime,
            is_custom,
            policy_doc_ref,
        })
    }
}

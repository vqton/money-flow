//! Data Transfer Objects for Cash & Bank (`CASH`) use-cases (`SPEC-CASH-001`).

use std::fmt;
use std::str::FromStr;

use domain::cash::{CashVoucherKind, PaymentMethod, StatementMatch};
use domain::gl::VoucherStatus;
use domain::{
    AccountingError, BankAccountId, BankStatementLineId, CashVoucherId, CompanyId, Money, UserId,
    VoucherId,
};

/// Input DTO for registering a company bank account (`POST .../cash/bank-accounts`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateBankAccountInput {
    /// Bank account number (unique per company).
    pub bank_acc_no: String,
    /// Bank institution name.
    pub bank_name: String,
    /// ISO 4217 3-letter uppercase currency code (e.g., `"VND"`, `"USD"`).
    pub currency_code: String,
    /// Linked GL Chart of Accounts code (e.g., `"1121"`, `"1122"`).
    pub gl_account_code: String,
    /// Non-negative overdraft limit in functional `VND` (`0` for no overdraft).
    pub overdraft_limit: Money,
}

/// Output DTO representing a persisted company bank account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BankAccountOutput {
    /// Server-assigned bank account UUID.
    pub id: BankAccountId,
    /// Tenant company UUID.
    pub company_id: CompanyId,
    /// Bank account number.
    pub bank_acc_no: String,
    /// Bank institution name.
    pub bank_name: String,
    /// Normalized 3-letter uppercase ISO 4217 currency code.
    pub currency_code: String,
    /// Linked GL Chart of Accounts code.
    pub gl_account_code: String,
    /// Non-negative overdraft limit in functional `VND`.
    pub overdraft_limit: Money,
    /// Whether the bank account is active for new postings.
    pub is_active: bool,
    /// Server UTC RFC-3339 creation timestamp.
    pub created_at: String,
}

/// Input DTO for creating an unposted `DRAFT` cash or bank voucher (`POST .../cash/vouchers`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreateCashDraftInput {
    /// Statutory voucher kind (`Receipt` `PT`, `Payment` `PC`, `CreditAdvice` `BC`, `DebitAdvice` `BN`).
    pub kind: CashVoucherKind,
    /// Required for bank vouchers (`BC`/`BN`); must be `None` for cash vouchers (`PT`/`PC`).
    pub bank_account_id: Option<BankAccountId>,
    /// Cash or bank GL account code (e.g., `"1111"` or `"1121"`).
    pub cash_account_code: String,
    /// Counterpart GL account code (e.g., `"131"`, `"331"`, `"141"`, `"5111"`, `"642"`).
    pub counterpart_account_code: String,
    /// ISO 4217 transaction currency code (e.g., `"VND"`, `"USD"`).
    pub currency_code: String,
    /// Original transaction-currency amount (`> 0`).
    pub orig_amount: Money,
    /// Translation FX rate (`> 0`; must equal `1` when `currency_code == "VND"`).
    pub fx_rate: Money,
    /// Posting date in `YYYY-MM-DD` format.
    pub posting_date: String,
    /// Human-readable voucher description.
    pub description: String,
    /// Optional supplier tax code (`MST`) for same-day `BR-CASH-002` aggregation.
    pub supplier_tax_code: Option<String>,
    /// Optional invoice or bank reference used for `BR-CASH-003` auto-matching.
    pub invoice_ref: Option<String>,
}

/// Input DTO for posting a `DRAFT` cash or bank voucher (`POST .../cash/vouchers/{vid}/post`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PostCashVoucherInput {
    /// Target draft cash/bank voucher identifier.
    pub cash_voucher_id: CashVoucherId,
}

/// Input DTO for voiding a `POSTED` cash or bank voucher (`POST .../cash/vouchers/{vid}/void`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VoidCashVoucherInput {
    /// Target posted cash/bank voucher identifier.
    pub cash_voucher_id: CashVoucherId,
    /// Mandatory non-empty void reason.
    pub reason: String,
}

/// Output DTO returned by cash voucher lifecycle use-cases (`create`, `post`, `void`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CashVoucherOutput {
    /// Server-assigned cash voucher UUID.
    pub id: CashVoucherId,
    /// Tenant company UUID.
    pub company_id: CompanyId,
    /// Statutory voucher kind (`PT`, `PC`, `BC`, `BN`).
    pub kind: CashVoucherKind,
    /// Derived payment method (`Cash` or `Bank`).
    pub payment_method: PaymentMethod,
    /// Linked company bank account UUID (for `BC`/`BN`).
    pub bank_account_id: Option<BankAccountId>,
    /// Cash or bank GL account code.
    pub cash_account_code: String,
    /// Counterpart GL account code.
    pub counterpart_account_code: String,
    /// Normalized 3-letter uppercase ISO 4217 currency code.
    pub currency_code: String,
    /// Original transaction-currency amount.
    pub orig_amount: Money,
    /// Translation FX rate to `VND`.
    pub fx_rate: Money,
    /// Functional `VND` amount (`round_half_up_0(orig_amount * fx_rate)`).
    pub amount_vnd: Money,
    /// Posting date in `YYYY-MM-DD` format.
    pub posting_date: String,
    /// Period calendar year derived from `posting_date`.
    pub period_year: i32,
    /// Period calendar month (`1..=12`) derived from `posting_date`.
    pub period_month: u8,
    /// Voucher description.
    pub description: String,
    /// Optional trimmed supplier tax code (`MST`).
    pub supplier_tax_code: Option<String>,
    /// Optional trimmed invoice or bank reference.
    pub invoice_ref: Option<String>,
    /// Whether input VAT is deductible under `BR-CASH-002`.
    pub vat_deductible: bool,
    /// Whether the expense is deductible for CIT under `BR-CASH-002`.
    pub cit_deductible: bool,
    /// Machine-readable compliance reason code when flagged (`None` when compliant).
    pub compliance_reason: Option<String>,
    /// Current lifecycle status (`Draft`, `Posted`, `Voided`).
    pub status: VoucherStatus,
    /// Linked GL voucher UUID once posted.
    pub gl_voucher_id: Option<VoucherId>,
    /// Server-derived creator (`UserId`).
    pub maker_id: UserId,
    /// Server-derived poster/approver (`UserId`), set on `POST`.
    pub checker_id: Option<UserId>,
    /// Server-derived voider (`UserId`), set on `VOID`.
    pub voided_by: Option<UserId>,
    /// Server UTC RFC-3339 creation timestamp.
    pub created_at: String,
    /// Server UTC RFC-3339 posting timestamp.
    pub posted_at: Option<String>,
    /// Server UTC RFC-3339 voiding timestamp.
    pub voided_at: Option<String>,
}

/// Reconciliation lifecycle status of an imported bank statement line.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BankStatementLineStatus {
    /// Imported and awaiting reconciliation with a posted bank voucher.
    Unmatched,
    /// Matched 1-to-1 against a posted bank voucher (`BC`/`BN`).
    Matched,
}

impl BankStatementLineStatus {
    /// Returns the canonical persisted representation (`UNMATCHED` or `MATCHED`).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unmatched => "UNMATCHED",
            Self::Matched => "MATCHED",
        }
    }
}

impl fmt::Display for BankStatementLineStatus {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for BankStatementLineStatus {
    type Err = AccountingError;

    fn from_str(raw: &str) -> Result<Self, Self::Err> {
        match raw.trim().to_ascii_uppercase().as_str() {
            "UNMATCHED" => Ok(Self::Unmatched),
            "MATCHED" => Ok(Self::Matched),
            _ => Err(AccountingError::InvalidAmount),
        }
    }
}

/// Single bank statement line input for `import_bank_statements`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BankStatementLineInput {
    /// Bank transaction date in `YYYY-MM-DD` format.
    pub tx_date: String,
    /// `true` for bank credit/inflow (`BC`), `false` for bank debit/outflow (`BN`).
    pub is_credit: bool,
    /// Positive transaction amount.
    pub amount: Money,
    /// Statement line narrative/description.
    pub description: String,
    /// Optional bank/invoice reference used for `ExactWithRef` matching.
    pub reference: Option<String>,
}

/// Input DTO for importing bank statement lines (`POST .../cash/bank-statements/import`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportBankStatementsInput {
    /// Target company bank account identifier.
    pub bank_account_id: BankAccountId,
    /// Statement lines to import and auto-reconcile.
    pub lines: Vec<BankStatementLineInput>,
}

/// Output DTO representing a persisted imported bank statement line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BankStatementLineOutput {
    /// Server-assigned bank statement line UUID.
    pub id: BankStatementLineId,
    /// Tenant company UUID.
    pub company_id: CompanyId,
    /// Target bank account UUID.
    pub bank_account_id: BankAccountId,
    /// Bank transaction date (`YYYY-MM-DD`).
    pub tx_date: String,
    /// `true` for bank credit/inflow, `false` for bank debit/outflow.
    pub is_credit: bool,
    /// Transaction amount.
    pub amount: Money,
    /// Statement line description.
    pub description: String,
    /// Optional trimmed bank reference.
    pub reference: Option<String>,
    /// Reconciliation status (`Unmatched` or `Matched`).
    pub status: BankStatementLineStatus,
    /// Matched posted bank voucher UUID, if reconciled.
    pub matched_cash_voucher_id: Option<CashVoucherId>,
    /// Server UTC RFC-3339 import timestamp.
    pub imported_at: String,
}

/// Output DTO returned by `import_bank_statements`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BankStatementImportOutput {
    /// Target bank account UUID.
    pub bank_account_id: BankAccountId,
    /// Number of newly imported statement lines.
    pub imported_count: usize,
    /// Number of 1-to-1 matches established during this import.
    pub matched_count: usize,
    /// Newly imported statement lines (reflecting any matches made in this run).
    pub lines: Vec<BankStatementLineOutput>,
    /// Deterministic matches established during auto-reconciliation.
    pub matches: Vec<StatementMatch>,
}

/// Output DTO returned by `get_cash_balance`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CashBalanceOutput {
    /// Tenant company UUID.
    pub company_id: CompanyId,
    /// Queried GL cash or bank account code (e.g., `"1111"`, `"1121"`).
    pub account_code: String,
    /// Functional currency code (`"VND"`).
    pub currency_code: String,
    /// Net posted GL balance (`Σ(debit) - Σ(credit)` across `POSTED` voucher lines).
    pub balance_vnd: Money,
}

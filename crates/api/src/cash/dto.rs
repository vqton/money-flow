//! HTTP Data Transfer Objects for Cash & Bank (`CASH`) endpoints (`SPEC-CASH-001`).

use app::cash::{
    BankAccountOutput, BankStatementImportOutput, BankStatementLineOutput, CashBalanceOutput,
    CashVoucherOutput,
};
use domain::cash::{MatchConfidence, StatementMatch};
use domain::gl::VoucherStatus;
use domain::{BankAccountId, BankStatementLineId, CashVoucherId, CompanyId, UserId, VoucherId};
use serde::{Deserialize, Serialize};

/// Request payload for `POST /api/v1/companies/{id}/cash/bank-accounts`.
#[derive(Debug, Deserialize)]
pub struct CreateBankAccountRequest {
    /// Bank account number (unique per company).
    pub bank_acc_no: String,
    /// Bank institution name.
    pub bank_name: String,
    /// ISO 4217 currency code (defaults to `"VND"`).
    pub currency_code: Option<String>,
    /// Linked GL Chart of Accounts code (e.g., `"1121"`, `"1122"`).
    pub gl_account_code: String,
    /// Non-negative overdraft limit in functional `VND` (defaults to `"0"`).
    pub overdraft_limit: Option<String>,
}

/// Response DTO representing a company bank account.
#[derive(Debug, Serialize)]
pub struct BankAccountResponse {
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
    pub overdraft_limit: String,
    /// Whether the bank account is active for new postings.
    pub is_active: bool,
    /// Server UTC RFC-3339 creation timestamp.
    pub created_at: String,
}

impl From<BankAccountOutput> for BankAccountResponse {
    fn from(out: BankAccountOutput) -> Self {
        Self {
            id: out.id,
            company_id: out.company_id,
            bank_acc_no: out.bank_acc_no,
            bank_name: out.bank_name,
            currency_code: out.currency_code,
            gl_account_code: out.gl_account_code,
            overdraft_limit: out.overdraft_limit.to_string(),
            is_active: out.is_active,
            created_at: out.created_at,
        }
    }
}

/// Query parameters for `GET /api/v1/companies/{id}/cash/balance`.
#[derive(Debug, Deserialize)]
pub struct CashBalanceQuery {
    /// GL cash or bank account code (e.g., `"1111"`, `"1121"`).
    pub account_code: String,
}

/// Response DTO for `GET /api/v1/companies/{id}/cash/balance`.
#[derive(Debug, Serialize)]
pub struct CashBalanceResponse {
    /// Tenant company UUID.
    pub company_id: CompanyId,
    /// Queried GL cash or bank account code.
    pub account_code: String,
    /// Functional currency code (`"VND"`).
    pub currency_code: String,
    /// Net posted GL balance (`Σ(debit) - Σ(credit)`).
    pub balance_vnd: String,
}

impl From<CashBalanceOutput> for CashBalanceResponse {
    fn from(out: CashBalanceOutput) -> Self {
        Self {
            company_id: out.company_id,
            account_code: out.account_code,
            currency_code: out.currency_code,
            balance_vnd: out.balance_vnd.to_string(),
        }
    }
}

/// Request payload for `POST /api/v1/companies/{id}/cash/vouchers`.
#[derive(Debug, Deserialize)]
pub struct CreateCashDraftRequest {
    /// Statutory voucher kind (`PT`, `PC`, `BC`, `BN`, or enum name).
    pub kind: String,
    /// Linked company bank account UUID (required for `BC`/`BN`, omitted for `PT`/`PC`).
    pub bank_account_id: Option<BankAccountId>,
    /// Cash or bank GL account code (e.g., `"1111"`, `"1121"`).
    pub cash_account_code: String,
    /// Counterpart GL account code (e.g., `"131"`, `"331"`, `"141"`, `"5111"`, `"642"`).
    pub counterpart_account_code: String,
    /// ISO 4217 currency code (defaults to `"VND"`).
    pub currency_code: Option<String>,
    /// Original transaction-currency amount (`> 0`).
    pub orig_amount: String,
    /// Translation FX rate (defaults to `"1"`).
    pub fx_rate: Option<String>,
    /// Posting date in `YYYY-MM-DD` format.
    pub posting_date: String,
    /// Human-readable voucher description.
    pub description: String,
    /// Optional supplier tax code (`MST`) for same-day `BR-CASH-002` aggregation.
    pub supplier_tax_code: Option<String>,
    /// Optional invoice or bank reference used for `BR-CASH-003` auto-matching.
    pub invoice_ref: Option<String>,
}

/// Request payload for `POST /api/v1/companies/{id}/cash/vouchers/{vid}/void`.
#[derive(Debug, Deserialize)]
pub struct VoidCashVoucherRequest {
    /// Mandatory non-empty void reason.
    pub reason: String,
}

/// Response DTO returned by cash voucher lifecycle endpoints.
#[derive(Debug, Serialize)]
pub struct CashVoucherResponse {
    /// Server-assigned cash voucher UUID.
    pub id: CashVoucherId,
    /// Tenant company UUID.
    pub company_id: CompanyId,
    /// Statutory voucher kind (`PT`, `PC`, `BC`, `BN`).
    pub kind: String,
    /// Payment settlement channel (`CASH` or `BANK`).
    pub payment_method: String,
    /// Linked company bank account UUID (for `BC`/`BN`).
    pub bank_account_id: Option<BankAccountId>,
    /// Cash or bank GL account code.
    pub cash_account_code: String,
    /// Counterpart GL account code.
    pub counterpart_account_code: String,
    /// Normalized 3-letter uppercase ISO 4217 currency code.
    pub currency_code: String,
    /// Original transaction-currency amount.
    pub orig_amount: String,
    /// Translation FX rate to `VND`.
    pub fx_rate: String,
    /// Functional `VND` amount (`round_half_up_0(orig_amount * fx_rate)`).
    pub amount_vnd: String,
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
    /// Current lifecycle status (`DRAFT`, `POSTED`, `VOIDED`).
    pub status: String,
    /// Server-assigned gapless voucher number once posted.
    pub voucher_number: Option<String>,
    /// Linked GL voucher UUID once posted.
    pub gl_voucher_id: Option<VoucherId>,
    /// Server-derived creator (`UserId`).
    pub maker_id: UserId,
    /// Server-derived poster/approver (`UserId`).
    pub checker_id: Option<UserId>,
    /// Server-derived voider (`UserId`).
    pub voided_by: Option<UserId>,
    /// Server UTC RFC-3339 creation timestamp.
    pub created_at: String,
    /// Server UTC RFC-3339 posting timestamp.
    pub posted_at: Option<String>,
    /// Server UTC RFC-3339 voiding timestamp.
    pub voided_at: Option<String>,
}

impl From<CashVoucherOutput> for CashVoucherResponse {
    fn from(out: CashVoucherOutput) -> Self {
        let (status, voucher_number) = match out.status {
            VoucherStatus::Draft => ("DRAFT".to_owned(), None),
            VoucherStatus::Posted { voucher_number } => ("POSTED".to_owned(), Some(voucher_number)),
            VoucherStatus::Voided { voucher_number, .. } => {
                ("VOIDED".to_owned(), Some(voucher_number))
            }
        };
        Self {
            id: out.id,
            company_id: out.company_id,
            kind: out.kind.voucher_type_code().to_owned(),
            payment_method: out.payment_method.as_str().to_owned(),
            bank_account_id: out.bank_account_id,
            cash_account_code: out.cash_account_code,
            counterpart_account_code: out.counterpart_account_code,
            currency_code: out.currency_code,
            orig_amount: out.orig_amount.to_string(),
            fx_rate: out.fx_rate.to_string(),
            amount_vnd: out.amount_vnd.to_string(),
            posting_date: out.posting_date,
            period_year: out.period_year,
            period_month: out.period_month,
            description: out.description,
            supplier_tax_code: out.supplier_tax_code,
            invoice_ref: out.invoice_ref,
            vat_deductible: out.vat_deductible,
            cit_deductible: out.cit_deductible,
            compliance_reason: out.compliance_reason,
            status,
            voucher_number,
            gl_voucher_id: out.gl_voucher_id,
            maker_id: out.maker_id,
            checker_id: out.checker_id,
            voided_by: out.voided_by,
            created_at: out.created_at,
            posted_at: out.posted_at,
            voided_at: out.voided_at,
        }
    }
}

/// Single bank statement line request item.
#[derive(Debug, Deserialize)]
pub struct BankStatementLineRequest {
    /// Bank transaction date in `YYYY-MM-DD` format.
    pub tx_date: String,
    /// `true` for bank credit/inflow (`BC`), `false` for bank debit/outflow (`BN`).
    pub is_credit: bool,
    /// Positive transaction amount.
    pub amount: String,
    /// Statement line narrative/description.
    pub description: String,
    /// Optional bank/invoice reference used for `ExactWithRef` matching.
    pub reference: Option<String>,
}

/// Request payload for `POST /api/v1/companies/{id}/cash/bank-statements/import`.
#[derive(Debug, Deserialize)]
pub struct ImportBankStatementsRequest {
    /// Target company bank account UUID.
    pub bank_account_id: BankAccountId,
    /// Statement lines to import and auto-reconcile.
    pub lines: Vec<BankStatementLineRequest>,
}

/// Response DTO representing an imported bank statement line.
#[derive(Debug, Serialize)]
pub struct BankStatementLineResponse {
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
    pub amount: String,
    /// Statement line description.
    pub description: String,
    /// Optional trimmed bank reference.
    pub reference: Option<String>,
    /// Reconciliation status (`UNMATCHED` or `MATCHED`).
    pub status: String,
    /// Matched posted bank voucher UUID, if reconciled.
    pub matched_cash_voucher_id: Option<CashVoucherId>,
    /// Server UTC RFC-3339 import timestamp.
    pub imported_at: String,
}

impl From<BankStatementLineOutput> for BankStatementLineResponse {
    fn from(out: BankStatementLineOutput) -> Self {
        Self {
            id: out.id,
            company_id: out.company_id,
            bank_account_id: out.bank_account_id,
            tx_date: out.tx_date,
            is_credit: out.is_credit,
            amount: out.amount.to_string(),
            description: out.description,
            reference: out.reference,
            status: out.status.as_str().to_owned(),
            matched_cash_voucher_id: out.matched_cash_voucher_id,
            imported_at: out.imported_at,
        }
    }
}

/// Response DTO representing an established 1-to-1 statement match.
#[derive(Debug, Serialize)]
pub struct StatementMatchResponse {
    /// Matched bank statement line UUID.
    pub statement_line_id: BankStatementLineId,
    /// Matched posted bank voucher UUID.
    pub cash_voucher_id: CashVoucherId,
    /// Match confidence level (`ExactWithRef` or `ExactAmountAndDate`).
    pub confidence: MatchConfidence,
}

impl From<StatementMatch> for StatementMatchResponse {
    fn from(m: StatementMatch) -> Self {
        Self {
            statement_line_id: m.statement_line_id,
            cash_voucher_id: m.cash_voucher_id,
            confidence: m.confidence,
        }
    }
}

/// Response DTO returned by `POST /api/v1/companies/{id}/cash/bank-statements/import`.
#[derive(Debug, Serialize)]
pub struct BankStatementImportResponse {
    /// Target bank account UUID.
    pub bank_account_id: BankAccountId,
    /// Number of newly imported statement lines.
    pub imported_count: usize,
    /// Number of 1-to-1 matches established during this import.
    pub matched_count: usize,
    /// Newly imported statement lines.
    pub lines: Vec<BankStatementLineResponse>,
    /// Deterministic matches established during auto-reconciliation.
    pub matches: Vec<StatementMatchResponse>,
}

impl From<BankStatementImportOutput> for BankStatementImportResponse {
    fn from(out: BankStatementImportOutput) -> Self {
        Self {
            bank_account_id: out.bank_account_id,
            imported_count: out.imported_count,
            matched_count: out.matched_count,
            lines: out.lines.into_iter().map(Into::into).collect(),
            matches: out.matches.into_iter().map(Into::into).collect(),
        }
    }
}

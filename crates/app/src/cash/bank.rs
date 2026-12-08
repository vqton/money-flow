//! Cash & Bank (`CASH`) bank account, balance, and statement reconciliation use-cases (`SPEC-CASH-001`).

use std::collections::HashMap;
use std::sync::Arc;

use domain::auth::Role;
use domain::cash::{StatementCandidate, VoucherMatchCandidate, auto_match_statements};
use domain::gl::VoucherStatus;
use domain::{AccountingError, BankAccountId, BankStatementLineId, CashVoucherId};

use crate::cash::dto::{
    BankAccountOutput, BankStatementImportOutput, BankStatementLineOutput, BankStatementLineStatus,
    CashBalanceOutput, CreateBankAccountInput, ImportBankStatementsInput,
};
use crate::cash::ports::{CashUnitOfWork, StoredBankAccount, StoredBankStatementLine};
use crate::cash::{
    load_verified_bank_account, load_verified_company, normalize_optional_str,
    verify_account_exists,
};
use crate::error::AppError;
use crate::gl::dto::ActorContext;
use crate::gl::validation::{json_escape, parse_posting_date, validate_period_ym};
use crate::ports::Clock;

/// Registers a new company bank account (`ClientAccountant` or `ChiefAccountant` only)
/// and records an atomic `CREATE_BANK_ACCOUNT` audit log.
///
/// # Errors
///
/// Returns [`AppError::Forbidden`] if `actor.role` is not `ClientAccountant` or `ChiefAccountant`,
/// [`AppError::Validation`] if required fields are blank, currency is invalid, or `gl_account_code`
/// does not exist in COA, [`AppError::Domain`] with [`AccountingError::NegativeAmount`] if
/// `overdraft_limit < 0`, [`AppError::NotFound`] if the company does not exist,
/// [`AppError::Conflict`] if `bank_acc_no` already exists for the company, or [`AppError::Storage`]
/// on persistence failure.
pub fn create_bank_account<U: CashUnitOfWork>(
    uow: &U,
    clock: &Arc<dyn Clock>,
    actor: ActorContext,
    input: CreateBankAccountInput,
) -> Result<BankAccountOutput, AppError> {
    if !matches!(actor.role, Role::ClientAccountant | Role::ChiefAccountant) {
        return Err(AppError::Forbidden(
            "role is not authorized to create bank accounts".to_owned(),
        ));
    }

    let bank_acc_no = input.bank_acc_no.trim().to_owned();
    if bank_acc_no.is_empty() {
        return Err(AppError::Validation(
            "bank_acc_no must not be empty".to_owned(),
        ));
    }
    let bank_name = input.bank_name.trim().to_owned();
    if bank_name.is_empty() {
        return Err(AppError::Validation(
            "bank_name must not be empty".to_owned(),
        ));
    }
    let currency_code = input.currency_code.trim().to_ascii_uppercase();
    if currency_code.len() != 3 || !currency_code.bytes().all(|b| b.is_ascii_uppercase()) {
        return Err(AppError::Validation(
            "currency_code must be 3 uppercase ASCII letters".to_owned(),
        ));
    }
    let gl_account_code = input.gl_account_code.trim().to_owned();
    if gl_account_code.is_empty() {
        return Err(AppError::Validation(
            "gl_account_code must not be empty".to_owned(),
        ));
    }
    if input.overdraft_limit.is_negative() {
        return Err(AppError::Domain(AccountingError::NegativeAmount));
    }

    let overdraft_limit = input.overdraft_limit;
    let clock = Arc::clone(clock);

    uow.execute(actor.company_id, move |tx| {
        let _company = load_verified_company(tx, actor.company_id)?;
        verify_account_exists(tx, actor.company_id, &gl_account_code)?;

        let id = tx.next_bank_account_id()?;
        let created_at = clock.now_rfc3339();
        let account = StoredBankAccount {
            id,
            company_id: actor.company_id,
            bank_acc_no,
            bank_name,
            currency_code,
            gl_account_code,
            overdraft_limit,
            is_active: true,
            created_at,
        };

        tx.insert_bank_account(&account)?;

        let details = format_bank_account_audit_json(&account);
        tx.record_audit(
            Some(actor.company_id),
            actor.user_id,
            "CREATE_BANK_ACCOUNT",
            "bank_account",
            &account.id.to_string(),
            &details,
        )?;

        Ok(to_bank_account_output(account))
    })
}

/// Lists all bank accounts belonging to `actor.company_id` (any assigned role except `SystemAdmin`).
///
/// # Errors
///
/// Returns [`AppError::Forbidden`] if `actor.role == Role::SystemAdmin`, [`AppError::NotFound`] if
/// the company does not exist, [`AppError::Domain`] on tenant mismatch, or [`AppError::Storage`]
/// on persistence failure.
pub fn list_bank_accounts<U: CashUnitOfWork>(
    uow: &U,
    actor: ActorContext,
) -> Result<Vec<BankAccountOutput>, AppError> {
    if matches!(actor.role, Role::SystemAdmin) {
        return Err(AppError::Forbidden(
            "system admin cannot access tenant bank accounts".to_owned(),
        ));
    }

    uow.execute(actor.company_id, move |tx| {
        let _company = load_verified_company(tx, actor.company_id)?;
        let accounts = tx.list_bank_accounts(actor.company_id)?;
        let mut out = Vec::with_capacity(accounts.len());
        for account in accounts {
            if account.company_id != actor.company_id {
                return Err(AppError::Domain(AccountingError::TenantMismatch));
            }
            out.push(to_bank_account_output(account));
        }
        Ok(out)
    })
}

/// Computes the net posted GL balance (`Σ(debit) - Σ(credit)`) for `account_code`
/// (any assigned role except `SystemAdmin`).
///
/// # Errors
///
/// Returns [`AppError::Forbidden`] if `actor.role == Role::SystemAdmin`, [`AppError::Validation`]
/// if `account_code` is blank or unknown in COA, [`AppError::NotFound`] if the company does not
/// exist, or [`AppError::Storage`] on persistence failure.
pub fn get_cash_balance<U: CashUnitOfWork>(
    uow: &U,
    actor: ActorContext,
    account_code: &str,
) -> Result<CashBalanceOutput, AppError> {
    if matches!(actor.role, Role::SystemAdmin) {
        return Err(AppError::Forbidden(
            "system admin cannot access tenant cash balances".to_owned(),
        ));
    }

    let code = account_code.trim().to_owned();
    if code.is_empty() {
        return Err(AppError::Validation(
            "account_code must not be empty".to_owned(),
        ));
    }

    uow.execute(actor.company_id, move |tx| {
        let company = load_verified_company(tx, actor.company_id)?;
        verify_account_exists(tx, actor.company_id, &code)?;
        let balance_vnd = tx.get_gl_account_balance(actor.company_id, &code)?;

        Ok(CashBalanceOutput {
            company_id: actor.company_id,
            account_code: code,
            currency_code: company.functional_currency,
            balance_vnd,
        })
    })
}

/// Imports bank statement lines for a company bank account and runs deterministic 1-to-1
/// auto-matching (`BR-CASH-003`) against unmatched `POSTED` bank vouchers (`BC`/`BN`),
/// recording atomic `IMPORT_BANK_STATEMENT` (and `MATCH_BANK_STATEMENT` when matches > 0) audit logs.
///
/// # Errors
///
/// Returns [`AppError::Forbidden`] if `actor.role` cannot create/import drafts,
/// [`AppError::Validation`] for empty batches, invalid dates, or non-positive amounts,
/// [`AppError::Domain`] for negative amounts or tenant mismatches, [`AppError::NotFound`] if the
/// company or bank account does not exist, or [`AppError::Storage`] on persistence failure.
pub fn import_bank_statements<U: CashUnitOfWork>(
    uow: &U,
    clock: &Arc<dyn Clock>,
    actor: ActorContext,
    input: ImportBankStatementsInput,
) -> Result<BankStatementImportOutput, AppError> {
    if !actor.role.can_create_draft() {
        return Err(AppError::Forbidden(
            "role is not authorized to import bank statements".to_owned(),
        ));
    }

    if input.lines.is_empty() {
        return Err(AppError::Validation(
            "at least one bank statement line is required".to_owned(),
        ));
    }

    struct NormalizedLine {
        tx_date: String,
        is_credit: bool,
        amount: domain::Money,
        description: String,
        reference: Option<String>,
    }

    let mut normalized = Vec::with_capacity(input.lines.len());
    for line in input.lines {
        let (tx_date, year, month) = parse_posting_date(&line.tx_date)?;
        validate_period_ym(year, month)?;
        if line.amount.is_negative() {
            return Err(AppError::Domain(AccountingError::NegativeAmount));
        }
        if line.amount.is_zero() {
            return Err(AppError::Validation(
                "statement line amount must be > 0".to_owned(),
            ));
        }
        normalized.push(NormalizedLine {
            tx_date,
            is_credit: line.is_credit,
            amount: line.amount,
            description: line.description,
            reference: normalize_optional_str(line.reference.as_deref()),
        });
    }

    let bank_account_id = input.bank_account_id;
    let clock = Arc::clone(clock);

    uow.execute(actor.company_id, move |tx| {
        let _company = load_verified_company(tx, actor.company_id)?;
        let _bank = load_verified_bank_account(tx, actor.company_id, bank_account_id)?;

        let imported_at = clock.now_rfc3339();
        let mut inserted_lines = Vec::with_capacity(normalized.len());
        for item in normalized {
            let id = tx.next_statement_line_id()?;
            inserted_lines.push(StoredBankStatementLine {
                id,
                company_id: actor.company_id,
                bank_account_id,
                tx_date: item.tx_date,
                is_credit: item.is_credit,
                amount: item.amount,
                description: item.description,
                reference: item.reference,
                status: BankStatementLineStatus::Unmatched,
                matched_cash_voucher_id: None,
                imported_at: imported_at.clone(),
            });
        }
        tx.insert_statement_lines(&inserted_lines)?;

        let unmatched_lines =
            tx.list_unmatched_statement_lines(actor.company_id, bank_account_id)?;
        let unmatched_vouchers =
            tx.list_unmatched_posted_bank_vouchers(actor.company_id, bank_account_id)?;

        let mut stmt_candidates = Vec::with_capacity(unmatched_lines.len());
        for line in &unmatched_lines {
            if line.company_id != actor.company_id {
                return Err(AppError::Domain(AccountingError::TenantMismatch));
            }
            if line.bank_account_id == bank_account_id
                && line.status == BankStatementLineStatus::Unmatched
            {
                stmt_candidates.push(StatementCandidate {
                    statement_line_id: line.id,
                    tx_date: line.tx_date.clone(),
                    amount: line.amount,
                    is_credit: line.is_credit,
                    reference: line.reference.clone(),
                });
            }
        }

        let mut voucher_candidates = Vec::with_capacity(unmatched_vouchers.len());
        for voucher in &unmatched_vouchers {
            if voucher.company_id != actor.company_id {
                return Err(AppError::Domain(AccountingError::TenantMismatch));
            }
            if voucher.bank_account_id == Some(bank_account_id)
                && matches!(voucher.status, VoucherStatus::Posted { .. })
            {
                voucher_candidates.push(VoucherMatchCandidate {
                    cash_voucher_id: voucher.id,
                    posting_date: voucher.posting_date.clone(),
                    amount_vnd: voucher.amount_vnd,
                    is_credit: !voucher.kind.is_outflow(),
                    reference: voucher.invoice_ref.clone(),
                });
            }
        }

        let matches = auto_match_statements(&stmt_candidates, &voucher_candidates);
        let mut matched_by_line: HashMap<BankStatementLineId, CashVoucherId> =
            HashMap::with_capacity(matches.len());
        for m in &matches {
            tx.mark_statement_matched(actor.company_id, m.statement_line_id, m.cash_voucher_id)?;
            matched_by_line.insert(m.statement_line_id, m.cash_voucher_id);
        }

        let lines_out: Vec<BankStatementLineOutput> = inserted_lines
            .into_iter()
            .map(|mut line| {
                if let Some(&vid) = matched_by_line.get(&line.id) {
                    line.status = BankStatementLineStatus::Matched;
                    line.matched_cash_voucher_id = Some(vid);
                }
                to_statement_line_output(line)
            })
            .collect();

        let imported_count = lines_out.len();
        let matched_count = matches.len();
        let import_details =
            format_import_audit_json(bank_account_id, imported_count, matched_count, &imported_at);
        tx.record_audit(
            Some(actor.company_id),
            actor.user_id,
            "IMPORT_BANK_STATEMENT",
            "bank_account",
            &bank_account_id.to_string(),
            &import_details,
        )?;

        if matched_count > 0 {
            let match_details =
                format_match_audit_json(bank_account_id, matched_count, &imported_at);
            tx.record_audit(
                Some(actor.company_id),
                actor.user_id,
                "MATCH_BANK_STATEMENT",
                "bank_account",
                &bank_account_id.to_string(),
                &match_details,
            )?;
        }

        Ok(BankStatementImportOutput {
            bank_account_id,
            imported_count,
            matched_count,
            lines: lines_out,
            matches,
        })
    })
}

fn to_bank_account_output(a: StoredBankAccount) -> BankAccountOutput {
    BankAccountOutput {
        id: a.id,
        company_id: a.company_id,
        bank_acc_no: a.bank_acc_no,
        bank_name: a.bank_name,
        currency_code: a.currency_code,
        gl_account_code: a.gl_account_code,
        overdraft_limit: a.overdraft_limit,
        is_active: a.is_active,
        created_at: a.created_at,
    }
}

fn to_statement_line_output(l: StoredBankStatementLine) -> BankStatementLineOutput {
    BankStatementLineOutput {
        id: l.id,
        company_id: l.company_id,
        bank_account_id: l.bank_account_id,
        tx_date: l.tx_date,
        is_credit: l.is_credit,
        amount: l.amount,
        description: l.description,
        reference: l.reference,
        status: l.status,
        matched_cash_voucher_id: l.matched_cash_voucher_id,
        imported_at: l.imported_at,
    }
}

fn format_bank_account_audit_json(a: &StoredBankAccount) -> String {
    format!(
        "{{\"bank_acc_no\":\"{}\",\"bank_name\":\"{}\",\"currency_code\":\"{}\",\"gl_account_code\":\"{}\",\"overdraft_limit\":\"{}\",\"created_at\":\"{}\"}}",
        json_escape(&a.bank_acc_no),
        json_escape(&a.bank_name),
        json_escape(&a.currency_code),
        json_escape(&a.gl_account_code),
        json_escape(&a.overdraft_limit.to_string()),
        json_escape(&a.created_at),
    )
}

fn format_import_audit_json(
    bank_account_id: BankAccountId,
    imported_count: usize,
    matched_count: usize,
    imported_at: &str,
) -> String {
    format!(
        "{{\"bank_account_id\":\"{}\",\"imported_count\":{},\"matched_count\":{},\"imported_at\":\"{}\"}}",
        json_escape(&bank_account_id.to_string()),
        imported_count,
        matched_count,
        json_escape(imported_at),
    )
}

fn format_match_audit_json(
    bank_account_id: BankAccountId,
    matched_count: usize,
    matched_at: &str,
) -> String {
    format!(
        "{{\"bank_account_id\":\"{}\",\"matched_count\":{},\"matched_at\":\"{}\"}}",
        json_escape(&bank_account_id.to_string()),
        matched_count,
        json_escape(matched_at),
    )
}

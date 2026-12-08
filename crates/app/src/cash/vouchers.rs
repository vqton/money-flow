//! Cash & Bank (`CASH`) voucher lifecycle use-cases (`create_cash_draft`, `post_cash_voucher`, `void_cash_voucher`).

use std::sync::Arc;

use domain::auth::{VoucherOp, requires_chief_approval, validate_maker_checker};
use domain::cash::{
    CashVoucherKind, CashVoucherLines, PaymentMethod, evaluate_non_cash_compliance,
    validate_sufficient_balance,
};
use domain::gl::VoucherStatus;
use domain::{AccountingError, Money};

use crate::cash::dto::{
    CashVoucherOutput, CreateCashDraftInput, PostCashVoucherInput, VoidCashVoucherInput,
};
use crate::cash::ports::{CashUnitOfWork, StoredCashVoucher};
use crate::cash::{
    build_gl_lines, ensure_period_open, load_verified_bank_account, load_verified_cash_voucher,
    load_verified_company, normalize_optional_str, validate_bank_for_voucher,
    verify_account_exists,
};
use crate::error::AppError;
use crate::gl::dto::ActorContext;
use crate::gl::ports::StoredVoucher;
use crate::gl::validation::{json_escape, parse_posting_date, validate_period_ym};
use crate::ports::Clock;

/// Creates an unposted `DRAFT` cash or bank voucher (`PT`, `PC`, `BC`, `BN`), validating
/// COA accounts, active/currency/GL-matched bank accounts (`BC`/`BN`), and preliminary
/// `BR-CASH-002` compliance flags, and records an atomic `CREATE_CASH_VOUCHER` audit log.
///
/// # Errors
///
/// Returns [`AppError::Forbidden`] if `actor.role` cannot create drafts, [`AppError::Validation`]
/// for invalid dates, bank account linkage/currency/COA mismatches, [`AppError::Conflict`] if the
/// target bank account is inactive, [`AppError::Domain`] for cash-line invariant violations,
/// [`AppError::NotFound`] if the company or bank account does not exist, or [`AppError::Storage`]
/// on persistence failure.
pub fn create_cash_draft<U: CashUnitOfWork>(
    uow: &U,
    clock: &Arc<dyn Clock>,
    actor: ActorContext,
    input: CreateCashDraftInput,
) -> Result<CashVoucherOutput, AppError> {
    if !actor.role.can_create_draft() {
        return Err(AppError::Forbidden(
            "role is not authorized to create draft cash vouchers".to_owned(),
        ));
    }

    let (posting_date, period_year, period_month) = parse_posting_date(&input.posting_date)?;
    validate_period_ym(period_year, period_month)?;

    let lines = CashVoucherLines::new(
        input.kind,
        &input.cash_account_code,
        &input.counterpart_account_code,
        &input.currency_code,
        input.orig_amount,
        input.fx_rate,
    )?;

    let payment_method = input.kind.payment_method();
    match (payment_method, input.bank_account_id) {
        (PaymentMethod::Bank, None) => {
            return Err(AppError::Validation(
                "bank_account_id is required for bank vouchers".to_owned(),
            ));
        }
        (PaymentMethod::Cash, Some(_)) => {
            return Err(AppError::Validation(
                "bank_account_id must not be set for physical cash vouchers".to_owned(),
            ));
        }
        _ => {}
    }

    let supplier_tax_code = normalize_optional_str(input.supplier_tax_code.as_deref());
    let invoice_ref = normalize_optional_str(input.invoice_ref.as_deref());
    let description = input.description;
    let clock = Arc::clone(clock);

    uow.execute(actor.company_id, move |tx| {
        let _company = load_verified_company(tx, actor.company_id)?;
        verify_account_exists(tx, actor.company_id, &lines.cash_account_code)?;
        verify_account_exists(tx, actor.company_id, &lines.counterpart_account_code)?;

        if let Some(bank_id) = input.bank_account_id {
            let bank = load_verified_bank_account(tx, actor.company_id, bank_id)?;
            validate_bank_for_voucher(&bank, &lines)?;
        }

        let same_day_prior = match (&supplier_tax_code, input.kind) {
            (Some(tax), CashVoucherKind::Payment) => {
                tx.sum_posted_cash_to_supplier_on_date(actor.company_id, tax, &posting_date)?
            }
            _ => Money::ZERO,
        };
        let assessment = evaluate_non_cash_compliance(
            input.kind,
            lines.amount_vnd,
            same_day_prior,
            supplier_tax_code.is_some(),
        )?;

        let id = tx.next_cash_voucher_id()?;
        let created_at = clock.now_rfc3339();
        let voucher = StoredCashVoucher {
            id,
            company_id: actor.company_id,
            kind: input.kind,
            payment_method,
            bank_account_id: input.bank_account_id,
            cash_account_code: lines.cash_account_code,
            counterpart_account_code: lines.counterpart_account_code,
            currency_code: lines.currency_code,
            orig_amount: lines.orig_amount,
            fx_rate: lines.fx_rate,
            amount_vnd: lines.amount_vnd,
            posting_date,
            period_year,
            period_month,
            description,
            supplier_tax_code,
            invoice_ref,
            vat_deductible: assessment.vat_deductible,
            cit_deductible: assessment.cit_deductible,
            compliance_reason: assessment.reason_code.map(str::to_owned),
            status: VoucherStatus::Draft,
            gl_voucher_id: None,
            maker_id: actor.user_id,
            checker_id: None,
            voided_by: None,
            created_at,
            posted_at: None,
            voided_at: None,
        };

        tx.insert_cash_voucher(&voucher)?;

        let details = format_create_audit_json(&voucher);
        tx.record_audit(
            Some(actor.company_id),
            actor.user_id,
            "CREATE_CASH_VOUCHER",
            "cash_voucher",
            &voucher.id.to_string(),
            &details,
        )?;

        Ok(CashVoucherOutput::from(voucher))
    })
}

/// Posts a `DRAFT` cash or bank voucher after enforcing SoD (`ADR-0006`), period lock (`422`),
/// active bank account checks, `BR-CASH-001` negative-cash/overdraft prevention (`422`), and
/// authoritative `BR-CASH-002` `5,000,000 VND` compliance, atomically emitting a 2-line `POSTED`
/// GL voucher and `POST_CASH_VOUCHER` audit record.
///
/// # Errors
///
/// Returns [`AppError::NotFound`] if the company, voucher, or bank account does not exist,
/// [`AppError::Conflict`] if already posted/voided or bank account is inactive,
/// [`AppError::Forbidden`] on RBAC or `Maker != Checker` violations,
/// [`AppError::Domain`] for `PeriodClosed`, `NegativeCashBalance`, or invariant violations,
/// [`AppError::Validation`] for COA/currency mismatches, or [`AppError::Storage`] on failure.
pub fn post_cash_voucher<U: CashUnitOfWork>(
    uow: &U,
    clock: &Arc<dyn Clock>,
    actor: ActorContext,
    input: PostCashVoucherInput,
) -> Result<CashVoucherOutput, AppError> {
    let clock = Arc::clone(clock);

    uow.execute(actor.company_id, move |tx| {
        let company = load_verified_company(tx, actor.company_id)?;
        let mut voucher = load_verified_cash_voucher(tx, actor.company_id, input.cash_voucher_id)?;

        match &voucher.status {
            VoucherStatus::Draft => {}
            VoucherStatus::Posted { .. } => {
                return Err(AppError::Conflict(
                    "cash voucher is already posted".to_owned(),
                ));
            }
            VoucherStatus::Voided { .. } => {
                return Err(AppError::Conflict(
                    "cannot post a voided cash voucher".to_owned(),
                ));
            }
        }

        let lines = CashVoucherLines::new(
            voucher.kind,
            &voucher.cash_account_code,
            &voucher.counterpart_account_code,
            &voucher.currency_code,
            voucher.orig_amount,
            voucher.fx_rate,
        )?;
        verify_account_exists(tx, actor.company_id, &lines.cash_account_code)?;
        verify_account_exists(tx, actor.company_id, &lines.counterpart_account_code)?;

        let needs_chief = requires_chief_approval(
            lines.amount_vnd,
            VoucherOp::Post,
            company.approval_threshold,
        );
        if !actor.role.can_post(needs_chief) {
            return Err(AppError::Forbidden(
                "role is not authorized to post this cash voucher".to_owned(),
            ));
        }
        if needs_chief && validate_maker_checker(voucher.maker_id, actor.user_id).is_err() {
            return Err(AppError::Forbidden(
                "maker and checker must be different users".to_owned(),
            ));
        }

        ensure_period_open(
            tx,
            actor.company_id,
            voucher.period_year,
            voucher.period_month,
        )?;

        let overdraft_limit = match voucher.kind.payment_method() {
            PaymentMethod::Bank => {
                let bank_id = voucher.bank_account_id.ok_or_else(|| {
                    AppError::Validation("bank_account_id is required for bank vouchers".to_owned())
                })?;
                let bank = load_verified_bank_account(tx, actor.company_id, bank_id)?;
                validate_bank_for_voucher(&bank, &lines)?;
                bank.overdraft_limit
            }
            PaymentMethod::Cash => Money::ZERO,
        };

        if voucher.kind.is_outflow() {
            let current_balance =
                tx.get_gl_account_balance(actor.company_id, &lines.cash_account_code)?;
            let _post_balance = validate_sufficient_balance(
                &lines.cash_account_code,
                current_balance,
                lines.amount_vnd,
                overdraft_limit,
            )?;
        }

        let has_supplier_tax = voucher
            .supplier_tax_code
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty());
        let same_day_prior = match (&voucher.supplier_tax_code, voucher.kind) {
            (Some(tax), CashVoucherKind::Payment) => tx.sum_posted_cash_to_supplier_on_date(
                actor.company_id,
                tax,
                &voucher.posting_date,
            )?,
            _ => Money::ZERO,
        };
        let assessment = evaluate_non_cash_compliance(
            voucher.kind,
            lines.amount_vnd,
            same_day_prior,
            has_supplier_tax,
        )?;

        let voucher_type = voucher.kind.voucher_type_code().to_owned();
        let voucher_number = tx.next_voucher_number(
            actor.company_id,
            &voucher_type,
            voucher.period_year,
            voucher.period_month,
        )?;
        let gl_voucher_id = tx.next_gl_voucher_id()?;
        let posted_at = clock.now_rfc3339();
        let next_status = voucher.status.clone().post(voucher_number.clone())?;

        let gl_voucher = StoredVoucher {
            id: gl_voucher_id,
            company_id: actor.company_id,
            voucher_type,
            period_year: voucher.period_year,
            period_month: voucher.period_month,
            posting_date: voucher.posting_date.clone(),
            description: voucher.description.clone(),
            status: next_status.clone(),
            intercompany: false,
            maker_id: voucher.maker_id,
            checker_id: Some(actor.user_id),
            voided_by: None,
            created_at: voucher.created_at.clone(),
            posted_at: Some(posted_at.clone()),
            voided_at: None,
            lines: build_gl_lines(&lines)?,
        };
        tx.insert_posted_gl_voucher(&gl_voucher)?;

        tx.update_cash_voucher_posted(
            actor.company_id,
            voucher.id,
            gl_voucher_id,
            &voucher_number,
            actor.user_id,
            &posted_at,
            assessment.vat_deductible,
            assessment.cit_deductible,
            assessment.reason_code,
        )?;

        let details = format_post_audit_json(
            &voucher_number,
            gl_voucher_id,
            lines.amount_vnd,
            assessment.vat_deductible,
            assessment.cit_deductible,
            &posted_at,
        );
        tx.record_audit(
            Some(actor.company_id),
            actor.user_id,
            "POST_CASH_VOUCHER",
            "cash_voucher",
            &voucher.id.to_string(),
            &details,
        )?;

        voucher.status = next_status;
        voucher.gl_voucher_id = Some(gl_voucher_id);
        voucher.checker_id = Some(actor.user_id);
        voucher.posted_at = Some(posted_at);
        voucher.vat_deductible = assessment.vat_deductible;
        voucher.cit_deductible = assessment.cit_deductible;
        voucher.compliance_reason = assessment.reason_code.map(str::to_owned);

        Ok(CashVoucherOutput::from(voucher))
    })
}

/// Non-destructively voids a `POSTED` cash or bank voucher (`ChiefAccountant` only,
/// `Maker != Voider`, non-empty reason, open period, not reconciled to a bank statement) and
/// voids the linked GL voucher atomically with a `VOID_CASH_VOUCHER` audit record.
///
/// # Errors
///
/// Returns [`AppError::Forbidden`] if `actor.role` cannot void or `maker_id == actor.user_id`,
/// [`AppError::Domain`] for blank `reason` (`VoidMetadataMissing`), `AlreadyVoided`, or
/// `PeriodClosed`, [`AppError::Conflict`] if still `Draft` or reconciled (`is_voucher_matched`),
/// [`AppError::NotFound`] if the company or voucher does not exist, or [`AppError::Storage`] on
/// persistence failure.
pub fn void_cash_voucher<U: CashUnitOfWork>(
    uow: &U,
    clock: &Arc<dyn Clock>,
    actor: ActorContext,
    input: VoidCashVoucherInput,
) -> Result<CashVoucherOutput, AppError> {
    if !actor.role.can_void() {
        return Err(AppError::Forbidden(
            "role is not authorized to void cash vouchers".to_owned(),
        ));
    }

    let trimmed_reason = input.reason.trim().to_owned();
    if trimmed_reason.is_empty() {
        return Err(AppError::Domain(AccountingError::VoidMetadataMissing));
    }

    let clock = Arc::clone(clock);

    uow.execute(actor.company_id, move |tx| {
        let _company = load_verified_company(tx, actor.company_id)?;
        let mut voucher = load_verified_cash_voucher(tx, actor.company_id, input.cash_voucher_id)?;

        let voucher_number = match &voucher.status {
            VoucherStatus::Draft => {
                return Err(AppError::Conflict(
                    "cannot void a draft cash voucher".to_owned(),
                ));
            }
            VoucherStatus::Voided { .. } => {
                return Err(AppError::Domain(AccountingError::AlreadyVoided));
            }
            VoucherStatus::Posted { voucher_number } => voucher_number.clone(),
        };

        if validate_maker_checker(voucher.maker_id, actor.user_id).is_err() {
            return Err(AppError::Forbidden(
                "maker cannot void their own cash voucher".to_owned(),
            ));
        }

        ensure_period_open(
            tx,
            actor.company_id,
            voucher.period_year,
            voucher.period_month,
        )?;

        if tx.is_voucher_matched(actor.company_id, voucher.id)? {
            return Err(AppError::Conflict(
                "cannot void a reconciled bank voucher".to_owned(),
            ));
        }

        let gl_voucher_id = voucher.gl_voucher_id.ok_or_else(|| {
            AppError::Storage("posted cash voucher is missing linked gl_voucher_id".to_owned())
        })?;

        let voided_at = clock.now_rfc3339();
        let next_status = voucher.status.clone().void(&trimmed_reason)?;

        tx.mark_gl_voucher_voided(
            actor.company_id,
            gl_voucher_id,
            actor.user_id,
            &trimmed_reason,
            &voided_at,
        )?;
        tx.update_cash_voucher_voided(
            actor.company_id,
            voucher.id,
            actor.user_id,
            &trimmed_reason,
            &voided_at,
        )?;

        let details = format_void_audit_json(&voucher_number, &trimmed_reason, &voided_at);
        tx.record_audit(
            Some(actor.company_id),
            actor.user_id,
            "VOID_CASH_VOUCHER",
            "cash_voucher",
            &voucher.id.to_string(),
            &details,
        )?;

        voucher.status = next_status;
        voucher.voided_by = Some(actor.user_id);
        voucher.voided_at = Some(voided_at);

        Ok(CashVoucherOutput::from(voucher))
    })
}

fn format_create_audit_json(v: &StoredCashVoucher) -> String {
    format!(
        "{{\"kind\":\"{}\",\"payment_method\":\"{}\",\"amount_vnd\":\"{}\",\"posting_date\":\"{}\",\"vat_deductible\":{},\"cit_deductible\":{},\"created_at\":\"{}\"}}",
        json_escape(v.kind.voucher_type_code()),
        json_escape(v.payment_method.as_str()),
        json_escape(&v.amount_vnd.to_string()),
        json_escape(&v.posting_date),
        v.vat_deductible,
        v.cit_deductible,
        json_escape(&v.created_at),
    )
}

fn format_post_audit_json(
    voucher_number: &str,
    gl_voucher_id: domain::VoucherId,
    amount_vnd: Money,
    vat_deductible: bool,
    cit_deductible: bool,
    posted_at: &str,
) -> String {
    format!(
        "{{\"voucher_number\":\"{}\",\"gl_voucher_id\":\"{}\",\"amount_vnd\":\"{}\",\"vat_deductible\":{},\"cit_deductible\":{},\"posted_at\":\"{}\"}}",
        json_escape(voucher_number),
        json_escape(&gl_voucher_id.to_string()),
        json_escape(&amount_vnd.to_string()),
        vat_deductible,
        cit_deductible,
        json_escape(posted_at),
    )
}

fn format_void_audit_json(voucher_number: &str, reason: &str, voided_at: &str) -> String {
    format!(
        "{{\"voucher_number\":\"{}\",\"reason\":\"{}\",\"voided_at\":\"{}\"}}",
        json_escape(voucher_number),
        json_escape(reason),
        json_escape(voided_at),
    )
}

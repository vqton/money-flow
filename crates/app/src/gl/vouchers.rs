//! General Ledger (`GL`) voucher lifecycle use-cases (`create_draft`, `post_voucher`, `void_voucher`).

use std::collections::BTreeSet;
use std::sync::Arc;

use domain::auth::{VoucherOp, requires_chief_approval, validate_maker_checker};
use domain::gl::VoucherStatus;
use domain::gl::period::AccountingPeriod;
use domain::{AccountingError, CompanyId, Money, UserId, VoucherId};

use crate::error::AppError;
use crate::gl::dto::{
    ActorContext, CreateDraftInput, PostVoucherInput, VoidVoucherInput, VoucherOutput,
};
use crate::gl::ports::{CompanyGlConfig, GlTx, GlUnitOfWork, StoredVoucher, StoredVoucherLine};
use crate::gl::validation::{
    json_escape, normalize_and_validate_lines, normalize_voucher_type, parse_posting_date,
    validate_period_ym, validate_stored_lines,
};
use crate::ports::Clock;

/// Creates an unposted `DRAFT` voucher with server-assigned ID, server timestamp,
/// COA existence checks, FX/double-entry validation, and an atomic `CREATE_VOUCHER` audit log.
///
/// Draft creation does not allocate a gap-free `voucher_number` and is permitted even when the
/// target accounting period is closed (`SPEC-GL-001` §3).
///
/// # Errors
///
/// Returns [`AppError::Forbidden`] if `actor.role` cannot create drafts, [`AppError::Validation`]
/// for invalid dates, voucher types, FX rules, or unknown COA accounts, [`AppError::Domain`] for
/// double-entry or tenant invariants, [`AppError::NotFound`] if the company does not exist, or
/// [`AppError::Storage`] on persistence failure.
pub fn create_draft<U: GlUnitOfWork>(
    uow: &U,
    clock: &Arc<dyn Clock>,
    actor: ActorContext,
    input: CreateDraftInput,
) -> Result<VoucherOutput, AppError> {
    if !actor.role.can_create_draft() {
        return Err(AppError::Forbidden(
            "role is not authorized to create draft vouchers".to_owned(),
        ));
    }

    let voucher_type = normalize_voucher_type(&input.voucher_type)?;
    let (posting_date, period_year, period_month) = parse_posting_date(&input.posting_date)?;
    validate_period_ym(period_year, period_month)?;
    let (stored_lines, total_amount) = normalize_and_validate_lines(&input.lines)?;

    let clock = Arc::clone(clock);
    let description = input.description;
    let intercompany = input.intercompany;

    uow.execute(actor.company_id, move |tx| {
        let _company = load_verified_company(tx, actor.company_id)?;
        verify_accounts_exist(tx, actor.company_id, &stored_lines)?;

        let voucher_id = tx.next_voucher_id()?;
        let created_at = clock.now_rfc3339();
        let voucher = StoredVoucher {
            id: voucher_id,
            company_id: actor.company_id,
            voucher_type,
            period_year,
            period_month,
            posting_date,
            description,
            status: VoucherStatus::Draft,
            intercompany,
            maker_id: actor.user_id,
            checker_id: None,
            voided_by: None,
            created_at,
            posted_at: None,
            voided_at: None,
            lines: stored_lines,
        };

        tx.insert_voucher(&voucher)?;

        let period_label = format!("{:04}-{:02}", voucher.period_year, voucher.period_month);
        let details = format_create_audit_json(&voucher, &period_label, total_amount);
        tx.record_audit(
            Some(actor.company_id),
            actor.user_id,
            "CREATE_VOUCHER",
            "voucher",
            &voucher.id.to_string(),
            &details,
        )?;

        Ok(to_voucher_output(voucher, total_amount))
    })
}

/// Posts a `DRAFT` voucher after re-validating lines, COA accounts, RBAC/SoD thresholds,
/// and period-lock state, assigning a gap-free `voucher_number` and server `posted_at`
/// atomically with a `POST_VOUCHER` audit record.
///
/// # Errors
///
/// Returns [`AppError::NotFound`] if the company or voucher does not exist,
/// [`AppError::Conflict`] if the voucher is not in `Draft` status, [`AppError::Forbidden`] if
/// RBAC or `Maker != Checker` SoD fails, [`AppError::Domain`] for double-entry, tenant, or
/// `PeriodClosed` violations, [`AppError::Validation`] for FX/COA errors, or [`AppError::Storage`]
/// on persistence failure.
pub fn post_voucher<U: GlUnitOfWork>(
    uow: &U,
    clock: &Arc<dyn Clock>,
    actor: ActorContext,
    input: PostVoucherInput,
) -> Result<VoucherOutput, AppError> {
    let clock = Arc::clone(clock);

    uow.execute(actor.company_id, move |tx| {
        let company = load_verified_company(tx, actor.company_id)?;
        let mut voucher = load_verified_voucher(tx, actor.company_id, input.voucher_id)?;

        match &voucher.status {
            VoucherStatus::Draft => {}
            VoucherStatus::Posted { .. } => {
                return Err(AppError::Conflict("voucher is already posted".to_owned()));
            }
            VoucherStatus::Voided { .. } => {
                return Err(AppError::Conflict(
                    "cannot post a voided voucher".to_owned(),
                ));
            }
        }

        let total_amount = validate_stored_lines(&voucher.lines)?;
        verify_accounts_exist(tx, actor.company_id, &voucher.lines)?;

        let needs_chief =
            requires_chief_approval(total_amount, VoucherOp::Post, company.approval_threshold);
        if !actor.role.can_post(needs_chief) {
            return Err(AppError::Forbidden(
                "role is not authorized to post this voucher".to_owned(),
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

        let voucher_number = tx.next_voucher_number(
            actor.company_id,
            &voucher.voucher_type,
            voucher.period_year,
            voucher.period_month,
        )?;
        let posted_at = clock.now_rfc3339();
        let next_status = voucher.status.clone().post(voucher_number.clone())?;

        tx.mark_voucher_posted(
            actor.company_id,
            voucher.id,
            &voucher_number,
            actor.user_id,
            &posted_at,
        )?;

        let period_label = format!("{:04}-{:02}", voucher.period_year, voucher.period_month);
        let details = format_post_audit_json(
            &voucher_number,
            &period_label,
            total_amount,
            voucher.maker_id,
            actor.user_id,
            &posted_at,
        );
        tx.record_audit(
            Some(actor.company_id),
            actor.user_id,
            "POST_VOUCHER",
            "voucher",
            &voucher.id.to_string(),
            &details,
        )?;

        voucher.status = next_status;
        voucher.checker_id = Some(actor.user_id);
        voucher.posted_at = Some(posted_at);

        Ok(to_voucher_output(voucher, total_amount))
    })
}

/// Non-destructively voids a `POSTED` voucher (`ChiefAccountant` only, `Maker != Voider`,
/// non-empty reason, open period) and writes an atomic `VOID_VOUCHER` audit log.
///
/// # Errors
///
/// Returns [`AppError::Forbidden`] if `actor.role` cannot void or `maker_id == actor.user_id`,
/// [`AppError::Domain`] with [`AccountingError::VoidMetadataMissing`] for blank `reason`,
/// [`AccountingError::AlreadyVoided`] if already voided, or [`AccountingError::PeriodClosed`] if
/// the voucher's period is closed, [`AppError::Conflict`] if the voucher is still a `Draft`,
/// [`AppError::NotFound`] if the company or voucher does not exist, or [`AppError::Storage`] on
/// persistence failure.
pub fn void_voucher<U: GlUnitOfWork>(
    uow: &U,
    clock: &Arc<dyn Clock>,
    actor: ActorContext,
    input: VoidVoucherInput,
) -> Result<VoucherOutput, AppError> {
    if !actor.role.can_void() {
        return Err(AppError::Forbidden(
            "role is not authorized to void vouchers".to_owned(),
        ));
    }

    let trimmed_reason = input.reason.trim().to_owned();
    if trimmed_reason.is_empty() {
        return Err(AppError::Domain(AccountingError::VoidMetadataMissing));
    }

    let clock = Arc::clone(clock);

    uow.execute(actor.company_id, move |tx| {
        let _company = load_verified_company(tx, actor.company_id)?;
        let mut voucher = load_verified_voucher(tx, actor.company_id, input.voucher_id)?;

        let voucher_number = match &voucher.status {
            VoucherStatus::Draft => {
                return Err(AppError::Conflict("cannot void a draft voucher".to_owned()));
            }
            VoucherStatus::Voided { .. } => {
                return Err(AppError::Domain(AccountingError::AlreadyVoided));
            }
            VoucherStatus::Posted { voucher_number } => voucher_number.clone(),
        };

        if validate_maker_checker(voucher.maker_id, actor.user_id).is_err() {
            return Err(AppError::Forbidden(
                "maker cannot void their own voucher".to_owned(),
            ));
        }

        ensure_period_open(
            tx,
            actor.company_id,
            voucher.period_year,
            voucher.period_month,
        )?;

        let total_amount = validate_stored_lines(&voucher.lines)?;
        let voided_at = clock.now_rfc3339();
        let next_status = voucher.status.clone().void(&trimmed_reason)?;

        tx.mark_voucher_voided(
            actor.company_id,
            voucher.id,
            actor.user_id,
            &trimmed_reason,
            &voided_at,
        )?;

        let period_label = format!("{:04}-{:02}", voucher.period_year, voucher.period_month);
        let details =
            format_void_audit_json(&voucher_number, &period_label, &trimmed_reason, &voided_at);
        tx.record_audit(
            Some(actor.company_id),
            actor.user_id,
            "VOID_VOUCHER",
            "voucher",
            &voucher.id.to_string(),
            &details,
        )?;

        voucher.status = next_status;
        voucher.voided_by = Some(actor.user_id);
        voucher.voided_at = Some(voided_at);

        Ok(to_voucher_output(voucher, total_amount))
    })
}

fn load_verified_company(
    tx: &dyn GlTx,
    company_id: CompanyId,
) -> Result<CompanyGlConfig, AppError> {
    let company = tx
        .get_company_config(company_id)?
        .ok_or_else(|| AppError::NotFound(format!("company {company_id}")))?;
    if company.company_id != company_id {
        return Err(AppError::Domain(AccountingError::TenantMismatch));
    }
    if company.functional_currency != "VND" {
        return Err(AppError::Validation(format!(
            "unsupported functional_currency '{}'; only VND is supported",
            company.functional_currency
        )));
    }
    Ok(company)
}

fn load_verified_voucher(
    tx: &dyn GlTx,
    company_id: CompanyId,
    voucher_id: VoucherId,
) -> Result<StoredVoucher, AppError> {
    let voucher = tx
        .get_voucher(company_id, voucher_id)?
        .ok_or_else(|| AppError::NotFound(format!("voucher {voucher_id}")))?;
    if voucher.company_id != company_id {
        return Err(AppError::Domain(AccountingError::TenantMismatch));
    }
    Ok(voucher)
}

fn verify_accounts_exist(
    tx: &dyn GlTx,
    company_id: CompanyId,
    lines: &[StoredVoucherLine],
) -> Result<(), AppError> {
    let mut checked = BTreeSet::new();
    for line in lines {
        if checked.insert(line.account_code.as_str())
            && !tx.account_exists(company_id, &line.account_code)?
        {
            return Err(AppError::Validation(format!(
                "account_code '{}' does not exist in chart of accounts",
                line.account_code
            )));
        }
    }
    Ok(())
}

fn ensure_period_open(
    tx: &dyn GlTx,
    company_id: CompanyId,
    year: i32,
    month: u8,
) -> Result<(), AppError> {
    let stored_period = tx.get_period(company_id, year, month)?;
    let period = match stored_period {
        Some(sp) => {
            if sp.company_id != company_id {
                return Err(AppError::Domain(AccountingError::TenantMismatch));
            }
            sp.period
        }
        None => AccountingPeriod::open(year, month)?,
    };
    period.ensure_open()?;
    Ok(())
}

fn to_voucher_output(voucher: StoredVoucher, total_amount: Money) -> VoucherOutput {
    VoucherOutput {
        id: voucher.id,
        company_id: voucher.company_id,
        voucher_type: voucher.voucher_type,
        period_year: voucher.period_year,
        period_month: voucher.period_month,
        posting_date: voucher.posting_date,
        description: voucher.description,
        status: voucher.status,
        total_amount,
        intercompany: voucher.intercompany,
        maker_id: voucher.maker_id,
        checker_id: voucher.checker_id,
        voided_by: voucher.voided_by,
        created_at: voucher.created_at,
        posted_at: voucher.posted_at,
        voided_at: voucher.voided_at,
        lines: voucher.lines,
    }
}

fn format_create_audit_json(
    voucher: &StoredVoucher,
    period_label: &str,
    total_amount: Money,
) -> String {
    format!(
        "{{\"voucher_type\":\"{}\",\"posting_date\":\"{}\",\"period\":\"{}\",\"total_amount\":\"{}\",\"line_count\":{},\"intercompany\":{},\"created_at\":\"{}\"}}",
        json_escape(&voucher.voucher_type),
        json_escape(&voucher.posting_date),
        json_escape(period_label),
        json_escape(&total_amount.to_string()),
        voucher.lines.len(),
        voucher.intercompany,
        json_escape(&voucher.created_at),
    )
}

fn format_post_audit_json(
    voucher_number: &str,
    period_label: &str,
    total_amount: Money,
    maker_id: UserId,
    checker_id: UserId,
    posted_at: &str,
) -> String {
    format!(
        "{{\"voucher_number\":\"{}\",\"period\":\"{}\",\"total_amount\":\"{}\",\"maker_id\":\"{}\",\"checker_id\":\"{}\",\"posted_at\":\"{}\"}}",
        json_escape(voucher_number),
        json_escape(period_label),
        json_escape(&total_amount.to_string()),
        json_escape(&maker_id.to_string()),
        json_escape(&checker_id.to_string()),
        json_escape(posted_at),
    )
}

fn format_void_audit_json(
    voucher_number: &str,
    period_label: &str,
    reason: &str,
    voided_at: &str,
) -> String {
    format!(
        "{{\"voucher_number\":\"{}\",\"period\":\"{}\",\"reason\":\"{}\",\"voided_at\":\"{}\"}}",
        json_escape(voucher_number),
        json_escape(period_label),
        json_escape(reason),
        json_escape(voided_at),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_uuid<U: std::str::FromStr>(n: u128) -> U
    where
        <U as std::str::FromStr>::Err: std::fmt::Debug,
    {
        format!("{n:032x}").parse().expect("valid test uuid")
    }

    #[test]
    fn audit_json_formatters_escape_and_match_contract() {
        let cid = CompanyId::new("0101234561");
        let vid = VoucherId(test_uuid(2));
        let maker = UserId(test_uuid(3));
        let checker = UserId(test_uuid(4));
        let total = Money::parse_exact("1500000").expect("valid money");

        let voucher = StoredVoucher {
            id: vid,
            company_id: cid,
            voucher_type: "PKT".to_owned(),
            period_year: 2027,
            period_month: 7,
            posting_date: "2027-07-15".to_owned(),
            description: "desc".to_owned(),
            status: VoucherStatus::Draft,
            intercompany: true,
            maker_id: maker,
            checker_id: None,
            voided_by: None,
            created_at: "2027-07-15T10:00:00Z".to_owned(),
            posted_at: None,
            voided_at: None,
            lines: vec![
                StoredVoucherLine {
                    line_no: 1,
                    account_code: "1111".to_owned(),
                    currency_code: "VND".to_owned(),
                    orig_amount: total,
                    fx_rate: Money::parse_exact("1").expect("one"),
                    debit: total,
                    credit: Money::ZERO,
                    dim_dept: None,
                    dim_project: None,
                    branch_id: None,
                },
                StoredVoucherLine {
                    line_no: 2,
                    account_code: "5111".to_owned(),
                    currency_code: "VND".to_owned(),
                    orig_amount: total,
                    fx_rate: Money::parse_exact("1").expect("one"),
                    debit: Money::ZERO,
                    credit: total,
                    dim_dept: None,
                    dim_project: None,
                    branch_id: None,
                },
            ],
        };

        let create_json = format_create_audit_json(&voucher, "2027-07", total);
        assert_eq!(
            create_json,
            "{\"voucher_type\":\"PKT\",\"posting_date\":\"2027-07-15\",\"period\":\"2027-07\",\"total_amount\":\"1500000\",\"line_count\":2,\"intercompany\":true,\"created_at\":\"2027-07-15T10:00:00Z\"}"
        );

        let post_json = format_post_audit_json(
            "PKT-202707-0001",
            "2027-07",
            total,
            maker,
            checker,
            "2027-07-15T10:05:00Z",
        );
        assert_eq!(
            post_json,
            format!(
                "{{\"voucher_number\":\"PKT-202707-0001\",\"period\":\"2027-07\",\"total_amount\":\"1500000\",\"maker_id\":\"{maker}\",\"checker_id\":\"{checker}\",\"posted_at\":\"2027-07-15T10:05:00Z\"}}"
            )
        );

        let void_json = format_void_audit_json(
            "PKT-202707-0001",
            "2027-07",
            "duplicate \"entry\"\nfix",
            "2027-07-15T10:10:00Z",
        );
        assert_eq!(
            void_json,
            "{\"voucher_number\":\"PKT-202707-0001\",\"period\":\"2027-07\",\"reason\":\"duplicate \\\"entry\\\"\\nfix\",\"voided_at\":\"2027-07-15T10:10:00Z\"}"
        );
    }
}

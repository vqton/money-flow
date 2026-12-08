//! General Ledger (`GL`) accounting period lifecycle use-cases (`close_period`, `reopen_period`).

use std::sync::Arc;

use domain::gl::period::AccountingPeriod;
use domain::{AccountingError, CompanyId};

use crate::error::AppError;
use crate::gl::dto::{ActorContext, ClosePeriodInput, PeriodOutput, ReopenPeriodInput};
use crate::gl::ports::{GlTx, GlUnitOfWork, StoredPeriod};
use crate::gl::validation::{json_escape, validate_period_ym};
use crate::ports::Clock;

/// Closes an open accounting period (`ChiefAccountant` only) and writes an atomic
/// `PERIOD_CLOSE` audit record.
///
/// # Errors
///
/// Returns [`AppError::Forbidden`] if `actor.role` cannot close periods,
/// [`AppError::Validation`] if `year` is out of bounds, [`AppError::Domain`] for invalid `month`,
/// tenant mismatch, or [`AccountingError::PeriodStateUnchanged`] if already closed,
/// [`AppError::NotFound`] if the company does not exist, or [`AppError::Storage`] on persistence failure.
pub fn close_period<U: GlUnitOfWork>(
    uow: &U,
    clock: &Arc<dyn Clock>,
    actor: ActorContext,
    input: ClosePeriodInput,
) -> Result<PeriodOutput, AppError> {
    if !actor.role.can_close_period() {
        return Err(AppError::Forbidden(
            "role is not authorized to close accounting periods".to_owned(),
        ));
    }

    validate_period_ym(input.year, input.month)?;
    let clock = Arc::clone(clock);

    uow.execute(actor.company_id, move |tx| {
        verify_company_exists(tx, actor.company_id)?;

        let stored = tx.get_period(actor.company_id, input.year, input.month)?;
        let current = match stored {
            Some(s) => {
                if s.company_id != actor.company_id {
                    return Err(AppError::Domain(AccountingError::TenantMismatch));
                }
                s.period
            }
            None => AccountingPeriod::open(input.year, input.month)?,
        };

        let closed = current.close()?;
        let closed_at = clock.now_rfc3339();
        let period_label = closed.label();

        tx.save_period(&StoredPeriod {
            company_id: actor.company_id,
            period: closed.clone(),
            closed_by: Some(actor.user_id),
            closed_at: Some(closed_at.clone()),
        })?;

        let details = format_close_audit_json(&period_label, &closed_at);
        tx.record_audit(
            Some(actor.company_id),
            actor.user_id,
            "PERIOD_CLOSE",
            "accounting_period",
            &period_label,
            &details,
        )?;

        Ok(PeriodOutput {
            company_id: actor.company_id,
            year: closed.year,
            month: closed.month,
            is_closed: true,
            closed_by: Some(actor.user_id),
            closed_at: Some(closed_at),
        })
    })
}

/// Reopens a closed accounting period (`ChiefAccountant` only, mandatory non-empty `reason`)
/// and writes an atomic `PERIOD_REOPEN` audit record.
///
/// # Errors
///
/// Returns [`AppError::Forbidden`] if `actor.role` cannot reopen periods,
/// [`AppError::Validation`] if `year` is out of bounds, [`AppError::Domain`] for invalid `month`,
/// blank `reason` ([`AccountingError::VoidMetadataMissing`]), tenant mismatch, or
/// [`AccountingError::PeriodStateUnchanged`] if already open, [`AppError::NotFound`] if the
/// company or period does not exist, or [`AppError::Storage`] on persistence failure.
pub fn reopen_period<U: GlUnitOfWork>(
    uow: &U,
    clock: &Arc<dyn Clock>,
    actor: ActorContext,
    input: ReopenPeriodInput,
) -> Result<PeriodOutput, AppError> {
    if !actor.role.can_close_period() {
        return Err(AppError::Forbidden(
            "role is not authorized to reopen accounting periods".to_owned(),
        ));
    }

    validate_period_ym(input.year, input.month)?;

    let trimmed_reason = input.reason.trim().to_owned();
    if trimmed_reason.is_empty() {
        return Err(AppError::Domain(AccountingError::VoidMetadataMissing));
    }

    let clock = Arc::clone(clock);

    uow.execute(actor.company_id, move |tx| {
        verify_company_exists(tx, actor.company_id)?;

        let stored = tx
            .get_period(actor.company_id, input.year, input.month)?
            .ok_or_else(|| {
                AppError::NotFound(format!(
                    "accounting period {:04}-{:02}",
                    input.year, input.month
                ))
            })?;
        if stored.company_id != actor.company_id {
            return Err(AppError::Domain(AccountingError::TenantMismatch));
        }

        let reopened = stored.period.reopen(&trimmed_reason)?;
        let reopened_at = clock.now_rfc3339();
        let period_label = reopened.label();

        tx.save_period(&StoredPeriod {
            company_id: actor.company_id,
            period: reopened.clone(),
            closed_by: None,
            closed_at: None,
        })?;

        let details = format_reopen_audit_json(&period_label, &trimmed_reason, &reopened_at);
        tx.record_audit(
            Some(actor.company_id),
            actor.user_id,
            "PERIOD_REOPEN",
            "accounting_period",
            &period_label,
            &details,
        )?;

        Ok(PeriodOutput {
            company_id: actor.company_id,
            year: reopened.year,
            month: reopened.month,
            is_closed: false,
            closed_by: None,
            closed_at: None,
        })
    })
}

fn verify_company_exists(tx: &dyn GlTx, company_id: CompanyId) -> Result<(), AppError> {
    let company = tx
        .get_company_config(company_id)?
        .ok_or_else(|| AppError::NotFound(format!("company {company_id}")))?;
    if company.company_id != company_id {
        return Err(AppError::Domain(AccountingError::TenantMismatch));
    }
    Ok(())
}

fn format_close_audit_json(period_label: &str, closed_at: &str) -> String {
    format!(
        "{{\"period\":\"{}\",\"closed_at\":\"{}\"}}",
        json_escape(period_label),
        json_escape(closed_at),
    )
}

fn format_reopen_audit_json(period_label: &str, reason: &str, reopened_at: &str) -> String {
    format!(
        "{{\"period\":\"{}\",\"reason\":\"{}\",\"reopened_at\":\"{}\"}}",
        json_escape(period_label),
        json_escape(reason),
        json_escape(reopened_at),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn period_audit_json_formatters_escape_and_match_contract() {
        assert_eq!(
            format_close_audit_json("2027-07", "2027-07-31T23:59:59Z"),
            "{\"period\":\"2027-07\",\"closed_at\":\"2027-07-31T23:59:59Z\"}"
        );
        assert_eq!(
            format_reopen_audit_json(
                "2027-07",
                "late \"vendor\" invoice\\adj",
                "2027-08-01T08:00:00Z",
            ),
            "{\"period\":\"2027-07\",\"reason\":\"late \\\"vendor\\\" invoice\\\\adj\",\"reopened_at\":\"2027-08-01T08:00:00Z\"}"
        );
    }
}

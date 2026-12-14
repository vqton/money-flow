//! Application service and port for `EINV` (`SPEC-EINV-001`).

use crate::error::AppError;
use crate::ports::AuditSink;
use domain::auth::Role;
use domain::einv::{EInvoiceStatus, ensure_online_for_issuance};
use domain::ids::{CompanyId, UserId};
use domain::money::Money;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EInvoice {
    pub id: i64,
    pub company_id: CompanyId,
    pub symbol: String,
    pub invoice_no: String,
    pub total_amount: Money,
    pub idempotency_key: String,
    pub status: EInvoiceStatus,
}

pub trait EInvRepo {
    fn issue_invoice(
        &self,
        company_id: CompanyId,
        symbol: &str,
        invoice_no: &str,
        total_amount: Money,
        idempotency_key: &str,
    ) -> Result<EInvoice, AppError>;

    fn list_invoices(&self, company_id: CompanyId) -> Result<Vec<EInvoice>, AppError>;
}

pub struct EInvService<'a, R: EInvRepo, A: AuditSink> {
    pub repo: &'a R,
    pub audit: &'a A,
}

impl<'a, R: EInvRepo, A: AuditSink> EInvService<'a, R, A> {
    #[allow(clippy::too_many_arguments)]
    pub fn issue(
        &self,
        actor: UserId,
        role: Role,
        company_id: CompanyId,
        is_online: bool,
        symbol: &str,
        invoice_no: &str,
        total_amount: Money,
        idempotency_key: &str,
    ) -> Result<EInvoice, AppError> {
        ensure_online_for_issuance(is_online)
            .map_err(|_| AppError::Conflict("e-invoice issuance requires online mode".into()))?;
        if !matches!(role, Role::ClientAccountant | Role::ChiefAccountant) {
            return Err(AppError::Forbidden(
                "only ClientAccountant or ChiefAccountant can issue e-invoices".into(),
            ));
        }
        if idempotency_key.trim().is_empty() {
            return Err(AppError::Validation("idempotency_key is required".into()));
        }
        let inv = self.repo.issue_invoice(
            company_id,
            symbol,
            invoice_no,
            total_amount,
            idempotency_key.trim(),
        )?;
        self.audit.record(
            Some(company_id),
            actor,
            "ISSUE_E_INVOICE",
            "e_invoice",
            &inv.id.to_string(),
            &format!("{{\"invoice_no\":\"{}\"}}", inv.invoice_no),
        )?;
        Ok(inv)
    }
}

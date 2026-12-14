//! Accounts Receivable (AR) application use-cases and ports (`SPEC-AR-001`).

use crate::error::AppError;
use crate::ports::AuditSink;
use domain::ap::{AgingBucket, classify_aging_bucket};
use domain::ar::{Customer, RevenueRecognitionMode, validate_credit_limit};
use domain::auth::Role;
use domain::ids::{CompanyId, UserId};
use domain::money::Money;

/// Sales invoice status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SalesInvoiceStatus {
    Draft,
    Posted,
    Voided,
}

/// Sales invoice record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SalesInvoice {
    pub id: i64,
    pub company_id: CompanyId,
    pub customer_id: i64,
    pub invoice_no: String,
    pub total_amount: Money,
    pub outstanding_amount: Money,
    pub due_date: String,
    pub recognition_mode: RevenueRecognitionMode,
    pub status: SalesInvoiceStatus,
}

/// AR aging summary row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArAgingRow {
    pub customer_id: i64,
    pub invoice_id: i64,
    pub outstanding_amount: Money,
    pub bucket: AgingBucket,
}

/// Persistence port for AR.
pub trait ArRepo {
    fn create_customer(
        &self,
        company_id: CompanyId,
        tax_code: &str,
        name: &str,
        credit_limit: Money,
        payment_terms_days: i64,
    ) -> Result<Customer, AppError>;

    fn list_customers(&self, company_id: CompanyId) -> Result<Vec<Customer>, AppError>;

    fn get_customer(&self, company_id: CompanyId, customer_id: i64) -> Result<Customer, AppError>;

    fn customer_outstanding(
        &self,
        company_id: CompanyId,
        customer_id: i64,
    ) -> Result<Money, AppError>;

    fn create_invoice_draft(
        &self,
        company_id: CompanyId,
        customer_id: i64,
        invoice_no: &str,
        total_amount: Money,
        due_date: &str,
        recognition_mode: RevenueRecognitionMode,
    ) -> Result<SalesInvoice, AppError>;

    fn get_invoice(&self, company_id: CompanyId, invoice_id: i64)
    -> Result<SalesInvoice, AppError>;

    fn update_invoice_status(
        &self,
        company_id: CompanyId,
        invoice_id: i64,
        status: SalesInvoiceStatus,
    ) -> Result<SalesInvoice, AppError>;

    fn list_open_invoices(&self, company_id: CompanyId) -> Result<Vec<SalesInvoice>, AppError>;
}

/// AR application service.
pub struct ArService<'a, R: ArRepo, A: AuditSink> {
    pub repo: &'a R,
    pub audit: &'a A,
}

impl<'a, R: ArRepo, A: AuditSink> ArService<'a, R, A> {
    fn ensure_write_role(role: Role) -> Result<(), AppError> {
        match role {
            Role::FirmOwner | Role::SystemAdmin | Role::Auditor => Err(AppError::Forbidden(
                "role is read-only or denied for AR mutations".into(),
            )),
            _ => Ok(()),
        }
    }

    pub fn create_customer(
        &self,
        role: Role,
        company_id: CompanyId,
        tax_code: &str,
        name: &str,
        credit_limit: Money,
        payment_terms_days: i64,
    ) -> Result<Customer, AppError> {
        Self::ensure_write_role(role)?;
        if name.trim().is_empty() {
            return Err(AppError::Validation("customer name is required".into()));
        }
        self.repo.create_customer(
            company_id,
            tax_code,
            name.trim(),
            credit_limit,
            payment_terms_days,
        )
    }

    pub fn post_invoice(
        &self,
        actor: UserId,
        role: Role,
        company_id: CompanyId,
        invoice_id: i64,
    ) -> Result<SalesInvoice, AppError> {
        Self::ensure_write_role(role)?;
        if role == Role::JuniorDataEntry {
            return Err(AppError::Forbidden(
                "JuniorDataEntry cannot post AR invoices".into(),
            ));
        }
        let inv = self.repo.get_invoice(company_id, invoice_id)?;
        if inv.status != SalesInvoiceStatus::Draft {
            return Err(AppError::Conflict("invoice is not in Draft status".into()));
        }
        let customer = self.repo.get_customer(company_id, inv.customer_id)?;
        let outstanding = self
            .repo
            .customer_outstanding(company_id, inv.customer_id)?;
        let chief_override = role == Role::ChiefAccountant;
        validate_credit_limit(
            customer.credit_limit,
            outstanding,
            inv.total_amount,
            chief_override,
        )?;

        let updated =
            self.repo
                .update_invoice_status(company_id, invoice_id, SalesInvoiceStatus::Posted)?;
        self.audit.record(
            Some(company_id),
            actor,
            "POST_AR_INVOICE",
            "ar_sales_invoice",
            &invoice_id.to_string(),
            &format!("{{\"invoice_no\":\"{}\"}}", updated.invoice_no),
        )?;
        Ok(updated)
    }

    pub fn void_invoice(
        &self,
        actor: UserId,
        role: Role,
        company_id: CompanyId,
        invoice_id: i64,
        reason: &str,
    ) -> Result<SalesInvoice, AppError> {
        if role != Role::ChiefAccountant {
            return Err(AppError::Forbidden(
                "only ChiefAccountant can void AR invoices".into(),
            ));
        }
        if reason.trim().is_empty() {
            return Err(AppError::Validation("void reason is required".into()));
        }
        let inv = self.repo.get_invoice(company_id, invoice_id)?;
        if inv.status == SalesInvoiceStatus::Voided {
            return Err(AppError::Conflict("invoice already voided".into()));
        }
        let updated =
            self.repo
                .update_invoice_status(company_id, invoice_id, SalesInvoiceStatus::Voided)?;
        self.audit.record(
            Some(company_id),
            actor,
            "VOID_AR_INVOICE",
            "ar_sales_invoice",
            &invoice_id.to_string(),
            &format!("{{\"reason\":\"{}\"}}", reason.trim()),
        )?;
        Ok(updated)
    }

    pub fn aging(
        &self,
        company_id: CompanyId,
        overdue_days_fn: impl Fn(&str) -> i64,
    ) -> Result<Vec<ArAgingRow>, AppError> {
        let invoices = self.repo.list_open_invoices(company_id)?;
        Ok(invoices
            .into_iter()
            .filter(|i| !i.outstanding_amount.is_zero())
            .map(|i| {
                let days = overdue_days_fn(&i.due_date);
                ArAgingRow {
                    customer_id: i.customer_id,
                    invoice_id: i.id,
                    outstanding_amount: i.outstanding_amount,
                    bucket: classify_aging_bucket(days),
                }
            })
            .collect())
    }
}

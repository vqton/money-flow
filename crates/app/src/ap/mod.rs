//! Accounts Payable (AP) application use-cases and ports (`SPEC-AP-001`).

use crate::error::AppError;
use crate::ports::AuditSink;
use domain::ap::{
    AgingBucket, Supplier, ThreeWayMatchInput, classify_aging_bucket, validate_three_way_match,
};
use domain::auth::Role;
use domain::ids::{CompanyId, UserId};
use domain::money::Money;

/// Vendor bill status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VendorBillStatus {
    Draft,
    Posted,
    Voided,
}

/// Vendor bill record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VendorBill {
    pub id: i64,
    pub company_id: CompanyId,
    pub supplier_id: i64,
    pub bill_no: String,
    pub total_amount: Money,
    pub outstanding_amount: Money,
    pub due_date: String,
    pub status: VendorBillStatus,
}

/// AP aging summary row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApAgingRow {
    pub supplier_id: i64,
    pub bill_id: i64,
    pub outstanding_amount: Money,
    pub bucket: AgingBucket,
}

/// Persistence port for AP.
pub trait ApRepo {
    fn create_supplier(
        &self,
        company_id: CompanyId,
        tax_code: &str,
        name: &str,
        is_foreign: bool,
        is_related_party: bool,
    ) -> Result<Supplier, AppError>;

    fn list_suppliers(&self, company_id: CompanyId) -> Result<Vec<Supplier>, AppError>;

    fn create_bill_draft(
        &self,
        company_id: CompanyId,
        supplier_id: i64,
        bill_no: &str,
        total_amount: Money,
        due_date: &str,
    ) -> Result<VendorBill, AppError>;

    fn get_bill(&self, company_id: CompanyId, bill_id: i64) -> Result<VendorBill, AppError>;

    fn update_bill_status(
        &self,
        company_id: CompanyId,
        bill_id: i64,
        status: VendorBillStatus,
    ) -> Result<VendorBill, AppError>;

    fn list_open_bills(&self, company_id: CompanyId) -> Result<Vec<VendorBill>, AppError>;
}

/// AP application service.
pub struct ApService<'a, R: ApRepo, A: AuditSink> {
    pub repo: &'a R,
    pub audit: &'a A,
}

impl<'a, R: ApRepo, A: AuditSink> ApService<'a, R, A> {
    fn ensure_write_role(role: Role) -> Result<(), AppError> {
        match role {
            Role::FirmOwner | Role::SystemAdmin | Role::Auditor => Err(AppError::Forbidden(
                "role is read-only or denied for AP mutations".into(),
            )),
            _ => Ok(()),
        }
    }

    pub fn create_supplier(
        &self,
        role: Role,
        company_id: CompanyId,
        tax_code: &str,
        name: &str,
        is_foreign: bool,
        is_related_party: bool,
    ) -> Result<Supplier, AppError> {
        Self::ensure_write_role(role)?;
        if name.trim().is_empty() {
            return Err(AppError::Validation("supplier name is required".into()));
        }
        self.repo.create_supplier(
            company_id,
            tax_code,
            name.trim(),
            is_foreign,
            is_related_party,
        )
    }

    pub fn list_suppliers(&self, company_id: CompanyId) -> Result<Vec<Supplier>, AppError> {
        self.repo.list_suppliers(company_id)
    }

    pub fn post_bill(
        &self,
        actor: UserId,
        role: Role,
        company_id: CompanyId,
        bill_id: i64,
        match_input: &ThreeWayMatchInput,
    ) -> Result<VendorBill, AppError> {
        Self::ensure_write_role(role)?;
        if role == Role::JuniorDataEntry {
            return Err(AppError::Forbidden(
                "JuniorDataEntry cannot post AP bills".into(),
            ));
        }
        let chief_override = role == Role::ChiefAccountant;
        validate_three_way_match(match_input, chief_override)?;
        let bill = self.repo.get_bill(company_id, bill_id)?;
        if bill.status != VendorBillStatus::Draft {
            return Err(AppError::Conflict("bill is not in Draft status".into()));
        }
        let updated =
            self.repo
                .update_bill_status(company_id, bill_id, VendorBillStatus::Posted)?;
        self.audit.record(
            Some(company_id),
            actor,
            "POST_AP_BILL",
            "ap_vendor_bill",
            &bill_id.to_string(),
            &format!("{{\"bill_no\":\"{}\"}}", updated.bill_no),
        )?;
        Ok(updated)
    }

    pub fn void_bill(
        &self,
        actor: UserId,
        role: Role,
        company_id: CompanyId,
        bill_id: i64,
        reason: &str,
    ) -> Result<VendorBill, AppError> {
        if role != Role::ChiefAccountant {
            return Err(AppError::Forbidden(
                "only ChiefAccountant can void AP bills".into(),
            ));
        }
        if reason.trim().is_empty() {
            return Err(AppError::Validation("void reason is required".into()));
        }
        let bill = self.repo.get_bill(company_id, bill_id)?;
        if bill.status == VendorBillStatus::Voided {
            return Err(AppError::Conflict("bill already voided".into()));
        }
        let updated =
            self.repo
                .update_bill_status(company_id, bill_id, VendorBillStatus::Voided)?;
        self.audit.record(
            Some(company_id),
            actor,
            "VOID_AP_BILL",
            "ap_vendor_bill",
            &bill_id.to_string(),
            &format!("{{\"reason\":\"{}\"}}", reason.trim()),
        )?;
        Ok(updated)
    }

    pub fn aging(
        &self,
        company_id: CompanyId,
        overdue_days_fn: impl Fn(&str) -> i64,
    ) -> Result<Vec<ApAgingRow>, AppError> {
        let bills = self.repo.list_open_bills(company_id)?;
        Ok(bills
            .into_iter()
            .filter(|b| !b.outstanding_amount.is_zero())
            .map(|b| {
                let days = overdue_days_fn(&b.due_date);
                ApAgingRow {
                    supplier_id: b.supplier_id,
                    bill_id: b.id,
                    outstanding_amount: b.outstanding_amount,
                    bucket: classify_aging_bucket(days),
                }
            })
            .collect())
    }
}

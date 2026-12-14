//! Application services and ports for `TAX` & `PAY` (`SPEC-TAX-001`, `SPEC-PAY-001`).

use crate::error::AppError;
use crate::ports::AuditSink;
use domain::auth::Role;
use domain::ids::{CompanyId, UserId};
use domain::money::Money;
use domain::pay::{compute_insurance, compute_pit};
use domain::tax::{CitTier, compute_cit};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaxType {
    Vat,
    Cit,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaxReturnStatus {
    Draft,
    ReadyToSign,
    Filed,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaxReturn {
    pub id: i64,
    pub company_id: CompanyId,
    pub period_ym: String,
    pub tax_type: TaxType,
    pub taxable_amount: Money,
    pub tax_payable: Money,
    pub status: TaxReturnStatus,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PayRun {
    pub id: i64,
    pub company_id: CompanyId,
    pub period_ym: String,
    pub gross_total: Money,
    pub employee_ins_total: Money,
    pub employer_ins_total: Money,
    pub pit_total: Money,
}

pub trait TaxRepo {
    fn upsert_return(
        &self,
        company_id: CompanyId,
        period_ym: &str,
        tax_type: TaxType,
        taxable_amount: Money,
        tax_payable: Money,
    ) -> Result<TaxReturn, AppError>;

    fn mark_ready_to_sign(
        &self,
        company_id: CompanyId,
        return_id: i64,
    ) -> Result<TaxReturn, AppError>;
}

pub trait PayRepo {
    fn upsert_pay_run(
        &self,
        company_id: CompanyId,
        period_ym: &str,
        gross_total: Money,
        employee_ins_total: Money,
        employer_ins_total: Money,
        pit_total: Money,
    ) -> Result<PayRun, AppError>;

    fn get_pay_run(&self, company_id: CompanyId, period_ym: &str) -> Result<PayRun, AppError>;
}

fn ensure_write_role(role: Role) -> Result<(), AppError> {
    match role {
        Role::FirmOwner | Role::SystemAdmin | Role::Auditor => Err(AppError::Forbidden(
            "role is read-only or denied for TAX/PAY mutations".into(),
        )),
        _ => Ok(()),
    }
}

pub struct TaxService<'a, R: TaxRepo, A: AuditSink> {
    pub repo: &'a R,
    pub audit: &'a A,
}

impl<'a, R: TaxRepo, A: AuditSink> TaxService<'a, R, A> {
    pub fn create_cit_return(
        &self,
        actor: UserId,
        role: Role,
        company_id: CompanyId,
        period_ym: &str,
        taxable_income: Money,
        tier: CitTier,
    ) -> Result<TaxReturn, AppError> {
        ensure_write_role(role)?;
        let payable = compute_cit(taxable_income, tier)?;
        let ret = self.repo.upsert_return(
            company_id,
            period_ym,
            TaxType::Cit,
            taxable_income,
            payable,
        )?;
        self.audit.record(
            Some(company_id),
            actor,
            "UPSERT_TAX_RETURN",
            "tax_return",
            &ret.id.to_string(),
            &format!("{{\"period_ym\":\"{}\"}}", ret.period_ym),
        )?;
        Ok(ret)
    }

    pub fn mark_ready_to_sign(
        &self,
        actor: UserId,
        role: Role,
        company_id: CompanyId,
        return_id: i64,
    ) -> Result<TaxReturn, AppError> {
        if role != Role::ChiefAccountant && role != Role::ClientAccountant {
            return Err(AppError::Forbidden(
                "only Accountant or ChiefAccountant can mark READY_TO_SIGN".into(),
            ));
        }
        let ret = self.repo.mark_ready_to_sign(company_id, return_id)?;
        self.audit.record(
            Some(company_id),
            actor,
            "TAX_READY_TO_SIGN",
            "tax_return",
            &ret.id.to_string(),
            "{}",
        )?;
        Ok(ret)
    }
}

pub struct PayService<'a, R: PayRepo, A: AuditSink> {
    pub repo: &'a R,
    pub audit: &'a A,
}

impl<'a, R: PayRepo, A: AuditSink> PayService<'a, R, A> {
    pub fn run_payroll(
        &self,
        actor: UserId,
        role: Role,
        company_id: CompanyId,
        period_ym: &str,
        gross_total: Money,
        taxable_income: Money,
    ) -> Result<PayRun, AppError> {
        ensure_write_role(role)?;
        let ins = compute_insurance(gross_total)?;
        let pit = compute_pit(taxable_income)?;
        let run = self.repo.upsert_pay_run(
            company_id,
            period_ym,
            gross_total,
            ins.employee_10_5,
            ins.employer_21_5,
            pit,
        )?;
        self.audit.record(
            Some(company_id),
            actor,
            "RUN_PAYROLL",
            "pay_run",
            &run.id.to_string(),
            &format!("{{\"period_ym\":\"{}\"}}", run.period_ym),
        )?;
        Ok(run)
    }
}

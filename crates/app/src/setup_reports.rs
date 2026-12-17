//! Company setup parameters, opening balances (`0 VND` tie-out), and `B 01-DN` / `B 02-DN` reports.

use crate::error::AppError;
use crate::ports::AuditSink;
use domain::auth::Role;
use domain::ids::{CompanyId, UserId};
use domain::inv::CostingMethod;
use domain::mig::{OpeningBalanceLine, validate_opening_cutover};
use domain::money::Money;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountingRegime {
    Tt99,
    Tt133,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VatMethod {
    Deduction,
    Direct,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompanySettings {
    pub company_id: CompanyId,
    pub regime: AccountingRegime,
    pub costing_method: CostingMethod,
    pub vat_method: VatMethod,
    pub fiscal_year_start_month: i64,
    pub company_name: String,
    pub address: String,
    pub director_name: String,
    pub chief_accountant_name: String,
    pub allow_negative_inventory: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct B01DnSummary {
    pub total_assets: Money,
    pub total_liabilities_and_equity: Money,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct B02DnSummary {
    pub total_revenue: Money,
    pub total_expense: Money,
    pub net_profit: Money,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct B03DnSummary {
    pub operating_inflow: Money,
    pub operating_outflow: Money,
    pub net_cash_flow: Money,
    pub opening_cash: Money,
    pub closing_cash: Money,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpeningBalancesState {
    pub cutover_date: String,
    pub is_locked: bool,
    pub lines: Vec<OpeningBalanceLine>,
}

pub trait SetupReportsRepo {
    fn upsert_settings(&self, settings: &CompanySettings) -> Result<CompanySettings, AppError>;
    fn get_settings(&self, company_id: CompanyId) -> Result<CompanySettings, AppError>;
    fn get_opening_balances(&self, company_id: CompanyId)
    -> Result<OpeningBalancesState, AppError>;
    fn save_opening_balances(
        &self,
        company_id: CompanyId,
        cutover_date: &str,
        lines: &[OpeningBalanceLine],
    ) -> Result<(), AppError>;
    fn read_b01_dn(&self, company_id: CompanyId) -> Result<B01DnSummary, AppError>;
    fn read_b02_dn(&self, company_id: CompanyId) -> Result<B02DnSummary, AppError>;
    fn read_b03_dn(&self, company_id: CompanyId) -> Result<B03DnSummary, AppError>;
}

pub struct SetupReportsService<'a, R: SetupReportsRepo, A: AuditSink> {
    pub repo: &'a R,
    pub audit: &'a A,
}

impl<'a, R: SetupReportsRepo, A: AuditSink> SetupReportsService<'a, R, A> {
    pub fn update_settings(
        &self,
        actor: UserId,
        role: Role,
        settings: &CompanySettings,
    ) -> Result<CompanySettings, AppError> {
        if role != Role::ChiefAccountant && role != Role::ClientAccountant {
            return Err(AppError::Forbidden(
                "only Accountant or ChiefAccountant can update company settings".into(),
            ));
        }
        if !(1..=12).contains(&settings.fiscal_year_start_month) {
            return Err(AppError::Validation(
                "fiscal_year_start_month must be 1..=12".into(),
            ));
        }
        let saved = self.repo.upsert_settings(settings)?;
        self.audit.record(
            Some(settings.company_id),
            actor,
            "UPDATE_COMPANY_SETTINGS",
            "company_settings",
            settings.company_id.as_str(),
            "{}",
        )?;
        Ok(saved)
    }

    pub fn import_opening_balances(
        &self,
        actor: UserId,
        role: Role,
        company_id: CompanyId,
        cutover_date: &str,
        lines: &[OpeningBalanceLine],
    ) -> Result<Money, AppError> {
        if role != Role::ChiefAccountant {
            return Err(AppError::Forbidden(
                "only ChiefAccountant can import opening balances".into(),
            ));
        }
        let total = validate_opening_cutover(lines)?;
        self.repo
            .save_opening_balances(company_id, cutover_date, lines)?;
        self.audit.record(
            Some(company_id),
            actor,
            "IMPORT_OPENING_BALANCES",
            "opening_balances",
            cutover_date,
            &format!("{{\"total\":\"{}\"}}", total.as_decimal()),
        )?;
        Ok(total)
    }

    pub fn b01_dn(&self, company_id: CompanyId) -> Result<B01DnSummary, AppError> {
        self.repo.read_b01_dn(company_id)
    }

    pub fn b02_dn(&self, company_id: CompanyId) -> Result<B02DnSummary, AppError> {
        let s = self.repo.read_b02_dn(company_id)?;
        let net = s.total_revenue.as_decimal() - s.total_expense.as_decimal();
        Ok(B02DnSummary {
            total_revenue: s.total_revenue,
            total_expense: s.total_expense,
            net_profit: Money::from_decimal(net),
        })
    }

    pub fn b03_dn(&self, company_id: CompanyId) -> Result<B03DnSummary, AppError> {
        let s = self.repo.read_b03_dn(company_id)?;
        let net = s.operating_inflow.as_decimal() - s.operating_outflow.as_decimal();
        let closing = s.opening_cash.as_decimal() + net;
        Ok(B03DnSummary {
            operating_inflow: s.operating_inflow,
            operating_outflow: s.operating_outflow,
            net_cash_flow: Money::from_decimal(net),
            opening_cash: s.opening_cash,
            closing_cash: Money::from_decimal(closing),
        })
    }

    pub fn get_opening_balances(
        &self,
        company_id: CompanyId,
    ) -> Result<OpeningBalancesState, AppError> {
        self.repo.get_opening_balances(company_id)
    }
}

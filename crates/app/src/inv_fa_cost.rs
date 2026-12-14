//! Application services and ports for `INV`, `FA`, `COST` (`SPEC-INV-001`, `SPEC-FA-001`, `SPEC-COST-001`).

use crate::error::AppError;
use crate::ports::AuditSink;
use domain::auth::Role;
use domain::cost::compute_finished_goods_cost;
use domain::fa::{monthly_straight_line_depreciation, tax_depreciable_basis};
use domain::ids::{CompanyId, UserId};
use domain::inv::CostingMethod;
use domain::money::Money;

/// Inventory item record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InvItem {
    pub id: i64,
    pub company_id: CompanyId,
    pub sku: String,
    pub name: String,
    pub costing_method: CostingMethod,
    pub active: bool,
}

/// Fixed asset record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FaAsset {
    pub id: i64,
    pub company_id: CompanyId,
    pub asset_code: String,
    pub name: String,
    pub cost: Money,
    pub useful_life_months: i64,
    pub is_passenger_car_under_9_seats: bool,
}

/// Cost pool (`154`) record.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CostPool {
    pub id: i64,
    pub company_id: CompanyId,
    pub period_ym: String,
    pub opening_wip_154: Money,
    pub direct_material_621: Money,
    pub direct_labor_622: Money,
    pub overhead_627: Money,
    pub closing_wip_154: Money,
}

/// Persistence port for `INV`.
pub trait InvRepo {
    fn create_item(
        &self,
        company_id: CompanyId,
        sku: &str,
        name: &str,
        costing_method: CostingMethod,
    ) -> Result<InvItem, AppError>;

    fn list_items(&self, company_id: CompanyId) -> Result<Vec<InvItem>, AppError>;
}

/// Persistence port for `FA`.
pub trait FaRepo {
    fn create_asset(
        &self,
        company_id: CompanyId,
        asset_code: &str,
        name: &str,
        cost: Money,
        useful_life_months: i64,
        is_passenger_car_under_9_seats: bool,
    ) -> Result<FaAsset, AppError>;

    fn get_asset(&self, company_id: CompanyId, asset_id: i64) -> Result<FaAsset, AppError>;
}

/// Persistence port for `COST`.
pub trait CostRepo {
    #[allow(clippy::too_many_arguments)]
    fn upsert_pool(
        &self,
        company_id: CompanyId,
        period_ym: &str,
        opening_wip_154: Money,
        direct_material_621: Money,
        direct_labor_622: Money,
        overhead_627: Money,
        closing_wip_154: Money,
    ) -> Result<CostPool, AppError>;

    fn get_pool(&self, company_id: CompanyId, period_ym: &str) -> Result<CostPool, AppError>;
}

fn ensure_write_role(role: Role) -> Result<(), AppError> {
    match role {
        Role::FirmOwner | Role::SystemAdmin | Role::Auditor => Err(AppError::Forbidden(
            "role is read-only or denied for INV/FA/COST mutations".into(),
        )),
        _ => Ok(()),
    }
}

/// `INV` application service.
pub struct InvService<'a, R: InvRepo, A: AuditSink> {
    pub repo: &'a R,
    pub audit: &'a A,
}

impl<'a, R: InvRepo, A: AuditSink> InvService<'a, R, A> {
    pub fn create_item(
        &self,
        actor: UserId,
        role: Role,
        company_id: CompanyId,
        sku: &str,
        name: &str,
        costing_method: CostingMethod,
    ) -> Result<InvItem, AppError> {
        ensure_write_role(role)?;
        if sku.trim().is_empty() || name.trim().is_empty() {
            return Err(AppError::Validation("sku and name are required".into()));
        }
        let item = self
            .repo
            .create_item(company_id, sku.trim(), name.trim(), costing_method)?;
        self.audit.record(
            Some(company_id),
            actor,
            "CREATE_INV_ITEM",
            "inv_item",
            &item.id.to_string(),
            &format!("{{\"sku\":\"{}\"}}", item.sku),
        )?;
        Ok(item)
    }
}

/// `FA` application service.
pub struct FaService<'a, R: FaRepo, A: AuditSink> {
    pub repo: &'a R,
    pub audit: &'a A,
}

impl<'a, R: FaRepo, A: AuditSink> FaService<'a, R, A> {
    #[allow(clippy::too_many_arguments)]
    pub fn create_asset(
        &self,
        actor: UserId,
        role: Role,
        company_id: CompanyId,
        asset_code: &str,
        name: &str,
        cost: Money,
        useful_life_months: i64,
        is_passenger_car_under_9_seats: bool,
    ) -> Result<FaAsset, AppError> {
        ensure_write_role(role)?;
        if asset_code.trim().is_empty() || name.trim().is_empty() || useful_life_months <= 0 {
            return Err(AppError::Validation(
                "asset_code, name, and positive useful_life_months are required".into(),
            ));
        }
        let asset = self.repo.create_asset(
            company_id,
            asset_code.trim(),
            name.trim(),
            cost,
            useful_life_months,
            is_passenger_car_under_9_seats,
        )?;
        self.audit.record(
            Some(company_id),
            actor,
            "CREATE_FA_ASSET",
            "fa_asset",
            &asset.id.to_string(),
            &format!("{{\"asset_code\":\"{}\"}}", asset.asset_code),
        )?;
        Ok(asset)
    }

    pub fn monthly_depreciation(
        &self,
        company_id: CompanyId,
        asset_id: i64,
    ) -> Result<(Money, Money), AppError> {
        let asset = self.repo.get_asset(company_id, asset_id)?;
        let basis = tax_depreciable_basis(asset.cost, asset.is_passenger_car_under_9_seats);
        let monthly = monthly_straight_line_depreciation(basis, asset.useful_life_months)?;
        Ok((basis, monthly))
    }
}

/// `COST` application service.
pub struct CostService<'a, R: CostRepo, A: AuditSink> {
    pub repo: &'a R,
    pub audit: &'a A,
}

impl<'a, R: CostRepo, A: AuditSink> CostService<'a, R, A> {
    #[allow(clippy::too_many_arguments)]
    pub fn upsert_pool(
        &self,
        actor: UserId,
        role: Role,
        company_id: CompanyId,
        period_ym: &str,
        opening_wip_154: Money,
        direct_material_621: Money,
        direct_labor_622: Money,
        overhead_627: Money,
        closing_wip_154: Money,
    ) -> Result<CostPool, AppError> {
        ensure_write_role(role)?;
        let _ = compute_finished_goods_cost(
            opening_wip_154,
            direct_material_621,
            direct_labor_622,
            overhead_627,
            closing_wip_154,
        )?;
        let pool = self.repo.upsert_pool(
            company_id,
            period_ym,
            opening_wip_154,
            direct_material_621,
            direct_labor_622,
            overhead_627,
            closing_wip_154,
        )?;
        self.audit.record(
            Some(company_id),
            actor,
            "UPSERT_COST_POOL",
            "cost_pool",
            &pool.id.to_string(),
            &format!("{{\"period_ym\":\"{}\"}}", pool.period_ym),
        )?;
        Ok(pool)
    }

    pub fn finished_goods_cost(
        &self,
        company_id: CompanyId,
        period_ym: &str,
    ) -> Result<Money, AppError> {
        let p = self.repo.get_pool(company_id, period_ym)?;
        Ok(compute_finished_goods_cost(
            p.opening_wip_154,
            p.direct_material_621,
            p.direct_labor_622,
            p.overhead_627,
            p.closing_wip_154,
        )?)
    }
}

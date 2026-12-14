//! SQLite repositories for `INV`, `FA`, `COST` (`SPEC-INV-001`, `SPEC-FA-001`, `SPEC-COST-001`).

use app::AppError;
use app::inv_fa_cost::{CostPool, CostRepo, FaAsset, FaRepo, InvItem, InvRepo};
use domain::ids::CompanyId;
use domain::inv::CostingMethod;
use domain::money::Money;
use rusqlite::{Connection, OptionalExtension, params};

/// SQLite-backed repository for `INV`, `FA`, and `COST`.
pub struct SqliteInvFaCostRepo<'a> {
    pub conn: &'a Connection,
}

fn costing_method_str(m: CostingMethod) -> &'static str {
    match m {
        CostingMethod::Fifo => "FIFO",
        CostingMethod::WeightedAveragePerpetual => "WEIGHTED_AVG_PERPETUAL",
        CostingMethod::WeightedAverageMonthly => "WEIGHTED_AVG_MONTHLY",
        CostingMethod::SpecificIdentification => "SPECIFIC_ID",
    }
}

fn parse_costing_method(raw: &str) -> Result<CostingMethod, AppError> {
    match raw {
        "FIFO" => Ok(CostingMethod::Fifo),
        "WEIGHTED_AVG_PERPETUAL" => Ok(CostingMethod::WeightedAveragePerpetual),
        "WEIGHTED_AVG_MONTHLY" => Ok(CostingMethod::WeightedAverageMonthly),
        "SPECIFIC_ID" => Ok(CostingMethod::SpecificIdentification),
        other => Err(AppError::Storage(format!(
            "unknown costing method: {other}"
        ))),
    }
}

impl InvRepo for SqliteInvFaCostRepo<'_> {
    fn create_item(
        &self,
        company_id: CompanyId,
        sku: &str,
        name: &str,
        costing_method: CostingMethod,
    ) -> Result<InvItem, AppError> {
        self.conn
            .execute(
                "INSERT INTO inv_items (company_id, sku, name, costing_method)
                 VALUES (?1, ?2, ?3, ?4)",
                params![
                    company_id.0.to_string(),
                    sku,
                    name,
                    costing_method_str(costing_method),
                ],
            )
            .map_err(|e| AppError::Storage(e.to_string()))?;
        let id = self.conn.last_insert_rowid();
        Ok(InvItem {
            id,
            company_id,
            sku: sku.to_string(),
            name: name.to_string(),
            costing_method,
            active: true,
        })
    }

    fn list_items(&self, company_id: CompanyId) -> Result<Vec<InvItem>, AppError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, sku, name, costing_method, active
                 FROM inv_items
                 WHERE company_id = ?1
                 ORDER BY id ASC",
            )
            .map_err(|e| AppError::Storage(e.to_string()))?;
        let rows = stmt
            .query_map(params![company_id.0.to_string()], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, i64>(4)?,
                ))
            })
            .map_err(|e| AppError::Storage(e.to_string()))?;
        let mut out = Vec::new();
        for r in rows {
            let row = r.map_err(|e| AppError::Storage(e.to_string()))?;
            out.push(InvItem {
                id: row.0,
                company_id,
                sku: row.1,
                name: row.2,
                costing_method: parse_costing_method(&row.3)?,
                active: row.4 != 0,
            });
        }
        Ok(out)
    }
}

impl FaRepo for SqliteInvFaCostRepo<'_> {
    fn create_asset(
        &self,
        company_id: CompanyId,
        asset_code: &str,
        name: &str,
        cost: Money,
        useful_life_months: i64,
        is_passenger_car_under_9_seats: bool,
    ) -> Result<FaAsset, AppError> {
        let cost_str = cost.as_decimal().to_string();
        self.conn
            .execute(
                "INSERT INTO fa_assets
                 (company_id, asset_code, name, cost, useful_life_months, is_passenger_car_under_9_seats)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    company_id.0.to_string(),
                    asset_code,
                    name,
                    cost_str,
                    useful_life_months,
                    i64::from(is_passenger_car_under_9_seats),
                ],
            )
            .map_err(|e| AppError::Storage(e.to_string()))?;
        let id = self.conn.last_insert_rowid();
        Ok(FaAsset {
            id,
            company_id,
            asset_code: asset_code.to_string(),
            name: name.to_string(),
            cost,
            useful_life_months,
            is_passenger_car_under_9_seats,
        })
    }

    fn get_asset(&self, company_id: CompanyId, asset_id: i64) -> Result<FaAsset, AppError> {
        let row = self
            .conn
            .query_row(
                "SELECT id, asset_code, name, cost, useful_life_months, is_passenger_car_under_9_seats
                 FROM fa_assets
                 WHERE company_id = ?1 AND id = ?2",
                params![company_id.0.to_string(), asset_id],
                |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, i64>(4)?,
                        r.get::<_, i64>(5)?,
                    ))
                },
            )
            .optional()
            .map_err(|e| AppError::Storage(e.to_string()))?
            .ok_or_else(|| AppError::NotFound(format!("fa asset {asset_id} not found")))?;

        Ok(FaAsset {
            id: row.0,
            company_id,
            asset_code: row.1,
            name: row.2,
            cost: Money::parse_exact(&row.3)?,
            useful_life_months: row.4,
            is_passenger_car_under_9_seats: row.5 != 0,
        })
    }
}

impl CostRepo for SqliteInvFaCostRepo<'_> {
    fn upsert_pool(
        &self,
        company_id: CompanyId,
        period_ym: &str,
        opening_wip_154: Money,
        direct_material_621: Money,
        direct_labor_622: Money,
        overhead_627: Money,
        closing_wip_154: Money,
    ) -> Result<CostPool, AppError> {
        self.conn
            .execute(
                "INSERT INTO cost_pools
                 (company_id, period_ym, opening_wip_154, direct_material_621, direct_labor_622, overhead_627, closing_wip_154)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT(company_id, period_ym) DO UPDATE SET
                   opening_wip_154 = excluded.opening_wip_154,
                   direct_material_621 = excluded.direct_material_621,
                   direct_labor_622 = excluded.direct_labor_622,
                   overhead_627 = excluded.overhead_627,
                   closing_wip_154 = excluded.closing_wip_154",
                params![
                    company_id.0.to_string(),
                    period_ym,
                    opening_wip_154.as_decimal().to_string(),
                    direct_material_621.as_decimal().to_string(),
                    direct_labor_622.as_decimal().to_string(),
                    overhead_627.as_decimal().to_string(),
                    closing_wip_154.as_decimal().to_string(),
                ],
            )
            .map_err(|e| AppError::Storage(e.to_string()))?;
        self.get_pool(company_id, period_ym)
    }

    fn get_pool(&self, company_id: CompanyId, period_ym: &str) -> Result<CostPool, AppError> {
        let row = self
            .conn
            .query_row(
                "SELECT id, period_ym, opening_wip_154, direct_material_621, direct_labor_622, overhead_627, closing_wip_154
                 FROM cost_pools
                 WHERE company_id = ?1 AND period_ym = ?2",
                params![company_id.0.to_string(), period_ym],
                |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, String>(4)?,
                        r.get::<_, String>(5)?,
                        r.get::<_, String>(6)?,
                    ))
                },
            )
            .optional()
            .map_err(|e| AppError::Storage(e.to_string()))?
            .ok_or_else(|| AppError::NotFound(format!("cost pool {period_ym} not found")))?;

        Ok(CostPool {
            id: row.0,
            company_id,
            period_ym: row.1,
            opening_wip_154: Money::parse_exact(&row.2)?,
            direct_material_621: Money::parse_exact(&row.3)?,
            direct_labor_622: Money::parse_exact(&row.4)?,
            overhead_627: Money::parse_exact(&row.5)?,
            closing_wip_154: Money::parse_exact(&row.6)?,
        })
    }
}

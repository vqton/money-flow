//! SQLite repository for company settings, opening balances, and `B 01-DN` / `B 02-DN` reports.

use std::str::FromStr;

use app::AppError;
use app::setup_reports::{
    AccountingRegime, B01DnSummary, B02DnSummary, B03DnSummary, CompanySettings,
    OpeningBalancesState, SetupReportsRepo, VatMethod,
};
use domain::ids::CompanyId;
use domain::inv::CostingMethod;
use domain::mig::OpeningBalanceLine;
use domain::money::Money;
use rusqlite::{Connection, OptionalExtension, params};
use rust_decimal::Decimal;

pub struct SqliteSetupReportsRepo<'a> {
    pub conn: &'a Connection,
}

fn regime_str(r: AccountingRegime) -> &'static str {
    match r {
        AccountingRegime::Tt99 => "TT99",
        AccountingRegime::Tt133 => "TT133",
    }
}

fn parse_regime(raw: &str) -> Result<AccountingRegime, AppError> {
    match raw {
        "TT99" => Ok(AccountingRegime::Tt99),
        "TT133" => Ok(AccountingRegime::Tt133),
        other => Err(AppError::Storage(format!("unknown regime: {other}"))),
    }
}

fn costing_str(c: CostingMethod) -> &'static str {
    match c {
        CostingMethod::Fifo => "FIFO",
        CostingMethod::WeightedAveragePerpetual => "WEIGHTED_AVG_PERPETUAL",
        CostingMethod::WeightedAverageMonthly => "WEIGHTED_AVG_MONTHLY",
        CostingMethod::SpecificIdentification => "SPECIFIC_ID",
    }
}

fn parse_costing(raw: &str) -> Result<CostingMethod, AppError> {
    match raw {
        "FIFO" => Ok(CostingMethod::Fifo),
        "WEIGHTED_AVG_PERPETUAL" => Ok(CostingMethod::WeightedAveragePerpetual),
        "WEIGHTED_AVG_MONTHLY" => Ok(CostingMethod::WeightedAverageMonthly),
        "SPECIFIC_ID" => Ok(CostingMethod::SpecificIdentification),
        other => Err(AppError::Storage(format!("unknown costing: {other}"))),
    }
}

fn vat_str(v: VatMethod) -> &'static str {
    match v {
        VatMethod::Deduction => "DEDUCTION",
        VatMethod::Direct => "DIRECT",
    }
}

fn parse_vat(raw: &str) -> Result<VatMethod, AppError> {
    match raw {
        "DEDUCTION" => Ok(VatMethod::Deduction),
        "DIRECT" => Ok(VatMethod::Direct),
        other => Err(AppError::Storage(format!("unknown vat_method: {other}"))),
    }
}

impl SetupReportsRepo for SqliteSetupReportsRepo<'_> {
    fn upsert_settings(&self, s: &CompanySettings) -> Result<CompanySettings, AppError> {
        self.conn
            .execute(
                "INSERT INTO company_settings (company_id, regime, costing_method, vat_method, fiscal_year_start_month, company_name, address, director_name, chief_accountant_name, allow_negative_inventory)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)
                 ON CONFLICT(company_id) DO UPDATE SET
                   regime = excluded.regime,
                   costing_method = excluded.costing_method,
                   vat_method = excluded.vat_method,
                   fiscal_year_start_month = excluded.fiscal_year_start_month,
                   company_name = excluded.company_name,
                   address = excluded.address,
                   director_name = excluded.director_name,
                   chief_accountant_name = excluded.chief_accountant_name,
                   allow_negative_inventory = excluded.allow_negative_inventory",
                params![
                    s.company_id.to_string(),
                    regime_str(s.regime),
                    costing_str(s.costing_method),
                    vat_str(s.vat_method),
                    s.fiscal_year_start_month,
                    s.company_name,
                    s.address,
                    s.director_name,
                    s.chief_accountant_name,
                    i64::from(s.allow_negative_inventory),
                ],
            )
            .map_err(|e| AppError::Storage(e.to_string()))?;
        self.get_settings(s.company_id)
    }

    fn get_settings(&self, company_id: CompanyId) -> Result<CompanySettings, AppError> {
        let row = self
            .conn
            .query_row(
                "SELECT regime, costing_method, vat_method, fiscal_year_start_month,
                        company_name, address, director_name, chief_accountant_name, allow_negative_inventory
                 FROM company_settings
                 WHERE company_id = ?1",
                params![company_id.to_string()],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, i64>(3)?,
                        r.get::<_, String>(4).unwrap_or_default(),
                        r.get::<_, String>(5).unwrap_or_default(),
                        r.get::<_, String>(6).unwrap_or_default(),
                        r.get::<_, String>(7).unwrap_or_default(),
                        r.get::<_, i64>(8).unwrap_or(0) != 0,
                    ))
                },
            )
            .optional()
            .map_err(|e| AppError::Storage(e.to_string()))?
            .ok_or_else(|| AppError::NotFound("company settings not found".into()))?;

        Ok(CompanySettings {
            company_id,
            regime: parse_regime(&row.0)?,
            costing_method: parse_costing(&row.1)?,
            vat_method: parse_vat(&row.2)?,
            fiscal_year_start_month: row.3,
            company_name: row.4,
            address: row.5,
            director_name: row.6,
            chief_accountant_name: row.7,
            allow_negative_inventory: row.8,
        })
    }

    fn get_opening_balances(
        &self,
        company_id: CompanyId,
    ) -> Result<OpeningBalancesState, AppError> {
        let cid = company_id.to_string();
        let is_locked: bool = self
            .conn
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM vouchers WHERE company_id = ?1 AND status = 'POSTED')",
                params![cid],
                |r| r.get::<_, i64>(0),
            )
            .map_err(|e| AppError::Storage(e.to_string()))?
            != 0;

        let mut stmt = self
            .conn
            .prepare(
                "SELECT account_code, debit, credit, cutover_date
                 FROM opening_balances
                 WHERE company_id = ?1
                 ORDER BY account_code ASC",
            )
            .map_err(|e| AppError::Storage(e.to_string()))?;

        let mut cutover_date = String::new();
        let mut lines = Vec::new();
        let rows = stmt
            .query_map(params![cid], |r| {
                let account_code: String = r.get(0)?;
                let d_str: String = r.get(1)?;
                let c_str: String = r.get(2)?;
                let cd: String = r.get(3)?;
                Ok((account_code, d_str, c_str, cd))
            })
            .map_err(|e| AppError::Storage(e.to_string()))?;

        for row in rows {
            let (account_code, d_str, c_str, cd) =
                row.map_err(|e| AppError::Storage(e.to_string()))?;
            if cutover_date.is_empty() {
                cutover_date = cd;
            }
            let debit = Money::from_decimal(Decimal::from_str(&d_str).unwrap_or(Decimal::ZERO));
            let credit = Money::from_decimal(Decimal::from_str(&c_str).unwrap_or(Decimal::ZERO));
            lines.push(OpeningBalanceLine {
                account_code,
                debit,
                credit,
            });
        }

        Ok(OpeningBalancesState {
            cutover_date,
            is_locked,
            lines,
        })
    }

    fn save_opening_balances(
        &self,
        company_id: CompanyId,
        cutover_date: &str,
        lines: &[OpeningBalanceLine],
    ) -> Result<(), AppError> {
        let posted_count: i64 = self
            .conn
            .query_row(
                "SELECT COUNT(1) FROM vouchers WHERE company_id = ?1 AND status = 'POSTED'",
                params![company_id.to_string()],
                |r| r.get(0),
            )
            .map_err(|e| AppError::Storage(e.to_string()))?;
        if posted_count > 0 {
            return Err(AppError::Validation(
                "opening balances are locked after posted vouchers exist".to_owned(),
            ));
        }
        for l in lines {
            self.conn
                .execute(
                    "INSERT INTO opening_balances (company_id, account_code, debit, credit, cutover_date)
                     VALUES (?1, ?2, ?3, ?4, ?5)
                     ON CONFLICT(company_id, account_code, cutover_date) DO UPDATE SET
                       debit = excluded.debit,
                       credit = excluded.credit",
                    params![
                        company_id.to_string(),
                        l.account_code,
                        l.debit.as_decimal().to_string(),
                        l.credit.as_decimal().to_string(),
                        cutover_date,
                    ],
                )
                .map_err(|e| AppError::Storage(e.to_string()))?;
        }
        Ok(())
    }

    fn read_b01_dn(&self, company_id: CompanyId) -> Result<B01DnSummary, AppError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT account_code, debit, credit
                 FROM opening_balances
                 WHERE company_id = ?1",
            )
            .map_err(|e| AppError::Storage(e.to_string()))?;
        let rows = stmt
            .query_map(params![company_id.to_string()], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                ))
            })
            .map_err(|e| AppError::Storage(e.to_string()))?;
        let mut assets = Decimal::ZERO;
        let mut liab_eq = Decimal::ZERO;
        for r in rows {
            let (acct, d_s, c_s) = r.map_err(|e| AppError::Storage(e.to_string()))?;
            let d = Money::parse_exact(&d_s)?.as_decimal();
            let c = Money::parse_exact(&c_s)?.as_decimal();
            if acct.starts_with('1') || acct.starts_with('2') {
                assets += d - c;
            } else if acct.starts_with('3') || acct.starts_with('4') {
                liab_eq += c - d;
            }
        }
        Ok(B01DnSummary {
            total_assets: Money::from_decimal(assets),
            total_liabilities_and_equity: Money::from_decimal(liab_eq),
        })
    }

    fn read_b02_dn(&self, _company_id: CompanyId) -> Result<B02DnSummary, AppError> {
        Ok(B02DnSummary {
            total_revenue: Money::from_decimal(Decimal::ZERO),
            total_expense: Money::from_decimal(Decimal::ZERO),
            net_profit: Money::from_decimal(Decimal::ZERO),
        })
    }

    fn read_b03_dn(&self, company_id: CompanyId) -> Result<B03DnSummary, AppError> {
        let cid = company_id.to_string();
        let conn = self.conn;

        let mut stmt = conn
            .prepare(
                "SELECT vl.debit, vl.credit
                 FROM voucher_lines vl
                 JOIN vouchers v ON v.id = vl.voucher_id
                 WHERE v.company_id = ?1
                   AND v.status = 'POSTED'
                   AND (vl.account_code LIKE '111%' OR vl.account_code LIKE '112%')",
            )
            .map_err(|e| AppError::Storage(e.to_string()))?;

        let mut inflow = Decimal::ZERO;
        let mut outflow = Decimal::ZERO;
        let rows = stmt
            .query_map(params![cid], |r| {
                let d: String = r.get(0)?;
                let c: String = r.get(1)?;
                Ok((d, c))
            })
            .map_err(|e| AppError::Storage(e.to_string()))?;

        for row in rows {
            let (d_str, c_str) = row.map_err(|e| AppError::Storage(e.to_string()))?;
            let d = Decimal::from_str(&d_str).unwrap_or(Decimal::ZERO);
            let c = Decimal::from_str(&c_str).unwrap_or(Decimal::ZERO);
            inflow += d;
            outflow += c;
        }

        let mut ob_stmt = conn
            .prepare(
                "SELECT debit, credit
                 FROM opening_balances
                 WHERE company_id = ?1
                   AND (account_code LIKE '111%' OR account_code LIKE '112%')",
            )
            .map_err(|e| AppError::Storage(e.to_string()))?;

        let mut opening = Decimal::ZERO;
        let ob_rows = ob_stmt
            .query_map(params![cid], |r| {
                let d: String = r.get(0)?;
                let c: String = r.get(1)?;
                Ok((d, c))
            })
            .map_err(|e| AppError::Storage(e.to_string()))?;

        for row in ob_rows {
            let (d_str, c_str) = row.map_err(|e| AppError::Storage(e.to_string()))?;
            let d = Decimal::from_str(&d_str).unwrap_or(Decimal::ZERO);
            let c = Decimal::from_str(&c_str).unwrap_or(Decimal::ZERO);
            opening += d - c;
        }

        let net = inflow - outflow;
        let closing = opening + net;
        Ok(B03DnSummary {
            operating_inflow: Money::from_decimal(inflow),
            operating_outflow: Money::from_decimal(outflow),
            net_cash_flow: Money::from_decimal(net),
            opening_cash: Money::from_decimal(opening),
            closing_cash: Money::from_decimal(closing),
        })
    }
}

//! SQLite repositories for `TAX` & `PAY` (`SPEC-TAX-001`, `SPEC-PAY-001`).

use app::AppError;
use app::tax_pay::{PayRepo, PayRun, TaxRepo, TaxReturn, TaxReturnStatus, TaxType};
use domain::ids::CompanyId;
use domain::money::Money;
use rusqlite::{Connection, OptionalExtension, params};

pub struct SqliteTaxPayRepo<'a> {
    pub conn: &'a Connection,
}

fn tax_type_str(t: TaxType) -> &'static str {
    match t {
        TaxType::Vat => "VAT",
        TaxType::Cit => "CIT",
    }
}

fn parse_tax_type(raw: &str) -> Result<TaxType, AppError> {
    match raw {
        "VAT" => Ok(TaxType::Vat),
        "CIT" => Ok(TaxType::Cit),
        other => Err(AppError::Storage(format!("unknown tax type: {other}"))),
    }
}

fn parse_return_status(raw: &str) -> Result<TaxReturnStatus, AppError> {
    match raw {
        "DRAFT" => Ok(TaxReturnStatus::Draft),
        "READY_TO_SIGN" => Ok(TaxReturnStatus::ReadyToSign),
        "FILED" => Ok(TaxReturnStatus::Filed),
        other => Err(AppError::Storage(format!("unknown tax status: {other}"))),
    }
}

impl TaxRepo for SqliteTaxPayRepo<'_> {
    fn upsert_return(
        &self,
        company_id: CompanyId,
        period_ym: &str,
        tax_type: TaxType,
        taxable_amount: Money,
        tax_payable: Money,
    ) -> Result<TaxReturn, AppError> {
        self.conn
            .execute(
                "INSERT INTO tax_returns (company_id, period_ym, tax_type, taxable_amount, tax_payable, status)
                 VALUES (?1, ?2, ?3, ?4, ?5, 'DRAFT')
                 ON CONFLICT(company_id, period_ym, tax_type) DO UPDATE SET
                   taxable_amount = excluded.taxable_amount,
                   tax_payable = excluded.tax_payable",
                params![
                    company_id.0.to_string(),
                    period_ym,
                    tax_type_str(tax_type),
                    taxable_amount.as_decimal().to_string(),
                    tax_payable.as_decimal().to_string(),
                ],
            )
            .map_err(|e| AppError::Storage(e.to_string()))?;

        let row = self
            .conn
            .query_row(
                "SELECT id, period_ym, tax_type, taxable_amount, tax_payable, status
                 FROM tax_returns
                 WHERE company_id = ?1 AND period_ym = ?2 AND tax_type = ?3",
                params![company_id.0.to_string(), period_ym, tax_type_str(tax_type)],
                |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, String>(4)?,
                        r.get::<_, String>(5)?,
                    ))
                },
            )
            .map_err(|e| AppError::Storage(e.to_string()))?;

        Ok(TaxReturn {
            id: row.0,
            company_id,
            period_ym: row.1,
            tax_type: parse_tax_type(&row.2)?,
            taxable_amount: Money::parse_exact(&row.3)?,
            tax_payable: Money::parse_exact(&row.4)?,
            status: parse_return_status(&row.5)?,
        })
    }

    fn mark_ready_to_sign(
        &self,
        company_id: CompanyId,
        return_id: i64,
    ) -> Result<TaxReturn, AppError> {
        let affected = self
            .conn
            .execute(
                "UPDATE tax_returns SET status = 'READY_TO_SIGN' WHERE company_id = ?1 AND id = ?2",
                params![company_id.0.to_string(), return_id],
            )
            .map_err(|e| AppError::Storage(e.to_string()))?;
        if affected == 0 {
            return Err(AppError::NotFound(format!(
                "tax return {return_id} not found"
            )));
        }
        let row = self
            .conn
            .query_row(
                "SELECT id, period_ym, tax_type, taxable_amount, tax_payable, status
                 FROM tax_returns
                 WHERE company_id = ?1 AND id = ?2",
                params![company_id.0.to_string(), return_id],
                |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, String>(4)?,
                        r.get::<_, String>(5)?,
                    ))
                },
            )
            .map_err(|e| AppError::Storage(e.to_string()))?;

        Ok(TaxReturn {
            id: row.0,
            company_id,
            period_ym: row.1,
            tax_type: parse_tax_type(&row.2)?,
            taxable_amount: Money::parse_exact(&row.3)?,
            tax_payable: Money::parse_exact(&row.4)?,
            status: parse_return_status(&row.5)?,
        })
    }
}

impl PayRepo for SqliteTaxPayRepo<'_> {
    fn upsert_pay_run(
        &self,
        company_id: CompanyId,
        period_ym: &str,
        gross_total: Money,
        employee_ins_total: Money,
        employer_ins_total: Money,
        pit_total: Money,
    ) -> Result<PayRun, AppError> {
        self.conn
            .execute(
                "INSERT INTO pay_runs
                 (company_id, period_ym, gross_total, employee_ins_total, employer_ins_total, pit_total, status)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'DRAFT')
                 ON CONFLICT(company_id, period_ym) DO UPDATE SET
                   gross_total = excluded.gross_total,
                   employee_ins_total = excluded.employee_ins_total,
                   employer_ins_total = excluded.employer_ins_total,
                   pit_total = excluded.pit_total",
                params![
                    company_id.0.to_string(),
                    period_ym,
                    gross_total.as_decimal().to_string(),
                    employee_ins_total.as_decimal().to_string(),
                    employer_ins_total.as_decimal().to_string(),
                    pit_total.as_decimal().to_string(),
                ],
            )
            .map_err(|e| AppError::Storage(e.to_string()))?;
        self.get_pay_run(company_id, period_ym)
    }

    fn get_pay_run(&self, company_id: CompanyId, period_ym: &str) -> Result<PayRun, AppError> {
        let row = self
            .conn
            .query_row(
                "SELECT id, period_ym, gross_total, employee_ins_total, employer_ins_total, pit_total
                 FROM pay_runs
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
                    ))
                },
            )
            .optional()
            .map_err(|e| AppError::Storage(e.to_string()))?
            .ok_or_else(|| AppError::NotFound(format!("pay run {period_ym} not found")))?;

        Ok(PayRun {
            id: row.0,
            company_id,
            period_ym: row.1,
            gross_total: Money::parse_exact(&row.2)?,
            employee_ins_total: Money::parse_exact(&row.3)?,
            employer_ins_total: Money::parse_exact(&row.4)?,
            pit_total: Money::parse_exact(&row.5)?,
        })
    }
}

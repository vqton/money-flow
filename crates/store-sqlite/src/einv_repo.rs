//! SQLite repository for `EINV` (`SPEC-EINV-001`).

use app::AppError;
use app::einv::{EInvRepo, EInvoice};
use domain::einv::EInvoiceStatus;
use domain::ids::CompanyId;
use domain::money::Money;
use rusqlite::{Connection, params};

pub struct SqliteEInvRepo<'a> {
    pub conn: &'a Connection,
}

fn parse_status(raw: &str) -> Result<EInvoiceStatus, AppError> {
    match raw {
        "DRAFT" => Ok(EInvoiceStatus::Draft),
        "ISSUED" => Ok(EInvoiceStatus::Issued),
        "ADJUSTED" => Ok(EInvoiceStatus::Adjusted),
        "CANCELLED" => Ok(EInvoiceStatus::Cancelled),
        other => Err(AppError::Storage(format!("unknown einv status: {other}"))),
    }
}

impl EInvRepo for SqliteEInvRepo<'_> {
    fn issue_invoice(
        &self,
        company_id: CompanyId,
        symbol: &str,
        invoice_no: &str,
        total_amount: Money,
        idempotency_key: &str,
    ) -> Result<EInvoice, AppError> {
        self.conn
            .execute(
                "INSERT INTO e_invoices (company_id, symbol, invoice_no, total_amount, idempotency_key, status)
                 VALUES (?1, ?2, ?3, ?4, ?5, 'ISSUED')
                 ON CONFLICT(company_id, idempotency_key) DO NOTHING",
                params![
                    company_id.0.to_string(),
                    symbol,
                    invoice_no,
                    total_amount.as_decimal().to_string(),
                    idempotency_key,
                ],
            )
            .map_err(|e| AppError::Storage(e.to_string()))?;

        let row = self
            .conn
            .query_row(
                "SELECT id, symbol, invoice_no, total_amount, idempotency_key, status
                 FROM e_invoices
                 WHERE company_id = ?1 AND idempotency_key = ?2",
                params![company_id.0.to_string(), idempotency_key],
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

        Ok(EInvoice {
            id: row.0,
            company_id,
            symbol: row.1,
            invoice_no: row.2,
            total_amount: Money::parse_exact(&row.3)?,
            idempotency_key: row.4,
            status: parse_status(&row.5)?,
        })
    }

    fn list_invoices(&self, company_id: CompanyId) -> Result<Vec<EInvoice>, AppError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, symbol, invoice_no, total_amount, idempotency_key, status
                 FROM e_invoices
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
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                ))
            })
            .map_err(|e| AppError::Storage(e.to_string()))?;
        let mut out = Vec::new();
        for r in rows {
            let row = r.map_err(|e| AppError::Storage(e.to_string()))?;
            out.push(EInvoice {
                id: row.0,
                company_id,
                symbol: row.1,
                invoice_no: row.2,
                total_amount: Money::parse_exact(&row.3)?,
                idempotency_key: row.4,
                status: parse_status(&row.5)?,
            });
        }
        Ok(out)
    }
}

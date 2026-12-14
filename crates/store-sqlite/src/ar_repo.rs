//! SQLite repository for Accounts Receivable (`SPEC-AR-001`).

use app::AppError;
use app::ar::{ArRepo, SalesInvoice, SalesInvoiceStatus};
use domain::ar::{Customer, RevenueRecognitionMode};
use domain::ids::CompanyId;
use domain::money::Money;
use rusqlite::{Connection, OptionalExtension, params};
use rust_decimal::Decimal;

/// SQLite-backed [`ArRepo`] operating on a client company connection.
pub struct SqliteArRepo<'a> {
    pub conn: &'a Connection,
}

fn parse_invoice_status(raw: &str) -> Result<SalesInvoiceStatus, AppError> {
    match raw {
        "DRAFT" => Ok(SalesInvoiceStatus::Draft),
        "POSTED" => Ok(SalesInvoiceStatus::Posted),
        "VOIDED" => Ok(SalesInvoiceStatus::Voided),
        other => Err(AppError::Storage(format!(
            "unknown invoice status: {other}"
        ))),
    }
}

fn invoice_status_str(status: SalesInvoiceStatus) -> &'static str {
    match status {
        SalesInvoiceStatus::Draft => "DRAFT",
        SalesInvoiceStatus::Posted => "POSTED",
        SalesInvoiceStatus::Voided => "VOIDED",
    }
}

fn parse_recognition_mode(raw: &str) -> Result<RevenueRecognitionMode, AppError> {
    match raw {
        "IMMEDIATE" => Ok(RevenueRecognitionMode::Immediate),
        "DEFERRED_3387" => Ok(RevenueRecognitionMode::Deferred3387),
        other => Err(AppError::Storage(format!(
            "unknown recognition mode: {other}"
        ))),
    }
}

fn recognition_mode_str(mode: RevenueRecognitionMode) -> &'static str {
    match mode {
        RevenueRecognitionMode::Immediate => "IMMEDIATE",
        RevenueRecognitionMode::Deferred3387 => "DEFERRED_3387",
    }
}

impl ArRepo for SqliteArRepo<'_> {
    fn create_customer(
        &self,
        company_id: CompanyId,
        tax_code: &str,
        name: &str,
        credit_limit: Money,
        payment_terms_days: i64,
    ) -> Result<Customer, AppError> {
        let limit_str = credit_limit.as_decimal().to_string();
        self.conn
            .execute(
                "INSERT INTO ar_customers (company_id, tax_code, name, credit_limit, payment_terms_days)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    company_id.0.to_string(),
                    tax_code,
                    name,
                    limit_str,
                    payment_terms_days,
                ],
            )
            .map_err(|e| AppError::Storage(e.to_string()))?;
        let id = self.conn.last_insert_rowid();
        Ok(Customer {
            id,
            company_id,
            tax_code: tax_code.to_string(),
            name: name.to_string(),
            credit_limit,
            payment_terms_days,
            active: true,
        })
    }

    fn list_customers(&self, company_id: CompanyId) -> Result<Vec<Customer>, AppError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, tax_code, name, credit_limit, payment_terms_days, active
                 FROM ar_customers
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
                    r.get::<_, i64>(5)?,
                ))
            })
            .map_err(|e| AppError::Storage(e.to_string()))?;
        let mut out = Vec::new();
        for r in rows {
            let row = r.map_err(|e| AppError::Storage(e.to_string()))?;
            out.push(Customer {
                id: row.0,
                company_id,
                tax_code: row.1,
                name: row.2,
                credit_limit: Money::parse_exact(&row.3)?,
                payment_terms_days: row.4,
                active: row.5 != 0,
            });
        }
        Ok(out)
    }

    fn get_customer(&self, company_id: CompanyId, customer_id: i64) -> Result<Customer, AppError> {
        let row = self
            .conn
            .query_row(
                "SELECT id, tax_code, name, credit_limit, payment_terms_days, active
                 FROM ar_customers
                 WHERE company_id = ?1 AND id = ?2",
                params![company_id.0.to_string(), customer_id],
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
            .ok_or_else(|| AppError::NotFound(format!("ar customer {customer_id} not found")))?;

        Ok(Customer {
            id: row.0,
            company_id,
            tax_code: row.1,
            name: row.2,
            credit_limit: Money::parse_exact(&row.3)?,
            payment_terms_days: row.4,
            active: row.5 != 0,
        })
    }

    fn customer_outstanding(
        &self,
        company_id: CompanyId,
        customer_id: i64,
    ) -> Result<Money, AppError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT outstanding_amount
                 FROM ar_sales_invoices
                 WHERE company_id = ?1 AND customer_id = ?2 AND status = 'POSTED'",
            )
            .map_err(|e| AppError::Storage(e.to_string()))?;
        let rows = stmt
            .query_map(params![company_id.0.to_string(), customer_id], |r| {
                r.get::<_, String>(0)
            })
            .map_err(|e| AppError::Storage(e.to_string()))?;
        let mut total = Decimal::ZERO;
        for r in rows {
            let amt_str = r.map_err(|e| AppError::Storage(e.to_string()))?;
            let m = Money::parse_exact(&amt_str)?;
            total = total
                .checked_add(m.as_decimal())
                .ok_or(domain::AccountingError::ArithmeticOverflow)?;
        }
        Ok(Money::from_decimal(total))
    }

    fn create_invoice_draft(
        &self,
        company_id: CompanyId,
        customer_id: i64,
        invoice_no: &str,
        total_amount: Money,
        due_date: &str,
        recognition_mode: RevenueRecognitionMode,
    ) -> Result<SalesInvoice, AppError> {
        let amt = total_amount.as_decimal().to_string();
        self.conn
            .execute(
                "INSERT INTO ar_sales_invoices
                 (company_id, customer_id, invoice_no, total_amount, outstanding_amount, due_date, recognition_mode, status)
                 VALUES (?1, ?2, ?3, ?4, ?4, ?5, ?6, 'DRAFT')",
                params![
                    company_id.0.to_string(),
                    customer_id,
                    invoice_no,
                    amt,
                    due_date,
                    recognition_mode_str(recognition_mode),
                ],
            )
            .map_err(|e| AppError::Storage(e.to_string()))?;
        let id = self.conn.last_insert_rowid();
        Ok(SalesInvoice {
            id,
            company_id,
            customer_id,
            invoice_no: invoice_no.to_string(),
            total_amount,
            outstanding_amount: total_amount,
            due_date: due_date.to_string(),
            recognition_mode,
            status: SalesInvoiceStatus::Draft,
        })
    }

    fn get_invoice(
        &self,
        company_id: CompanyId,
        invoice_id: i64,
    ) -> Result<SalesInvoice, AppError> {
        let row = self
            .conn
            .query_row(
                "SELECT id, customer_id, invoice_no, total_amount, outstanding_amount, due_date, recognition_mode, status
                 FROM ar_sales_invoices
                 WHERE company_id = ?1 AND id = ?2",
                params![company_id.0.to_string(), invoice_id],
                |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, i64>(1)?,
                        r.get::<_, String>(2)?,
                        r.get::<_, String>(3)?,
                        r.get::<_, String>(4)?,
                        r.get::<_, String>(5)?,
                        r.get::<_, String>(6)?,
                        r.get::<_, String>(7)?,
                    ))
                },
            )
            .optional()
            .map_err(|e| AppError::Storage(e.to_string()))?
            .ok_or_else(|| AppError::NotFound(format!("ar invoice {invoice_id} not found")))?;

        Ok(SalesInvoice {
            id: row.0,
            company_id,
            customer_id: row.1,
            invoice_no: row.2,
            total_amount: Money::parse_exact(&row.3)?,
            outstanding_amount: Money::parse_exact(&row.4)?,
            due_date: row.5,
            recognition_mode: parse_recognition_mode(&row.6)?,
            status: parse_invoice_status(&row.7)?,
        })
    }

    fn update_invoice_status(
        &self,
        company_id: CompanyId,
        invoice_id: i64,
        status: SalesInvoiceStatus,
    ) -> Result<SalesInvoice, AppError> {
        let affected = self
            .conn
            .execute(
                "UPDATE ar_sales_invoices SET status = ?1 WHERE company_id = ?2 AND id = ?3",
                params![
                    invoice_status_str(status),
                    company_id.0.to_string(),
                    invoice_id
                ],
            )
            .map_err(|e| AppError::Storage(e.to_string()))?;
        if affected == 0 {
            return Err(AppError::NotFound(format!(
                "ar invoice {invoice_id} not found"
            )));
        }
        self.get_invoice(company_id, invoice_id)
    }

    fn list_open_invoices(&self, company_id: CompanyId) -> Result<Vec<SalesInvoice>, AppError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, customer_id, invoice_no, total_amount, outstanding_amount, due_date, recognition_mode, status
                 FROM ar_sales_invoices
                 WHERE company_id = ?1 AND status = 'POSTED'
                 ORDER BY due_date ASC, id ASC",
            )
            .map_err(|e| AppError::Storage(e.to_string()))?;
        let rows = stmt
            .query_map(params![company_id.0.to_string()], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, String>(4)?,
                    r.get::<_, String>(5)?,
                    r.get::<_, String>(6)?,
                    r.get::<_, String>(7)?,
                ))
            })
            .map_err(|e| AppError::Storage(e.to_string()))?;
        let mut out = Vec::new();
        for r in rows {
            let row = r.map_err(|e| AppError::Storage(e.to_string()))?;
            out.push(SalesInvoice {
                id: row.0,
                company_id,
                customer_id: row.1,
                invoice_no: row.2,
                total_amount: Money::parse_exact(&row.3)?,
                outstanding_amount: Money::parse_exact(&row.4)?,
                due_date: row.5,
                recognition_mode: parse_recognition_mode(&row.6)?,
                status: parse_invoice_status(&row.7)?,
            });
        }
        Ok(out)
    }
}

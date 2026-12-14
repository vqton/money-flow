//! SQLite repository for Accounts Payable (`SPEC-AP-001`).

use app::AppError;
use app::ap::{ApRepo, VendorBill, VendorBillStatus};
use domain::ap::Supplier;
use domain::ids::CompanyId;
use domain::money::Money;
use rusqlite::{Connection, OptionalExtension, params};

/// SQLite-backed [`ApRepo`] operating on a client company connection.
pub struct SqliteApRepo<'a> {
    pub conn: &'a Connection,
}

fn parse_bill_status(raw: &str) -> Result<VendorBillStatus, AppError> {
    match raw {
        "DRAFT" => Ok(VendorBillStatus::Draft),
        "POSTED" => Ok(VendorBillStatus::Posted),
        "VOIDED" => Ok(VendorBillStatus::Voided),
        other => Err(AppError::Storage(format!("unknown bill status: {other}"))),
    }
}

fn bill_status_str(status: VendorBillStatus) -> &'static str {
    match status {
        VendorBillStatus::Draft => "DRAFT",
        VendorBillStatus::Posted => "POSTED",
        VendorBillStatus::Voided => "VOIDED",
    }
}

impl ApRepo for SqliteApRepo<'_> {
    fn create_supplier(
        &self,
        company_id: CompanyId,
        tax_code: &str,
        name: &str,
        is_foreign: bool,
        is_related_party: bool,
    ) -> Result<Supplier, AppError> {
        self.conn
            .execute(
                "INSERT INTO ap_suppliers (company_id, tax_code, name, is_foreign, is_related_party)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    company_id.0.to_string(),
                    tax_code,
                    name,
                    i64::from(is_foreign),
                    i64::from(is_related_party),
                ],
            )
            .map_err(|e| AppError::Storage(e.to_string()))?;
        let id = self.conn.last_insert_rowid();
        Ok(Supplier {
            id,
            company_id,
            tax_code: tax_code.to_string(),
            name: name.to_string(),
            is_foreign,
            is_related_party,
            active: true,
        })
    }

    fn list_suppliers(&self, company_id: CompanyId) -> Result<Vec<Supplier>, AppError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, tax_code, name, is_foreign, is_related_party, active
                 FROM ap_suppliers
                 WHERE company_id = ?1
                 ORDER BY id ASC",
            )
            .map_err(|e| AppError::Storage(e.to_string()))?;
        let rows = stmt
            .query_map(params![company_id.0.to_string()], |row| {
                Ok(Supplier {
                    id: row.get(0)?,
                    company_id,
                    tax_code: row.get(1)?,
                    name: row.get(2)?,
                    is_foreign: row.get::<_, i64>(3)? != 0,
                    is_related_party: row.get::<_, i64>(4)? != 0,
                    active: row.get::<_, i64>(5)? != 0,
                })
            })
            .map_err(|e| AppError::Storage(e.to_string()))?;
        let mut out = Vec::new();
        for r in rows {
            out.push(r.map_err(|e| AppError::Storage(e.to_string()))?);
        }
        Ok(out)
    }

    fn create_bill_draft(
        &self,
        company_id: CompanyId,
        supplier_id: i64,
        bill_no: &str,
        total_amount: Money,
        due_date: &str,
    ) -> Result<VendorBill, AppError> {
        let amt = total_amount.as_decimal().to_string();
        self.conn
            .execute(
                "INSERT INTO ap_vendor_bills
                 (company_id, supplier_id, bill_no, total_amount, outstanding_amount, due_date, status)
                 VALUES (?1, ?2, ?3, ?4, ?4, ?5, 'DRAFT')",
                params![company_id.0.to_string(), supplier_id, bill_no, amt, due_date],
            )
            .map_err(|e| AppError::Storage(e.to_string()))?;
        let id = self.conn.last_insert_rowid();
        Ok(VendorBill {
            id,
            company_id,
            supplier_id,
            bill_no: bill_no.to_string(),
            total_amount,
            outstanding_amount: total_amount,
            due_date: due_date.to_string(),
            status: VendorBillStatus::Draft,
        })
    }

    fn get_bill(&self, company_id: CompanyId, bill_id: i64) -> Result<VendorBill, AppError> {
        let row = self
            .conn
            .query_row(
                "SELECT id, supplier_id, bill_no, total_amount, outstanding_amount, due_date, status
                 FROM ap_vendor_bills
                 WHERE company_id = ?1 AND id = ?2",
                params![company_id.0.to_string(), bill_id],
                |r| {
                    Ok((
                        r.get::<_, i64>(0)?,
                        r.get::<_, i64>(1)?,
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
            .ok_or_else(|| AppError::NotFound(format!("ap bill {bill_id} not found")))?;

        Ok(VendorBill {
            id: row.0,
            company_id,
            supplier_id: row.1,
            bill_no: row.2,
            total_amount: Money::parse_exact(&row.3)?,
            outstanding_amount: Money::parse_exact(&row.4)?,
            due_date: row.5,
            status: parse_bill_status(&row.6)?,
        })
    }

    fn update_bill_status(
        &self,
        company_id: CompanyId,
        bill_id: i64,
        status: VendorBillStatus,
    ) -> Result<VendorBill, AppError> {
        let affected = self
            .conn
            .execute(
                "UPDATE ap_vendor_bills SET status = ?1 WHERE company_id = ?2 AND id = ?3",
                params![bill_status_str(status), company_id.0.to_string(), bill_id],
            )
            .map_err(|e| AppError::Storage(e.to_string()))?;
        if affected == 0 {
            return Err(AppError::NotFound(format!("ap bill {bill_id} not found")));
        }
        self.get_bill(company_id, bill_id)
    }

    fn list_open_bills(&self, company_id: CompanyId) -> Result<Vec<VendorBill>, AppError> {
        let mut stmt = self
            .conn
            .prepare(
                "SELECT id, supplier_id, bill_no, total_amount, outstanding_amount, due_date, status
                 FROM ap_vendor_bills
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
                ))
            })
            .map_err(|e| AppError::Storage(e.to_string()))?;
        let mut out = Vec::new();
        for r in rows {
            let row = r.map_err(|e| AppError::Storage(e.to_string()))?;
            out.push(VendorBill {
                id: row.0,
                company_id,
                supplier_id: row.1,
                bill_no: row.2,
                total_amount: Money::parse_exact(&row.3)?,
                outstanding_amount: Money::parse_exact(&row.4)?,
                due_date: row.5,
                status: parse_bill_status(&row.6)?,
            });
        }
        Ok(out)
    }
}

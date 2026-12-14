//! SQLite repository for Bank Reconciliation (`bank_statement_lines`).

use std::sync::Arc;

use app::ports::Clock;
use rusqlite::{OptionalExtension, params};

use crate::StoreError;
use crate::audit::append_audit_in_tx;
use crate::pool::ClientPool;

/// Bank statement line DTO.
#[derive(Debug, Clone)]
pub struct BankStatementLineDto {
    /// Line UUID.
    pub id: String,
    /// Transaction date (`YYYY-MM-DD`).
    pub tx_date: String,
    /// Description.
    pub description: String,
    /// Signed decimal amount as `TEXT` (negative for debit/outflow, positive for credit/inflow).
    pub amount: String,
    /// Whether matched (`true` = `MATCHED`, `false` = `UNMATCHED`).
    pub matched: bool,
}

/// Input row for importing bank statement lines.
#[derive(Debug, Clone)]
pub struct ImportBankLineInput {
    /// Transaction date (`YYYY-MM-DD`).
    pub tx_date: String,
    /// Description.
    pub description: String,
    /// Signed decimal amount as string.
    pub amount: String,
}

/// SQLite-backed repository for Bank Reconciliation.
pub struct SqliteBankReconcileRepo {
    pool: Arc<ClientPool>,
    clock: Arc<dyn Clock>,
}

impl SqliteBankReconcileRepo {
    /// Creates a new [`SqliteBankReconcileRepo`].
    #[must_use]
    pub fn new(pool: Arc<ClientPool>, clock: Arc<dyn Clock>) -> Self {
        Self { pool, clock }
    }

    /// Lists bank statement lines for `company_id`.
    pub fn list_lines(&self, company_id: &str) -> Result<Vec<BankStatementLineDto>, StoreError> {
        let reader = self.pool.reader(company_id)?;
        let conn = reader.lock().map_err(|_| StoreError::WriterClosed)?;
        let mut stmt = conn.prepare(
            "SELECT id, tx_date, description, is_credit, amount, status
             FROM bank_statement_lines
             WHERE company_id = ?1
             ORDER BY tx_date DESC, id DESC",
        )?;
        let rows = stmt
            .query_map(params![company_id], |r| {
                let is_credit: i64 = r.get(3)?;
                let raw_amt: String = r.get(4)?;
                let status: String = r.get(5)?;
                let signed_amt = if is_credit == 0 && !raw_amt.starts_with('-') {
                    format!("-{raw_amt}")
                } else {
                    raw_amt
                };
                Ok(BankStatementLineDto {
                    id: r.get(0)?,
                    tx_date: r.get(1)?,
                    description: r.get(2)?,
                    amount: signed_amt,
                    matched: status == "MATCHED",
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Imports bank statement lines inside `BEGIN IMMEDIATE` and writes an atomic audit log.
    pub fn import_lines(
        &self,
        company_id: &str,
        actor: &str,
        lines: Vec<ImportBankLineInput>,
    ) -> Result<usize, StoreError> {
        let cid = company_id.to_owned();
        let act = actor.to_owned();
        let now = self.clock.now_rfc3339();
        let count = lines.len();
        let writer = self.pool.writer(&cid)?;
        writer.write_immediate(move |tx| {
            let bank_account_id: String = match tx
                .query_row(
                    "SELECT id FROM bank_accounts WHERE company_id = ?1 LIMIT 1",
                    params![cid],
                    |r| r.get(0),
                )
                .optional()?
            {
                Some(id) => id,
                None => {
                    let default_id = format!("ba-default-{cid}");
                    tx.execute(
                        "INSERT INTO bank_accounts (id, company_id, account_number, bank_name, gl_account_code, currency, is_active, created_at)
                         VALUES (?1, ?2, '0000000000', 'Default Bank (1121)', '1121', 'VND', 1, ?3)",
                        params![default_id, cid, now],
                    )?;
                    default_id
                }
            };

            for line in lines {
                let parsed: rust_decimal::Decimal = line
                    .amount
                    .trim()
                    .parse()
                    .map_err(|_| StoreError::WriterClosed)?;
                let is_credit = if parsed.is_sign_negative() { 0_i64 } else { 1_i64 };
                let abs_amt = parsed.abs().to_string();
                let line_id = uuid::Uuid::new_v4().to_string();
                tx.execute(
                    "INSERT INTO bank_statement_lines (id, company_id, bank_account_id, tx_date, is_credit, amount, description, status, imported_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'UNMATCHED', ?8)",
                    params![
                        line_id,
                        cid,
                        bank_account_id,
                        line.tx_date,
                        is_credit,
                        abs_amt,
                        line.description,
                        now
                    ],
                )?;
            }

            append_audit_in_tx(
                tx,
                &uuid::Uuid::new_v4().to_string(),
                Some(&cid),
                &act,
                "BANK_STATEMENT_IMPORT",
                "bank_statement_lines",
                &cid,
                &format!("imported {count} lines"),
                &now,
            )?;
            Ok(count)
        })
    }

    /// Toggles a bank statement line between `MATCHED` and `UNMATCHED` with an atomic audit log.
    pub fn toggle_line(
        &self,
        company_id: &str,
        actor: &str,
        line_id: &str,
    ) -> Result<bool, StoreError> {
        let cid = company_id.to_owned();
        let act = actor.to_owned();
        let lid = line_id.to_owned();
        let now = self.clock.now_rfc3339();
        let writer = self.pool.writer(&cid)?;
        writer.write_immediate(move |tx| {
            let current: String = tx.query_row(
                "SELECT status FROM bank_statement_lines WHERE company_id = ?1 AND id = ?2",
                params![cid, lid],
                |r| r.get(0),
            )?;
            let next = if current == "MATCHED" {
                "UNMATCHED"
            } else {
                "MATCHED"
            };
            tx.execute(
                "UPDATE bank_statement_lines SET status = ?1 WHERE company_id = ?2 AND id = ?3",
                params![next, cid, lid],
            )?;
            append_audit_in_tx(
                tx,
                &uuid::Uuid::new_v4().to_string(),
                Some(&cid),
                &act,
                "BANK_RECONCILE_MATCH",
                "bank_statement_lines",
                &lid,
                next,
                &now,
            )?;
            Ok(next == "MATCHED")
        })
    }
}

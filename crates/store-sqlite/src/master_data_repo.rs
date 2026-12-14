//! SQLite repository for Master Data (`accounts`, `partners`, `inv_items`).

use std::sync::Arc;

use app::ports::Clock;
use rusqlite::params;

use crate::StoreError;
use crate::pool::ClientPool;

/// Master data row (`code` + `name`).
#[derive(Debug, Clone)]
pub struct MasterDataItem {
    /// Unique business code.
    pub code: String,
    /// Display name.
    pub name: String,
}

/// SQLite-backed repository for Master Data.
pub struct SqliteMasterDataRepo {
    pool: Arc<ClientPool>,
    clock: Arc<dyn Clock>,
}

impl SqliteMasterDataRepo {
    /// Creates a new [`SqliteMasterDataRepo`].
    #[must_use]
    pub fn new(pool: Arc<ClientPool>, clock: Arc<dyn Clock>) -> Self {
        Self { pool, clock }
    }

    /// Lists chart of accounts entries for `company_id`.
    pub fn list_coa(&self, company_id: &str) -> Result<Vec<MasterDataItem>, StoreError> {
        let reader = self.pool.reader(company_id)?;
        let conn = reader.lock().map_err(|_| StoreError::WriterClosed)?;
        let mut stmt = conn
            .prepare("SELECT code, name FROM accounts WHERE company_id = ?1 ORDER BY code ASC")?;
        let rows = stmt
            .query_map(params![company_id], |r| {
                Ok(MasterDataItem {
                    code: r.get(0)?,
                    name: r.get(1)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Inserts or updates a chart of accounts entry for `company_id`.
    pub fn upsert_coa(
        &self,
        company_id: &str,
        code: &str,
        name: &str,
    ) -> Result<MasterDataItem, StoreError> {
        let cid = company_id.to_owned();
        let c = code.trim().to_owned();
        let n = name.trim().to_owned();
        let nb =
            if c.starts_with('3') || c.starts_with('4') || c.starts_with('5') || c.starts_with('7')
            {
                "Credit"
            } else {
                "Debit"
            };
        let writer = self.pool.writer(&cid)?;
        let res_code = c.clone();
        let res_name = n.clone();
        writer.write_immediate(move |tx| {
            tx.execute(
                "INSERT INTO accounts (company_id, code, name, normal_balance)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(company_id, code) DO UPDATE SET name = excluded.name",
                params![cid, c, n, nb],
            )?;
            Ok(())
        })?;
        Ok(MasterDataItem {
            code: res_code,
            name: res_name,
        })
    }

    /// Lists partners (customers/suppliers) for `company_id`.
    pub fn list_partners(&self, company_id: &str) -> Result<Vec<MasterDataItem>, StoreError> {
        let reader = self.pool.reader(company_id)?;
        let conn = reader.lock().map_err(|_| StoreError::WriterClosed)?;
        let mut stmt = conn
            .prepare("SELECT code, name FROM partners WHERE company_id = ?1 ORDER BY code ASC")?;
        let rows = stmt
            .query_map(params![company_id], |r| {
                Ok(MasterDataItem {
                    code: r.get(0)?,
                    name: r.get(1)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Inserts or updates a partner for `company_id`.
    pub fn upsert_partner(
        &self,
        company_id: &str,
        code: &str,
        name: &str,
    ) -> Result<MasterDataItem, StoreError> {
        let cid = company_id.to_owned();
        let c = code.trim().to_owned();
        let n = name.trim().to_owned();
        let now = self.clock.now_rfc3339();
        let writer = self.pool.writer(&cid)?;
        let res_code = c.clone();
        let res_name = n.clone();
        writer.write_immediate(move |tx| {
            tx.execute(
                "INSERT INTO partners (company_id, code, name, kind, created_at)
                 VALUES (?1, ?2, ?3, 'BOTH', ?4)
                 ON CONFLICT(company_id, code) DO UPDATE SET name = excluded.name",
                params![cid, c, n, now],
            )?;
            Ok(())
        })?;
        Ok(MasterDataItem {
            code: res_code,
            name: res_name,
        })
    }

    /// Lists inventory items for `company_id`.
    pub fn list_items(&self, company_id: &str) -> Result<Vec<MasterDataItem>, StoreError> {
        let reader = self.pool.reader(company_id)?;
        let conn = reader.lock().map_err(|_| StoreError::WriterClosed)?;
        let mut stmt = conn.prepare(
            "SELECT sku, name FROM inv_items WHERE company_id = ?1 AND active = 1 ORDER BY sku ASC",
        )?;
        let rows = stmt
            .query_map(params![company_id], |r| {
                Ok(MasterDataItem {
                    code: r.get(0)?,
                    name: r.get(1)?,
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Inserts or updates an inventory item for `company_id`.
    pub fn upsert_item(
        &self,
        company_id: &str,
        code: &str,
        name: &str,
    ) -> Result<MasterDataItem, StoreError> {
        let cid = company_id.to_owned();
        let c = code.trim().to_owned();
        let n = name.trim().to_owned();
        let writer = self.pool.writer(&cid)?;
        let res_code = c.clone();
        let res_name = n.clone();
        writer.write_immediate(move |tx| {
            tx.execute(
                "INSERT INTO inv_items (company_id, sku, name)
                 VALUES (?1, ?2, ?3)
                 ON CONFLICT(company_id, sku) DO UPDATE SET name = excluded.name",
                params![cid, c, n],
            )?;
            Ok(())
        })?;
        Ok(MasterDataItem {
            code: res_code,
            name: res_name,
        })
    }
}

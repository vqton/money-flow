//! SQLite repository for Master Data (`accounts`, `partners`, `inv_items`).

use std::sync::Arc;

use app::ports::Clock;
use rusqlite::params;

use crate::StoreError;
use crate::pool::ClientPool;

/// Master data row (`code` + `name` + `is_active` + `details`).
#[derive(Debug, Clone)]
pub struct MasterDataItem {
    /// Unique business code.
    pub code: String,
    /// Display name.
    pub name: String,
    /// Active flag (`false` = soft-deactivated).
    pub is_active: bool,
    /// Kind-specific attributes.
    pub details: serde_json::Value,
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
        let mut stmt = conn.prepare(
            "SELECT code, name, is_active FROM accounts WHERE company_id = ?1 ORDER BY code ASC",
        )?;
        let rows = stmt
            .query_map(params![company_id], |r| {
                Ok(MasterDataItem {
                    code: r.get(0)?,
                    name: r.get(1)?,
                    is_active: r.get::<_, i64>(2).unwrap_or(1) != 0,
                    details: serde_json::json!({}),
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
            is_active: true,
            details: serde_json::json!({}),
        })
    }

    /// Lists partners (customers/suppliers) for `company_id`.
    pub fn list_partners(&self, company_id: &str) -> Result<Vec<MasterDataItem>, StoreError> {
        let reader = self.pool.reader(company_id)?;
        let conn = reader.lock().map_err(|_| StoreError::WriterClosed)?;
        let mut stmt = conn.prepare(
            "SELECT code, name, is_active, partner_type, tax_code, address, email, phone, bank_account, credit_limit, payment_term_days
             FROM partners WHERE company_id = ?1 ORDER BY code ASC",
        )?;
        let rows = stmt
            .query_map(params![company_id], |r| {
                Ok(MasterDataItem {
                    code: r.get(0)?,
                    name: r.get(1)?,
                    is_active: r.get::<_, i64>(2).unwrap_or(1) != 0,
                    details: serde_json::json!({
                        "partner_type": r.get::<_, String>(3).unwrap_or_else(|_| "CUSTOMER".to_owned()),
                        "tax_code": r.get::<_, String>(4).unwrap_or_default(),
                        "address": r.get::<_, String>(5).unwrap_or_default(),
                        "email": r.get::<_, String>(6).unwrap_or_default(),
                        "phone": r.get::<_, String>(7).unwrap_or_default(),
                        "bank_account": r.get::<_, String>(8).unwrap_or_default(),
                        "credit_limit": r.get::<_, String>(9).unwrap_or_else(|_| "0".to_owned()),
                        "payment_term_days": r.get::<_, i64>(10).unwrap_or(30),
                    }),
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
        details: &serde_json::Value,
    ) -> Result<MasterDataItem, StoreError> {
        let cid = company_id.to_owned();
        let c = code.trim().to_owned();
        let n = name.trim().to_owned();
        let partner_type = details
            .get("partner_type")
            .and_then(|v| v.as_str())
            .unwrap_or("CUSTOMER")
            .to_owned();
        let tax_code = details
            .get("tax_code")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned();
        let address = details
            .get("address")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned();
        let email = details
            .get("email")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned();
        let phone = details
            .get("phone")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned();
        let bank_account = details
            .get("bank_account")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned();
        let credit_limit = details
            .get("credit_limit")
            .and_then(|v| v.as_str())
            .unwrap_or("0")
            .to_owned();
        let payment_term_days = details
            .get("payment_term_days")
            .and_then(|v| v.as_i64())
            .unwrap_or(30);
        let now = self.clock.now_rfc3339();
        let writer = self.pool.writer(&cid)?;
        let res_code = c.clone();
        let res_name = n.clone();
        let res_details = details.clone();
        writer.write_immediate(move |tx| {
            tx.execute(
                "INSERT INTO partners (company_id, code, name, kind, created_at, partner_type, tax_code, address, email, phone, bank_account, credit_limit, payment_term_days)
                 VALUES (?1, ?2, ?3, 'BOTH', ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
                 ON CONFLICT(company_id, code) DO UPDATE SET
                   name = excluded.name,
                   partner_type = excluded.partner_type,
                   tax_code = excluded.tax_code,
                   address = excluded.address,
                   email = excluded.email,
                   phone = excluded.phone,
                   bank_account = excluded.bank_account,
                   credit_limit = excluded.credit_limit,
                   payment_term_days = excluded.payment_term_days",
                params![cid, c, n, now, partner_type, tax_code, address, email, phone, bank_account, credit_limit, payment_term_days],
            )?;
            Ok(())
        })?;
        Ok(MasterDataItem {
            code: res_code,
            name: res_name,
            is_active: true,
            details: res_details,
        })
    }

    /// Lists inventory items for `company_id`.
    pub fn list_items(&self, company_id: &str) -> Result<Vec<MasterDataItem>, StoreError> {
        let reader = self.pool.reader(company_id)?;
        let conn = reader.lock().map_err(|_| StoreError::WriterClosed)?;
        let mut stmt = conn.prepare(
            "SELECT sku, name, is_active, item_type, unit, vat_rate, inventory_account, revenue_account, cogs_account
             FROM inv_items WHERE company_id = ?1 ORDER BY sku ASC",
        )?;
        let rows = stmt
            .query_map(params![company_id], |r| {
                Ok(MasterDataItem {
                    code: r.get(0)?,
                    name: r.get(1)?,
                    is_active: r.get::<_, i64>(2).unwrap_or(1) != 0,
                    details: serde_json::json!({
                        "item_type": r.get::<_, String>(3).unwrap_or_else(|_| "GOODS".to_owned()),
                        "unit": r.get::<_, String>(4).unwrap_or_else(|_| "Cái".to_owned()),
                        "vat_rate": r.get::<_, String>(5).unwrap_or_else(|_| "10".to_owned()),
                        "inventory_account": r.get::<_, String>(6).unwrap_or_else(|_| "156".to_owned()),
                        "revenue_account": r.get::<_, String>(7).unwrap_or_else(|_| "511".to_owned()),
                        "cogs_account": r.get::<_, String>(8).unwrap_or_else(|_| "632".to_owned()),
                    }),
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
        details: &serde_json::Value,
    ) -> Result<MasterDataItem, StoreError> {
        let cid = company_id.to_owned();
        let c = code.trim().to_owned();
        let n = name.trim().to_owned();
        let item_type = details
            .get("item_type")
            .and_then(|v| v.as_str())
            .unwrap_or("GOODS")
            .to_owned();
        let unit = details
            .get("unit")
            .and_then(|v| v.as_str())
            .unwrap_or("Cái")
            .to_owned();
        let vat_rate = details
            .get("vat_rate")
            .and_then(|v| v.as_str())
            .unwrap_or("10")
            .to_owned();
        let inv_acc = details
            .get("inventory_account")
            .and_then(|v| v.as_str())
            .unwrap_or("156")
            .to_owned();
        let rev_acc = details
            .get("revenue_account")
            .and_then(|v| v.as_str())
            .unwrap_or("511")
            .to_owned();
        let cogs_acc = details
            .get("cogs_account")
            .and_then(|v| v.as_str())
            .unwrap_or("632")
            .to_owned();
        let writer = self.pool.writer(&cid)?;
        let res_code = c.clone();
        let res_name = n.clone();
        let res_details = details.clone();
        writer.write_immediate(move |tx| {
            tx.execute(
                "INSERT INTO inv_items (company_id, sku, name, item_type, unit, vat_rate, inventory_account, revenue_account, cogs_account)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
                 ON CONFLICT(company_id, sku) DO UPDATE SET
                   name = excluded.name,
                   item_type = excluded.item_type,
                   unit = excluded.unit,
                   vat_rate = excluded.vat_rate,
                   inventory_account = excluded.inventory_account,
                   revenue_account = excluded.revenue_account,
                   cogs_account = excluded.cogs_account",
                params![cid, c, n, item_type, unit, vat_rate, inv_acc, rev_acc, cogs_acc],
            )?;
            Ok(())
        })?;
        Ok(MasterDataItem {
            code: res_code,
            name: res_name,
            is_active: true,
            details: res_details,
        })
    }

    /// Lists bank accounts for `company_id`.
    pub fn list_bank_accounts(&self, company_id: &str) -> Result<Vec<MasterDataItem>, StoreError> {
        let reader = self.pool.reader(company_id)?;
        let conn = reader.lock().map_err(|_| StoreError::WriterClosed)?;
        let mut stmt = conn.prepare(
            "SELECT code, name, is_active, account_number, bank_name, branch, currency
             FROM bank_accounts WHERE company_id = ?1 ORDER BY code ASC",
        )?;
        let rows = stmt
            .query_map(params![company_id], |r| {
                Ok(MasterDataItem {
                    code: r.get(0)?,
                    name: r.get(1)?,
                    is_active: r.get::<_, i64>(2).unwrap_or(1) != 0,
                    details: serde_json::json!({
                        "account_number": r.get::<_, String>(3).unwrap_or_default(),
                        "bank_name": r.get::<_, String>(4).unwrap_or_default(),
                        "branch": r.get::<_, String>(5).unwrap_or_default(),
                        "currency": r.get::<_, String>(6).unwrap_or_else(|_| "VND".to_owned()),
                    }),
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Inserts or updates a bank account for `company_id`.
    pub fn upsert_bank_account(
        &self,
        company_id: &str,
        code: &str,
        name: &str,
        details: &serde_json::Value,
    ) -> Result<MasterDataItem, StoreError> {
        let cid = company_id.to_owned();
        let c = code.trim().to_owned();
        let n = name.trim().to_owned();
        let account_number = details
            .get("account_number")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned();
        let bank_name = details
            .get("bank_name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned();
        let branch = details
            .get("branch")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_owned();
        let currency = details
            .get("currency")
            .and_then(|v| v.as_str())
            .unwrap_or("VND")
            .to_owned();
        let writer = self.pool.writer(&cid)?;
        let res_code = c.clone();
        let res_name = n.clone();
        let res_details = details.clone();
        writer.write_immediate(move |tx| {
            tx.execute(
                "INSERT INTO bank_accounts (company_id, code, name, account_number, bank_name, branch, currency)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT(company_id, code) DO UPDATE SET
                   name = excluded.name,
                   account_number = excluded.account_number,
                   bank_name = excluded.bank_name,
                   branch = excluded.branch,
                   currency = excluded.currency",
                params![cid, c, n, account_number, bank_name, branch, currency],
            )?;
            Ok(())
        })?;
        Ok(MasterDataItem {
            code: res_code,
            name: res_name,
            is_active: true,
            details: res_details,
        })
    }

    /// Lists assets (TSCĐ/CCDC/THCP) for `company_id`.
    pub fn list_assets(&self, company_id: &str) -> Result<Vec<MasterDataItem>, StoreError> {
        let reader = self.pool.reader(company_id)?;
        let conn = reader.lock().map_err(|_| StoreError::WriterClosed)?;
        let mut stmt = conn.prepare(
            "SELECT code, name, is_active, asset_type, original_cost, useful_life_months, depreciation_account, expense_account
             FROM assets WHERE company_id = ?1 ORDER BY code ASC",
        )?;
        let rows = stmt
            .query_map(params![company_id], |r| {
                Ok(MasterDataItem {
                    code: r.get(0)?,
                    name: r.get(1)?,
                    is_active: r.get::<_, i64>(2).unwrap_or(1) != 0,
                    details: serde_json::json!({
                        "asset_type": r.get::<_, String>(3).unwrap_or_else(|_| "TSCD".to_owned()),
                        "original_cost": r.get::<_, String>(4).unwrap_or_else(|_| "0".to_owned()),
                        "useful_life_months": r.get::<_, i64>(5).unwrap_or(12),
                        "depreciation_account": r.get::<_, String>(6).unwrap_or_else(|_| "214".to_owned()),
                        "expense_account": r.get::<_, String>(7).unwrap_or_else(|_| "642".to_owned()),
                    }),
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Inserts or updates an asset for `company_id`.
    pub fn upsert_asset(
        &self,
        company_id: &str,
        code: &str,
        name: &str,
        details: &serde_json::Value,
    ) -> Result<MasterDataItem, StoreError> {
        let cid = company_id.to_owned();
        let c = code.trim().to_owned();
        let n = name.trim().to_owned();
        let asset_type = details
            .get("asset_type")
            .and_then(|v| v.as_str())
            .unwrap_or("TSCD")
            .to_owned();
        let original_cost = details
            .get("original_cost")
            .and_then(|v| v.as_str())
            .unwrap_or("0")
            .to_owned();
        let useful_life_months = details
            .get("useful_life_months")
            .and_then(|v| v.as_i64())
            .unwrap_or(12);
        let depreciation_account = details
            .get("depreciation_account")
            .and_then(|v| v.as_str())
            .unwrap_or("214")
            .to_owned();
        let expense_account = details
            .get("expense_account")
            .and_then(|v| v.as_str())
            .unwrap_or("642")
            .to_owned();
        let writer = self.pool.writer(&cid)?;
        let res_code = c.clone();
        let res_name = n.clone();
        let res_details = details.clone();
        writer.write_immediate(move |tx| {
            tx.execute(
                "INSERT INTO assets (company_id, code, name, asset_type, original_cost, useful_life_months, depreciation_account, expense_account)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
                 ON CONFLICT(company_id, code) DO UPDATE SET
                   name = excluded.name,
                   asset_type = excluded.asset_type,
                   original_cost = excluded.original_cost,
                   useful_life_months = excluded.useful_life_months,
                   depreciation_account = excluded.depreciation_account,
                   expense_account = excluded.expense_account",
                params![cid, c, n, asset_type, original_cost, useful_life_months, depreciation_account, expense_account],
            )?;
            Ok(())
        })?;
        Ok(MasterDataItem {
            code: res_code,
            name: res_name,
            is_active: true,
            details: res_details,
        })
    }

    /// Lists currencies for `company_id`.
    pub fn list_currencies(&self, company_id: &str) -> Result<Vec<MasterDataItem>, StoreError> {
        let reader = self.pool.reader(company_id)?;
        let conn = reader.lock().map_err(|_| StoreError::WriterClosed)?;
        let mut stmt = conn.prepare(
            "SELECT code, name, is_active, exchange_rate, is_functional
             FROM currencies WHERE company_id = ?1 ORDER BY is_functional DESC, code ASC",
        )?;
        let rows = stmt
            .query_map(params![company_id], |r| {
                Ok(MasterDataItem {
                    code: r.get(0)?,
                    name: r.get(1)?,
                    is_active: r.get::<_, i64>(2).unwrap_or(1) != 0,
                    details: serde_json::json!({
                        "exchange_rate": r.get::<_, String>(3).unwrap_or_else(|_| "1".to_owned()),
                        "is_functional": r.get::<_, i64>(4).unwrap_or(0) != 0,
                    }),
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Inserts or updates a currency for `company_id`.
    pub fn upsert_currency(
        &self,
        company_id: &str,
        code: &str,
        name: &str,
        details: &serde_json::Value,
    ) -> Result<MasterDataItem, StoreError> {
        let cid = company_id.to_owned();
        let c = code.trim().to_uppercase();
        let n = name.trim().to_owned();
        let exchange_rate = details
            .get("exchange_rate")
            .and_then(|v| v.as_str())
            .unwrap_or("1")
            .to_owned();
        let is_functional: i64 = if details
            .get("is_functional")
            .and_then(|v| v.as_bool())
            .unwrap_or(c == "VND")
        {
            1
        } else {
            0
        };
        let writer = self.pool.writer(&cid)?;
        let res_code = c.clone();
        let res_name = n.clone();
        let res_details = details.clone();
        writer.write_immediate(move |tx| {
            tx.execute(
                "INSERT INTO currencies (company_id, code, name, exchange_rate, is_functional)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(company_id, code) DO UPDATE SET
                   name = excluded.name,
                   exchange_rate = excluded.exchange_rate",
                params![cid, c, n, exchange_rate, is_functional],
            )?;
            Ok(())
        })?;
        Ok(MasterDataItem {
            code: res_code,
            name: res_name,
            is_active: true,
            details: res_details,
        })
    }

    /// Lists units of measure (`uoms`) for `company_id`.
    pub fn list_uoms(&self, company_id: &str) -> Result<Vec<MasterDataItem>, StoreError> {
        let reader = self.pool.reader(company_id)?;
        let conn = reader.lock().map_err(|_| StoreError::WriterClosed)?;
        let mut stmt = conn.prepare(
            "SELECT code, name_vi, name_en, is_active
             FROM uoms WHERE company_id = ?1 ORDER BY code ASC",
        )?;
        let rows = stmt
            .query_map(params![company_id], |r| {
                let code: String = r.get(0)?;
                let name: String = r.get(1)?;
                let name_en: Option<String> = r.get(2)?;
                let active: i64 = r.get(3)?;
                Ok(MasterDataItem {
                    code,
                    name,
                    is_active: active != 0,
                    details: serde_json::json!({ "name_en": name_en }),
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        Ok(rows)
    }

    /// Upserts a unit of measure (`uoms`) for `company_id`.
    pub fn upsert_uom(
        &self,
        company_id: &str,
        code: &str,
        name: &str,
        details: &serde_json::Value,
    ) -> Result<MasterDataItem, StoreError> {
        let cid = company_id.to_owned();
        let c = code.trim().to_uppercase();
        let n = name.trim().to_owned();
        let name_en = details
            .get("name_en")
            .and_then(|v| v.as_str())
            .map(|s| s.trim().to_owned())
            .filter(|s| !s.is_empty());

        let writer = self.pool.writer(&cid)?;
        let res_code = c.clone();
        let res_name = n.clone();
        let res_details = serde_json::json!({ "name_en": name_en });
        writer.write_immediate(move |tx| {
            tx.execute(
                "INSERT INTO uoms (company_id, code, name_vi, name_en)
                 VALUES (?1, ?2, ?3, ?4)
                 ON CONFLICT(company_id, code) DO UPDATE SET
                   name_vi = excluded.name_vi,
                   name_en = excluded.name_en",
                params![cid, c, n, name_en],
            )?;
            Ok(())
        })?;
        Ok(MasterDataItem {
            code: res_code,
            name: res_name,
            is_active: true,
            details: res_details,
        })
    }

    /// Sets `is_active` for a master data record.
    pub fn set_active(
        &self,
        company_id: &str,
        kind: &str,
        code: &str,
        is_active: bool,
    ) -> Result<(), StoreError> {
        let cid = company_id.to_owned();
        let c = code.trim().to_owned();
        let flag: i64 = if is_active { 1 } else { 0 };
        let sql = match kind {
            "coa" => "UPDATE accounts SET is_active = ?1 WHERE company_id = ?2 AND code = ?3",
            "partners" => "UPDATE partners SET is_active = ?1 WHERE company_id = ?2 AND code = ?3",
            "items" => "UPDATE inv_items SET is_active = ?1 WHERE company_id = ?2 AND sku = ?3",
            "bank_accounts" => {
                "UPDATE bank_accounts SET is_active = ?1 WHERE company_id = ?2 AND code = ?3"
            }
            "assets" => "UPDATE assets SET is_active = ?1 WHERE company_id = ?2 AND code = ?3",
            "currencies" => {
                "UPDATE currencies SET is_active = ?1 WHERE company_id = ?2 AND code = ?3"
            }
            "uoms" => "UPDATE uoms SET is_active = ?1 WHERE company_id = ?2 AND code = ?3",
            _ => return Err(StoreError::WriterClosed),
        };
        let writer = self.pool.writer(&cid)?;
        writer.write_immediate(move |tx| {
            tx.execute(sql, params![flag, cid, c])?;
            Ok(())
        })?;
        Ok(())
    }
}

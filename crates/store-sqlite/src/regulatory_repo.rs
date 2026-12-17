//! Layer 2 Versioned Regulatory Reference Data queries & idempotent client provisioning.

use rusqlite::{Connection, params};

use crate::StoreError;

/// Legal instrument metadata row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegalInstrumentRow {
    pub id: String,
    pub doc_number: String,
    pub title_vi: String,
    pub issuing_authority: String,
    pub effective_date: String,
    pub expiry_date: Option<String>,
    pub status: String,
    pub source_url: String,
}

/// Versioned regulatory dataset metadata row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegulatoryDatasetRow {
    pub id: String,
    pub code: String,
    pub version: String,
    pub regime_code: String,
    pub title_vi: String,
    pub effective_from: String,
    pub effective_to: Option<String>,
    pub status: String,
    pub checksum: String,
    pub legal_instrument_id: String,
}

/// COA template row inside a regulatory dataset.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegulatoryCoaRow {
    pub account_code: String,
    pub name_vi: String,
    pub level: i64,
    pub parent_code: Option<String>,
    pub normal_balance: String,
}

/// Lists all legal instruments from `registry.db`.
pub fn list_legal_instruments(conn: &Connection) -> Result<Vec<LegalInstrumentRow>, StoreError> {
    let mut stmt = conn.prepare(
        "SELECT id, doc_number, title_vi, issuing_authority, effective_date, expiry_date, status, source_url
         FROM legal_instruments ORDER BY effective_date DESC, id ASC",
    )?;
    let rows = stmt
        .query_map([], |r| {
            Ok(LegalInstrumentRow {
                id: r.get(0)?,
                doc_number: r.get(1)?,
                title_vi: r.get(2)?,
                issuing_authority: r.get(3)?,
                effective_date: r.get(4)?,
                expiry_date: r.get(5)?,
                status: r.get(6)?,
                source_url: r.get(7)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

/// Lists all regulatory datasets from `registry.db`.
pub fn list_regulatory_datasets(
    conn: &Connection,
) -> Result<Vec<RegulatoryDatasetRow>, StoreError> {
    let mut stmt = conn.prepare(
        "SELECT id, code, version, regime_code, title_vi, effective_from, effective_to, status, checksum, legal_instrument_id
         FROM regulatory_datasets ORDER BY effective_from DESC, id ASC",
    )?;
    let rows = stmt
        .query_map([], |r| {
            Ok(RegulatoryDatasetRow {
                id: r.get(0)?,
                code: r.get(1)?,
                version: r.get(2)?,
                regime_code: r.get(3)?,
                title_vi: r.get(4)?,
                effective_from: r.get(5)?,
                effective_to: r.get(6)?,
                status: r.get(7)?,
                checksum: r.get(8)?,
                legal_instrument_id: r.get(9)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

/// Lists COA template rows for a given `dataset_id`.
pub fn list_dataset_coa(
    conn: &Connection,
    dataset_id: &str,
) -> Result<Vec<RegulatoryCoaRow>, StoreError> {
    let mut stmt = conn.prepare(
        "SELECT account_code, name_vi, level, parent_code, normal_balance
         FROM regulatory_coa_templates WHERE dataset_id = ?1 ORDER BY account_code ASC",
    )?;
    let rows = stmt
        .query_map(params![dataset_id], |r| {
            Ok(RegulatoryCoaRow {
                account_code: r.get(0)?,
                name_vi: r.get(1)?,
                level: r.get(2)?,
                parent_code: r.get(3)?,
                normal_balance: r.get(4)?,
            })
        })?
        .collect::<Result<Vec<_>, _>>()?;
    Ok(rows)
}

/// Idempotently provisions a Layer 2 COA dataset into a client DB without overwriting client-owned accounts.
pub fn provision_client_regime(
    reg_conn: &Connection,
    client_conn: &Connection,
    company_id: &str,
    dataset_id: &str,
    approved_by: &str,
) -> Result<usize, StoreError> {
    let (regime_code, version, effective_from): (String, String, String) = reg_conn.query_row(
        "SELECT regime_code, version, effective_from FROM regulatory_datasets WHERE id = ?1 AND status = 'Published'",
        params![dataset_id],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;

    let coa = list_dataset_coa(reg_conn, dataset_id)?;
    let mut inserted = 0usize;
    for row in &coa {
        let changed = client_conn.execute(
            "INSERT OR IGNORE INTO accounts (company_id, code, name, normal_balance)
             VALUES (?1, ?2, ?3, ?4)",
            params![
                company_id,
                row.account_code,
                row.name_vi,
                row.normal_balance
            ],
        )?;
        inserted += changed;
    }

    client_conn.execute(
        "INSERT INTO client_regulatory_profiles (company_id, regime_code, dataset_version, effective_from, approved_by)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(company_id) DO UPDATE SET
           regime_code = excluded.regime_code,
           dataset_version = excluded.dataset_version,
           effective_from = excluded.effective_from,
           approved_by = excluded.approved_by,
           installed_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')",
        params![company_id, regime_code, version, effective_from, approved_by],
    )?;

    Ok(inserted)
}

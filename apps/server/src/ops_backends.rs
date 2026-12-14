//! Server-side adapters for `MasterDataBackend`, `BankReconcileBackend`, and `AuditLogsBackend`.

use api::audit_logs::{AuditLogDto, AuditLogsBackend};
use api::bank_reconcile::{BankLineDto, BankReconcileBackend, ImportBankLineDto};
use api::error::ApiError;
use api::master_data::{MasterDataBackend, MasterDataItemDto};
use store_sqlite::audit_repo::SqliteAuditRepo;
use store_sqlite::bank_reconcile_repo::{ImportBankLineInput, SqliteBankReconcileRepo};
use store_sqlite::master_data_repo::SqliteMasterDataRepo;

/// Adapter for [`MasterDataBackend`].
pub struct MasterDataAdapter(pub SqliteMasterDataRepo);

impl MasterDataBackend for MasterDataAdapter {
    fn list(&self, company_id: &str, kind: &str) -> Result<Vec<MasterDataItemDto>, ApiError> {
        let rows = match kind {
            "coa" => self.0.list_coa(company_id),
            "partners" => self.0.list_partners(company_id),
            "items" => self.0.list_items(company_id),
            other => {
                return Err(ApiError::from(app::AppError::Validation(format!(
                    "unknown master-data kind '{other}'"
                ))));
            }
        }
        .map_err(|_| ApiError::internal())?;
        Ok(rows
            .into_iter()
            .map(|r| MasterDataItemDto {
                code: r.code,
                name: r.name,
            })
            .collect())
    }

    fn upsert(
        &self,
        company_id: &str,
        kind: &str,
        code: &str,
        name: &str,
    ) -> Result<MasterDataItemDto, ApiError> {
        let item = match kind {
            "coa" => self.0.upsert_coa(company_id, code, name),
            "partners" => self.0.upsert_partner(company_id, code, name),
            "items" => self.0.upsert_item(company_id, code, name),
            other => {
                return Err(ApiError::from(app::AppError::Validation(format!(
                    "unknown master-data kind '{other}'"
                ))));
            }
        }
        .map_err(|_| ApiError::internal())?;
        Ok(MasterDataItemDto {
            code: item.code,
            name: item.name,
        })
    }
}

/// Adapter for [`BankReconcileBackend`].
pub struct BankReconcileAdapter(pub SqliteBankReconcileRepo);

impl BankReconcileBackend for BankReconcileAdapter {
    fn list_lines(&self, company_id: &str) -> Result<Vec<BankLineDto>, ApiError> {
        let rows = self
            .0
            .list_lines(company_id)
            .map_err(|_| ApiError::internal())?;
        Ok(rows
            .into_iter()
            .map(|r| BankLineDto {
                id: r.id,
                tx_date: r.tx_date,
                description: r.description,
                amount: r.amount,
                matched: r.matched,
            })
            .collect())
    }

    fn import_lines(
        &self,
        company_id: &str,
        actor: &str,
        lines: Vec<ImportBankLineDto>,
    ) -> Result<usize, ApiError> {
        let inputs = lines
            .into_iter()
            .map(|l| ImportBankLineInput {
                tx_date: l.tx_date,
                description: l.description,
                amount: l.amount,
            })
            .collect();
        self.0
            .import_lines(company_id, actor, inputs)
            .map_err(|_| ApiError::internal())
    }

    fn toggle_line(&self, company_id: &str, actor: &str, line_id: &str) -> Result<bool, ApiError> {
        self.0
            .toggle_line(company_id, actor, line_id)
            .map_err(|_| ApiError::internal())
    }
}

/// Adapter for [`AuditLogsBackend`].
pub struct AuditLogsAdapter(pub SqliteAuditRepo);

impl AuditLogsBackend for AuditLogsAdapter {
    fn list_logs(
        &self,
        company_id: &str,
        query: Option<&str>,
        limit: usize,
    ) -> Result<Vec<AuditLogDto>, ApiError> {
        let rows = self
            .0
            .list_logs(company_id, query, limit)
            .map_err(|_| ApiError::internal())?;
        Ok(rows
            .into_iter()
            .map(|r| AuditLogDto {
                ts: r.ts,
                actor: r.actor,
                action: r.action,
                target: r.target,
            })
            .collect())
    }
}

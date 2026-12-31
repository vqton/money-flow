//! Verifiable client backup snapshot, SHA-256 manifest verification, and safe restore (Law 88/2015/QH13).

use crate::{
    accounting_core::context::ActiveClient,
    config::AppConfig,
    error::ApiError,
    firm::auth::{AuthenticatedUser, require_admin},
};
use actix_web::{HttpResponse, post, web};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use std::collections::BTreeMap;

/// Verifiable backup manifest metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupManifest {
    /// Snapshot schema version (`1.0`).
    pub version: String,
    /// Client tax code (`MST`).
    pub company_id: String,
    /// Accounting regime (`TT99_2025` or `TT133_2016`).
    pub regime_code: String,
    /// UTC creation timestamp.
    pub created_at: DateTime<Utc>,
    /// Admin user ID who generated the backup.
    pub created_by: i64,
    /// Row counts per backed-up table.
    pub row_counts: BTreeMap<String, usize>,
    /// SHA-256 hex digest of canonical JSON `data`.
    pub sha256_checksum: String,
}

/// Portable client backup bundle (`manifest` + `data`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientBackupBundle {
    /// Manifest with checksum and metadata.
    pub manifest: BackupManifest,
    /// Structured JSON snapshot of client accounting tables.
    pub data: Value,
}

fn canonicalize_json(val: &Value) -> Value {
    match val {
        Value::Object(map) => {
            let mut sorted = BTreeMap::new();
            for (k, v) in map {
                sorted.insert(k.clone(), canonicalize_json(v));
            }
            let mut out = serde_json::Map::new();
            for (k, v) in sorted {
                out.insert(k, v);
            }
            Value::Object(out)
        }
        Value::Array(arr) => Value::Array(arr.iter().map(canonicalize_json).collect()),
        Value::Number(n) => {
            if n.is_i64() || n.is_u64() {
                Value::Number(n.clone())
            } else if let Some(f) = n.as_f64() {
                if f.is_finite() && f.fract() == 0.0 && f.abs() <= 9_007_199_254_740_991.0 {
                    Value::Number(serde_json::Number::from(f as i64))
                } else {
                    Value::Number(n.clone())
                }
            } else {
                Value::Number(n.clone())
            }
        }
        other => other.clone(),
    }
}

/// Computes canonical lowercase hex SHA-256 checksum over serialized JSON `data`.
pub fn compute_bundle_sha256(data: &Value) -> Result<String, ApiError> {
    let canonical = canonicalize_json(data);
    let bytes = serde_json::to_vec(&canonical).map_err(|e| ApiError::Internal(e.to_string()))?;
    let digest = Sha256::digest(&bytes);
    Ok(digest.iter().map(|b| format!("{b:02x}")).collect())
}

struct BackupTableSpec {
    name: &'static str,
    order_by: &'static str,
    has_identity_id: bool,
    /// Explicit column list when table has `GENERATED ALWAYS AS (...) STORED` columns.
    explicit_columns: Option<&'static str>,
}

const BACKUP_TABLES: &[BackupTableSpec] = &[
    BackupTableSpec {
        name: "company_profile",
        order_by: "company_id",
        has_identity_id: false,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "chart_of_accounts",
        order_by: "account_code",
        has_identity_id: false,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "accounting_periods",
        order_by: "period_code",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "uoms",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "departments",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "employees",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "exchange_rates",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "customers",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "suppliers",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "bank_accounts",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "warehouses",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "items",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "construction_projects",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "service_contracts",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "fixed_assets",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: Some(
            "id, company_id, code, name, asset_account, accum_account, expense_account, original_cost, accumulated_depreciation, useful_life_months, start_date, is_active, disposed_at",
        ),
    },
    BackupTableSpec {
        name: "prepaid_expenses",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: Some(
            "id, company_id, code, name, prepaid_account, expense_account, total_amount, amortized_amount, useful_life_months, start_date, is_active",
        ),
    },
    BackupTableSpec {
        name: "vouchers",
        order_by: "COALESCE(reversal_of_voucher_id, 0) ASC, id ASC",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "voucher_lines",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "opening_ar_ap_items",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "opening_inventory_items",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "ar_ap_ledger",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "ar_ap_allocations",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "inventory_balances",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "inventory_movements",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "inventory_cost_recalculations",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "inventory_cost_recalculation_items",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "project_costs",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "asset_depreciation_runs",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "asset_depreciation_lines",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "fixed_asset_disposals",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "prepaid_amortization_runs",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "payroll_runs",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "payroll_lines",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "payroll_adjustments",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "cit_provision_runs",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "fx_revaluation_runs",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: None,
    },
    BackupTableSpec {
        name: "documents",
        order_by: "id",
        has_identity_id: true,
        explicit_columns: None,
    },
];

async fn export_table_rows(
    pool: &PgPool,
    spec: &BackupTableSpec,
    company_id: &str,
) -> Result<Vec<Value>, ApiError> {
    let cols = spec.explicit_columns.unwrap_or("*");
    let sql = format!(
        "SELECT row_to_json(t) FROM (SELECT {cols} FROM {} WHERE company_id = $1 ORDER BY {}) t",
        spec.name, spec.order_by
    );
    sqlx::query_scalar::<_, Value>(&sql)
        .bind(company_id)
        .fetch_all(pool)
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))
}

fn verify_row_counts(manifest: &BackupManifest, data: &Value) -> bool {
    let Some(obj) = data.as_object() else {
        return false;
    };
    manifest.row_counts.iter().all(|(table, expected)| {
        obj.get(table)
            .and_then(|v| v.as_array())
            .is_some_and(|arr| arr.len() == *expected)
    })
}

/// Exports a verifiable client backup snapshot with SHA-256 manifest (`ADMIN` only).
#[post("/api/v1/ops/backup")]
pub async fn export_client_backup(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
) -> Result<HttpResponse, ApiError> {
    require_admin(&user)?;
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    let regime_code = sqlx::query_scalar::<_, String>(
        "SELECT regime_code FROM company_profile WHERE company_id = $1",
    )
    .bind(&client.company_id)
    .fetch_optional(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?
    .unwrap_or_else(|| "TT99_2025".to_string());

    let mut data_map = serde_json::Map::new();
    let mut row_counts = BTreeMap::new();
    for spec in BACKUP_TABLES {
        let rows = export_table_rows(&client.pool, spec, &client.company_id).await?;
        row_counts.insert(spec.name.to_string(), rows.len());
        data_map.insert(spec.name.to_string(), Value::Array(rows));
    }
    let data = Value::Object(data_map);
    let sha256_checksum = compute_bundle_sha256(&data)?;

    let manifest = BackupManifest {
        version: "1.0".to_string(),
        company_id: client.company_id.clone(),
        regime_code,
        created_at: Utc::now(),
        created_by: user.user_id,
        row_counts: row_counts.clone(),
        sha256_checksum: sha256_checksum.clone(),
    };

    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id, details)
         VALUES ($1, $2, 'BACKUP', 'company', $3, $4::jsonb)",
    )
    .bind(&client.company_id)
    .bind(user.user_id)
    .bind(&client.company_id)
    .bind(
        serde_json::json!({
            "sha256_checksum": sha256_checksum,
            "row_counts": row_counts,
        })
        .to_string(),
    )
    .execute(&client.pool)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(ClientBackupBundle { manifest, data }))
}

/// Verifies SHA-256 integrity and manifest row counts of a client backup bundle (`ADMIN` only).
#[post("/api/v1/ops/backup/verify")]
pub async fn verify_client_backup(
    user: AuthenticatedUser,
    body: web::Json<ClientBackupBundle>,
) -> Result<HttpResponse, ApiError> {
    require_admin(&user)?;
    let computed = compute_bundle_sha256(&body.data)?;
    let valid =
        computed == body.manifest.sha256_checksum && verify_row_counts(&body.manifest, &body.data);
    Ok(HttpResponse::Ok().json(serde_json::json!({
        "valid": valid,
        "company_id": body.manifest.company_id,
        "expected_sha256": body.manifest.sha256_checksum,
        "computed_sha256": computed,
    })))
}

/// Restores a verified client backup bundle into a clean target client database (`ADMIN` only).
#[post("/api/v1/ops/backup/restore")]
pub async fn restore_client_backup(
    control_pool: web::Data<PgPool>,
    cfg: web::Data<AppConfig>,
    user: AuthenticatedUser,
    body: web::Json<ClientBackupBundle>,
) -> Result<HttpResponse, ApiError> {
    require_admin(&user)?;
    let client = ActiveClient::resolve(control_pool.get_ref(), cfg.get_ref(), &user).await?;

    if body.manifest.company_id != client.company_id {
        return Err(ApiError::UnprocessableEntity(format!(
            "MST_MISMATCH: backup company_id {} does not match active client {}",
            body.manifest.company_id, client.company_id
        )));
    }
    let computed = compute_bundle_sha256(&body.data)?;
    if computed != body.manifest.sha256_checksum || !verify_row_counts(&body.manifest, &body.data) {
        return Err(ApiError::UnprocessableEntity(
            "CHECKSUM_MISMATCH: backup SHA-256 or manifest verification failed".to_string(),
        ));
    }

    let data_obj = body.data.as_object().ok_or_else(|| {
        ApiError::UnprocessableEntity("backup data must be a JSON object".to_string())
    })?;

    // Verify every row's company_id matches target client MST before mutating state.
    for spec in BACKUP_TABLES {
        if let Some(rows) = data_obj.get(spec.name).and_then(|v| v.as_array()) {
            for row in rows {
                if row.get("company_id").and_then(|v| v.as_str())
                    != Some(client.company_id.as_str())
                {
                    return Err(ApiError::UnprocessableEntity(format!(
                        "MST_MISMATCH: row in {} does not belong to client {}",
                        spec.name, client.company_id
                    )));
                }
            }
        }
    }

    let mut tx = client
        .pool
        .begin()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    // Ensure target client has zero operational/transactional records across all non-seed tables.
    for table in [
        "vouchers",
        "customers",
        "suppliers",
        "bank_accounts",
        "warehouses",
        "items",
        "employees",
        "departments",
        "construction_projects",
        "service_contracts",
        "fixed_assets",
        "prepaid_expenses",
        "documents",
    ] {
        let cnt_sql = format!("SELECT COUNT(*) FROM {table} WHERE company_id = $1");
        let cnt: i64 = sqlx::query_scalar(&cnt_sql)
            .bind(&client.company_id)
            .fetch_one(&mut *tx)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;
        if cnt > 0 {
            return Err(ApiError::UnprocessableEntity(format!(
                "TARGET_NOT_EMPTY: restore requires an empty target client ({table} has {cnt} rows)"
            )));
        }
    }

    // Clear initial seeded master rows on the empty target before restoring exact snapshot rows.
    for table in [
        "uoms",
        "accounting_periods",
        "chart_of_accounts",
        "company_profile",
    ] {
        let del_sql = format!("DELETE FROM {table} WHERE company_id = $1");
        sqlx::query(&del_sql)
            .bind(&client.company_id)
            .execute(&mut *tx)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;
    }

    let mut restored_counts = BTreeMap::new();
    for spec in BACKUP_TABLES {
        let rows = data_obj
            .get(spec.name)
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();
        restored_counts.insert(spec.name.to_string(), rows.len());
        if rows.is_empty() {
            continue;
        }
        let override_clause = if spec.has_identity_id {
            "OVERRIDING SYSTEM VALUE "
        } else {
            ""
        };
        let insert_sql = if let Some(cols) = spec.explicit_columns {
            format!(
                "INSERT INTO {} ({cols}) {override_clause}
                 SELECT {cols} FROM jsonb_populate_recordset(NULL::{}, $1::jsonb)",
                spec.name, spec.name
            )
        } else {
            format!(
                "INSERT INTO {} {override_clause}
                 SELECT * FROM jsonb_populate_recordset(NULL::{}, $1::jsonb)",
                spec.name, spec.name
            )
        };
        sqlx::query(&insert_sql)
            .bind(Value::Array(rows))
            .execute(&mut *tx)
            .await
            .map_err(|e| ApiError::Internal(e.to_string()))?;

        if spec.has_identity_id {
            let seq_sql = format!(
                "SELECT setval(pg_get_serial_sequence('{}', 'id'), COALESCE((SELECT MAX(id) FROM {}), 1), true)",
                spec.name, spec.name
            );
            sqlx::query(&seq_sql)
                .execute(&mut *tx)
                .await
                .map_err(|e| ApiError::Internal(e.to_string()))?;
        }
    }

    sqlx::query(
        "INSERT INTO audit_logs (company_id, actor_user_id, action, entity_type, entity_id, details)
         VALUES ($1, $2, 'RESTORE', 'company', $3, $4::jsonb)",
    )
    .bind(&client.company_id)
    .bind(user.user_id)
    .bind(&client.company_id)
    .bind(
        serde_json::json!({
            "sha256_checksum": body.manifest.sha256_checksum,
            "restored_counts": restored_counts,
        })
        .to_string(),
    )
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::Internal(e.to_string()))?;

    tx.commit()
        .await
        .map_err(|e| ApiError::Internal(e.to_string()))?;

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "restored": true,
        "company_id": client.company_id,
        "sha256_checksum": body.manifest.sha256_checksum,
        "restored_counts": restored_counts,
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backup_sha256_is_deterministic_and_detects_tampering() {
        let data = serde_json::json!({
            "vouchers": [{ "id": 1, "voucher_number": "JV-202612-000001" }]
        });
        let h1 = compute_bundle_sha256(&data).unwrap();
        let h2 = compute_bundle_sha256(&data).unwrap();
        assert_eq!(h1.len(), 64);
        assert_eq!(h1, h2);

        let tampered = serde_json::json!({
            "vouchers": [{ "id": 1, "voucher_number": "JV-202612-000002" }]
        });
        let h3 = compute_bundle_sha256(&tampered).unwrap();
        assert_ne!(h1, h3);

        let float_int = serde_json::json!({ "amount": 0.0, "qty": 10.0 });
        let int_only = serde_json::json!({ "amount": 0, "qty": 10 });
        assert_eq!(
            compute_bundle_sha256(&float_int).unwrap(),
            compute_bundle_sha256(&int_only).unwrap(),
            "integer-valued floats (0.0) must canonicalize identically to JS JSON integers (0)"
        );
    }
}

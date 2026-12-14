//! Versioned and SHA-256 checksummed migration runner reading embedded `/migrations`.

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use sha2::{Digest, Sha256};

use crate::StoreError;

/// Embedded SQL migration descriptor.
#[derive(Debug, Clone, Copy)]
pub struct Migration {
    /// Monotonic migration version (`1`, `2`, ...).
    pub version: i64,
    /// Human-readable migration name.
    pub name: &'static str,
    /// Embedded SQL contents.
    pub sql: &'static str,
}

/// Embedded migrations for `registry.db`.
pub const REGISTRY_MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        name: "0001_init",
        sql: include_str!("../../../migrations/registry/0001_init.sql"),
    },
    Migration {
        version: 2,
        name: "0002_companies",
        sql: include_str!("../../../migrations/registry/0002_companies.sql"),
    },
    Migration {
        version: 3,
        name: "0003_auth_rbac",
        sql: include_str!("../../../migrations/registry/0003_auth_rbac.sql"),
    },
    Migration {
        version: 4,
        name: "0004_audit_logs",
        sql: include_str!("../../../migrations/registry/0004_audit_logs.sql"),
    },
];

/// Embedded migrations for per-client `{company_id}.db`.
pub const CLIENT_MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        name: "0001_init",
        sql: include_str!("../../../migrations/client/0001_init.sql"),
    },
    Migration {
        version: 2,
        name: "0002_schema_metadata",
        sql: include_str!("../../../migrations/client/0002_schema_metadata.sql"),
    },
    Migration {
        version: 3,
        name: "0003_audit_logs",
        sql: include_str!("../../../migrations/client/0003_audit_logs.sql"),
    },
    Migration {
        version: 4,
        name: "0004_gl_core",
        sql: include_str!("../../../migrations/client/0004_gl_core.sql"),
    },
    Migration {
        version: 5,
        name: "0005_cash_bank",
        sql: include_str!("../../../migrations/client/0005_cash_bank.sql"),
    },
    Migration {
        version: 6,
        name: "0006_sync_outbox_inbox",
        sql: include_str!("../../../migrations/client/0006_sync_outbox_inbox.sql"),
    },
    Migration {
        version: 7,
        name: "0007_ledger_immutability_triggers",
        sql: include_str!("../../../migrations/client/0007_ledger_immutability_triggers.sql"),
    },
    Migration {
        version: 8,
        name: "0008_ap_ar_core",
        sql: include_str!("../../../migrations/client/0008_ap_ar_core.sql"),
    },
    Migration {
        version: 9,
        name: "0009_inv_fa_cost",
        sql: include_str!("../../../migrations/client/0009_inv_fa_cost.sql"),
    },
    Migration {
        version: 10,
        name: "0010_tax_pay",
        sql: include_str!("../../../migrations/client/0010_tax_pay.sql"),
    },
    Migration {
        version: 11,
        name: "0011_close_practice",
        sql: include_str!("../../../migrations/client/0011_close_practice.sql"),
    },
    Migration {
        version: 12,
        name: "0012_einv",
        sql: include_str!("../../../migrations/client/0012_einv.sql"),
    },
    Migration {
        version: 13,
        name: "0013_company_settings_opening",
        sql: include_str!("../../../migrations/client/0013_company_settings_opening.sql"),
    },
    Migration {
        version: 14,
        name: "0015_partners",
        sql: include_str!("../../../migrations/client/0015_partners.sql"),
    },
];

/// Computes lowercase hex SHA-256 checksum for `sql`.
#[must_use]
pub fn sha256_hex(sql: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(sql.as_bytes());
    let digest = hasher.finalize();
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

/// Applies `migrations` inside `BEGIN IMMEDIATE` transactions, verifying checksums of applied steps.
pub fn run_migrations(conn: &mut Connection, migrations: &[Migration]) -> Result<(), StoreError> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_version (
            version INTEGER PRIMARY KEY NOT NULL,
            name TEXT NOT NULL,
            checksum TEXT NOT NULL,
            applied_at TEXT NOT NULL
        );",
    )?;

    for m in migrations {
        let checksum = sha256_hex(m.sql);
        let existing: Option<String> = conn
            .query_row(
                "SELECT checksum FROM schema_version WHERE version = ?1",
                params![m.version],
                |r| r.get(0),
            )
            .optional()?;

        if let Some(recorded) = existing {
            if recorded != checksum {
                return Err(StoreError::ChecksumMismatch {
                    version: m.version,
                    name: m.name.to_owned(),
                    expected: recorded,
                    actual: checksum,
                });
            }
            continue;
        }

        let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
        tx.execute_batch(m.sql)?;
        tx.execute(
            "INSERT INTO schema_version (version, name, checksum, applied_at)
             VALUES (?1, ?2, ?3, datetime('now'))",
            params![m.version, m.name, checksum],
        )?;
        tx.commit()?;
    }

    Ok(())
}

//! Idempotent synthetic demo company & data seeder (`seed-demo`).

use std::path::Path;
use std::sync::Arc;

use app::gl::{
    ActorContext, CreateDraftInput, CreateDraftLineInput, GlService, GlUseCases, PostVoucherInput,
};
use app::ports::Clock;
use domain::Money;
use domain::auth::Role;
use domain::gl::account::AccountingRegime;
use domain::ids::{CompanyId, UserId};
use rust_decimal::Decimal;
use store_sqlite::connection::SqliteConfig;
use store_sqlite::gl::{SqliteGlUnitOfWork, default_coa_seed, seed_company_gl};
use store_sqlite::pool::ClientPool;
use store_sqlite::registry::RegistryStore;

use crate::ToolsError;

/// Synthetic MST for the demo company.
pub const DEMO_COMPANY_ID: &str = "0312345678";
const DEMO_COMPANY_NAME: &str = "Cong ty TNHH Cong nghe Demo Viet Nam";
const DEMO_NOW: &str = "2026-12-14T09:00:00Z";
const DEMO_PASSWORD_LOCKED: &str = "!demo-no-password-login!";

const DEMO_USERS: [(&str, &str, &str, bool); 3] = [
    ("demo_admin", "Demo Admin", "SystemAdmin", true),
    (
        "demo_accountant",
        "Demo Ke toan truong",
        "ChiefAccountant",
        false,
    ),
    ("demo_viewer", "Demo Kiem toan / Xem", "Auditor", false),
];

struct FixedClock;

impl Clock for FixedClock {
    fn now_rfc3339(&self) -> String {
        DEMO_NOW.to_owned()
    }
}

/// Idempotently seeds the demo company, 3 role-scoped users, TT99 CoA, open period, and 4 vouchers.
/// Returns `Ok(true)` if newly seeded, `Ok(false)` if demo company already existed.
pub fn run_seed_demo(registry_path: &Path, client_dir: &Path) -> Result<bool, ToolsError> {
    if let Some(parent) = registry_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::create_dir_all(client_dir)?;

    let cfg = SqliteConfig::default();
    let reg = RegistryStore::open(registry_path, &cfg)?;

    let already_exists = reg.find_company(DEMO_COMPANY_ID)?.is_some();
    if !already_exists {
        reg.register_company(
            DEMO_COMPANY_ID,
            DEMO_COMPANY_NAME,
            DEMO_COMPANY_ID,
            DEMO_NOW,
        )?;
    }

    let mut accountant_user_id = String::new();
    for (username, display_name, role, is_admin) in DEMO_USERS {
        let user_id = match reg.find_user_by_username(username)? {
            Some(existing) => existing.id,
            None => {
                let id = uuid::Uuid::new_v4().to_string();
                reg.create_user(
                    &id,
                    username,
                    display_name,
                    DEMO_PASSWORD_LOCKED,
                    is_admin,
                    DEMO_NOW,
                )?;
                id
            }
        };
        if username == "demo_accountant" {
            accountant_user_id = user_id.clone();
        }
        if reg
            .get_user_company_role(&user_id, DEMO_COMPANY_ID)?
            .is_none()
        {
            reg.assign_user_company(&user_id, DEMO_COMPANY_ID, role, DEMO_NOW, "seed-demo")?;
        }
    }

    if already_exists {
        return Ok(false);
    }

    let company_id = CompanyId::new(DEMO_COMPANY_ID);
    let pool = Arc::new(ClientPool::new(client_dir, 4, cfg)?);

    let accounts = default_coa_seed(AccountingRegime::Tt99_2025);
    seed_company_gl(
        &pool,
        company_id,
        AccountingRegime::Tt99_2025,
        "VND",
        None,
        accounts,
    )?;

    let writer = pool.writer(DEMO_COMPANY_ID)?;
    writer.write_immediate(|tx| {
        tx.execute(
            "INSERT OR IGNORE INTO accounting_periods (company_id, year, month, is_closed)
             VALUES (?1, ?2, ?3, 0)",
            rusqlite::params![DEMO_COMPANY_ID, 2026_i32, 12_i32],
        )?;
        Ok(())
    })?;

    let clock: Arc<dyn Clock> = Arc::new(FixedClock);
    let uow = SqliteGlUnitOfWork::new(Arc::clone(&pool), Arc::clone(&clock));
    let gl = GlService::new(uow, clock);
    let parsed_uuid = uuid::Uuid::parse_str(&accountant_user_id)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidInput, format!("{e:?}")))?;
    let parsed_user_id = UserId(parsed_uuid);
    let maker = ActorContext {
        company_id,
        user_id: UserId(uuid::Uuid::new_v4()),
        role: Role::ClientAccountant,
    };
    let checker = ActorContext {
        company_id,
        user_id: parsed_user_id,
        role: Role::ChiefAccountant,
    };

    let sample_vouchers = [
        (
            "2026-12-01",
            "PT",
            "Gop von dieu le bang tien mat",
            "1111",
            "4111",
            Decimal::new(500_000_000, 0),
        ),
        (
            "2026-12-03",
            "PC",
            "Chuyen tien mat gui ngan hang",
            "1121",
            "1111",
            Decimal::new(300_000_000, 0),
        ),
        (
            "2026-12-05",
            "HD",
            "Ban dich vu phan mem cho khach hang",
            "131",
            "5111",
            Decimal::new(120_000_000, 0),
        ),
        (
            "2026-12-10",
            "BC",
            "Thu tien khach hang chuyen khoan",
            "1121",
            "131",
            Decimal::new(120_000_000, 0),
        ),
    ];

    for (date, vno, desc, dr, cr, amt) in sample_vouchers {
        let money = Money::from_decimal(amt);
        let dr_line = CreateDraftLineInput::vnd_debit(dr, money)
            .map_err(|e| std::io::Error::other(format!("line {dr}: {e}")))?;
        let cr_line = CreateDraftLineInput::vnd_credit(cr, money)
            .map_err(|e| std::io::Error::other(format!("line {cr}: {e}")))?;

        let draft = gl
            .create_draft(
                maker,
                CreateDraftInput {
                    voucher_type: vno.to_owned(),
                    posting_date: date.to_owned(),
                    description: format!("[{vno}] {desc}"),
                    intercompany: false,
                    lines: vec![dr_line, cr_line],
                },
            )
            .map_err(|e| std::io::Error::other(format!("draft {vno} failed: {e}")))?;

        gl.post_voucher(
            checker,
            PostVoucherInput {
                voucher_id: draft.id,
            },
        )
        .map_err(|e| std::io::Error::other(format!("post {vno} failed: {e}")))?;
    }

    // Seed closed prior period (2026-11), Opening Balances, Partners, and Bank 112 statement lines.
    let writer = pool.writer(DEMO_COMPANY_ID)?;
    writer.write_immediate(|conn| {
        conn.execute(
            "INSERT OR IGNORE INTO accounting_periods (company_id, year, month, is_closed, closed_at, closed_by)
             VALUES (?1, 2026, 11, 1, ?2, ?3)",
            rusqlite::params![DEMO_COMPANY_ID, DEMO_NOW, "demo_accountant"],
        )?;
        conn.execute(
            "INSERT OR IGNORE INTO partners (company_id, code, name, kind, created_at)
             VALUES (?1, 'KH001', 'Cong ty TNHH Khach hang Alpha', 'CUSTOMER', ?2),
                    (?1, 'NCC01', 'Cong ty CP Nha cung cap Beta', 'SUPPLIER', ?2)",
            rusqlite::params![DEMO_COMPANY_ID, DEMO_NOW],
        )?;
        conn.execute(
            "INSERT OR IGNORE INTO opening_balances (company_id, account_code, debit, credit, cutover_date)
             VALUES (?1, '1111', '500000000', '0', '2026-01-01'),
                    (?1, '1121', '1000000000', '0', '2026-01-01'),
                    (?1, '4111', '0', '1500000000', '2026-01-01')",
            rusqlite::params![DEMO_COMPANY_ID],
        )?;
        Ok(())
    })?;

    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seed_demo_is_idempotent() {
        let dir = tempfile::tempdir().expect("tempdir");
        let reg = dir.path().join("registry.db");
        let clients = dir.path().join("clients");

        assert!(run_seed_demo(&reg, &clients).expect("first seed"));
        assert!(!run_seed_demo(&reg, &clients).expect("second seed is no-op"));
        assert_eq!(
            crate::run_integrity_check(&reg, &clients).expect("integrity"),
            2
        );
    }
}

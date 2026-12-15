use app::ports::AuditSink;
use app::setup_reports::{AccountingRegime, CompanySettings, SetupReportsService, VatMethod};
use domain::AccountingError;
use domain::auth::Role;
use domain::ids::{CompanyId, UserId};
use domain::inv::CostingMethod;
use domain::mig::OpeningBalanceLine;
use domain::money::Money;
use rusqlite::Connection;
use rust_decimal::Decimal;
use store_sqlite::migrate::{CLIENT_MIGRATIONS, run_migrations};
use store_sqlite::setup_reports_repo::SqliteSetupReportsRepo;

struct NoopAudit;
impl AuditSink for NoopAudit {
    fn record(
        &self,
        _: Option<CompanyId>,
        _: UserId,
        _: &str,
        _: &str,
        _: &str,
        _: &str,
    ) -> Result<(), AccountingError> {
        Ok(())
    }
}

#[test]
fn company_settings_opening_balances_and_b01_dn() {
    let mut conn = Connection::open_in_memory().expect("open");
    run_migrations(&mut conn, &CLIENT_MIGRATIONS).expect("migrate");

    let cid = CompanyId::new("0101234567");
    let chief = UserId(uuid::Uuid::new_v4());
    let repo = SqliteSetupReportsRepo { conn: &conn };
    let audit = NoopAudit;
    let svc = SetupReportsService {
        repo: &repo,
        audit: &audit,
    };

    let settings = CompanySettings {
        company_id: cid,
        regime: AccountingRegime::Tt99,
        costing_method: CostingMethod::Fifo,
        vat_method: VatMethod::Deduction,
        fiscal_year_start_month: 1,
        company_name: String::new(),
        address: String::new(),
        director_name: String::new(),
        chief_accountant_name: String::new(),
        allow_negative_inventory: false,
    };
    let saved = svc
        .update_settings(chief, Role::ChiefAccountant, &settings)
        .expect("update_settings");
    assert_eq!(saved.regime, AccountingRegime::Tt99);

    let lines = vec![
        OpeningBalanceLine {
            account_code: "1111".into(),
            debit: Money::from_decimal(Decimal::from(50_000_000)),
            credit: Money::from_decimal(Decimal::ZERO),
        },
        OpeningBalanceLine {
            account_code: "4111".into(),
            debit: Money::from_decimal(Decimal::ZERO),
            credit: Money::from_decimal(Decimal::from(50_000_000)),
        },
    ];
    let total = svc
        .import_opening_balances(chief, Role::ChiefAccountant, cid, "2026-01-01", &lines)
        .expect("import_opening_balances");
    assert_eq!(total.as_decimal(), Decimal::from(50_000_000));

    let b01 = svc.b01_dn(cid).expect("b01_dn");
    assert_eq!(b01.total_assets, b01.total_liabilities_and_equity);
}

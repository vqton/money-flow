use app::inv_fa_cost::{CostService, FaService, InvRepo, InvService};
use app::ports::AuditSink;
use domain::AccountingError;
use domain::auth::Role;
use domain::ids::{CompanyId, UserId};
use domain::inv::CostingMethod;
use domain::money::Money;
use rusqlite::Connection;
use rust_decimal::Decimal;
use store_sqlite::inv_fa_cost_repo::SqliteInvFaCostRepo;
use store_sqlite::migrate::{CLIENT_MIGRATIONS, run_migrations};

struct NoopAudit;

impl AuditSink for NoopAudit {
    fn record(
        &self,
        _company_id: Option<CompanyId>,
        _actor: UserId,
        _action: &str,
        _entity_type: &str,
        _entity_id: &str,
        _details: &str,
    ) -> Result<(), AccountingError> {
        Ok(())
    }
}

#[test]
fn inv_fa_cost_sqlite_lifecycle() {
    let mut conn = Connection::open_in_memory().expect("open_in_memory");
    run_migrations(&mut conn, CLIENT_MIGRATIONS).expect("run_migrations");

    let company = CompanyId(uuid::Uuid::new_v4());
    let actor = UserId(uuid::Uuid::new_v4());
    let repo = SqliteInvFaCostRepo { conn: &conn };
    let audit = NoopAudit;

    let inv = InvService {
        repo: &repo,
        audit: &audit,
    };
    let item = inv
        .create_item(
            actor,
            Role::ClientAccountant,
            company,
            "SKU-01",
            "Raw Material A",
            CostingMethod::Fifo,
        )
        .expect("create_item");
    assert_eq!(item.sku, "SKU-01");
    assert_eq!(repo.list_items(company).expect("list_items").len(), 1);

    let fa = FaService {
        repo: &repo,
        audit: &audit,
    };
    let car = fa
        .create_asset(
            actor,
            Role::ClientAccountant,
            company,
            "CAR-01",
            "Company Sedan",
            Money::from_decimal(Decimal::from(2_400_000_000_i64)),
            120,
            true,
        )
        .expect("create_asset");
    let (basis, monthly) = fa.monthly_depreciation(company, car.id).expect("dep");
    assert_eq!(basis.as_decimal(), Decimal::from(1_600_000_000_i64));
    assert_eq!(monthly.as_decimal(), Decimal::from(13_333_333));

    let cost = CostService {
        repo: &repo,
        audit: &audit,
    };
    cost.upsert_pool(
        actor,
        Role::ClientAccountant,
        company,
        "2026-12",
        Money::from_decimal(Decimal::from(1_000_000)),
        Money::from_decimal(Decimal::from(5_000_000)),
        Money::from_decimal(Decimal::from(2_000_000)),
        Money::from_decimal(Decimal::from(1_500_000)),
        Money::from_decimal(Decimal::from(500_000)),
    )
    .expect("upsert_pool");
    let fg = cost
        .finished_goods_cost(company, "2026-12")
        .expect("finished_goods_cost");
    assert_eq!(fg.as_decimal(), Decimal::from(9_000_000));
}

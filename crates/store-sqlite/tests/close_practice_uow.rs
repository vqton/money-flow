use app::close_practice::{CloseService, PracticeRepo, PracticeService};
use app::ports::AuditSink;
use domain::AccountingError;
use domain::auth::Role;
use domain::ids::{CompanyId, UserId};
use domain::money::Money;
use rusqlite::Connection;
use rust_decimal::Decimal;
use store_sqlite::close_practice_repo::SqliteClosePracticeRepo;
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
fn close_and_practice_sqlite_lifecycle() {
    let mut conn = Connection::open_in_memory().expect("open_in_memory");
    run_migrations(&mut conn, CLIENT_MIGRATIONS).expect("run_migrations");

    let company = CompanyId(uuid::Uuid::new_v4());
    let chief = UserId(uuid::Uuid::new_v4());
    let repo = SqliteClosePracticeRepo { conn: &conn };
    let audit = NoopAudit;

    let close = CloseService {
        repo: &repo,
        audit: &audit,
    };
    let run = close
        .execute_close(
            chief,
            Role::ChiefAccountant,
            company,
            "2026-12",
            Money::from_decimal(Decimal::from(150_000_000)),
            Money::from_decimal(Decimal::from(95_000_000)),
        )
        .expect("execute_close");
    assert_eq!(run.net_profit_421.as_decimal(), Decimal::from(55_000_000));

    let prac = PracticeService {
        repo: &repo,
        audit: &audit,
    };
    let task = prac
        .create_task(chief, Role::FirmOwner, company, "AML Review Q4", true)
        .expect("create_task");
    assert!(task.aml_flagged);
    assert_eq!(repo.list_tasks(company).expect("list_tasks").len(), 1);
}

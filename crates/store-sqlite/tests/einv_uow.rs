use app::einv::{EInvRepo, EInvService};
use app::ports::AuditSink;
use domain::AccountingError;
use domain::auth::Role;
use domain::einv::EInvoiceStatus;
use domain::ids::{CompanyId, UserId};
use domain::money::Money;
use rusqlite::Connection;
use rust_decimal::Decimal;
use store_sqlite::einv_repo::SqliteEInvRepo;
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
fn einv_online_only_and_idempotency() {
    let mut conn = Connection::open_in_memory().expect("open_in_memory");
    run_migrations(&mut conn, CLIENT_MIGRATIONS).expect("run_migrations");

    let company = CompanyId(uuid::Uuid::new_v4());
    let actor = UserId(uuid::Uuid::new_v4());
    let repo = SqliteEInvRepo { conn: &conn };
    let audit = NoopAudit;
    let svc = EInvService {
        repo: &repo,
        audit: &audit,
    };

    // Offline issuance rejected
    assert!(
        svc.issue(
            actor,
            Role::ClientAccountant,
            company,
            false,
            "1C26TAA",
            "0000001",
            Money::from_decimal(Decimal::from(1_100_000)),
            "idem-1",
        )
        .is_err()
    );

    // Online issuance succeeds and is idempotent
    let first = svc
        .issue(
            actor,
            Role::ClientAccountant,
            company,
            true,
            "1C26TAA",
            "0000001",
            Money::from_decimal(Decimal::from(1_100_000)),
            "idem-1",
        )
        .expect("issue");
    assert_eq!(first.status, EInvoiceStatus::Issued);

    let replay = svc
        .issue(
            actor,
            Role::ClientAccountant,
            company,
            true,
            "1C26TAA",
            "0000001",
            Money::from_decimal(Decimal::from(1_100_000)),
            "idem-1",
        )
        .expect("replay");
    assert_eq!(first.id, replay.id);
    assert_eq!(repo.list_invoices(company).expect("list").len(), 1);
}

use app::ports::AuditSink;
use app::tax_pay::{PayService, TaxReturnStatus, TaxService};
use domain::AccountingError;
use domain::auth::Role;
use domain::ids::{CompanyId, UserId};
use domain::money::Money;
use domain::tax::CitTier;
use rusqlite::Connection;
use rust_decimal::Decimal;
use store_sqlite::migrate::{CLIENT_MIGRATIONS, run_migrations};
use store_sqlite::tax_pay_repo::SqliteTaxPayRepo;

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
fn tax_and_pay_sqlite_lifecycle() {
    let mut conn = Connection::open_in_memory().expect("open_in_memory");
    run_migrations(&mut conn, CLIENT_MIGRATIONS).expect("run_migrations");

    let company = CompanyId(uuid::Uuid::new_v4());
    let actor = UserId(uuid::Uuid::new_v4());
    let repo = SqliteTaxPayRepo { conn: &conn };
    let audit = NoopAudit;

    let tax = TaxService {
        repo: &repo,
        audit: &audit,
    };
    let ret = tax
        .create_cit_return(
            actor,
            Role::ClientAccountant,
            company,
            "2026-12",
            Money::from_decimal(Decimal::from(100_000_000)),
            CitTier::Micro15,
        )
        .expect("create_cit_return");
    assert_eq!(ret.tax_payable.as_decimal(), Decimal::from(15_000_000));
    let ready = tax
        .mark_ready_to_sign(actor, Role::ClientAccountant, company, ret.id)
        .expect("mark_ready_to_sign");
    assert_eq!(ready.status, TaxReturnStatus::ReadyToSign);

    let pay = PayService {
        repo: &repo,
        audit: &audit,
    };
    let run = pay
        .run_payroll(
            actor,
            Role::ClientAccountant,
            company,
            "2026-12",
            Money::from_decimal(Decimal::from(20_000_000)),
            Money::from_decimal(Decimal::from(10_000_000)),
        )
        .expect("run_payroll");
    assert_eq!(
        run.employee_ins_total.as_decimal(),
        Decimal::from(2_100_000)
    );
    assert_eq!(run.pit_total.as_decimal(), Decimal::from(750_000));
}

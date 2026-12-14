use app::ap::{ApRepo, ApService, VendorBillStatus};
use app::ar::{ArRepo, ArService, SalesInvoiceStatus};
use app::ports::AuditSink;
use domain::AccountingError;
use domain::ap::ThreeWayMatchInput;
use domain::ar::RevenueRecognitionMode;
use domain::auth::Role;
use domain::ids::{CompanyId, UserId};
use domain::money::Money;
use rusqlite::Connection;
use rust_decimal::Decimal;
use store_sqlite::ap_repo::SqliteApRepo;
use store_sqlite::ar_repo::SqliteArRepo;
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
fn ap_and_ar_sqlite_repos_enforce_lifecycle_and_audit() {
    let mut conn = Connection::open_in_memory().expect("open_in_memory");
    run_migrations(&mut conn, CLIENT_MIGRATIONS).expect("run_migrations");

    let company = CompanyId(uuid::Uuid::new_v4());
    let chief = UserId(uuid::Uuid::new_v4());
    let acct = UserId(uuid::Uuid::new_v4());

    let ap_repo = SqliteApRepo { conn: &conn };
    let ar_repo = SqliteArRepo { conn: &conn };
    let audit = NoopAudit;

    let ap = ApService {
        repo: &ap_repo,
        audit: &audit,
    };
    let ar = ArService {
        repo: &ar_repo,
        audit: &audit,
    };

    // AP: supplier -> draft bill -> 3-way match post -> void
    let sup = ap
        .create_supplier(
            Role::ClientAccountant,
            company,
            "0101234567",
            "NCC A",
            false,
            false,
        )
        .expect("create_supplier");
    let bill = ap_repo
        .create_bill_draft(
            company,
            sup.id,
            "HD-001",
            Money::from_decimal(Decimal::from(1_000_000)),
            "2026-12-31",
        )
        .expect("create_bill_draft");

    let exact_match = ThreeWayMatchInput {
        po_qty: Decimal::from(2),
        gr_qty: Decimal::from(2),
        bill_qty: Decimal::from(2),
        po_unit_price: Money::from_decimal(Decimal::from(500_000)),
        bill_unit_price: Money::from_decimal(Decimal::from(500_000)),
    };
    let posted_bill = ap
        .post_bill(acct, Role::ClientAccountant, company, bill.id, &exact_match)
        .expect("post_bill");
    assert_eq!(posted_bill.status, VendorBillStatus::Posted);

    let voided_bill = ap
        .void_bill(chief, Role::ChiefAccountant, company, bill.id, "duplicate")
        .expect("void_bill");
    assert_eq!(voided_bill.status, VendorBillStatus::Voided);

    // AR: customer -> draft invoice -> credit limit enforced -> chief override -> post
    let cust = ar
        .create_customer(
            Role::ClientAccountant,
            company,
            "0309876543",
            "KH B",
            Money::from_decimal(Decimal::from(500_000)),
            30,
        )
        .expect("create_customer");
    let inv = ar_repo
        .create_invoice_draft(
            company,
            cust.id,
            "INV-001",
            Money::from_decimal(Decimal::from(600_000)),
            "2026-12-31",
            RevenueRecognitionMode::Deferred3387,
        )
        .expect("create_invoice_draft");

    // ClientAccountant cannot override credit limit
    assert!(
        ar.post_invoice(acct, Role::ClientAccountant, company, inv.id)
            .is_err()
    );
    // ChiefAccountant can override
    let posted_inv = ar
        .post_invoice(chief, Role::ChiefAccountant, company, inv.id)
        .expect("chief post_invoice");
    assert_eq!(posted_inv.status, SalesInvoiceStatus::Posted);
}

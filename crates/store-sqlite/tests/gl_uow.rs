use std::sync::Arc;

use app::gl::dto::{
    ActorContext, ClosePeriodInput, CreateDraftInput, CreateDraftLineInput, PostVoucherInput,
    ReopenPeriodInput, VoidVoucherInput,
};
use app::gl::{GlService, GlUseCases};
use app::ports::Clock;
use domain::auth::Role;
use domain::gl::account::AccountingRegime;
use domain::{CompanyId, Money, UserId};
use rust_decimal::Decimal;
use store_sqlite::connection::SqliteConfig;
use store_sqlite::gl::{SqliteGlUnitOfWork, seed_company_gl};
use store_sqlite::pool::ClientPool;
use tempfile::tempdir;
use uuid::Uuid;

struct FixedClock(&'static str);
impl Clock for FixedClock {
    fn now_rfc3339(&self) -> String {
        self.0.to_owned()
    }
}

#[test]
fn sqlite_gl_uow_runs_full_voucher_and_period_lifecycle() {
    let dir = tempdir().expect("tempdir");
    let pool = Arc::new(ClientPool::new(dir.path(), 4, SqliteConfig::default()).expect("pool"));
    let cid = CompanyId(Uuid::parse_str("11111111-1111-4111-8111-111111111111").expect("uuid"));
    let maker = UserId(Uuid::new_v4());
    let chief = UserId(Uuid::new_v4());

    seed_company_gl(
        &pool,
        cid,
        AccountingRegime::Tt99_2025,
        "VND",
        None,
        &[
            ("1111", "Tien mat", "Debit"),
            ("5111", "Doanh thu", "Credit"),
        ],
    )
    .expect("seed gl");

    let uow = SqliteGlUnitOfWork::new(
        Arc::clone(&pool),
        Arc::new(FixedClock("2027-07-15T10:00:00Z")),
    );
    let svc = GlService::new(uow, Arc::new(FixedClock("2027-07-15T10:00:00Z")));

    let draft = svc
        .create_draft(
            ActorContext {
                user_id: maker,
                company_id: cid,
                role: Role::ClientAccountant,
            },
            CreateDraftInput {
                voucher_type: "pkt".to_owned(),
                posting_date: "2027-07-15".to_owned(),
                description: "Ban hang".to_owned(),
                intercompany: false,
                lines: vec![
                    CreateDraftLineInput {
                        account_code: "1111".to_owned(),
                        currency_code: "VND".to_owned(),
                        orig_amount: Money::from_decimal(Decimal::new(1_000_000, 0)),
                        fx_rate: Money::from_decimal(Decimal::ONE),
                        debit: Money::from_decimal(Decimal::new(1_000_000, 0)),
                        credit: Money::ZERO,
                        dim_dept: None,
                        dim_project: None,
                        branch_id: None,
                    },
                    CreateDraftLineInput {
                        account_code: "5111".to_owned(),
                        currency_code: "VND".to_owned(),
                        orig_amount: Money::from_decimal(Decimal::new(1_000_000, 0)),
                        fx_rate: Money::from_decimal(Decimal::ONE),
                        debit: Money::ZERO,
                        credit: Money::from_decimal(Decimal::new(1_000_000, 0)),
                        dim_dept: None,
                        dim_project: None,
                        branch_id: None,
                    },
                ],
            },
        )
        .expect("create draft");

    let posted = svc
        .post_voucher(
            ActorContext {
                user_id: chief,
                company_id: cid,
                role: Role::ChiefAccountant,
            },
            PostVoucherInput {
                voucher_id: draft.id,
            },
        )
        .expect("post");
    assert_eq!(
        posted.status,
        domain::gl::VoucherStatus::Posted {
            voucher_number: "PKT-202707-0001".to_owned(),
        }
    );

    let voided = svc
        .void_voucher(
            ActorContext {
                user_id: chief,
                company_id: cid,
                role: Role::ChiefAccountant,
            },
            VoidVoucherInput {
                voucher_id: draft.id,
                reason: "nhap nham".to_owned(),
            },
        )
        .expect("void");
    assert_eq!(
        voided.status,
        domain::gl::VoucherStatus::Voided {
            voucher_number: "PKT-202707-0001".to_owned(),
            reason: "nhap nham".to_owned(),
        }
    );

    svc.close_period(
        ActorContext {
            user_id: chief,
            company_id: cid,
            role: Role::ChiefAccountant,
        },
        ClosePeriodInput {
            year: 2027,
            month: 7,
        },
    )
    .expect("close");

    svc.reopen_period(
        ActorContext {
            user_id: chief,
            company_id: cid,
            role: Role::ChiefAccountant,
        },
        ReopenPeriodInput {
            year: 2027,
            month: 7,
            reason: "dieu chinh".to_owned(),
        },
    )
    .expect("reopen");
}

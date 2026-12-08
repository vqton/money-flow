use std::sync::Arc;

use app::gl::dto::{
    ActorContext, CreateDraftInput, CreateDraftLineInput, PostVoucherInput, VoidVoucherInput,
};
use app::gl::{GlService, GlUseCases};
use app::ports::Clock;
use domain::auth::Role;
use domain::gl::account::AccountingRegime;
use domain::gl::trial_balance::TrialBalanceRow;
use domain::{CompanyId, Money, UserId};
use rust_decimal::Decimal;
use store_sqlite::connection::SqliteConfig;
use store_sqlite::gl::{SqliteGlUnitOfWork, default_coa_seed, read_trial_balance, seed_company_gl};
use store_sqlite::pool::ClientPool;
use tempfile::tempdir;
use uuid::Uuid;

struct FixedClock(&'static str);
impl Clock for FixedClock {
    fn now_rfc3339(&self) -> String {
        self.0.to_owned()
    }
}

fn line(account_code: &str, debit: i64, credit: i64) -> CreateDraftLineInput {
    CreateDraftLineInput {
        account_code: account_code.to_owned(),
        debit: Money::from_decimal(Decimal::new(debit, 0)),
        credit: Money::from_decimal(Decimal::new(credit, 0)),
        currency_code: "VND".to_owned(),
        orig_amount: Money::from_decimal(Decimal::new(debit.max(credit), 0)),
        fx_rate: Money::from_decimal(Decimal::ONE),
        dim_dept: None,
        dim_project: None,
        branch_id: None,
    }
}

#[test]
fn read_trial_balance_includes_posted_and_excludes_draft_and_voided() {
    let dir = tempdir().expect("tempdir");
    let pool = Arc::new(ClientPool::new(dir.path(), 4, SqliteConfig::default()).expect("pool"));
    let cid = CompanyId(Uuid::parse_str("11111111-1111-4111-8111-111111111111").expect("uuid"));
    let maker = UserId(Uuid::new_v4());
    let chief = UserId(Uuid::new_v4());

    let tt99 = default_coa_seed(AccountingRegime::Tt99_2025);
    let tt133 = default_coa_seed(AccountingRegime::Tt133_2016);
    assert!(!tt99.is_empty());
    assert!(!tt133.is_empty());

    seed_company_gl(&pool, cid, AccountingRegime::Tt99_2025, "VND", None, tt99).expect("seed gl");

    let clock = Arc::new(FixedClock("2027-07-15T10:00:00Z"));
    let uow = SqliteGlUnitOfWork::new(Arc::clone(&pool), clock.clone());
    let svc = GlService::new(uow, clock);
    let maker_ctx = ActorContext {
        user_id: maker,
        company_id: cid,
        role: Role::ClientAccountant,
    };
    let chief_ctx = ActorContext {
        user_id: chief,
        company_id: cid,
        role: Role::ChiefAccountant,
    };

    // 1. Posted voucher (included)
    let v1 = svc
        .create_draft(
            maker_ctx,
            CreateDraftInput {
                voucher_type: "PT".to_owned(),
                posting_date: "2027-07-15".to_owned(),
                description: "Posted receipt".to_owned(),
                intercompany: false,
                lines: vec![line("1111", 100_000, 0), line("5111", 0, 100_000)],
            },
        )
        .expect("draft v1");
    svc.post_voucher(chief_ctx, PostVoucherInput { voucher_id: v1.id })
        .expect("post v1");

    // 2. Draft voucher (excluded)
    svc.create_draft(
        maker_ctx,
        CreateDraftInput {
            voucher_type: "PT".to_owned(),
            posting_date: "2027-07-16".to_owned(),
            description: "Draft only".to_owned(),
            intercompany: false,
            lines: vec![line("1111", 50_000, 0), line("5111", 0, 50_000)],
        },
    )
    .expect("draft v2");

    // 3. Voided voucher (excluded)
    let v3 = svc
        .create_draft(
            maker_ctx,
            CreateDraftInput {
                voucher_type: "PT".to_owned(),
                posting_date: "2027-07-17".to_owned(),
                description: "To void".to_owned(),
                intercompany: false,
                lines: vec![line("1111", 25_000, 0), line("5111", 0, 25_000)],
            },
        )
        .expect("draft v3");
    svc.post_voucher(chief_ctx, PostVoucherInput { voucher_id: v3.id })
        .expect("post v3");
    svc.void_voucher(
        chief_ctx,
        VoidVoucherInput {
            voucher_id: v3.id,
            reason: "Mistake".to_owned(),
        },
    )
    .expect("void v3");

    let rows: Vec<TrialBalanceRow> =
        read_trial_balance(&pool, cid, 2027, 7).expect("read trial balance");

    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].account_code, "1111");
    assert_eq!(
        rows[0].debit_total,
        Money::from_decimal(Decimal::new(100_000, 0))
    );
    assert_eq!(rows[0].credit_total, Money::from_decimal(Decimal::ZERO));
    assert_eq!(rows[1].account_code, "5111");
    assert_eq!(rows[1].debit_total, Money::from_decimal(Decimal::ZERO));
    assert_eq!(
        rows[1].credit_total,
        Money::from_decimal(Decimal::new(100_000, 0))
    );
}

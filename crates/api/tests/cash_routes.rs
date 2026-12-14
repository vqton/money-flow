use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use api::auth::{AuthBackend, SessionContext};
use api::gl::TrialBalanceBackend;
use api::{ApiError, router_with_gl_reports_and_cash};
use app::AppError;
use app::cash::{
    BankAccountOutput, BankStatementImportOutput, BankStatementLineOutput, BankStatementLineStatus,
    CashBalanceOutput, CashUseCases, CashVoucherOutput, CreateBankAccountInput,
    CreateCashDraftInput, ImportBankStatementsInput, PostCashVoucherInput, VoidCashVoucherInput,
};
use app::gl::{
    ActorContext, ClosePeriodInput, CreateDraftInput, GlUseCases, PeriodOutput, PostVoucherInput,
    ReopenPeriodInput, VoidVoucherInput, VoucherOutput,
};
use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use domain::auth::Role;
use domain::cash::{CashVoucherKind, MatchConfidence, PaymentMethod, StatementMatch};
use domain::gl::VoucherStatus;
use domain::gl::trial_balance::TrialBalanceRow;
use domain::{
    AccountingError, BankAccountId, BankStatementLineId, CashVoucherId, CompanyId, Money, UserId,
    VoucherId,
};
use http_body_util::BodyExt;
use tower::ServiceExt;
use uuid::Uuid;

#[derive(Default)]
struct FakeAuth {
    sessions: Mutex<HashMap<String, SessionContext>>,
    roles: Mutex<HashMap<(UserId, CompanyId), Role>>,
}

impl FakeAuth {
    fn seed_session(&self, token: &str, user_id: UserId, is_system_admin: bool) {
        self.sessions.lock().expect("lock").insert(
            token.to_owned(),
            SessionContext {
                session_id: format!("sid-{token}"),
                user_id,
                is_system_admin,
            },
        );
    }

    fn seed_company_role(&self, user_id: UserId, company_id: CompanyId, role: Role) {
        self.roles
            .lock()
            .expect("lock")
            .insert((user_id, company_id), role);
    }
}

impl AuthBackend for FakeAuth {
    fn login(
        &self,
        _username: &str,
        _password: &str,
    ) -> Result<(String, UserId, String), ApiError> {
        Err(ApiError::unauthorized("unused"))
    }

    fn resolve_session(&self, token: &str) -> Result<SessionContext, ApiError> {
        self.sessions
            .lock()
            .expect("lock")
            .get(token)
            .cloned()
            .ok_or_else(|| ApiError::unauthorized("invalid or expired session"))
    }

    fn revoke_session(&self, _session_id: &str) -> Result<(), ApiError> {
        Ok(())
    }

    fn create_user(
        &self,
        _username: &str,
        _password: &str,
        _is_system_admin: bool,
    ) -> Result<UserId, ApiError> {
        Ok(UserId(Uuid::new_v4()))
    }

    fn assign_company(
        &self,
        _user_id: UserId,
        _company_id: &str,
        _role: &str,
    ) -> Result<(), ApiError> {
        Ok(())
    }

    fn user_company_role(
        &self,
        user_id: UserId,
        company_id: CompanyId,
    ) -> Result<Option<Role>, ApiError> {
        Ok(self
            .roles
            .lock()
            .expect("lock")
            .get(&(user_id, company_id))
            .copied())
    }
}

struct StubGl;

impl GlUseCases for StubGl {
    fn create_draft(
        &self,
        _actor: ActorContext,
        _input: CreateDraftInput,
    ) -> Result<VoucherOutput, AppError> {
        unimplemented!()
    }

    fn post_voucher(
        &self,
        _actor: ActorContext,
        _input: PostVoucherInput,
    ) -> Result<VoucherOutput, AppError> {
        unimplemented!()
    }

    fn void_voucher(
        &self,
        _actor: ActorContext,
        _input: VoidVoucherInput,
    ) -> Result<VoucherOutput, AppError> {
        unimplemented!()
    }

    fn close_period(
        &self,
        _actor: ActorContext,
        _input: ClosePeriodInput,
    ) -> Result<PeriodOutput, AppError> {
        unimplemented!()
    }

    fn reopen_period(
        &self,
        _actor: ActorContext,
        _input: ReopenPeriodInput,
    ) -> Result<PeriodOutput, AppError> {
        unimplemented!()
    }
}

struct StubTrialBalance;

impl TrialBalanceBackend for StubTrialBalance {
    fn trial_balance(
        &self,
        _company_id: CompanyId,
        _year: i32,
        _month: u8,
    ) -> Result<Vec<TrialBalanceRow>, AppError> {
        Ok(Vec::new())
    }
}

enum CashMode {
    Nominal,
    Error(AppError),
}

struct FakeCash {
    mode: CashMode,
    last_actor: Mutex<Option<ActorContext>>,
}

impl FakeCash {
    fn nominal() -> Self {
        Self {
            mode: CashMode::Nominal,
            last_actor: Mutex::new(None),
        }
    }

    fn with_error(err: AppError) -> Self {
        Self {
            mode: CashMode::Error(err),
            last_actor: Mutex::new(None),
        }
    }

    fn record_actor(&self, actor: ActorContext) {
        *self.last_actor.lock().expect("lock") = Some(actor);
    }

    fn sample_bank_account(company_id: CompanyId, id: BankAccountId) -> BankAccountOutput {
        BankAccountOutput {
            id,
            company_id,
            bank_acc_no: "0011223344".to_owned(),
            bank_name: "Vietcombank".to_owned(),
            currency_code: "VND".to_owned(),
            gl_account_code: "1121".to_owned(),
            overdraft_limit: Money::ZERO,
            is_active: true,
            created_at: "2027-07-15T09:00:00Z".to_owned(),
        }
    }

    fn sample_voucher(
        actor: ActorContext,
        id: CashVoucherId,
        kind: CashVoucherKind,
        status: VoucherStatus,
    ) -> CashVoucherOutput {
        let payment_method = kind.payment_method();
        let is_draft = matches!(status, VoucherStatus::Draft);
        let is_voided = matches!(status, VoucherStatus::Voided { .. });
        let gl_voucher_id = if is_draft {
            None
        } else {
            Some(VoucherId(Uuid::new_v4()))
        };
        CashVoucherOutput {
            id,
            company_id: actor.company_id,
            kind,
            payment_method,
            bank_account_id: if payment_method == PaymentMethod::Bank {
                Some(BankAccountId(Uuid::new_v4()))
            } else {
                None
            },
            cash_account_code: if payment_method == PaymentMethod::Bank {
                "1121".to_owned()
            } else {
                "1111".to_owned()
            },
            counterpart_account_code: "131".to_owned(),
            currency_code: "VND".to_owned(),
            orig_amount: Money::parse_exact("2000000").expect("money"),
            fx_rate: Money::parse_exact("1").expect("money"),
            amount_vnd: Money::parse_exact("2000000").expect("money"),
            posting_date: "2027-07-15".to_owned(),
            period_year: 2027,
            period_month: 7,
            description: "Cash voucher".to_owned(),
            supplier_tax_code: None,
            invoice_ref: Some("INV-001".to_owned()),
            vat_deductible: true,
            cit_deductible: true,
            compliance_reason: None,
            status,
            gl_voucher_id,
            maker_id: actor.user_id,
            checker_id: if is_draft { None } else { Some(actor.user_id) },
            voided_by: if is_voided { Some(actor.user_id) } else { None },
            created_at: "2027-07-15T09:00:00Z".to_owned(),
            posted_at: if is_draft {
                None
            } else {
                Some("2027-07-15T09:05:00Z".to_owned())
            },
            voided_at: if is_voided {
                Some("2027-07-15T09:10:00Z".to_owned())
            } else {
                None
            },
        }
    }
}

impl CashUseCases for FakeCash {
    fn create_bank_account(
        &self,
        actor: ActorContext,
        input: CreateBankAccountInput,
    ) -> Result<BankAccountOutput, AppError> {
        self.record_actor(actor);
        match &self.mode {
            CashMode::Nominal => Ok(BankAccountOutput {
                id: BankAccountId(Uuid::new_v4()),
                company_id: actor.company_id,
                bank_acc_no: input.bank_acc_no,
                bank_name: input.bank_name,
                currency_code: input.currency_code,
                gl_account_code: input.gl_account_code,
                overdraft_limit: input.overdraft_limit,
                is_active: true,
                created_at: "2027-07-15T09:00:00Z".to_owned(),
            }),
            CashMode::Error(err) => Err(err.clone()),
        }
    }

    fn list_bank_accounts(&self, actor: ActorContext) -> Result<Vec<BankAccountOutput>, AppError> {
        self.record_actor(actor);
        match &self.mode {
            CashMode::Nominal => Ok(vec![Self::sample_bank_account(
                actor.company_id,
                BankAccountId(Uuid::new_v4()),
            )]),
            CashMode::Error(err) => Err(err.clone()),
        }
    }

    fn create_cash_draft(
        &self,
        actor: ActorContext,
        input: CreateCashDraftInput,
    ) -> Result<CashVoucherOutput, AppError> {
        self.record_actor(actor);
        match &self.mode {
            CashMode::Nominal => {
                let mut out = Self::sample_voucher(
                    actor,
                    CashVoucherId(Uuid::new_v4()),
                    input.kind,
                    VoucherStatus::Draft,
                );
                out.bank_account_id = input.bank_account_id;
                out.cash_account_code = input.cash_account_code;
                out.counterpart_account_code = input.counterpart_account_code;
                out.currency_code = input.currency_code;
                out.orig_amount = input.orig_amount;
                out.fx_rate = input.fx_rate;
                out.amount_vnd = input.orig_amount;
                out.posting_date = input.posting_date;
                out.description = input.description;
                out.supplier_tax_code = input.supplier_tax_code;
                out.invoice_ref = input.invoice_ref;
                Ok(out)
            }
            CashMode::Error(err) => Err(err.clone()),
        }
    }

    fn post_cash_voucher(
        &self,
        actor: ActorContext,
        input: PostCashVoucherInput,
    ) -> Result<CashVoucherOutput, AppError> {
        self.record_actor(actor);
        match &self.mode {
            CashMode::Nominal => Ok(Self::sample_voucher(
                actor,
                input.cash_voucher_id,
                CashVoucherKind::CreditAdvice,
                VoucherStatus::Posted {
                    voucher_number: "BC-202707-0001".to_owned(),
                },
            )),
            CashMode::Error(err) => Err(err.clone()),
        }
    }

    fn void_cash_voucher(
        &self,
        actor: ActorContext,
        input: VoidCashVoucherInput,
    ) -> Result<CashVoucherOutput, AppError> {
        self.record_actor(actor);
        match &self.mode {
            CashMode::Nominal => Ok(Self::sample_voucher(
                actor,
                input.cash_voucher_id,
                CashVoucherKind::CreditAdvice,
                VoucherStatus::Voided {
                    voucher_number: "BC-202707-0001".to_owned(),
                    reason: input.reason,
                },
            )),
            CashMode::Error(err) => Err(err.clone()),
        }
    }

    fn import_bank_statements(
        &self,
        actor: ActorContext,
        input: ImportBankStatementsInput,
    ) -> Result<BankStatementImportOutput, AppError> {
        self.record_actor(actor);
        match &self.mode {
            CashMode::Nominal => {
                let line_id = BankStatementLineId(Uuid::new_v4());
                let voucher_id = CashVoucherId(Uuid::new_v4());
                let first = input.lines.first().expect("line");
                Ok(BankStatementImportOutput {
                    bank_account_id: input.bank_account_id,
                    imported_count: input.lines.len(),
                    matched_count: 1,
                    lines: vec![BankStatementLineOutput {
                        id: line_id,
                        company_id: actor.company_id,
                        bank_account_id: input.bank_account_id,
                        tx_date: first.tx_date.clone(),
                        is_credit: first.is_credit,
                        amount: first.amount,
                        description: first.description.clone(),
                        reference: first.reference.clone(),
                        status: BankStatementLineStatus::Matched,
                        matched_cash_voucher_id: Some(voucher_id),
                        imported_at: "2027-07-15T10:00:00Z".to_owned(),
                    }],
                    matches: vec![StatementMatch {
                        statement_line_id: line_id,
                        cash_voucher_id: voucher_id,
                        confidence: MatchConfidence::ExactWithRef,
                    }],
                })
            }
            CashMode::Error(err) => Err(err.clone()),
        }
    }

    fn get_cash_balance(
        &self,
        actor: ActorContext,
        account_code: &str,
    ) -> Result<CashBalanceOutput, AppError> {
        self.record_actor(actor);
        match &self.mode {
            CashMode::Nominal => Ok(CashBalanceOutput {
                company_id: actor.company_id,
                account_code: account_code.to_owned(),
                currency_code: "VND".to_owned(),
                balance_vnd: Money::parse_exact("5000000").expect("money"),
            }),
            CashMode::Error(err) => Err(err.clone()),
        }
    }
}

fn build_app(auth: Arc<FakeAuth>, cash: Arc<FakeCash>) -> Router {
    router_with_gl_reports_and_cash(auth, Arc::new(StubGl), Arc::new(StubTrialBalance), cash)
}

fn bank_account_payload() -> &'static str {
    r#"{
        "bank_acc_no": "0011223344",
        "bank_name": "Vietcombank",
        "currency_code": "VND",
        "gl_account_code": "1121",
        "overdraft_limit": "1000000"
    }"#
}

fn cash_voucher_payload(bank_id: BankAccountId) -> String {
    format!(
        r#"{{
            "kind": "BC",
            "bank_account_id": "{bank_id}",
            "cash_account_code": "1121",
            "counterpart_account_code": "131",
            "currency_code": "VND",
            "orig_amount": "2000000",
            "fx_rate": "1",
            "posting_date": "2027-07-15",
            "description": "Customer transfer",
            "invoice_ref": "INV-001"
        }}"#
    )
}

fn import_payload(bank_id: BankAccountId) -> String {
    format!(
        r#"{{
            "bank_account_id": "{bank_id}",
            "lines": [
                {{
                    "tx_date": "2027-07-15",
                    "is_credit": true,
                    "amount": "2000000",
                    "description": "Transfer in",
                    "reference": "INV-001"
                }}
            ]
        }}"#
    )
}

#[tokio::test]
async fn cash_routes_require_authentication_401() {
    let auth = Arc::new(FakeAuth::default());
    let cash = Arc::new(FakeCash::nominal());
    let app = build_app(auth, cash);

    let cid = CompanyId::new("0101234567");
    let vid = CashVoucherId(Uuid::new_v4());
    let bank_id = BankAccountId(Uuid::new_v4());

    let routes = [
        (
            "POST",
            format!("/api/v1/companies/{cid}/cash/bank-accounts"),
            bank_account_payload().to_owned(),
        ),
        (
            "GET",
            format!("/api/v1/companies/{cid}/cash/bank-accounts"),
            String::new(),
        ),
        (
            "GET",
            format!("/api/v1/companies/{cid}/cash/balance?account_code=1111"),
            String::new(),
        ),
        (
            "POST",
            format!("/api/v1/companies/{cid}/cash/vouchers"),
            cash_voucher_payload(bank_id),
        ),
        (
            "POST",
            format!("/api/v1/companies/{cid}/cash/vouchers/{vid}/post"),
            String::new(),
        ),
        (
            "POST",
            format!("/api/v1/companies/{cid}/cash/vouchers/{vid}/void"),
            r#"{"reason":"mistake"}"#.to_owned(),
        ),
        (
            "POST",
            format!("/api/v1/companies/{cid}/cash/bank-statements/import"),
            import_payload(bank_id),
        ),
    ];

    for (method, uri, body) in routes {
        let mut builder = Request::builder().method(method).uri(&uri);
        if !body.is_empty() {
            builder = builder.header("content-type", "application/json");
        }
        let resp = app
            .clone()
            .oneshot(builder.body(Body::from(body)).expect("req"))
            .await
            .expect("resp");
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED, "{method} {uri}");
    }
}

#[tokio::test]
async fn cash_routes_reject_system_admin_and_unassigned_user_403() {
    let auth = Arc::new(FakeAuth::default());
    let admin_uid = UserId(Uuid::new_v4());
    let outsider_uid = UserId(Uuid::new_v4());
    let target_cid = CompanyId::new("0101234567");
    let other_cid = CompanyId::new("0201234567");

    auth.seed_session("tok-admin", admin_uid, true);
    auth.seed_company_role(admin_uid, target_cid, Role::ChiefAccountant);
    auth.seed_session("tok-outsider", outsider_uid, false);
    auth.seed_company_role(outsider_uid, other_cid, Role::ChiefAccountant);

    let cash = Arc::new(FakeCash::nominal());
    let app = build_app(auth, cash);
    let vid = CashVoucherId(Uuid::new_v4());
    let bank_id = BankAccountId(Uuid::new_v4());

    let routes = [
        (
            "POST",
            format!("/api/v1/companies/{target_cid}/cash/bank-accounts"),
            bank_account_payload().to_owned(),
        ),
        (
            "GET",
            format!("/api/v1/companies/{target_cid}/cash/bank-accounts"),
            String::new(),
        ),
        (
            "GET",
            format!("/api/v1/companies/{target_cid}/cash/balance?account_code=1111"),
            String::new(),
        ),
        (
            "POST",
            format!("/api/v1/companies/{target_cid}/cash/vouchers"),
            cash_voucher_payload(bank_id),
        ),
        (
            "POST",
            format!("/api/v1/companies/{target_cid}/cash/vouchers/{vid}/post"),
            String::new(),
        ),
        (
            "POST",
            format!("/api/v1/companies/{target_cid}/cash/vouchers/{vid}/void"),
            r#"{"reason":"mistake"}"#.to_owned(),
        ),
        (
            "POST",
            format!("/api/v1/companies/{target_cid}/cash/bank-statements/import"),
            import_payload(bank_id),
        ),
    ];

    for token in ["tok-admin", "tok-outsider"] {
        for (method, uri, body) in &routes {
            let mut builder = Request::builder()
                .method(*method)
                .uri(uri)
                .header("authorization", format!("Bearer {token}"));
            if !body.is_empty() {
                builder = builder.header("content-type", "application/json");
            }
            let resp = app
                .clone()
                .oneshot(builder.body(Body::from(body.clone())).expect("req"))
                .await
                .expect("resp");
            assert_eq!(
                resp.status(),
                StatusCode::FORBIDDEN,
                "token={token} {method} {uri}"
            );
        }
    }
}

#[tokio::test]
async fn cash_routes_nominal_flows_201_and_200() {
    let auth = Arc::new(FakeAuth::default());
    let uid = UserId(Uuid::new_v4());
    let cid = CompanyId::new("0101234567");
    auth.seed_session("tok-chief", uid, false);
    auth.seed_company_role(uid, cid, Role::ChiefAccountant);

    let cash = Arc::new(FakeCash::nominal());
    let app = build_app(auth, Arc::clone(&cash));

    // 1. Create bank account -> 201 Created
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1/companies/{cid}/cash/bank-accounts"))
                .header("authorization", "Bearer tok-chief")
                .header("content-type", "application/json")
                .body(Body::from(bank_account_payload()))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(resp.status(), StatusCode::CREATED);
    let bytes = resp.into_body().collect().await.expect("body").to_bytes();
    let bank_json: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(bank_json["gl_account_code"], "1121");
    assert_eq!(bank_json["overdraft_limit"], "1000000");
    let bank_id = BankAccountId(
        Uuid::parse_str(bank_json["id"].as_str().expect("id")).expect("valid bank uuid"),
    );
    assert_eq!(
        cash.last_actor.lock().expect("lock").map(|a| a.role),
        Some(Role::ChiefAccountant)
    );

    // 2. List bank accounts -> 200 OK
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri(format!("/api/v1/companies/{cid}/cash/bank-accounts"))
                .header("authorization", "Bearer tok-chief")
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(resp.status(), StatusCode::OK);
    let bytes = resp.into_body().collect().await.expect("body").to_bytes();
    let list_json: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(list_json.as_array().expect("array").len(), 1);

    // 3. Get cash balance -> 200 OK
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri(format!(
                    "/api/v1/companies/{cid}/cash/balance?account_code=1111"
                ))
                .header("authorization", "Bearer tok-chief")
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(resp.status(), StatusCode::OK);
    let bytes = resp.into_body().collect().await.expect("body").to_bytes();
    let bal_json: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(bal_json["account_code"], "1111");
    assert_eq!(bal_json["balance_vnd"], "5000000");

    // 4. Create cash voucher draft -> 201 Created
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1/companies/{cid}/cash/vouchers"))
                .header("authorization", "Bearer tok-chief")
                .header("content-type", "application/json")
                .body(Body::from(cash_voucher_payload(bank_id)))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(resp.status(), StatusCode::CREATED);
    let bytes = resp.into_body().collect().await.expect("body").to_bytes();
    let draft_json: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(draft_json["status"], "DRAFT");
    assert_eq!(draft_json["kind"], "BC");
    let vid = draft_json["id"].as_str().expect("id");

    // 5. Post cash voucher -> 200 OK
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1/companies/{cid}/cash/vouchers/{vid}/post"))
                .header("authorization", "Bearer tok-chief")
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(resp.status(), StatusCode::OK);
    let bytes = resp.into_body().collect().await.expect("body").to_bytes();
    let post_json: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(post_json["status"], "POSTED");
    assert_eq!(post_json["voucher_number"], "BC-202707-0001");

    // 6. Void cash voucher -> 200 OK
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1/companies/{cid}/cash/vouchers/{vid}/void"))
                .header("authorization", "Bearer tok-chief")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"reason":"duplicate bank advice"}"#))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(resp.status(), StatusCode::OK);
    let bytes = resp.into_body().collect().await.expect("body").to_bytes();
    let void_json: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(void_json["status"], "VOIDED");

    // 7. Import bank statements -> 200 OK
    let resp = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!(
                    "/api/v1/companies/{cid}/cash/bank-statements/import"
                ))
                .header("authorization", "Bearer tok-chief")
                .header("content-type", "application/json")
                .body(Body::from(import_payload(bank_id)))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(resp.status(), StatusCode::OK);
    let bytes = resp.into_body().collect().await.expect("body").to_bytes();
    let import_json: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(import_json["imported_count"], 1);
    assert_eq!(import_json["matched_count"], 1);
    assert_eq!(import_json["matches"][0]["confidence"], "ExactWithRef");
}

#[tokio::test]
async fn cash_routes_map_negative_cash_and_errors_correctly() {
    let cid = CompanyId::new("0101234567");
    let vid = CashVoucherId(Uuid::new_v4());

    let cases = [
        (
            AppError::Domain(AccountingError::NegativeCashBalance("1111".to_owned())),
            StatusCode::UNPROCESSABLE_ENTITY,
            "NEGATIVE_CASH_BALANCE",
        ),
        (
            AppError::Domain(AccountingError::PeriodClosed("2027-07".to_owned())),
            StatusCode::UNPROCESSABLE_ENTITY,
            "PERIOD_CLOSED",
        ),
        (
            AppError::Conflict("cannot void a reconciled bank voucher".to_owned()),
            StatusCode::CONFLICT,
            "CONFLICT",
        ),
    ];

    for (err, expected_status, expected_code) in cases {
        let auth = Arc::new(FakeAuth::default());
        let uid = UserId(Uuid::new_v4());
        auth.seed_session("tok-chief", uid, false);
        auth.seed_company_role(uid, cid, Role::ChiefAccountant);
        let cash = Arc::new(FakeCash::with_error(err));
        let app = build_app(auth, cash);

        let resp = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(format!("/api/v1/companies/{cid}/cash/vouchers/{vid}/post"))
                    .header("authorization", "Bearer tok-chief")
                    .body(Body::empty())
                    .expect("req"),
            )
            .await
            .expect("resp");
        assert_eq!(resp.status(), expected_status);
        let bytes = resp.into_body().collect().await.expect("body").to_bytes();
        let json: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
        assert_eq!(json["code"], expected_code);
    }

    // Invalid cash voucher kind -> 400 VALIDATION_ERROR
    let auth = Arc::new(FakeAuth::default());
    let uid = UserId(Uuid::new_v4());
    auth.seed_session("tok-maker", uid, false);
    auth.seed_company_role(uid, cid, Role::ClientAccountant);
    let app = build_app(auth, Arc::new(FakeCash::nominal()));
    let resp = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1/companies/{cid}/cash/vouchers"))
                .header("authorization", "Bearer tok-maker")
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{
                        "kind": "INVALID",
                        "cash_account_code": "1111",
                        "counterpart_account_code": "331",
                        "orig_amount": "1000",
                        "posting_date": "2027-07-15",
                        "description": "bad kind"
                    }"#,
                ))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    let bytes = resp.into_body().collect().await.expect("body").to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(json["code"], "VALIDATION_ERROR");
}

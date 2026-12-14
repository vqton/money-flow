use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use api::auth::{AuthBackend, SessionContext};
use api::{ApiError, router_with_gl};
use app::AppError;
use app::gl::{
    ActorContext, ClosePeriodInput, CreateDraftInput, GlUseCases, PeriodOutput, PostVoucherInput,
    ReopenPeriodInput, VoidVoucherInput, VoucherOutput,
};
use axum::body::Body;
use axum::http::{Request, StatusCode};
use domain::auth::Role;
use domain::gl::VoucherStatus;
use domain::{AccountingError, CompanyId, Money, UserId, VoucherId};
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

enum GlMode {
    Nominal,
    Error(AppError),
}

struct FakeGl {
    mode: GlMode,
}

impl FakeGl {
    fn nominal() -> Self {
        Self {
            mode: GlMode::Nominal,
        }
    }

    fn with_error(err: AppError) -> Self {
        Self {
            mode: GlMode::Error(err),
        }
    }

    fn sample_voucher(
        company_id: CompanyId,
        voucher_id: VoucherId,
        status: VoucherStatus,
        maker_id: UserId,
    ) -> VoucherOutput {
        VoucherOutput {
            id: voucher_id,
            company_id,
            voucher_type: "PC".to_owned(),
            period_year: 2026,
            period_month: 12,
            posting_date: "2026-12-08".to_owned(),
            description: "Test voucher".to_owned(),
            checker_id: if matches!(status, VoucherStatus::Draft) {
                None
            } else {
                Some(maker_id)
            },
            voided_by: if matches!(status, VoucherStatus::Voided { .. }) {
                Some(maker_id)
            } else {
                None
            },
            created_at: "2026-12-08T01:00:00Z".to_owned(),
            posted_at: if matches!(status, VoucherStatus::Draft) {
                None
            } else {
                Some("2026-12-08T01:01:00Z".to_owned())
            },
            voided_at: if matches!(status, VoucherStatus::Voided { .. }) {
                Some("2026-12-08T01:02:00Z".to_owned())
            } else {
                None
            },
            status,
            total_amount: Money::parse_exact("100000").expect("money"),
            intercompany: false,
            maker_id,
            lines: Vec::new(),
        }
    }
}

impl GlUseCases for FakeGl {
    fn create_draft(
        &self,
        actor: ActorContext,
        _input: CreateDraftInput,
    ) -> Result<VoucherOutput, AppError> {
        match &self.mode {
            GlMode::Nominal => Ok(Self::sample_voucher(
                actor.company_id,
                VoucherId(Uuid::new_v4()),
                VoucherStatus::Draft,
                actor.user_id,
            )),
            GlMode::Error(err) => Err(err.clone()),
        }
    }

    fn post_voucher(
        &self,
        actor: ActorContext,
        input: PostVoucherInput,
    ) -> Result<VoucherOutput, AppError> {
        match &self.mode {
            GlMode::Nominal => Ok(Self::sample_voucher(
                actor.company_id,
                input.voucher_id,
                VoucherStatus::Posted {
                    voucher_number: "PC-2026-12-0001".to_owned(),
                },
                actor.user_id,
            )),
            GlMode::Error(err) => Err(err.clone()),
        }
    }

    fn void_voucher(
        &self,
        actor: ActorContext,
        input: VoidVoucherInput,
    ) -> Result<VoucherOutput, AppError> {
        match &self.mode {
            GlMode::Nominal => Ok(Self::sample_voucher(
                actor.company_id,
                input.voucher_id,
                VoucherStatus::Voided {
                    voucher_number: "PC-2026-12-0001".to_owned(),
                    reason: input.reason,
                },
                actor.user_id,
            )),
            GlMode::Error(err) => Err(err.clone()),
        }
    }

    fn close_period(
        &self,
        actor: ActorContext,
        input: ClosePeriodInput,
    ) -> Result<PeriodOutput, AppError> {
        match &self.mode {
            GlMode::Nominal => Ok(PeriodOutput {
                company_id: actor.company_id,
                year: input.year,
                month: input.month,
                is_closed: true,
                closed_by: Some(actor.user_id),
                closed_at: Some("2026-12-08T01:03:00Z".to_owned()),
            }),
            GlMode::Error(err) => Err(err.clone()),
        }
    }

    fn reopen_period(
        &self,
        actor: ActorContext,
        input: ReopenPeriodInput,
    ) -> Result<PeriodOutput, AppError> {
        match &self.mode {
            GlMode::Nominal => Ok(PeriodOutput {
                company_id: actor.company_id,
                year: input.year,
                month: input.month,
                is_closed: false,
                closed_by: None,
                closed_at: None,
            }),
            GlMode::Error(err) => Err(err.clone()),
        }
    }
}

fn draft_payload() -> &'static str {
    r#"{
        "voucher_type": "PC",
        "posting_date": "2026-12-08",
        "description": "Cash payment",
        "lines": [
            {"account_code": "1111", "debit": "100000", "credit": "0"},
            {"account_code": "5111", "debit": "0", "credit": "100000"}
        ]
    }"#
}

#[tokio::test]
async fn gl_routes_require_authentication_401() {
    let auth = Arc::new(FakeAuth::default());
    let gl = Arc::new(FakeGl::nominal());
    let app = router_with_gl(auth, gl);

    let cid = Uuid::new_v4();
    let vid = Uuid::new_v4();

    let routes = [
        (format!("/api/v1/companies/{cid}/vouchers"), draft_payload()),
        (format!("/api/v1/companies/{cid}/vouchers/{vid}/post"), ""),
        (
            format!("/api/v1/companies/{cid}/vouchers/{vid}/void"),
            r#"{"reason":"mistake"}"#,
        ),
        (format!("/api/v1/companies/{cid}/periods/2026/12/close"), ""),
        (
            format!("/api/v1/companies/{cid}/periods/2026/12/reopen"),
            r#"{"reason":"audit"}"#,
        ),
    ];

    for (uri, body) in routes {
        let mut builder = Request::builder().method("POST").uri(&uri);
        if !body.is_empty() {
            builder = builder.header("content-type", "application/json");
        }
        let resp = app
            .clone()
            .oneshot(builder.body(Body::from(body.to_owned())).expect("req"))
            .await
            .expect("resp");
        assert_eq!(resp.status(), StatusCode::UNAUTHORIZED, "uri={uri}");
    }
}

#[tokio::test]
async fn gl_routes_nominal_flows_201_and_200() {
    let auth = Arc::new(FakeAuth::default());
    let uid = UserId(Uuid::new_v4());
    let cid = CompanyId::new("0101234567");
    auth.seed_session("tok-chief", uid, false);
    auth.seed_company_role(uid, cid, Role::ChiefAccountant);
    let gl = Arc::new(FakeGl::nominal());
    let app = router_with_gl(auth, gl);

    let vid = Uuid::new_v4();

    // 1. Create draft -> 201 Created
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1/companies/{cid}/vouchers"))
                .header("authorization", "Bearer tok-chief")
                .header("content-type", "application/json")
                .body(Body::from(draft_payload()))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(resp.status(), StatusCode::CREATED);
    let bytes = resp.into_body().collect().await.expect("body").to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(json["status"], "DRAFT");

    // 2. Post voucher -> 200 OK
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1/companies/{cid}/vouchers/{vid}/post"))
                .header("authorization", "Bearer tok-chief")
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(resp.status(), StatusCode::OK);
    let bytes = resp.into_body().collect().await.expect("body").to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(json["status"], "POSTED");

    // 3. Void voucher -> 200 OK
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1/companies/{cid}/vouchers/{vid}/void"))
                .header("authorization", "Bearer tok-chief")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"reason":"duplicate entry"}"#))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(resp.status(), StatusCode::OK);
    let bytes = resp.into_body().collect().await.expect("body").to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(json["status"], "VOIDED");

    // 4. Close period -> 200 OK
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1/companies/{cid}/periods/2026/12/close"))
                .header("authorization", "Bearer tok-chief")
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(resp.status(), StatusCode::OK);
    let bytes = resp.into_body().collect().await.expect("body").to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(json["is_closed"], true);

    // 5. Reopen period -> 200 OK
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri(format!("/api/v1/companies/{cid}/periods/2026/12/reopen"))
                .header("authorization", "Bearer tok-chief")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"reason":"audit adjustment"}"#))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(resp.status(), StatusCode::OK);
    let bytes = resp.into_body().collect().await.expect("body").to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&bytes).expect("json");
    assert_eq!(json["is_closed"], false);
}

#[tokio::test]
async fn gl_routes_map_app_errors_to_422_403_400() {
    let cid = CompanyId::new("0101234567");
    let vid = Uuid::new_v4();

    let cases = [
        (
            AppError::Domain(AccountingError::PeriodClosed("2026-12".to_owned())),
            StatusCode::UNPROCESSABLE_ENTITY,
        ),
        (
            AppError::Forbidden("Maker != Checker".to_owned()),
            StatusCode::FORBIDDEN,
        ),
        (
            AppError::Validation("invalid posting_date".to_owned()),
            StatusCode::BAD_REQUEST,
        ),
    ];

    for (err, expected_status) in cases {
        let auth = Arc::new(FakeAuth::default());
        let uid = UserId(Uuid::new_v4());
        auth.seed_session("tok-chief", uid, false);
        auth.seed_company_role(uid, cid, Role::ChiefAccountant);
        let gl = Arc::new(FakeGl::with_error(err));
        let app = router_with_gl(auth, gl);

        let resp = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri(format!("/api/v1/companies/{cid}/vouchers/{vid}/post"))
                    .header("authorization", "Bearer tok-chief")
                    .body(Body::empty())
                    .expect("req"),
            )
            .await
            .expect("resp");
        assert_eq!(resp.status(), expected_status);
    }
}

#[tokio::test]
async fn gl_routes_reject_system_admin_and_unassigned_user_403() {
    let auth = Arc::new(FakeAuth::default());
    let admin_uid = UserId(Uuid::new_v4());
    let outsider_uid = UserId(Uuid::new_v4());
    let target_cid = CompanyId::new("0101234567");
    let other_cid = CompanyId::new("0201234567");

    auth.seed_session("tok-admin", admin_uid, true);
    auth.seed_company_role(admin_uid, target_cid, Role::ChiefAccountant);
    auth.seed_session("tok-outsider", outsider_uid, false);
    auth.seed_company_role(outsider_uid, other_cid, Role::ChiefAccountant);

    let app = router_with_gl(auth, Arc::new(FakeGl::nominal()));
    let vid = Uuid::new_v4();

    let routes = [
        (
            format!("/api/v1/companies/{target_cid}/vouchers"),
            draft_payload(),
        ),
        (
            format!("/api/v1/companies/{target_cid}/vouchers/{vid}/post"),
            "",
        ),
        (
            format!("/api/v1/companies/{target_cid}/vouchers/{vid}/void"),
            r#"{"reason":"mistake"}"#,
        ),
        (
            format!("/api/v1/companies/{target_cid}/periods/2026/12/close"),
            "",
        ),
        (
            format!("/api/v1/companies/{target_cid}/periods/2026/12/reopen"),
            r#"{"reason":"audit"}"#,
        ),
    ];

    for token in ["tok-admin", "tok-outsider"] {
        for (uri, body) in &routes {
            let mut builder = Request::builder()
                .method("POST")
                .uri(uri)
                .header("authorization", format!("Bearer {token}"));
            if !body.is_empty() {
                builder = builder.header("content-type", "application/json");
            }
            let resp = app
                .clone()
                .oneshot(builder.body(Body::from((*body).to_owned())).expect("req"))
                .await
                .expect("resp");
            assert_eq!(
                resp.status(),
                StatusCode::FORBIDDEN,
                "token={token} uri={uri}"
            );
        }
    }
}

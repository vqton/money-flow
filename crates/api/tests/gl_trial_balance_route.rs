use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use app::error::AppError;
use app::gl::GlUseCases;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use domain::auth::Role;
use domain::gl::trial_balance::TrialBalanceRow;
use domain::{CompanyId, Money, UserId};
use tower::ServiceExt;
use uuid::Uuid;

use api::auth::{AuthBackend, SessionContext};
use api::gl::TrialBalanceBackend;
use api::router_with_gl_and_reports;

#[derive(Default)]
struct StubAuth {
    sessions: Mutex<HashMap<String, SessionContext>>,
    roles: Mutex<HashMap<(UserId, CompanyId), Role>>,
}

impl StubAuth {
    fn seed_session(&self, token: &str, user_id: UserId, is_system_admin: bool) {
        self.sessions.lock().expect("lock").insert(
            token.to_owned(),
            SessionContext {
                session_id: format!("sess-{token}"),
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

impl AuthBackend for StubAuth {
    fn login(
        &self,
        _email: &str,
        _password: &str,
    ) -> Result<(String, UserId, String), api::ApiError> {
        unimplemented!()
    }
    fn resolve_session(&self, token: &str) -> Result<SessionContext, api::ApiError> {
        self.sessions
            .lock()
            .expect("lock")
            .get(token)
            .cloned()
            .ok_or_else(|| api::ApiError::unauthorized("invalid session"))
    }
    fn revoke_session(&self, _token: &str) -> Result<(), api::ApiError> {
        unimplemented!()
    }
    fn create_user(
        &self,
        _email: &str,
        _password: &str,
        _is_system_admin: bool,
    ) -> Result<UserId, api::ApiError> {
        unimplemented!()
    }
    fn assign_company(
        &self,
        _user_id: UserId,
        _company_id: &str,
        _role: &str,
    ) -> Result<(), api::ApiError> {
        unimplemented!()
    }
    fn user_company_role(
        &self,
        user_id: UserId,
        company_id: CompanyId,
    ) -> Result<Option<Role>, api::ApiError> {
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
        _actor: app::gl::ActorContext,
        _input: app::gl::CreateDraftInput,
    ) -> Result<app::gl::VoucherOutput, AppError> {
        unimplemented!()
    }
    fn post_voucher(
        &self,
        _actor: app::gl::ActorContext,
        _input: app::gl::PostVoucherInput,
    ) -> Result<app::gl::VoucherOutput, AppError> {
        unimplemented!()
    }
    fn void_voucher(
        &self,
        _actor: app::gl::ActorContext,
        _input: app::gl::VoidVoucherInput,
    ) -> Result<app::gl::VoucherOutput, AppError> {
        unimplemented!()
    }
    fn close_period(
        &self,
        _actor: app::gl::ActorContext,
        _input: app::gl::ClosePeriodInput,
    ) -> Result<app::gl::PeriodOutput, AppError> {
        unimplemented!()
    }
    fn reopen_period(
        &self,
        _actor: app::gl::ActorContext,
        _input: app::gl::ReopenPeriodInput,
    ) -> Result<app::gl::PeriodOutput, AppError> {
        unimplemented!()
    }
}

struct StubTrialBalance;
impl TrialBalanceBackend for StubTrialBalance {
    fn trial_balance(
        &self,
        _company_id: CompanyId,
        year: i32,
        month: u8,
    ) -> Result<Vec<TrialBalanceRow>, AppError> {
        assert_eq!(year, 2027);
        assert_eq!(month, 7);
        Ok(vec![TrialBalanceRow {
            account_code: "1111".to_owned(),
            debit_total: Money::parse_exact("100000").expect("money"),
            credit_total: Money::parse_exact("0").expect("money"),
        }])
    }
}

#[tokio::test]
async fn get_trial_balance_returns_200_with_rows() {
    let cid = CompanyId::new("0101234567");
    let uid = UserId(Uuid::new_v4());
    let auth = Arc::new(StubAuth::default());
    auth.seed_session("tok", uid, false);
    auth.seed_company_role(uid, cid, Role::Auditor);
    let app = router_with_gl_and_reports(auth, Arc::new(StubGl), Arc::new(StubTrialBalance));

    let req = Request::builder()
        .method("GET")
        .uri(format!(
            "/api/v1/companies/{}/trial-balance?year=2027&month=7",
            cid
        ))
        .header("Authorization", "Bearer tok")
        .body(Body::empty())
        .expect("req");

    let resp = app.oneshot(req).await.expect("resp");
    assert_eq!(resp.status(), StatusCode::OK);
}

#[tokio::test]
async fn get_trial_balance_rejects_unauth_system_admin_and_unassigned() {
    let cid = CompanyId::new("0101234567");
    let other_cid = CompanyId::new("0201234567");
    let admin_uid = UserId(Uuid::new_v4());
    let outsider_uid = UserId(Uuid::new_v4());

    let auth = Arc::new(StubAuth::default());
    auth.seed_session("tok-admin", admin_uid, true);
    auth.seed_company_role(admin_uid, cid, Role::ChiefAccountant);
    auth.seed_session("tok-outsider", outsider_uid, false);
    auth.seed_company_role(outsider_uid, other_cid, Role::ChiefAccountant);

    let app = router_with_gl_and_reports(auth, Arc::new(StubGl), Arc::new(StubTrialBalance));
    let uri = format!(
        "/api/v1/companies/{}/trial-balance?year=2027&month=7",
        cid
    );

    // Unauthenticated -> 401
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri(&uri)
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    // SystemAdmin -> 403
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("GET")
                .uri(&uri)
                .header("Authorization", "Bearer tok-admin")
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    // Unassigned user -> 403
    let resp = app
        .oneshot(
            Request::builder()
                .method("GET")
                .uri(&uri)
                .header("Authorization", "Bearer tok-outsider")
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

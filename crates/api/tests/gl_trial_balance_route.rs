use std::sync::Arc;

use app::error::AppError;
use app::gl::GlUseCases;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use domain::gl::trial_balance::TrialBalanceRow;
use domain::{CompanyId, Money, UserId};
use tower::ServiceExt;
use uuid::Uuid;

use api::auth::{AuthBackend, SessionContext};
use api::gl::TrialBalanceBackend;
use api::router_with_gl_and_reports;

struct StubAuth(SessionContext);
impl AuthBackend for StubAuth {
    fn login(
        &self,
        _email: &str,
        _password: &str,
    ) -> Result<(String, UserId, String), api::ApiError> {
        unimplemented!()
    }
    fn resolve_session(&self, _token: &str) -> Result<SessionContext, api::ApiError> {
        Ok(self.0.clone())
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
    let cid = CompanyId(Uuid::new_v4());
    let uid = UserId(Uuid::new_v4());
    let auth = Arc::new(StubAuth(SessionContext {
        session_id: "sess-1".to_owned(),
        user_id: uid,
        is_system_admin: false,
    }));
    let app = router_with_gl_and_reports(auth, Arc::new(StubGl), Arc::new(StubTrialBalance));

    let req = Request::builder()
        .method("GET")
        .uri(format!(
            "/api/v1/companies/{}/trial-balance?year=2027&month=7",
            cid.0
        ))
        .header("Authorization", "Bearer tok")
        .body(Body::empty())
        .expect("req");

    let resp = app.oneshot(req).await.expect("resp");
    assert_eq!(resp.status(), StatusCode::OK);
}

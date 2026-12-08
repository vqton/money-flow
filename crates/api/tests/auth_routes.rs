use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use api::auth::{AuthBackend, SessionContext};
use api::{ApiError, router_with_auth};
use axum::body::Body;
use axum::http::{Request, StatusCode};
use domain::UserId;
use http_body_util::BodyExt;
use tower::ServiceExt;
use uuid::Uuid;

#[derive(Default)]
struct FakeAuth {
    users: Mutex<HashMap<String, (UserId, String, bool)>>,
    sessions: Mutex<HashMap<String, SessionContext>>,
}

impl AuthBackend for FakeAuth {
    fn login(&self, username: &str, password: &str) -> Result<(String, UserId, String), ApiError> {
        let users = self.users.lock().expect("lock");
        let (uid, pw, is_admin) = users
            .get(username)
            .ok_or_else(|| ApiError::unauthorized("invalid credentials"))?;
        if pw != password {
            return Err(ApiError::unauthorized("invalid credentials"));
        }
        let token = format!("tok-{username}");
        let ctx = SessionContext {
            session_id: format!("sid-{username}"),
            user_id: *uid,
            is_system_admin: *is_admin,
        };
        self.sessions
            .lock()
            .expect("lock")
            .insert(token.clone(), ctx);
        Ok((token, *uid, "2026-12-07T23:00:00Z".to_owned()))
    }

    fn resolve_session(&self, token: &str) -> Result<SessionContext, ApiError> {
        self.sessions
            .lock()
            .expect("lock")
            .get(token)
            .cloned()
            .ok_or_else(|| ApiError::unauthorized("invalid or expired session"))
    }

    fn revoke_session(&self, session_id: &str) -> Result<(), ApiError> {
        self.sessions
            .lock()
            .expect("lock")
            .retain(|_, v| v.session_id != session_id);
        Ok(())
    }

    fn create_user(
        &self,
        username: &str,
        password: &str,
        is_system_admin: bool,
    ) -> Result<UserId, ApiError> {
        let uid = UserId(Uuid::new_v4());
        self.users.lock().expect("lock").insert(
            username.to_owned(),
            (uid, password.to_owned(), is_system_admin),
        );
        Ok(uid)
    }

    fn assign_company(
        &self,
        _user_id: UserId,
        _company_id: &str,
        _role: &str,
    ) -> Result<(), ApiError> {
        Ok(())
    }
}

#[tokio::test]
async fn login_me_and_logout_flow() {
    let auth = Arc::new(FakeAuth::default());
    auth.create_user("chief", "secret", false).expect("seed");
    let app = router_with_auth(auth);

    // Unauthenticated /me -> 401
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/auth/me")
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    // Login -> 200 + token
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/auth/login")
                .header("content-type", "application/json")
                .body(Body::from(r#"{"username":"chief","password":"secret"}"#))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(resp.status(), StatusCode::OK);
    let body = resp.into_body().collect().await.expect("body").to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).expect("json");
    let token = json["token"].as_str().expect("token");

    // Authenticated /me -> 200
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .uri("/api/v1/auth/me")
                .header("authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(resp.status(), StatusCode::OK);

    // Logout -> 204
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/auth/logout")
                .header("authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(resp.status(), StatusCode::NO_CONTENT);

    // /me after logout -> 401
    let resp = app
        .oneshot(
            Request::builder()
                .uri("/api/v1/auth/me")
                .header("authorization", format!("Bearer {token}"))
                .body(Body::empty())
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn admin_routes_require_system_admin() {
    let auth = Arc::new(FakeAuth::default());
    auth.create_user("staff", "pw", false).expect("staff");
    auth.create_user("sysadmin", "pw", true).expect("admin");
    let (staff_tok, _, _) = auth.login("staff", "pw").expect("login staff");
    let (admin_tok, staff_uid, _) = auth.login("sysadmin", "pw").expect("login admin");
    let app = router_with_auth(auth);

    // Non-admin -> 403
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/admin/users")
                .header("authorization", format!("Bearer {staff_tok}"))
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"username":"u2","password":"pw","is_system_admin":false}"#,
                ))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    // Admin create user -> 201
    let resp = app
        .clone()
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/admin/users")
                .header("authorization", format!("Bearer {admin_tok}"))
                .header("content-type", "application/json")
                .body(Body::from(
                    r#"{"username":"u2","password":"pw","is_system_admin":false}"#,
                ))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(resp.status(), StatusCode::CREATED);

    // Admin assign company -> 204
    let resp = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/v1/admin/assignments")
                .header("authorization", format!("Bearer {admin_tok}"))
                .header("content-type", "application/json")
                .body(Body::from(format!(
                    r#"{{"user_id":"{staff_uid}","company_id":"11111111-1111-4111-8111-111111111111","role":"ClientAccountant"}}"#
                )))
                .expect("req"),
        )
        .await
        .expect("resp");
    assert_eq!(resp.status(), StatusCode::NO_CONTENT);
}

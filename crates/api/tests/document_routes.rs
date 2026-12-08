use std::sync::Arc;

use api::ApiError;
use api::auth::{AuthBackend, SessionContext};
use api::documents::documents_router;
use app::AppError;
use app::ports::{DocumentTextExtractor, ExtractedDocument};
use axum::body::Body;
use axum::http::{Request, StatusCode};
use domain::auth::Role;
use domain::{CompanyId, UserId};
use http_body_util::BodyExt;
use tower::ServiceExt;
use uuid::Uuid;

struct StubAuth {
    session: SessionContext,
    allowed_company: CompanyId,
}

impl AuthBackend for StubAuth {
    fn login(&self, _email: &str, _password: &str) -> Result<(String, UserId, String), ApiError> {
        unimplemented!()
    }
    fn resolve_session(&self, token: &str) -> Result<SessionContext, ApiError> {
        if token == "valid-tok" {
            Ok(self.session.clone())
        } else {
            Err(ApiError::unauthorized("invalid token"))
        }
    }
    fn revoke_session(&self, _token: &str) -> Result<(), ApiError> {
        unimplemented!()
    }
    fn create_user(
        &self,
        _email: &str,
        _password: &str,
        _is_system_admin: bool,
    ) -> Result<UserId, ApiError> {
        unimplemented!()
    }
    fn assign_company(
        &self,
        _user_id: UserId,
        _company_id: &str,
        _role: &str,
    ) -> Result<(), ApiError> {
        unimplemented!()
    }
    fn user_company_role(
        &self,
        _user_id: UserId,
        company_id: CompanyId,
    ) -> Result<Option<Role>, ApiError> {
        if company_id == self.allowed_company {
            Ok(Some(Role::ClientAccountant))
        } else {
            Ok(None)
        }
    }
}

struct StubExtractor;
impl DocumentTextExtractor for StubExtractor {
    fn extract_markdown(
        &self,
        filename: &str,
        bytes: &[u8],
    ) -> Result<ExtractedDocument, AppError> {
        if !filename.ends_with(".pdf") {
            return Err(AppError::Validation("unsupported extension".to_owned()));
        }
        Ok(ExtractedDocument {
            markdown: format!("# {filename}\n\nbytes={}", bytes.len()),
            extractor: "markitdown".to_owned(),
        })
    }
}

#[tokio::test]
async fn extract_markdown_requires_auth_and_validates_filename() {
    let cid = CompanyId(Uuid::new_v4());
    let uid = UserId(Uuid::new_v4());
    let app = documents_router(
        Arc::new(StubAuth {
            session: SessionContext {
                session_id: "s1".to_owned(),
                user_id: uid,
                is_system_admin: false,
            },
            allowed_company: cid,
        }),
        Arc::new(StubExtractor),
    );

    // 1. Missing Authorization -> 401
    let req_unauth = Request::builder()
        .method("POST")
        .uri(format!(
            "/api/v1/companies/{}/documents/extract-markdown",
            cid.0
        ))
        .header("X-Filename", "invoice.pdf")
        .body(Body::from("hello"))
        .expect("req");
    let resp = app.clone().oneshot(req_unauth).await.expect("resp");
    assert_eq!(resp.status(), StatusCode::UNAUTHORIZED);

    // 2. Missing X-Filename -> 400
    let req_no_name = Request::builder()
        .method("POST")
        .uri(format!(
            "/api/v1/companies/{}/documents/extract-markdown",
            cid.0
        ))
        .header("Authorization", "Bearer valid-tok")
        .body(Body::from("hello"))
        .expect("req");
    let resp = app.clone().oneshot(req_no_name).await.expect("resp");
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    // 3. Unsupported extension -> 400
    let req_bad_ext = Request::builder()
        .method("POST")
        .uri(format!(
            "/api/v1/companies/{}/documents/extract-markdown",
            cid.0
        ))
        .header("Authorization", "Bearer valid-tok")
        .header("X-Filename", "malware.exe")
        .body(Body::from("hello"))
        .expect("req");
    let resp = app.clone().oneshot(req_bad_ext).await.expect("resp");
    assert_eq!(resp.status(), StatusCode::BAD_REQUEST);

    // 4. Unassigned company -> 403
    let other_cid = CompanyId(Uuid::new_v4());
    let req_forbidden = Request::builder()
        .method("POST")
        .uri(format!(
            "/api/v1/companies/{}/documents/extract-markdown",
            other_cid.0
        ))
        .header("Authorization", "Bearer valid-tok")
        .header("X-Filename", "invoice.pdf")
        .body(Body::from("hello"))
        .expect("req");
    let resp = app.clone().oneshot(req_forbidden).await.expect("resp");
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    // 5. Valid PDF -> 200
    let req_ok = Request::builder()
        .method("POST")
        .uri(format!(
            "/api/v1/companies/{}/documents/extract-markdown",
            cid.0
        ))
        .header("Authorization", "Bearer valid-tok")
        .header("X-Filename", "invoice.pdf")
        .body(Body::from("pdf-bytes"))
        .expect("req");
    let resp = app.oneshot(req_ok).await.expect("resp");
    assert_eq!(resp.status(), StatusCode::OK);
    let body = resp.into_body().collect().await.expect("body").to_bytes();
    let json: serde_json::Value = serde_json::from_slice(&body).expect("json");
    assert_eq!(json["extractor"], "markitdown");
    assert_eq!(json["markdown"], "# invoice.pdf\n\nbytes=9");
}

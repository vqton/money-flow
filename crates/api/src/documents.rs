//! Document-intake HTTP routes (`markitdown` Markdown extraction).

use std::sync::Arc;

use app::ports::DocumentTextExtractor;
use axum::body::Bytes;
use axum::extract::{FromRequestParts, Path, State};
use axum::http::HeaderMap;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use axum::routing::post;
use axum::{Json, Router};
use domain::CompanyId;
use serde::Serialize;

use crate::ApiError;
use crate::auth::{AuthBackend, SessionContext};

/// Shared state for document-intake HTTP routes.
#[derive(Clone)]
pub struct DocumentState {
    /// Server-side session/auth backend.
    pub auth: Arc<dyn AuthBackend>,
    /// Unstructured attachment Markdown extractor.
    pub extractor: Arc<dyn DocumentTextExtractor>,
}

/// Authenticated session extractor for [`DocumentState`].
#[derive(Debug, Clone)]
pub struct DocumentSession(pub SessionContext);

impl FromRequestParts<DocumentState> for DocumentSession {
    type Rejection = ApiError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &DocumentState,
    ) -> Result<Self, Self::Rejection> {
        let header = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| ApiError::unauthorized("missing authorization header"))?;
        let token = header
            .strip_prefix("Bearer ")
            .map(str::trim)
            .filter(|t| !t.is_empty())
            .ok_or_else(|| ApiError::unauthorized("invalid authorization header"))?;
        let session = state.auth.resolve_session(token)?;
        Ok(Self(session))
    }
}

/// JSON response for `POST /api/v1/companies/{id}/documents/extract-markdown`.
#[derive(Debug, Serialize)]
pub struct ExtractMarkdownResponse {
    /// Extracted Markdown content.
    pub markdown: String,
    /// Extractor backend identifier.
    pub extractor: String,
}

/// Builds the Axum [`Router`] for document-intake routes.
pub fn documents_router(
    auth: Arc<dyn AuthBackend>,
    extractor: Arc<dyn DocumentTextExtractor>,
) -> Router {
    Router::new()
        .route(
            "/api/v1/companies/{id}/documents/extract-markdown",
            post(extract_markdown),
        )
        .with_state(DocumentState { auth, extractor })
}

/// `POST /api/v1/companies/{id}/documents/extract-markdown`
///
/// # Errors
///
/// Returns [`ApiError`] on missing auth (`401`), missing/invalid `X-Filename` (`400`),
/// or extractor failure (`500`).
pub async fn extract_markdown(
    State(state): State<DocumentState>,
    DocumentSession(session): DocumentSession,
    Path(company_id): Path<CompanyId>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<ExtractMarkdownResponse>, ApiError> {
    if session.is_system_admin {
        return Err(ApiError::forbidden(
            "system admin cannot access client documents",
        ));
    }
    if state
        .auth
        .user_company_role(session.user_id, company_id)?
        .is_none()
    {
        return Err(ApiError::forbidden("not assigned to company"));
    }

    let filename = headers
        .get("x-filename")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| ApiError {
            status: axum::http::StatusCode::BAD_REQUEST,
            code: "VALIDATION_ERROR",
            message: "missing X-Filename header".to_owned(),
        })?;

    let out = state.extractor.extract_markdown(filename, &body)?;
    Ok(Json(ExtractMarkdownResponse {
        markdown: out.markdown,
        extractor: out.extractor,
    }))
}

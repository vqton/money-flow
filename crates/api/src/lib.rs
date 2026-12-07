//! HTTP interface crate: Axum router, DTOs, error mapping, and server-derived `Actor` extractor (`ADR-0003`).

pub mod auth;
pub mod error;
pub mod health;

use std::sync::Arc;

use axum::Router;
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::routing::{get, post};
use domain::UserId;

use crate::auth::AuthBackend;

pub use error::ApiError;

/// Server-derived authenticated actor stub (`ADR-0003`).
///
/// Always rejects with `401 Unauthorized` until `P1` session verification is wired.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Actor(pub UserId);

impl<S> FromRequestParts<S> for Actor
where
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(_parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        Err(ApiError::unauthorized(
            "server session authentication not yet initialized (P1)",
        ))
    }
}

/// Builds the base Axum [`Router`] (`P0–P1` skeleton: `/health` only).
pub fn router() -> Router {
    Router::new().route("/health", get(health::health))
}

/// Builds the full Axum [`Router`] with `P1` auth and admin routes.
pub fn router_with_auth(auth: Arc<dyn AuthBackend>) -> Router {
    Router::new()
        .route("/health", get(health::health))
        .route("/api/v1/auth/login", post(auth::login))
        .route("/api/v1/auth/logout", post(auth::logout))
        .route("/api/v1/auth/me", get(auth::me))
        .route("/api/v1/admin/users", post(auth::create_user))
        .route("/api/v1/admin/assignments", post(auth::assign_company))
        .with_state(auth)
}

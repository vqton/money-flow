//! HTTP interface crate: Axum router, DTOs, error mapping, and server-derived `Actor` extractor (`ADR-0003`).

pub mod error;
pub mod health;

use axum::Router;
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::routing::get;
use domain::UserId;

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

    async fn from_request_parts(
        _parts: &mut Parts,
        _state: &S,
    ) -> Result<Self, Self::Rejection> {
        Err(ApiError::unauthorized(
            "server session authentication not yet initialized (P1)",
        ))
    }
}

/// Builds the base Axum [`Router`] (`P0–P1` skeleton: `/health` only).
pub fn router() -> Router {
    Router::new().route("/health", get(health::health))
}

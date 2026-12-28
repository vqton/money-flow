//! Firm Control Plane module: provider users, client registry, and trusted DB resolution.

pub mod auth;
pub mod db;
pub mod onboarding;
pub mod policy_params;
pub mod registry;
pub mod user_cli;
pub mod users_settings;

use serde::{Deserialize, Serialize};

/// Status of a client company in the Firm Control Plane.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ClientStatus {
    /// Client registered; DB provisioning or onboarding incomplete.
    Onboarding,
    /// Client active and ready for accounting operations.
    Active,
    /// Client suspended; read-only or blocked.
    Suspended,
}

/// Client registry entry owned by the Firm Control Plane.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientRecord {
    /// Vietnamese Tax Code (MST) serving as the canonical company identifier.
    pub company_id: String,
    /// Legal company name.
    pub legal_name: String,
    /// Current lifecycle status.
    pub status: ClientStatus,
    /// Dedicated PostgreSQL database name resolved server-side.
    pub database_name: String,
}

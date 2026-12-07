//! Audit-grade Vietnamese double-entry accounting engine (`money-flow`).
//!
//! Organized as a 5-layer clean architecture (`AGENTS.md` §3).

pub mod auth;
pub mod closing;
pub mod config;
pub mod db;
pub mod diagnostics;
pub mod dto;
pub mod error;
pub mod handlers;
pub mod ledger;
pub mod models;
pub mod state;

//! `accounting` CLI foundation (`clap` parser, JSON/text envelope, exit codes).

use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};
use serde::Serialize;

/// Supported CLI output formats.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum OutputFormat {
    Text,
    Json,
}

/// Top-level `accounting` CLI arguments.
#[derive(Debug, Parser)]
#[command(name = "accounting", version, about = "Money Flow Accounting CLI")]
pub struct Cli {
    /// Output format (`text` or `json`).
    #[arg(long, value_enum, default_value_t = OutputFormat::Text, global = true)]
    pub output: OutputFormat,

    /// Client company Tax Code (`MST`) scope.
    #[arg(long, global = true)]
    pub client: Option<String>,

    /// Dry-run mode (no business mutations).
    #[arg(long, global = true)]
    pub dry_run: bool,

    /// Correlation / request ID.
    #[arg(long, global = true)]
    pub request_id: Option<String>,

    /// Subcommand to execute.
    #[command(subcommand)]
    pub command: Commands,
}

/// Top-level command groups.
#[derive(Debug, Subcommand)]
pub enum Commands {
    /// System health and diagnostics.
    System {
        #[command(subcommand)]
        action: SystemCommands,
    },
    /// Database fleet operations (`migrate`, `backup`, `integrity-check`).
    Db {
        #[command(subcommand)]
        action: DbCommands,
    },
    /// User management (`create`).
    User {
        #[command(subcommand)]
        action: UserCommands,
    },
    /// Client assignment management (`grant`).
    Assignment {
        #[command(subcommand)]
        action: AssignmentCommands,
    },
    /// Client company operations (`list`).
    Client {
        #[command(subcommand)]
        action: ClientCommands,
    },
    /// Audit log inspection (`list`).
    Audit {
        #[command(subcommand)]
        action: AuditCommands,
    },
    /// Accounting period inspection (`status`).
    Period {
        #[command(subcommand)]
        action: PeriodCommands,
    },
    /// Print CLI version and build metadata.
    Version,
}

/// `accounting system` subcommands.
#[derive(Debug, Subcommand)]
pub enum SystemCommands {
    /// Check registry and client DB directory readiness.
    Health,
}

/// `accounting db` subcommands.
#[derive(Debug, Subcommand)]
pub enum DbCommands {
    /// Run pending SQLite migrations across registry and client DBs.
    Migrate,
    /// Run online `VACUUM INTO` backups across fleet.
    Backup,
    /// Run `PRAGMA integrity_check` across fleet.
    IntegrityCheck,
}

/// `accounting user` subcommands.
#[derive(Debug, Subcommand)]
pub enum UserCommands {
    /// Create a user (reads password from `ACCOUNTING_USER_PASSWORD` env var).
    Create {
        #[arg(long)]
        username: String,
        #[arg(long)]
        system_admin: bool,
    },
}

/// `accounting assignment` subcommands.
#[derive(Debug, Subcommand)]
pub enum AssignmentCommands {
    /// Grant a user an RBAC role on `--client <MST>`.
    Grant {
        #[arg(long)]
        user_id: String,
        #[arg(long)]
        role: String,
    },
}

/// `accounting client` subcommands.
#[derive(Debug, Subcommand)]
pub enum ClientCommands {
    /// List registered client companies.
    List,
}

/// `accounting audit` subcommands.
#[derive(Debug, Subcommand)]
pub enum AuditCommands {
    /// List recent audit logs for `--client <MST>`.
    List {
        #[arg(long, default_value_t = 20)]
        limit: usize,
    },
}

/// `accounting period` subcommands.
#[derive(Debug, Subcommand)]
pub enum PeriodCommands {
    /// Show accounting period status for `--client <MST>`.
    Status,
}

/// Stable JSON envelope (`schema_version = "1"`).
#[derive(Debug, Serialize)]
pub struct JsonEnvelope<T: Serialize> {
    pub schema_version: &'static str,
    pub command: String,
    pub status: &'static str,
    pub data: T,
    pub meta: JsonMeta,
}

/// Metadata block inside [`JsonEnvelope`].
#[derive(Debug, Serialize)]
pub struct JsonMeta {
    pub request_id: String,
    pub client: Option<String>,
}

/// Formats a successful response in `text` or `json`.
pub fn format_output<T: Serialize>(
    format: OutputFormat,
    command: &str,
    data: &T,
    text_summary: &str,
    request_id: &str,
    client: Option<&str>,
) -> String {
    match format {
        OutputFormat::Text => text_summary.to_owned(),
        OutputFormat::Json => {
            let env = JsonEnvelope {
                schema_version: "1",
                command: command.to_owned(),
                status: "success",
                data,
                meta: JsonMeta {
                    request_id: request_id.to_owned(),
                    client: client.map(str::to_owned),
                },
            };
            serde_json::to_string_pretty(&env).unwrap_or_else(|_| "{}".to_owned())
        }
    }
}

/// Resolves default DB paths from environment variables.
#[must_use]
pub fn default_paths() -> (PathBuf, PathBuf, PathBuf) {
    let reg = PathBuf::from(
        std::env::var("REGISTRY_DB_PATH").unwrap_or_else(|_| "./data/registry.db".to_owned()),
    );
    let clients = PathBuf::from(
        std::env::var("CLIENT_DB_DIR").unwrap_or_else(|_| "./data/clients".to_owned()),
    );
    let backups =
        PathBuf::from(std::env::var("BACKUP_DIR").unwrap_or_else(|_| "./backups".to_owned()));
    (reg, clients, backups)
}

//! Maintenance CLI (`migrate`, `backup`, `integrity-check`).

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use tools::{run_backup, run_integrity_check, run_migrate, run_seed_demo};
use tracing_subscriber::EnvFilter;

fn main() -> ExitCode {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt().with_env_filter(filter).try_init();

    let reg_path = PathBuf::from(
        env::var("REGISTRY_DB_PATH").unwrap_or_else(|_| "./data/registry.db".to_owned()),
    );
    let client_dir =
        PathBuf::from(env::var("CLIENT_DB_DIR").unwrap_or_else(|_| "./data/clients".to_owned()));
    let backup_dir =
        PathBuf::from(env::var("BACKUP_DIR").unwrap_or_else(|_| "./backups".to_owned()));

    let mut args = env::args().skip(1);
    let res = match args.next().as_deref() {
        Some("migrate") => run_migrate(&reg_path, &client_dir).map(|n| {
            tracing::info!(migrated_dbs = n, "fleet migration complete");
        }),
        Some("backup") => run_backup(&reg_path, &client_dir, &backup_dir).map(|items| {
            tracing::info!(backed_up_dbs = items.len(), "fleet backup complete");
        }),
        Some("integrity-check") => run_integrity_check(&reg_path, &client_dir).map(|n| {
            tracing::info!(checked_dbs = n, "integrity check passed");
        }),
        Some("seed-demo") => run_seed_demo(&reg_path, &client_dir).map(|seeded| {
            tracing::info!(seeded, "seed-demo complete");
        }),
        Some(other) => {
            tracing::warn!(command = %other, "unknown command; expected migrate | backup | integrity-check | seed-demo");
            return ExitCode::FAILURE;
        }
        None => {
            tracing::info!("usage: tools <migrate|backup|integrity-check|seed-demo>");
            return ExitCode::SUCCESS;
        }
    };

    match res {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            tracing::error!(error = %err, "command failed");
            ExitCode::FAILURE
        }
    }
}

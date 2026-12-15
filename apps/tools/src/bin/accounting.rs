//! `accounting` operator CLI binary.

use std::process::ExitCode;

use clap::Parser;
use domain::auth::Role;
use serde::Serialize;
use store_sqlite::connection::SqliteConfig;
use store_sqlite::pool::ClientPool;
use store_sqlite::registry::RegistryStore;
use tools::cli::{
    AssignmentCommands, AuditCommands, Cli, ClientCommands, Commands, DbCommands, PeriodCommands,
    SystemCommands, UserCommands, default_paths, format_output,
};
use tools::{run_backup, run_integrity_check, run_migrate};

#[derive(Serialize)]
struct HealthData {
    registry_exists: bool,
    client_dir_exists: bool,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let req_id = cli
        .request_id
        .clone()
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    let (reg_path, client_dir, backup_dir) = default_paths();

    match &cli.command {
        Commands::Version => {
            let ver = env!("CARGO_PKG_VERSION");
            let out = format_output(
                cli.output,
                "version",
                &serde_json::json!({ "version": ver }),
                &format!("accounting {ver}"),
                &req_id,
                cli.client.as_deref(),
            );
            println!("{out}");
            ExitCode::SUCCESS
        }
        Commands::System {
            action: SystemCommands::Health,
        } => {
            let data = HealthData {
                registry_exists: reg_path.exists(),
                client_dir_exists: client_dir.exists(),
            };
            let out = format_output(
                cli.output,
                "system.health",
                &data,
                &format!(
                    "health: registry={} client_dir={}",
                    data.registry_exists, data.client_dir_exists
                ),
                &req_id,
                cli.client.as_deref(),
            );
            println!("{out}");
            ExitCode::SUCCESS
        }
        Commands::Db { action } => {
            if cli.dry_run {
                let out = format_output(
                    cli.output,
                    "db.dry_run",
                    &serde_json::json!({ "dry_run": true }),
                    "dry-run: no database changes applied",
                    &req_id,
                    cli.client.as_deref(),
                );
                println!("{out}");
                return ExitCode::SUCCESS;
            }
            let res = match action {
                DbCommands::Migrate => run_migrate(&reg_path, &client_dir).map(|n| {
                    format_output(
                        cli.output,
                        "db.migrate",
                        &serde_json::json!({ "migrated_dbs": n }),
                        &format!("migrated {n} database(s)"),
                        &req_id,
                        cli.client.as_deref(),
                    )
                }),
                DbCommands::Backup => {
                    run_backup(&reg_path, &client_dir, &backup_dir).map(|items| {
                        format_output(
                            cli.output,
                            "db.backup",
                            &serde_json::json!({ "backed_up_dbs": items.len() }),
                            &format!("backed up {} database(s)", items.len()),
                            &req_id,
                            cli.client.as_deref(),
                        )
                    })
                }
                DbCommands::IntegrityCheck => {
                    run_integrity_check(&reg_path, &client_dir).map(|n| {
                        format_output(
                            cli.output,
                            "db.integrity-check",
                            &serde_json::json!({ "checked_dbs": n }),
                            &format!("integrity-check passed for {n} database(s)"),
                            &req_id,
                            cli.client.as_deref(),
                        )
                    })
                }
            };
            match res {
                Ok(out) => {
                    println!("{out}");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        Commands::User {
            action:
                UserCommands::Create {
                    username,
                    system_admin,
                },
        } => {
            if cli.dry_run {
                println!(
                    "{}",
                    format_output(
                        cli.output,
                        "user.create",
                        &serde_json::json!({ "dry_run": true, "username": username }),
                        &format!("dry-run: would create user {username}"),
                        &req_id,
                        cli.client.as_deref(),
                    )
                );
                return ExitCode::SUCCESS;
            }
            let Ok(pw) = std::env::var("ACCOUNTING_USER_PASSWORD") else {
                eprintln!("error: ACCOUNTING_USER_PASSWORD env var is required");
                return ExitCode::from(2);
            };
            let Ok(reg) = RegistryStore::open(&reg_path, &SqliteConfig::default()) else {
                eprintln!("error: failed to open registry.db");
                return ExitCode::FAILURE;
            };
            let uid = uuid::Uuid::new_v4().to_string();
            match reg.create_user(&uid, username, username, &pw, *system_admin, "cli") {
                Ok(()) => {
                    println!(
                        "{}",
                        format_output(
                            cli.output,
                            "user.create",
                            &serde_json::json!({ "user_id": uid, "username": username }),
                            &format!("created user {username} ({uid})"),
                            &req_id,
                            cli.client.as_deref(),
                        )
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        Commands::Assignment {
            action: AssignmentCommands::Grant { user_id, role },
        } => {
            let Some(client_id) = cli.client.as_deref() else {
                eprintln!("error: --client <MST> is required");
                return ExitCode::from(2);
            };
            if role.parse::<Role>().is_err() {
                eprintln!("error: invalid role '{role}'");
                return ExitCode::from(2);
            }
            let Ok(reg) = RegistryStore::open(&reg_path, &SqliteConfig::default()) else {
                eprintln!("error: failed to open registry.db");
                return ExitCode::FAILURE;
            };
            match reg.assign_user_company(user_id, client_id, role, "cli", "cli") {
                Ok(()) => {
                    println!(
                        "{}",
                        format_output(
                            cli.output,
                            "assignment.grant",
                            &serde_json::json!({ "user_id": user_id, "client": client_id, "role": role }),
                            &format!("granted {role} to {user_id} on {client_id}"),
                            &req_id,
                            Some(client_id),
                        )
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        Commands::Client {
            action: ClientCommands::List,
        } => {
            let Ok(reg) = RegistryStore::open(&reg_path, &SqliteConfig::default()) else {
                eprintln!("error: failed to open registry.db");
                return ExitCode::FAILURE;
            };
            match reg.list_companies() {
                Ok(companies) => {
                    let ids: Vec<String> = companies.into_iter().map(|c| c.id).collect();
                    println!(
                        "{}",
                        format_output(
                            cli.output,
                            "client.list",
                            &serde_json::json!({ "clients": ids }),
                            &format!("clients: {}", ids.join(", ")),
                            &req_id,
                            cli.client.as_deref(),
                        )
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        Commands::Audit {
            action: AuditCommands::List { limit },
        } => {
            let Some(client_id) = cli.client.as_deref() else {
                eprintln!("error: --client <MST> is required");
                return ExitCode::from(2);
            };
            let Ok(pool) = ClientPool::new(&client_dir, 4, SqliteConfig::default()) else {
                eprintln!("error: failed to open client pool");
                return ExitCode::FAILURE;
            };
            let Ok(reader) = pool.reader(client_id) else {
                eprintln!("error: failed to open client reader for {client_id}");
                return ExitCode::FAILURE;
            };
            let Ok(conn) = reader.lock() else {
                eprintln!("error: reader lock poisoned");
                return ExitCode::FAILURE;
            };
            let mut stmt = match conn.prepare(
                "SELECT id, actor, action, entity_type, entity_id FROM audit_logs ORDER BY id DESC LIMIT ?1",
            ) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let rows: Vec<serde_json::Value> = stmt
                .query_map([*limit as i64], |r| {
                    Ok(serde_json::json!({
                        "id": r.get::<_, i64>(0)?,
                        "actor": r.get::<_, String>(1)?,
                        "action": r.get::<_, String>(2)?,
                        "entity_type": r.get::<_, String>(3)?,
                        "entity_id": r.get::<_, String>(4)?,
                    }))
                })
                .map(|it| it.filter_map(Result::ok).collect())
                .unwrap_or_default();
            println!(
                "{}",
                format_output(
                    cli.output,
                    "audit.list",
                    &serde_json::json!({ "logs": rows }),
                    &format!("audit logs: {} row(s)", rows.len()),
                    &req_id,
                    Some(client_id),
                )
            );
            ExitCode::SUCCESS
        }
        Commands::Period {
            action: PeriodCommands::Status,
        } => {
            let Some(client_id) = cli.client.as_deref() else {
                eprintln!("error: --client <MST> is required");
                return ExitCode::from(2);
            };
            let Ok(pool) = ClientPool::new(&client_dir, 4, SqliteConfig::default()) else {
                eprintln!("error: failed to open client pool");
                return ExitCode::FAILURE;
            };
            let Ok(reader) = pool.reader(client_id) else {
                eprintln!("error: failed to open client reader for {client_id}");
                return ExitCode::FAILURE;
            };
            let Ok(conn) = reader.lock() else {
                eprintln!("error: reader lock poisoned");
                return ExitCode::FAILURE;
            };
            let mut stmt = match conn.prepare(
                "SELECT year, month, is_closed FROM accounting_periods ORDER BY year DESC, month DESC LIMIT 12",
            ) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("error: {e}");
                    return ExitCode::FAILURE;
                }
            };
            let rows: Vec<serde_json::Value> = stmt
                .query_map([], |r| {
                    Ok(serde_json::json!({
                        "year": r.get::<_, i32>(0)?,
                        "month": r.get::<_, i32>(1)?,
                        "is_closed": r.get::<_, i32>(2)? != 0,
                    }))
                })
                .map(|it| it.filter_map(Result::ok).collect())
                .unwrap_or_default();
            println!(
                "{}",
                format_output(
                    cli.output,
                    "period.status",
                    &serde_json::json!({ "periods": rows }),
                    &format!("periods: {} row(s)", rows.len()),
                    &req_id,
                    Some(client_id),
                )
            );
            ExitCode::SUCCESS
        }
    }
}

//! Production CLI for Firm Control Plane user management (`user_admin`).

use accounting::{
    config::AppConfig,
    firm::{
        db::{connect_control_pool, run_control_migrations},
        user_cli::{
            cli_create_user, cli_list_users, cli_reset_password, cli_revoke_sessions, cli_set_role,
            cli_set_user_active,
        },
    },
};
use clap::{Parser, Subcommand};
use std::io::Read;

#[derive(Debug, Parser)]
#[command(
    name = "user_admin",
    about = "Manage Firm Control Plane provider users"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Create a new provider user (bootstraps ADMIN or staff accounts)
    CreateUser {
        #[arg(long)]
        username: String,
        #[arg(long)]
        full_name: String,
        #[arg(long, default_value = "ACCOUNTANT")]
        role: String,
        #[arg(long)]
        password_stdin: bool,
    },
    /// List all provider users (omits password_hash)
    ListUsers {
        #[arg(long)]
        json: bool,
    },
    /// Change a user's RBAC role and revoke active sessions
    SetRole {
        #[arg(long)]
        username: String,
        #[arg(long)]
        role: String,
    },
    /// Enable a user account
    EnableUser {
        #[arg(long)]
        username: String,
    },
    /// Disable a user account and revoke active sessions
    DisableUser {
        #[arg(long)]
        username: String,
    },
    /// Reset a user's password and revoke active sessions
    ResetPassword {
        #[arg(long)]
        username: String,
        #[arg(long)]
        password_stdin: bool,
    },
    /// Revoke all active sessions for a user
    RevokeSessions {
        #[arg(long)]
        username: String,
    },
}

fn read_password(password_stdin: bool, confirm: bool) -> Result<String, String> {
    if password_stdin {
        let mut buf = String::new();
        std::io::stdin()
            .read_to_string(&mut buf)
            .map_err(|e| format!("failed to read stdin: {e}"))?;
        return Ok(buf.trim_end_matches(&['\r', '\n'][..]).to_string());
    }
    if let Ok(env_pw) = std::env::var("ACCOUNTING_CLI_PASSWORD") {
        return Ok(env_pw);
    }
    let pw = rpassword::prompt_password("Password: ").map_err(|e| e.to_string())?;
    if confirm {
        let pw2 = rpassword::prompt_password("Confirm password: ").map_err(|e| e.to_string())?;
        if pw != pw2 {
            return Err("passwords do not match".to_string());
        }
    }
    Ok(pw)
}

async fn run(cli: Cli) -> Result<(), String> {
    let _ = dotenvy::dotenv();
    let cfg = AppConfig::from_env();
    let pool = connect_control_pool(&cfg)
        .await
        .map_err(|e| format!("control DB connection failed: {e}"))?;
    run_control_migrations(&pool)
        .await
        .map_err(|e| format!("control DB migration failed: {e}"))?;

    match cli.command {
        Commands::CreateUser {
            username,
            full_name,
            role,
            password_stdin,
        } => {
            let pw = read_password(password_stdin, true)?;
            let created = cli_create_user(&pool, &username, &full_name, &role, &pw)
                .await
                .map_err(|e| e.to_string())?;
            println!(
                "Created user id={} username={} role={}",
                created.id, created.username, created.role
            );
        }
        Commands::ListUsers { json } => {
            let users = cli_list_users(&pool).await.map_err(|e| e.to_string())?;
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&users).map_err(|e| e.to_string())?
                );
            } else {
                println!(
                    "{:<5} {:<20} {:<18} {:<8} FULL NAME",
                    "ID", "USERNAME", "ROLE", "ACTIVE"
                );
                for u in users {
                    println!(
                        "{:<5} {:<20} {:<18} {:<8} {}",
                        u.id, u.username, u.role, u.is_active, u.full_name
                    );
                }
            }
        }
        Commands::SetRole { username, role } => {
            let updated = cli_set_role(&pool, &username, &role)
                .await
                .map_err(|e| e.to_string())?;
            println!(
                "Updated user username={} role={} (sessions revoked)",
                updated.username, updated.role
            );
        }
        Commands::EnableUser { username } => {
            let updated = cli_set_user_active(&pool, &username, true)
                .await
                .map_err(|e| e.to_string())?;
            println!("Enabled user username={}", updated.username);
        }
        Commands::DisableUser { username } => {
            let updated = cli_set_user_active(&pool, &username, false)
                .await
                .map_err(|e| e.to_string())?;
            println!(
                "Disabled user username={} (sessions revoked)",
                updated.username
            );
        }
        Commands::ResetPassword {
            username,
            password_stdin,
        } => {
            let pw = read_password(password_stdin, true)?;
            cli_reset_password(&pool, &username, &pw)
                .await
                .map_err(|e| e.to_string())?;
            println!("Reset password for username={username} (sessions revoked)");
        }
        Commands::RevokeSessions { username } => {
            let count = cli_revoke_sessions(&pool, &username)
                .await
                .map_err(|e| e.to_string())?;
            println!("Revoked {count} session(s) for username={username}");
        }
    }
    Ok(())
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    if let Err(err) = run(cli).await {
        eprintln!("Error: {err}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clap_parses_all_user_management_subcommands() {
        let c = Cli::try_parse_from([
            "user_admin",
            "create-user",
            "--username",
            "ops",
            "--full-name",
            "Ops",
            "--role",
            "ADMIN",
            "--password-stdin",
        ])
        .expect("create-user");
        assert!(matches!(c.command, Commands::CreateUser { .. }));

        assert!(Cli::try_parse_from(["user_admin", "list-users", "--json"]).is_ok());
        assert!(
            Cli::try_parse_from([
                "user_admin",
                "set-role",
                "--username",
                "ops",
                "--role",
                "CHIEF_ACCOUNTANT"
            ])
            .is_ok()
        );
        assert!(Cli::try_parse_from(["user_admin", "enable-user", "--username", "ops"]).is_ok());
        assert!(Cli::try_parse_from(["user_admin", "disable-user", "--username", "ops"]).is_ok());
        assert!(
            Cli::try_parse_from([
                "user_admin",
                "reset-password",
                "--username",
                "ops",
                "--password-stdin"
            ])
            .is_ok()
        );
        assert!(
            Cli::try_parse_from(["user_admin", "revoke-sessions", "--username", "ops"]).is_ok()
        );
    }
}

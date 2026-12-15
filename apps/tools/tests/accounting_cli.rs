//! Integration tests for the `accounting` CLI binary.

use std::process::Command;

#[test]
fn accounting_cli_version_and_health_json() {
    let bin = env!("CARGO_BIN_EXE_accounting");

    let ver = Command::new(bin)
        .args(["--output", "json", "version"])
        .output()
        .expect("run accounting version");
    assert!(ver.status.success());
    let stdout = String::from_utf8_lossy(&ver.stdout);
    assert!(stdout.contains("\"schema_version\": \"1\""));
    assert!(stdout.contains("\"command\": \"version\""));

    let health = Command::new(bin)
        .args(["--output", "json", "--dry-run", "db", "migrate"])
        .output()
        .expect("run accounting db migrate --dry-run");
    assert!(health.status.success());
    let h_out = String::from_utf8_lossy(&health.stdout);
    assert!(h_out.contains("\"dry_run\": true"));
}

#[test]
fn accounting_cli_fails_closed_on_missing_secret_or_client_scope() {
    let bin = env!("CARGO_BIN_EXE_accounting");

    let no_pw = Command::new(bin)
        .args(["user", "create", "--username", "alice"])
        .env_remove("ACCOUNTING_USER_PASSWORD")
        .output()
        .expect("run user create without password");
    assert_eq!(no_pw.status.code(), Some(2));

    let no_client = Command::new(bin)
        .args([
            "assignment",
            "grant",
            "--user-id",
            "u1",
            "--role",
            "ChiefAccountant",
        ])
        .output()
        .expect("run assignment grant without --client");
    assert_eq!(no_client.status.code(), Some(2));

    let no_audit_client = Command::new(bin)
        .args(["audit", "list"])
        .output()
        .expect("run audit list without --client");
    assert_eq!(no_audit_client.status.code(), Some(2));

    let no_period_client = Command::new(bin)
        .args(["period", "status"])
        .output()
        .expect("run period status without --client");
    assert_eq!(no_period_client.status.code(), Some(2));
}

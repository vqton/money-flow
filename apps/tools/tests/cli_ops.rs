use tempfile::tempdir;
use tools::{run_backup, run_integrity_check, run_migrate};

#[test]
fn migrate_backup_and_integrity_check_succeed_on_fleet() {
    let dir = tempdir().expect("tempdir");
    let reg_path = dir.path().join("registry.db");
    let client_dir = dir.path().join("clients");
    let backup_dir = dir.path().join("backups");
    std::fs::create_dir_all(&client_dir).expect("mkdir");

    // Seed an empty client DB file to simulate an existing tenant DB
    std::fs::File::create(client_dir.join("11111111-1111-4111-8111-111111111111.db"))
        .expect("touch client db");

    let migrated = run_migrate(&reg_path, &client_dir).expect("migrate");
    assert_eq!(migrated, 2); // registry.db + 1 client DB

    let checked = run_integrity_check(&reg_path, &client_dir).expect("integrity");
    assert_eq!(checked, 2);

    let backed_up = run_backup(&reg_path, &client_dir, &backup_dir).expect("backup");
    assert_eq!(backed_up.len(), 2);
    assert!(backup_dir.join("registry.db").exists());
    assert!(
        backup_dir
            .join("11111111-1111-4111-8111-111111111111.db")
            .exists()
    );
}

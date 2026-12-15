use std::path::Path;

use store_sqlite::StoreError;
use store_sqlite::connection::SqliteConfig;
use store_sqlite::pool::ClientPool;
use store_sqlite::registry::RegistryStore;
use tempfile::tempdir;

#[test]
fn rejects_unc_network_paths() {
    let res = ClientPool::new(
        Path::new(r"\\fileserver\share\clients"),
        4,
        SqliteConfig::default(),
    );
    assert!(matches!(res, Err(StoreError::NetworkPathForbidden)));
}

#[test]
fn lru_pool_evicts_oldest_and_preserves_data() {
    let dir = tempdir().expect("tempdir");
    let pool = ClientPool::new(dir.path(), 2, SqliteConfig::default()).expect("pool");

    let c1 = "0101234567";
    let c2 = "0201234567";
    let c3 = "0301234567";

    for cid in [c1, c2, c3] {
        let w = pool.writer(cid).expect("writer");
        w.write_immediate(|tx| {
            let ver: i64 =
                tx.query_row("SELECT MAX(version) FROM schema_version", [], |r| r.get(0))?;
            assert!(ver >= 2);
            Ok(())
        })
        .expect("tx");
    }

    assert!(pool.active_count() <= 2);
    assert!(pool.evictions() >= 1);

    // Re-opening c1 via reader still works cleanly.
    let r = pool.reader(c1).expect("reader");
    let conn = r.lock().expect("lock");
    let epoch: i64 = conn
        .query_row(
            "SELECT restore_epoch FROM schema_metadata WHERE id = 1",
            [],
            |row| row.get(0),
        )
        .expect("epoch");
    assert_eq!(epoch, 1);
}

#[test]
fn registry_registers_and_finds_company() {
    let dir = tempdir().expect("tempdir");
    let reg = RegistryStore::open(&dir.path().join("registry.db"), &SqliteConfig::default())
        .expect("open registry");

    let cid = "0101234567";
    reg.register_company(cid, "PILOT-01", "Pilot One Co.", "2026-12-07T00:00:00Z")
        .expect("register");

    let found = reg.find_company(cid).expect("find").expect("exists");
    assert_eq!(found.code, "PILOT-01");
    assert_eq!(found.status, "ACTIVE");
    assert_eq!(reg.list_companies().expect("list").len(), 1);
}

#[test]
fn company_lifecycle_status_transitions_and_validation() {
    let dir = tempfile::tempdir().expect("tempdir");
    let reg = store_sqlite::registry::RegistryStore::open(
        &dir.path().join("registry.db"),
        &SqliteConfig::default(),
    )
    .expect("open registry");
    reg.register_company("0101234567", "0101234567", "Test Co", "0101234567.db")
        .expect("register");
    reg.set_company_status("0101234567", "SUSPENDED")
        .expect("suspend");
    assert_eq!(
        reg.find_company("0101234567")
            .expect("find")
            .expect("company")
            .status,
        "SUSPENDED"
    );
    assert!(reg.set_company_status("0101234567", "INVALID").is_err());
}

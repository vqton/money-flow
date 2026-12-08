use store_sqlite::backup::{backup_database, bump_restore_epoch, read_restore_epoch};
use store_sqlite::connection::{SqliteConfig, open_connection};
use store_sqlite::pool::ClientPool;
use tempfile::tempdir;

#[test]
fn backup_database_runs_vacuum_into_and_verifies_integrity() {
    let dir = tempdir().expect("tempdir");
    let pool = ClientPool::new(dir.path(), 2, SqliteConfig::default()).expect("pool");
    let cid = "11111111-1111-4111-8111-111111111111";

    // Ensure DB exists and has schema_metadata
    let _ = pool.writer(cid).expect("writer");
    let src_path = dir.path().join(format!("{cid}.db"));
    let dst_path = dir.path().join(format!("{cid}.backup.db"));

    let sha256 = backup_database(&src_path, &dst_path, &SqliteConfig::default()).expect("backup");
    assert_eq!(sha256.len(), 64);

    let bconn = open_connection(&dst_path, &SqliteConfig::default()).expect("open backup");
    let check: String = bconn
        .query_row("PRAGMA integrity_check;", [], |r| r.get(0))
        .expect("integrity");
    assert_eq!(check, "ok");
}

#[test]
fn bump_restore_epoch_increments_atomically() {
    let dir = tempdir().expect("tempdir");
    let pool = ClientPool::new(dir.path(), 2, SqliteConfig::default()).expect("pool");
    let cid = "11111111-1111-4111-8111-111111111111";

    let w = pool.writer(cid).expect("writer");
    let r = pool.reader(cid).expect("reader");
    {
        let conn = r.lock().expect("lock");
        assert_eq!(read_restore_epoch(&conn).expect("epoch"), 1);
    }

    let next = w.write_immediate(bump_restore_epoch).expect("bump");
    assert_eq!(next, 2);

    let conn = r.lock().expect("lock");
    assert_eq!(read_restore_epoch(&conn).expect("epoch"), 2);
}

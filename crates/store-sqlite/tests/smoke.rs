use store_sqlite::StoreError;
use store_sqlite::connection::{SqliteConfig, open_connection};
use store_sqlite::migrate::{CLIENT_MIGRATIONS, Migration, run_migrations};
use store_sqlite::writer::WriterActor;

#[test]
fn sqlite_connection_enforces_wal_full_sync_and_foreign_keys() {
    let tmp = testkit::temp_db().expect("temp db");
    let conn = open_connection(&tmp.path, &SqliteConfig::default()).expect("open");

    let mode: String = conn
        .query_row("PRAGMA journal_mode", [], |r| r.get(0))
        .expect("journal_mode");
    assert_eq!(mode.to_lowercase(), "wal");

    let sync_mode: i64 = conn
        .query_row("PRAGMA synchronous", [], |r| r.get(0))
        .expect("synchronous");
    assert_eq!(sync_mode, 2); // FULL = 2

    let fk: i64 = conn
        .query_row("PRAGMA foreign_keys", [], |r| r.get(0))
        .expect("foreign_keys");
    assert_eq!(fk, 1);
}

#[test]
fn migration_runner_is_idempotent_and_detects_checksum_mismatch() {
    let tmp = testkit::temp_db().expect("temp db");
    let mut conn = open_connection(&tmp.path, &SqliteConfig::default()).expect("open");

    run_migrations(&mut conn, &CLIENT_MIGRATIONS).expect("first run");
    run_migrations(&mut conn, &CLIENT_MIGRATIONS).expect("idempotent second run");

    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM schema_version", [], |r| r.get(0))
        .expect("count");
    assert_eq!(count, CLIENT_MIGRATIONS.len() as i64);

    let tampered = [Migration {
        version: 1,
        name: "0001_init",
        sql: "CREATE TABLE tampered (id INTEGER);",
    }];
    let err = run_migrations(&mut conn, &tampered);
    assert!(matches!(
        err,
        Err(StoreError::ChecksumMismatch { version: 1, .. })
    ));
}

#[test]
fn writer_actor_executes_immediate_transaction() {
    let tmp = testkit::temp_db().expect("temp db");
    let actor = WriterActor::spawn(tmp.path.clone(), SqliteConfig::default()).expect("spawn");
    let ok = actor
        .write_immediate(|tx| {
            let v: i64 = tx.query_row("SELECT 42", [], |r| r.get(0))?;
            Ok(v)
        })
        .expect("write");
    assert_eq!(ok, 42);
}

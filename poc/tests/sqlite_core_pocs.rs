use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use rusqlite::{Connection, TransactionBehavior, params};
use store_sqlite::StoreError;
use store_sqlite::connection::SqliteConfig;
use store_sqlite::migrate::{Migration, run_migrations};
use store_sqlite::writer::WriterActor;
use tempfile::tempdir;

fn init_poc_ledger_schema(actor: &WriterActor) {
    actor
        .write_immediate(|tx| {
            tx.execute_batch(
                "CREATE TABLE IF NOT EXISTS sequences (
                    scope TEXT PRIMARY KEY NOT NULL,
                    last_seq INTEGER NOT NULL
                 );
                 CREATE TABLE IF NOT EXISTS vouchers (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    seq INTEGER NOT NULL UNIQUE,
                    amount TEXT NOT NULL
                 );
                 CREATE TABLE IF NOT EXISTS audit_logs (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    voucher_seq INTEGER NOT NULL UNIQUE,
                    action TEXT NOT NULL
                 );",
            )?;
            Ok(())
        })
        .expect("init poc schema");
}

#[tokio::test]
async fn poc_01_concurrent_write_contention() {
    let dir = tempdir().expect("tempdir");
    let db_path = dir.path().join("poc01.db");
    let actor =
        Arc::new(WriterActor::spawn(db_path.clone(), SqliteConfig::default()).expect("spawn"));
    init_poc_ledger_schema(&actor);

    let tasks = 20usize;
    let per_task = 25usize;
    let mut handles = Vec::with_capacity(tasks);

    for _ in 0..tasks {
        let actor_ref = Arc::clone(&actor);
        handles.push(tokio::spawn(async move {
            let mut latencies_ms = Vec::with_capacity(per_task);
            for _ in 0..per_task {
                let start = Instant::now();
                let res = tokio::task::spawn_blocking({
                    let a = Arc::clone(&actor_ref);
                    move || {
                        a.write_immediate(|tx| {
                            tx.execute(
                                "INSERT INTO sequences (scope, last_seq) VALUES ('PKT-202707', 1)
                                 ON CONFLICT(scope) DO UPDATE SET last_seq = last_seq + 1",
                                [],
                            )?;
                            let seq: i64 = tx.query_row(
                                "SELECT last_seq FROM sequences WHERE scope = 'PKT-202707'",
                                [],
                                |r| r.get(0),
                            )?;
                            tx.execute(
                                "INSERT INTO vouchers (seq, amount) VALUES (?1, '100000')",
                                params![seq],
                            )?;
                            tx.execute(
                                "INSERT INTO audit_logs (voucher_seq, action) VALUES (?1, 'POST_VOUCHER')",
                                params![seq],
                            )?;
                            Ok(())
                        })
                    }
                })
                .await
                .expect("join blocking");
                res.expect("0 SQLITE_BUSY failures");
                latencies_ms.push(start.elapsed().as_secs_f64() * 1000.0);
            }
            latencies_ms
        }));
    }

    let mut all_latencies = Vec::with_capacity(tasks * per_task);
    for h in handles {
        all_latencies.extend(h.await.expect("task join"));
    }
    all_latencies.sort_by(f64::total_cmp);
    let p95 = all_latencies[(all_latencies.len() * 95) / 100];
    println!("POC-01: 500 concurrent writes, 0 SQLITE_BUSY, p95={p95:.2} ms");
    assert!(p95 < 50.0, "p95 write latency {p95:.2} ms exceeded 50 ms");
}

#[test]
fn poc_04_online_backup_under_active_writes() {
    let dir = tempdir().expect("tempdir");
    let db_path = dir.path().join("poc04.db");
    let backup_path = dir.path().join("poc04_backup.db");
    let actor =
        Arc::new(WriterActor::spawn(db_path.clone(), SqliteConfig::default()).expect("spawn"));
    init_poc_ledger_schema(&actor);

    let done = Arc::new(AtomicUsize::new(0));
    let writer_actor = Arc::clone(&actor);
    let writer_done = Arc::clone(&done);
    let writer = std::thread::spawn(move || {
        for i in 1..=100i64 {
            writer_actor
                .write_immediate(move |tx| {
                    tx.execute(
                        "INSERT INTO vouchers (seq, amount) VALUES (?1, '50000')",
                        params![i],
                    )?;
                    Ok(())
                })
                .expect("write");
            writer_done.store(i as usize, Ordering::Release);
        }
    });

    // Wait until some writes have committed, then run VACUUM INTO while writer continues.
    while done.load(Ordering::Acquire) < 20 {
        std::thread::yield_now();
    }
    let backup_sql = format!(
        "VACUUM INTO '{}'",
        backup_path.to_string_lossy().replace('\'', "''")
    );
    let backup_src =
        store_sqlite::connection::open_connection(&db_path, &SqliteConfig::default())
            .expect("open backup src");
    backup_src
        .execute_batch(&backup_sql)
        .expect("VACUUM INTO backup");

    writer.join().expect("writer join");

    let backup_conn = Connection::open(&backup_path).expect("open backup");
    let check: String = backup_conn
        .query_row("PRAGMA integrity_check;", [], |r| r.get(0))
        .expect("integrity_check");
    let count: i64 = backup_conn
        .query_row("SELECT COUNT(*) FROM vouchers", [], |r| r.get(0))
        .expect("count");
    println!("POC-04: integrity_check={check}, backup_rows={count}");
    assert_eq!(check, "ok");
    assert!(count >= 20);
}

#[test]
fn poc_11_gapless_numbering_on_abort() {
    let dir = tempdir().expect("tempdir");
    let db_path = dir.path().join("poc11.db");
    let actor = WriterActor::spawn(db_path.clone(), SqliteConfig::default()).expect("spawn");
    init_poc_ledger_schema(&actor);

    let mut committed = 0i64;
    for attempt in 1..=50 {
        let should_fail = attempt % 5 == 0;
        let res = actor.write_immediate(move |tx| {
            tx.execute(
                "INSERT INTO sequences (scope, last_seq) VALUES ('PT-202707', 1)
                 ON CONFLICT(scope) DO UPDATE SET last_seq = last_seq + 1",
                [],
            )?;
            let seq: i64 = tx.query_row(
                "SELECT last_seq FROM sequences WHERE scope = 'PT-202707'",
                [],
                |r| r.get(0),
            )?;
            tx.execute(
                "INSERT INTO vouchers (seq, amount) VALUES (?1, '1000')",
                params![seq],
            )?;
            if should_fail {
                return Err(StoreError::Sqlite(rusqlite::Error::InvalidQuery));
            }
            tx.execute(
                "INSERT INTO audit_logs (voucher_seq, action) VALUES (?1, 'POST_VOUCHER')",
                params![seq],
            )?;
            Ok(())
        });
        if !should_fail {
            res.expect("commit");
            committed += 1;
        } else {
            assert!(res.is_err());
        }
    }

    let conn = Connection::open(&db_path).expect("open");
    let seqs: Vec<i64> = conn
        .prepare("SELECT seq FROM vouchers ORDER BY seq")
        .expect("prep")
        .query_map([], |r| r.get(0))
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("collect");
    let audit_count: i64 = conn
        .query_row("SELECT COUNT(*) FROM audit_logs", [], |r| r.get(0))
        .expect("audit count");
    assert_eq!(seqs.len() as i64, committed);
    assert_eq!(audit_count, committed);
    assert_eq!(seqs, (1..=committed).collect::<Vec<_>>());
    println!("POC-11: {committed} committed, 10 aborted, 0 gaps, 1:1 audit_logs");
}

#[test]
fn poc_14_fleet_migration_mid_flight_failure() {
    let dir = tempdir().expect("tempdir");
    let m1 = Migration {
        version: 1,
        name: "v1_init",
        sql: "CREATE TABLE items (id INTEGER PRIMARY KEY);",
    };
    let m2_ok = Migration {
        version: 2,
        name: "v2_add_note",
        sql: "ALTER TABLE items ADD COLUMN note TEXT;",
    };
    let m2_bad = Migration {
        version: 2,
        name: "v2_add_note",
        sql: "ALTER TABLE items ADD COLUMN note TEXT; INVALID SQL HERE;",
    };

    let mut dbs = Vec::with_capacity(100);
    for i in 0..100 {
        let p = dir.path().join(format!("client_{i:03}.db"));
        let mut c = Connection::open(&p).expect("open");
        run_migrations(&mut c, &[m1]).expect("v1");
        dbs.push(p);
    }

    // Fleet v2 with injected failure at #50
    for (idx, p) in dbs.iter().enumerate() {
        let mut c = Connection::open(p).expect("open");
        if idx == 49 {
            assert!(run_migrations(&mut c, &[m1, m2_bad]).is_err());
            break;
        }
        run_migrations(&mut c, &[m1, m2_ok]).expect("v2");
    }

    let check_ver = |p: &std::path::Path| -> i64 {
        let c = Connection::open(p).expect("open");
        c.query_row("SELECT MAX(version) FROM schema_version", [], |r| r.get(0))
            .expect("max ver")
    };
    assert_eq!(check_ver(&dbs[48]), 2);
    assert_eq!(check_ver(&dbs[49]), 1); // #50 rolled back cleanly at v1

    // Resume #50..100
    for p in &dbs[49..] {
        let mut c = Connection::open(p).expect("open");
        run_migrations(&mut c, &[m1, m2_ok]).expect("resume v2");
        assert_eq!(check_ver(p), 2);
    }
    println!("POC-14: 100 client DBs migrated, #50 rolled back cleanly and resumed to v2");
}

#[test]
fn poc_19_wal_checkpoint_reclaims_wal() {
    let dir = tempdir().expect("tempdir");
    let db_path = dir.path().join("poc19.db");
    let actor = WriterActor::spawn(db_path.clone(), SqliteConfig::default()).expect("spawn");
    init_poc_ledger_schema(&actor);

    // Hold an open read snapshot while writer posts 500 rows.
    let mut reader = Connection::open(&db_path).expect("reader");
    let read_tx = reader
        .transaction_with_behavior(TransactionBehavior::Deferred)
        .expect("read tx");
    let _: i64 = read_tx
        .query_row("SELECT COUNT(*) FROM vouchers", [], |r| r.get(0))
        .expect("snapshot read");

    for i in 1..=500i64 {
        actor
            .write_immediate(move |tx| {
                tx.execute(
                    "INSERT INTO vouchers (seq, amount) VALUES (?1, '100')",
                    params![i],
                )?;
                Ok(())
            })
            .expect("write");
    }

    drop(read_tx);
    drop(reader);

    let ckpt_conn =
        store_sqlite::connection::open_connection(&db_path, &SqliteConfig::default())
            .expect("open ckpt");
    let (busy, log_frames, checkpointed): (i64, i64, i64) = ckpt_conn
        .query_row("PRAGMA wal_checkpoint(TRUNCATE);", [], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?))
        })
        .expect("wal_checkpoint");

    println!(
        "POC-19: wal_checkpoint(TRUNCATE) busy={busy}, log_frames={log_frames}, checkpointed={checkpointed}"
    );
    assert_eq!(busy, 0);
}

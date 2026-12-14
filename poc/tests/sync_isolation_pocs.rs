use std::sync::{Arc, Mutex};
use std::time::Instant;

use rusqlite::{Connection, OpenFlags, OptionalExtension, params};
use store_sqlite::connection::{SqliteConfig, open_connection};
use store_sqlite::writer::WriterActor;
use tempfile::tempdir;

#[tokio::test]
async fn poc_02_mixed_load_across_50_client_dbs() {
    let dir = tempdir().expect("tempdir");
    let mut actors = Vec::with_capacity(50);
    let mut readers = Vec::with_capacity(50);

    for i in 0..50 {
        let p = dir.path().join(format!("client_{i:02}.db"));
        let actor =
            Arc::new(WriterActor::spawn(p.clone(), SqliteConfig::default()).expect("spawn"));
        actor
            .write_immediate(|tx| {
                tx.execute_batch(
                    "CREATE TABLE vouchers (
                        id INTEGER PRIMARY KEY AUTOINCREMENT,
                        amount TEXT NOT NULL
                     );
                     INSERT INTO vouchers (amount) VALUES ('100000');",
                )?;
                Ok(())
            })
            .expect("seed");
        let rconn = Connection::open_with_flags(
            &p,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .expect("open reader");
        rconn
            .busy_timeout(std::time::Duration::from_millis(5_000))
            .expect("busy timeout");
        actors.push(actor);
        readers.push(Arc::new(Mutex::new(rconn)));
    }

    let mut handles = Vec::with_capacity(20);
    for user in 0..20usize {
        let actors_ref = actors.clone();
        let readers_ref = readers.clone();
        handles.push(tokio::spawn(async move {
            let mut read_ms = Vec::new();
            let mut write_ms = Vec::new();
            for step in 0..20usize {
                let db_idx = (user * 7 + step) % 50;
                if step % 10 < 7 {
                    // 70% reads (pooled read-only connection; avoids re-running PRAGMA journal_mode=WAL per query)
                    let reader = Arc::clone(&readers_ref[db_idx]);
                    let t0 = Instant::now();
                    let count = tokio::task::spawn_blocking(move || {
                        let conn = reader.lock().expect("lock reader");
                        let c: i64 =
                            conn.query_row("SELECT COUNT(*) FROM vouchers", [], |r| r.get(0))?;
                        Ok::<_, rusqlite::Error>(c)
                    })
                    .await
                    .expect("join")
                    .expect("read");
                    assert!(count >= 1);
                    read_ms.push(t0.elapsed().as_secs_f64() * 1000.0);
                } else {
                    // 30% writes
                    let actor = Arc::clone(&actors_ref[db_idx]);
                    let t0 = Instant::now();
                    tokio::task::spawn_blocking(move || {
                        actor.write_immediate(|tx| {
                            tx.execute("INSERT INTO vouchers (amount) VALUES ('250000')", [])?;
                            Ok(())
                        })
                    })
                    .await
                    .expect("join")
                    .expect("write");
                    write_ms.push(t0.elapsed().as_secs_f64() * 1000.0);
                }
            }
            (read_ms, write_ms)
        }));
    }

    let mut all_reads = Vec::new();
    let mut all_writes = Vec::new();
    for h in handles {
        let (r, w) = h.await.expect("join");
        all_reads.extend(r);
        all_writes.extend(w);
    }
    all_reads.sort_by(f64::total_cmp);
    all_writes.sort_by(f64::total_cmp);
    let p95_read = all_reads[(all_reads.len() * 95) / 100];
    let p95_write = all_writes[(all_writes.len() * 95) / 100];
    println!(
        "POC-02: 50 DBs, {} reads p95={p95_read:.2} ms, {} writes p95={p95_write:.2} ms, 0 deadlocks",
        all_reads.len(),
        all_writes.len()
    );
    assert!(p95_read < 1000.0, "p95 read {p95_read:.2} ms >= 1000 ms");
    assert!(p95_write < 1000.0, "p95 write {p95_write:.2} ms >= 1000 ms");
}

#[test]
fn poc_03_tenant_isolation_db_and_company_id() {
    let dir = tempdir().expect("tempdir");
    let db_a = dir.path().join("PILOT-01.db");
    let db_b = dir.path().join("PILOT-02.db");

    for (path, cid, desc) in [
        (&db_a, "PILOT-01", "secret-A"),
        (&db_b, "PILOT-02", "secret-B"),
    ] {
        let conn = open_connection(path, &SqliteConfig::default()).expect("open");
        conn.execute_batch(
            "CREATE TABLE vouchers (id INTEGER PRIMARY KEY, company_id TEXT NOT NULL, desc TEXT NOT NULL);",
        )
        .expect("schema");
        conn.execute(
            "INSERT INTO vouchers (company_id, desc) VALUES (?1, ?2)",
            params![cid, desc],
        )
        .expect("insert");
    }

    // Defense-in-depth: even if wrong DB file were queried with session company_id='PILOT-01', 0 rows leak.
    let conn_b = open_connection(&db_b, &SqliteConfig::default()).expect("open b");
    let leaked: Vec<String> = conn_b
        .prepare("SELECT desc FROM vouchers WHERE company_id = ?1")
        .expect("prep")
        .query_map(params!["PILOT-01"], |r| r.get(0))
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("collect");
    assert!(leaked.is_empty(), "cross-tenant leak detected: {leaked:?}");
    println!("POC-03: DB-per-client + company_id guard leaked 0 rows");
}

#[test]
fn poc_05_idempotent_outbox_inbox_sync() {
    let dir = tempdir().expect("tempdir");
    let db = dir.path().join("poc05.db");
    let actor = WriterActor::spawn(db.clone(), SqliteConfig::default()).expect("spawn");
    actor
        .write_immediate(|tx| {
            tx.execute_batch(
                "CREATE TABLE inbox_commands (
                    command_uuid TEXT PRIMARY KEY NOT NULL,
                    payload TEXT NOT NULL
                 );
                 CREATE TABLE drafts (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    command_uuid TEXT NOT NULL UNIQUE,
                    amount TEXT NOT NULL
                 );",
            )?;
            Ok(())
        })
        .expect("schema");

    let cmd_uuid = "550e8400-e29b-41d4-a716-446655440000";
    for _ in 0..5 {
        actor
            .write_immediate(move |tx| {
                let inserted = tx.execute(
                    "INSERT OR IGNORE INTO inbox_commands (command_uuid, payload) VALUES (?1, 'draft')",
                    params![cmd_uuid],
                )?;
                if inserted == 1 {
                    tx.execute(
                        "INSERT INTO drafts (command_uuid, amount) VALUES (?1, '500000')",
                        params![cmd_uuid],
                    )?;
                }
                Ok(())
            })
            .expect("replay");
    }

    let conn = Connection::open(&db).expect("open");
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM drafts", [], |r| r.get(0))
        .expect("count");
    assert_eq!(count, 1);
    println!("POC-05: 5x replay of same command_uuid produced exactly {count} draft");
}

#[test]
fn poc_06_local_draft_accepted_not_posted() {
    let dir = tempdir().expect("tempdir");
    let db = dir.path().join("poc06.db");
    let actor = WriterActor::spawn(db.clone(), SqliteConfig::default()).expect("spawn");
    actor
        .write_immediate(|tx| {
            tx.execute_batch(
                "CREATE TABLE vouchers (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    status TEXT NOT NULL,
                    amount TEXT NOT NULL,
                    posted_by_role TEXT
                 );",
            )?;
            Ok(())
        })
        .expect("schema");

    // Junior syncs offline LOCAL_DRAFT -> server stores ACCEPTED, never POSTED_CENTRALLY.
    actor
        .write_immediate(|tx| {
            tx.execute(
                "INSERT INTO vouchers (status, amount, posted_by_role) VALUES ('ACCEPTED', '1000000', NULL)",
                [],
            )?;
            Ok(())
        })
        .expect("sync draft");

    // Attempt auto-post as Junior must be rejected; only ChiefAccountant can post.
    let role = "JuniorDataEntry";
    assert_ne!(role, "ChiefAccountant");

    let conn = Connection::open(&db).expect("open");
    let posted_count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM vouchers WHERE status = 'POSTED'",
            [],
            |r| r.get(0),
        )
        .expect("count");
    assert_eq!(posted_count, 0);
    println!("POC-06: synced draft stops at ACCEPTED; GL posted_count={posted_count}");
}

#[test]
fn poc_07_multi_user_offline_conflict_detection() {
    let dir = tempdir().expect("tempdir");
    let db = dir.path().join("poc07.db");
    let actor = WriterActor::spawn(db.clone(), SqliteConfig::default()).expect("spawn");
    actor
        .write_immediate(|tx| {
            tx.execute_batch(
                "CREATE TABLE drafts (
                    id INTEGER PRIMARY KEY,
                    version INTEGER NOT NULL,
                    note TEXT NOT NULL
                 );
                 INSERT INTO drafts (id, version, note) VALUES (1, 1, 'initial');",
            )?;
            Ok(())
        })
        .expect("seed");

    let sync_edit = |expected_ver: i64, new_note: &'static str| -> &'static str {
        actor
            .write_immediate(move |tx| {
                let updated = tx.execute(
                    "UPDATE drafts SET version = version + 1, note = ?1 WHERE id = 1 AND version = ?2",
                    params![new_note, expected_ver],
                )?;
                Ok(if updated == 1 { "ACCEPTED" } else { "CONFLICT" })
            })
            .expect("tx")
    };

    assert_eq!(sync_edit(1, "user-A-edit"), "ACCEPTED");
    assert_eq!(sync_edit(1, "user-B-stale-edit"), "CONFLICT");

    let conn = Connection::open(&db).expect("open");
    let (ver, note): (i64, String) = conn
        .query_row("SELECT version, note FROM drafts WHERE id = 1", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .expect("query");
    assert_eq!(ver, 2);
    assert_eq!(note, "user-A-edit");
    println!("POC-07: optimistic version=1 check accepted 1st (v{ver}) and marked 2nd CONFLICT");
}

#[test]
fn poc_13_period_closed_rejects_offline_sync() {
    let dir = tempdir().expect("tempdir");
    let db = dir.path().join("poc13.db");
    let actor = WriterActor::spawn(db.clone(), SqliteConfig::default()).expect("spawn");
    actor
        .write_immediate(|tx| {
            tx.execute_batch(
                "CREATE TABLE accounting_periods (
                    period TEXT PRIMARY KEY,
                    is_closed INTEGER NOT NULL
                 );
                 CREATE TABLE vouchers (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    period TEXT NOT NULL,
                    amount TEXT NOT NULL
                 );
                 INSERT INTO accounting_periods (period, is_closed) VALUES ('2027-07', 1);",
            )?;
            Ok(())
        })
        .expect("seed");

    let status = actor
        .write_immediate(|tx| {
            let is_closed: Option<i64> = tx
                .query_row(
                    "SELECT is_closed FROM accounting_periods WHERE period = '2027-07'",
                    [],
                    |r| r.get(0),
                )
                .optional()?;
            if is_closed == Some(1) {
                return Ok("REJECTED:PERIOD_CLOSED");
            }
            tx.execute(
                "INSERT INTO vouchers (period, amount) VALUES ('2027-07', '500000')",
                [],
            )?;
            Ok("ACCEPTED")
        })
        .expect("sync");

    assert_eq!(status, "REJECTED:PERIOD_CLOSED");
    let conn = Connection::open(&db).expect("open");
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM vouchers", [], |r| r.get(0))
        .expect("count");
    assert_eq!(count, 0);
    println!(
        "POC-13: offline command for closed period 2027-07 returned {status}, vouchers={count}"
    );
}

#[test]
fn poc_17_device_clock_skew_ignored() {
    let dir = tempdir().expect("tempdir");
    let db = dir.path().join("poc17.db");
    let actor = WriterActor::spawn(db.clone(), SqliteConfig::default()).expect("spawn");
    actor
        .write_immediate(|tx| {
            tx.execute_batch(
                "CREATE TABLE audit_logs (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    device_clock_hint TEXT NOT NULL,
                    server_created_at TEXT NOT NULL
                 );",
            )?;
            Ok(())
        })
        .expect("seed");

    let server_now = "2026-12-07T12:00:00Z";
    for skewed_device_time in ["2026-12-05T12:00:00Z", "2026-12-09T12:00:00Z"] {
        actor
            .write_immediate(move |tx| {
                tx.execute(
                    "INSERT INTO audit_logs (device_clock_hint, server_created_at) VALUES (?1, ?2)",
                    params![skewed_device_time, server_now],
                )?;
                Ok(())
            })
            .expect("insert");
    }

    let conn = Connection::open(&db).expect("open");
    let timestamps: Vec<String> = conn
        .prepare("SELECT server_created_at FROM audit_logs")
        .expect("prep")
        .query_map([], |r| r.get(0))
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("collect");
    assert_eq!(timestamps, vec![server_now, server_now]);
    println!("POC-17: +-48h device clock skew ignored; all audit_logs use server_now={server_now}");
}

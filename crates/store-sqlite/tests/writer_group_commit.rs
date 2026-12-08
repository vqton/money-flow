//! Group-commit behaviour of `WriterActor` (`ADR-0009`): batched fsync, per-job atomicity.

use std::sync::Arc;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use rusqlite::params;
use store_sqlite::StoreError;
use store_sqlite::connection::SqliteConfig;
use store_sqlite::writer::WriterActor;
use tempfile::tempdir;

fn spawn_actor(name: &str) -> (tempfile::TempDir, Arc<WriterActor>, std::path::PathBuf) {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().join(name);
    let actor = Arc::new(WriterActor::spawn(path.clone(), SqliteConfig::default()).expect("spawn"));
    actor
        .write_immediate(|tx| {
            tx.execute_batch("CREATE TABLE t (id INTEGER PRIMARY KEY, v TEXT NOT NULL);")?;
            Ok(())
        })
        .expect("schema");
    (dir, actor, path)
}

/// Blocks the writer thread until the returned sender is signalled, so later jobs queue up.
fn block_writer(actor: &Arc<WriterActor>) -> (mpsc::Sender<()>, thread::JoinHandle<()>) {
    let (release_tx, release_rx) = mpsc::channel::<()>();
    let (started_tx, started_rx) = mpsc::channel::<()>();
    let a = Arc::clone(actor);
    let handle = thread::spawn(move || {
        a.write_immediate(move |_tx| {
            started_tx.send(()).ok();
            release_rx.recv().ok();
            Ok(())
        })
        .expect("gate job");
    });
    started_rx.recv().expect("gate started");
    (release_tx, handle)
}

#[test]
fn queued_writes_share_a_single_commit() {
    let (_dir, actor, _path) = spawn_actor("batch.db");
    let (release, gate) = block_writer(&actor);
    let before = actor.commit_count();

    let workers: Vec<_> = (0..20_i64)
        .map(|i| {
            let a = Arc::clone(&actor);
            thread::spawn(move || {
                a.write_immediate(move |tx| {
                    tx.execute("INSERT INTO t (id, v) VALUES (?1, 'x')", params![i])?;
                    Ok(())
                })
                .expect("queued write");
            })
        })
        .collect();

    thread::sleep(Duration::from_millis(300));
    release.send(()).expect("release");
    gate.join().expect("gate join");
    for w in workers {
        w.join().expect("worker join");
    }

    let commits = actor.commit_count() - before;
    // Gate job + 20 queued jobs must not cost 21 separate fsyncs.
    assert!(commits < 21, "expected batched commits, got {commits}");
    let rows: i64 = actor
        .write_immediate(|tx| Ok(tx.query_row("SELECT COUNT(*) FROM t", [], |r| r.get(0))?))
        .expect("count");
    assert_eq!(rows, 20, "every queued write must be durable");
}

#[test]
fn failing_job_rolls_back_only_itself() {
    let (_dir, actor, _path) = spawn_actor("isolate.db");
    let (release, gate) = block_writer(&actor);

    let spawn_write = |id: i64, fail: bool| {
        let a = Arc::clone(&actor);
        thread::spawn(move || {
            a.write_immediate(move |tx| {
                tx.execute("INSERT INTO t (id, v) VALUES (?1, 'x')", params![id])?;
                if fail {
                    // Violates NOT NULL: the whole job (including the insert above) must vanish.
                    tx.execute(
                        "INSERT INTO t (id, v) VALUES (?1, NULL)",
                        params![id + 1000],
                    )?;
                }
                Ok(())
            })
        })
    };
    let ok_a = spawn_write(1, false);
    let bad = spawn_write(2, true);
    let ok_c = spawn_write(3, false);

    thread::sleep(Duration::from_millis(300));
    release.send(()).expect("release");
    gate.join().expect("gate join");

    assert!(ok_a.join().expect("a").is_ok());
    assert!(matches!(
        bad.join().expect("bad"),
        Err(StoreError::Sqlite(_))
    ));
    assert!(ok_c.join().expect("c").is_ok());

    let ids: Vec<i64> = actor
        .write_immediate(|tx| {
            let mut stmt = tx.prepare("SELECT id FROM t ORDER BY id")?;
            let rows = stmt.query_map([], |r| r.get(0))?;
            Ok(rows.collect::<Result<Vec<i64>, _>>()?)
        })
        .expect("ids");
    assert_eq!(
        ids,
        vec![1, 3],
        "failed job leaves no partial rows; neighbours survive"
    );
}

#[test]
fn serial_writes_still_commit_each_and_return_values() {
    let (_dir, actor, _path) = spawn_actor("serial.db");
    let before = actor.commit_count();
    let id = actor
        .write_immediate(|tx| {
            tx.execute("INSERT INTO t (id, v) VALUES (7, 'x')", [])?;
            Ok(tx.last_insert_rowid())
        })
        .expect("write");
    assert_eq!(id, 7);
    assert_eq!(actor.commit_count() - before, 1);
}

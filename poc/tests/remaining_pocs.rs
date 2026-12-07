use std::process::Command;
use std::time::Instant;

use rusqlite::{Connection, backup::Backup, params};
use sha2::{Digest, Sha256};
use store_sqlite::connection::{SqliteConfig, open_connection};
use store_sqlite::writer::WriterActor;
use tempfile::tempdir;

fn sha256_bytes(data: &[u8]) -> String {
    let digest = Sha256::digest(data);
    let mut out = String::with_capacity(digest.len() * 2);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(out, "{b:02x}");
    }
    out
}

/// Keystream XOR helper using SHA-256 counter blocks (POC-only; production uses AEAD).
fn xor_keystream(key: &[u8], data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len());
    for (block_idx, chunk) in data.chunks(32).enumerate() {
        let mut h = Sha256::new();
        h.update(key);
        h.update((block_idx as u64).to_le_bytes());
        let mask = h.finalize();
        for (i, &b) in chunk.iter().enumerate() {
            out.push(b ^ mask[i]);
        }
    }
    out
}

#[test]
fn poc_00_rusqlite_online_backup_api_and_immediate_tx() {
    let dir = tempdir().expect("tempdir");
    let src_path = dir.path().join("poc00_src.db");
    let dst_path = dir.path().join("poc00_dst.db");

    let actor = WriterActor::spawn(src_path.clone(), SqliteConfig::default()).expect("spawn");
    actor
        .write_immediate(|tx| {
            tx.execute_batch(
                "CREATE TABLE vouchers (id INTEGER PRIMARY KEY, amount TEXT NOT NULL);
                 INSERT INTO vouchers (amount) VALUES ('1250000');",
            )?;
            Ok(())
        })
        .expect("immediate tx");

    // Verify native rusqlite Online Backup API (unavailable directly in SQLx without raw handle escape).
    let src = open_connection(&src_path, &SqliteConfig::default()).expect("open src");
    let mut dst = open_connection(&dst_path, &SqliteConfig::default()).expect("open dst");
    {
        let backup = Backup::new(&src, &mut dst).expect("init backup");
        backup
            .run_to_completion(100, std::time::Duration::from_millis(5), None)
            .expect("backup run");
    }

    let amount: String = dst
        .query_row("SELECT amount FROM vouchers WHERE id = 1", [], |r| r.get(0))
        .expect("query backup");
    assert_eq!(amount, "1250000");
    println!("POC-00: rusqlite BEGIN IMMEDIATE + Online Backup API verified (amount={amount})");
}

#[test]
fn poc_08_offline_encrypted_attachment_chunked_upload() {
    // 5 MiB synthetic PDF/XML payload
    let payload: Vec<u8> = (0..(5 * 1024 * 1024)).map(|i| (i % 251) as u8).collect();
    let expected_sha = sha256_bytes(&payload);
    let local_key = b"offline-device-key-material";

    // Encrypt at rest locally
    let encrypted = xor_keystream(local_key, &payload);
    assert_ne!(encrypted, payload);

    // Decrypt and chunk into 512 KiB chunks, simulating disconnect/resume halfway
    let decrypted = xor_keystream(local_key, &encrypted);
    let chunk_size = 512 * 1024;
    let chunks: Vec<&[u8]> = decrypted.chunks(chunk_size).collect();
    assert_eq!(chunks.len(), 10);

    let mut server_buf = Vec::with_capacity(payload.len());
    for chunk in &chunks[..5] {
        server_buf.extend_from_slice(chunk);
    }
    // Simulated disconnect & resume from offset = 5 chunks
    for chunk in &chunks[5..] {
        server_buf.extend_from_slice(chunk);
    }

    assert_eq!(sha256_bytes(&server_buf), expected_sha);
    println!(
        "POC-08: 5 MiB attachment encrypted at rest, 10x512 KiB chunked resume matched SHA-256={expected_sha}"
    );
}

#[test]
fn poc_09_registry_client_outbox_eventual_consistency() {
    let dir = tempdir().expect("tempdir");
    let client_db = dir.path().join("client.db");
    let registry_db = dir.path().join("registry.db");

    let client_actor =
        WriterActor::spawn(client_db.clone(), SqliteConfig::default()).expect("client");
    let reg_actor =
        WriterActor::spawn(registry_db.clone(), SqliteConfig::default()).expect("registry");

    client_actor
        .write_immediate(|tx| {
            tx.execute_batch(
                "CREATE TABLE periods (period TEXT PRIMARY KEY, status TEXT NOT NULL);
                 CREATE TABLE outbox (id INTEGER PRIMARY KEY AUTOINCREMENT, event TEXT NOT NULL, dispatched INTEGER NOT NULL DEFAULT 0);",
            )?;
            Ok(())
        })
        .expect("init client");

    reg_actor
        .write_immediate(|tx| {
            tx.execute_batch(
                "CREATE TABLE practice_dashboard (company_id TEXT PRIMARY KEY, last_closed_period TEXT NOT NULL);",
            )?;
            Ok(())
        })
        .expect("init registry");

    let t0 = Instant::now();
    // Atomic period close + outbox insert in client DB
    client_actor
        .write_immediate(|tx| {
            tx.execute(
                "INSERT INTO periods (period, status) VALUES ('2027-07', 'CLOSED')",
                [],
            )?;
            tx.execute(
                "INSERT INTO outbox (event) VALUES ('PERIOD_CLOSED:PILOT-01:2027-07')",
                [],
            )?;
            Ok(())
        })
        .expect("close + outbox");

    // Dispatcher drains undispatched outbox events into registry.db
    let c_conn = open_connection(&client_db, &SqliteConfig::default()).expect("open client");
    let pending: Vec<(i64, String)> = c_conn
        .prepare("SELECT id, event FROM outbox WHERE dispatched = 0")
        .expect("prep")
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .expect("query")
        .collect::<Result<_, _>>()
        .expect("collect");

    for (id, ev) in pending {
        let parts: Vec<&str> = ev.split(':').collect();
        let company = parts[1].to_owned();
        let period = parts[2].to_owned();
        reg_actor
            .write_immediate(move |tx| {
                tx.execute(
                    "INSERT INTO practice_dashboard (company_id, last_closed_period) VALUES (?1, ?2)
                     ON CONFLICT(company_id) DO UPDATE SET last_closed_period = excluded.last_closed_period",
                    params![company, period],
                )?;
                Ok(())
            })
            .expect("update registry");
        client_actor
            .write_immediate(move |tx| {
                tx.execute(
                    "UPDATE outbox SET dispatched = 1 WHERE id = ?1",
                    params![id],
                )?;
                Ok(())
            })
            .expect("mark dispatched");
    }

    let elapsed = t0.elapsed();
    let r_conn = open_connection(&registry_db, &SqliteConfig::default()).expect("open reg");
    let synced_period: String = r_conn
        .query_row(
            "SELECT last_closed_period FROM practice_dashboard WHERE company_id = 'PILOT-01'",
            [],
            |r| r.get(0),
        )
        .expect("read reg");
    assert_eq!(synced_period, "2027-07");
    assert!(elapsed.as_secs_f64() <= 5.0);
    println!(
        "POC-09: client->registry outbox converged in {:.2} ms (<= 5000 ms)",
        elapsed.as_secs_f64() * 1000.0
    );
}

#[test]
fn poc_12_restore_epoch_resync_detection() {
    let dir = tempdir().expect("tempdir");
    let db = dir.path().join("poc12.db");
    let actor = WriterActor::spawn(db.clone(), SqliteConfig::default()).expect("spawn");
    actor
        .write_immediate(|tx| {
            tx.execute_batch(
                "CREATE TABLE schema_metadata (id INTEGER PRIMARY KEY CHECK (id = 1), restore_epoch INTEGER NOT NULL);
                 INSERT INTO schema_metadata (id, restore_epoch) VALUES (1, 1);",
            )?;
            Ok(())
        })
        .expect("seed");

    // Workstation caches epoch=1. Server DB is restored -> epoch bumps to 2.
    let workstation_epoch = 1i64;
    actor
        .write_immediate(|tx| {
            tx.execute(
                "UPDATE schema_metadata SET restore_epoch = 2 WHERE id = 1",
                [],
            )?;
            Ok(())
        })
        .expect("restore");

    let conn = open_connection(&db, &SqliteConfig::default()).expect("open");
    let server_epoch: i64 = conn
        .query_row(
            "SELECT restore_epoch FROM schema_metadata WHERE id = 1",
            [],
            |r| r.get(0),
        )
        .expect("query");

    let sync_result = if workstation_epoch != server_epoch {
        "RESYNC_REQUIRED"
    } else {
        "OK"
    };
    assert_eq!(sync_result, "RESYNC_REQUIRED");
    println!(
        "POC-12: workstation epoch={workstation_epoch} vs server epoch={server_epoch} -> {sync_result}"
    );
}

#[test]
fn poc_15_abrupt_process_kill_with_synchronous_full() {
    // Child mode: write WAL transactions in a loop until parent kills this process.
    if let Ok(child_db) = std::env::var("POC15_CHILD_DB") {
        let conn = open_connection(std::path::Path::new(&child_db), &SqliteConfig::default())
            .expect("child open");
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS tx_log (id INTEGER PRIMARY KEY AUTOINCREMENT, val TEXT NOT NULL);",
        )
        .expect("child schema");
        let mut i = 0u64;
        loop {
            i += 1;
            let _ = conn.execute(
                "INSERT INTO tx_log (val) VALUES (?1)",
                params![format!("tx-{i}")],
            );
        }
    }

    let dir = tempdir().expect("tempdir");
    let db_path = dir.path().join("poc15.db");
    let exe = std::env::current_exe().expect("current_exe");

    for round in 1..=3 {
        let mut child = Command::new(&exe)
            .arg("--exact")
            .arg("poc_15_abrupt_process_kill_with_synchronous_full")
            .env("POC15_CHILD_DB", &db_path)
            .spawn()
            .expect("spawn child");

        std::thread::sleep(std::time::Duration::from_millis(120));
        child.kill().expect("kill child");
        let _ = child.wait();

        let conn = Connection::open(&db_path).expect("reopen after kill");
        let check: String = conn
            .query_row("PRAGMA integrity_check;", [], |r| r.get(0))
            .expect("integrity_check");
        assert_eq!(check, "ok", "corruption detected on round {round}");
    }
    println!("POC-15: 3x abrupt Child::kill() during WAL writes -> 100% PRAGMA integrity_check=ok");
}

#[test]
fn poc_18_offline_encrypted_storage_and_remote_wipe() {
    let dir = tempdir().expect("tempdir");
    let local_store = dir.path().join("offline_draft.bin");
    let user_key = b"user-derived-offline-unlock-key";
    let draft_json = br#"{"draft_id":"d-1","amount":"500000"}"#;

    // Store encrypted offline draft
    let cipher = xor_keystream(user_key, draft_json);
    std::fs::write(&local_store, &cipher).expect("write cipher");

    // Offline unlock with user key
    let loaded = std::fs::read(&local_store).expect("read cipher");
    let plain = xor_keystream(user_key, &loaded);
    assert_eq!(plain, draft_json);

    // Reconnect receives remote_wipe=true -> purge local encrypted store
    let remote_wipe = true;
    if remote_wipe && local_store.exists() {
        std::fs::remove_file(&local_store).expect("wipe local store");
    }
    assert!(!local_store.exists());
    println!("POC-18: offline unlock succeeded; remote_wipe purged local draft store");
}

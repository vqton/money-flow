use rusqlite::Error as SqliteError;
use store_sqlite::StoreError;
use store_sqlite::audit::append_audit_in_tx;
use store_sqlite::connection::SqliteConfig;
use store_sqlite::pool::ClientPool;
use tempfile::tempdir;

#[test]
fn audit_logs_rejects_update_and_delete_via_triggers() {
    let dir = tempdir().expect("tempdir");
    let pool = ClientPool::new(dir.path(), 2, SqliteConfig::default()).expect("pool");
    let cid = "11111111-1111-4111-8111-111111111111";
    let actor = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa";

    let w = pool.writer(cid).expect("writer");
    w.write_immediate(move |tx| {
        append_audit_in_tx(
            tx,
            "aud-1",
            Some(cid),
            actor,
            "CREATE_VOUCHER",
            "voucher",
            "v-1",
            "{}",
            "2026-12-07T00:00:00Z",
        )?;
        Ok(())
    })
    .expect("append audit");

    // UPDATE must fail via BEFORE UPDATE trigger
    let upd = w.write_immediate(|tx| {
        tx.execute(
            "UPDATE audit_logs SET action = 'TAMPERED' WHERE id = 'aud-1'",
            [],
        )?;
        Ok(())
    });
    assert!(matches!(
        upd,
        Err(StoreError::Sqlite(SqliteError::SqliteFailure(_, _)))
    ));

    // DELETE must fail via BEFORE DELETE trigger
    let del = w.write_immediate(|tx| {
        tx.execute("DELETE FROM audit_logs WHERE id = 'aud-1'", [])?;
        Ok(())
    });
    assert!(matches!(
        del,
        Err(StoreError::Sqlite(SqliteError::SqliteFailure(_, _)))
    ));
}

#[test]
fn audit_logs_rolls_back_atomically_with_outer_tx() {
    let dir = tempdir().expect("tempdir");
    let pool = ClientPool::new(dir.path(), 2, SqliteConfig::default()).expect("pool");
    let cid = "11111111-1111-4111-8111-111111111111";
    let actor = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa";

    let w = pool.writer(cid).expect("writer");
    let res: Result<(), StoreError> = w.write_immediate(move |tx| {
        append_audit_in_tx(
            tx,
            "aud-abort",
            Some(cid),
            actor,
            "POST_VOUCHER",
            "voucher",
            "v-2",
            "{}",
            "2026-12-07T00:00:00Z",
        )?;
        Err(StoreError::Sqlite(SqliteError::InvalidQuery))
    });
    assert!(res.is_err());

    let r = pool.reader(cid).expect("reader");
    let conn = r.lock().expect("lock");
    let count: i64 = conn
        .query_row("SELECT COUNT(*) FROM audit_logs", [], |row| row.get(0))
        .expect("count");
    assert_eq!(count, 0);
}

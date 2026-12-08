use std::collections::{HashMap, VecDeque};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Instant;

use rusqlite::{Connection, OpenFlags};
use store_sqlite::connection::SqliteConfig;
use store_sqlite::writer::WriterActor;
use tempfile::tempdir;

struct LruDbPool {
    capacity: usize,
    base_dir: PathBuf,
    order: VecDeque<usize>,
    entries: HashMap<usize, (Arc<WriterActor>, Arc<Mutex<Connection>>)>,
    evictions: usize,
}

impl LruDbPool {
    fn new(capacity: usize, base_dir: PathBuf) -> Self {
        Self {
            capacity,
            base_dir,
            order: VecDeque::with_capacity(capacity),
            entries: HashMap::with_capacity(capacity),
            evictions: 0,
        }
    }

    fn get_or_open(&mut self, db_id: usize) -> (Arc<WriterActor>, Arc<Mutex<Connection>>) {
        if let Some((actor, reader)) = self.entries.get(&db_id) {
            let pair = (Arc::clone(actor), Arc::clone(reader));
            self.order.retain(|&id| id != db_id);
            self.order.push_back(db_id);
            return pair;
        }

        if self.entries.len() >= self.capacity
            && let Some(oldest) = self.order.pop_front()
        {
            self.entries.remove(&oldest);
            self.evictions += 1;
        }

        let path = self.base_dir.join(format!("client_{db_id:03}.db"));
        let actor =
            Arc::new(WriterActor::spawn(path.clone(), SqliteConfig::default()).expect("spawn"));
        let rconn = Connection::open_with_flags(
            &path,
            OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX,
        )
        .expect("open reader");
        rconn
            .busy_timeout(std::time::Duration::from_millis(5_000))
            .expect("busy timeout");
        let reader = Arc::new(Mutex::new(rconn));

        self.order.push_back(db_id);
        self.entries
            .insert(db_id, (Arc::clone(&actor), Arc::clone(&reader)));
        (actor, reader)
    }
}

#[tokio::test]
async fn poc_16_bounded_lru_actor_cache_200_dbs() {
    let dir = tempdir().expect("tempdir");
    // Seed 200 client DBs sequentially, dropping handles immediately.
    for i in 0..200 {
        let path = dir.path().join(format!("client_{i:03}.db"));
        let actor = WriterActor::spawn(path, SqliteConfig::default()).expect("seed spawn");
        actor
            .write_immediate(|tx| {
                tx.execute_batch(
                    "CREATE TABLE vouchers (id INTEGER PRIMARY KEY AUTOINCREMENT, amount TEXT NOT NULL);
                     INSERT INTO vouchers (amount) VALUES ('100000');",
                )?;
                Ok(())
            })
            .expect("seed write");
    }

    let pool = Arc::new(Mutex::new(LruDbPool::new(16, dir.path().to_path_buf())));
    let mut handles = Vec::with_capacity(20);

    for user in 0..20usize {
        let pool_ref = Arc::clone(&pool);
        handles.push(tokio::spawn(async move {
            let mut read_ms = Vec::new();
            let mut write_ms = Vec::new();
            for step in 0..15usize {
                let db_id = (user * 13 + step) % 200;
                let (actor, reader) = {
                    let mut p = pool_ref.lock().expect("lock pool");
                    assert!(p.entries.len() <= 16);
                    p.get_or_open(db_id)
                };
                if step % 10 < 7 {
                    let t0 = Instant::now();
                    let count = tokio::task::spawn_blocking(move || {
                        let conn = reader.lock().expect("lock reader");
                        conn.query_row("SELECT COUNT(*) FROM vouchers", [], |r| r.get::<_, i64>(0))
                    })
                    .await
                    .expect("join")
                    .expect("read");
                    assert!(count >= 1);
                    read_ms.push(t0.elapsed().as_secs_f64() * 1000.0);
                } else {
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
    let (active, evictions) = {
        let p = pool.lock().expect("lock pool");
        (p.entries.len(), p.evictions)
    };
    println!(
        "POC-16: 200 DBs, max_active={active}/16, evictions={evictions}, {} reads p95={p95_read:.2} ms, {} writes p95={p95_write:.2} ms, 0 EMFILE",
        all_reads.len(),
        all_writes.len()
    );
    assert!(active <= 16);
    assert!(evictions > 0);
}

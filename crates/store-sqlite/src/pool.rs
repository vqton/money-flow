//! Bounded LRU pool of per-client `WriterActor` + read-only `Connection` handles (`SPEC-FND-001`).

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use rusqlite::Connection;

use crate::StoreError;
use crate::connection::{SqliteConfig, open_connection, open_reader};
use crate::migrate::{CLIENT_MIGRATIONS, run_migrations};
use crate::writer::WriterActor;

struct PoolState {
    order: VecDeque<String>,
    entries: HashMap<String, (Arc<WriterActor>, Arc<Mutex<Connection>>)>,
    evictions: usize,
}

/// Bounded LRU pool managing `{CLIENT_DB_DIR}/{company_id}.db` handles.
pub struct ClientPool {
    base_dir: PathBuf,
    capacity: usize,
    cfg: SqliteConfig,
    state: Mutex<PoolState>,
}

impl ClientPool {
    /// Creates a [`ClientPool`] rooted at `base_dir` with max `capacity` active client DBs.
    ///
    /// # Errors
    ///
    /// Returns [`StoreError::NetworkPathForbidden`] if `base_dir` is a UNC/network share path.
    pub fn new(base_dir: &Path, capacity: usize, cfg: SqliteConfig) -> Result<Self, StoreError> {
        let raw = base_dir.to_string_lossy();
        if raw.starts_with(r"\\") || raw.starts_with("//") {
            return Err(StoreError::NetworkPathForbidden);
        }
        std::fs::create_dir_all(base_dir)
            .map_err(|e| StoreError::Sqlite(rusqlite::Error::InvalidPath(e.to_string().into())))?;

        Ok(Self {
            base_dir: base_dir.to_path_buf(),
            capacity: capacity.max(1),
            cfg,
            state: Mutex::new(PoolState {
                order: VecDeque::with_capacity(capacity.max(1)),
                entries: HashMap::with_capacity(capacity.max(1)),
                evictions: 0,
            }),
        })
    }

    /// Returns the [`WriterActor`] for `company_id`, opening and migrating the DB if needed.
    pub fn writer(&self, company_id: &str) -> Result<Arc<WriterActor>, StoreError> {
        let (writer, _) = self.get_or_open(company_id)?;
        Ok(writer)
    }

    /// Returns the pooled read-only [`Connection`] for `company_id`.
    pub fn reader(&self, company_id: &str) -> Result<Arc<Mutex<Connection>>, StoreError> {
        let (_, reader) = self.get_or_open(company_id)?;
        Ok(reader)
    }

    /// Returns the number of currently open client DB slots.
    #[must_use]
    pub fn active_count(&self) -> usize {
        self.state.lock().map(|g| g.entries.len()).unwrap_or(0)
    }

    /// Returns the base directory containing client SQLite databases.
    #[must_use]
    pub fn base_dir(&self) -> &Path {
        &self.base_dir
    }

    /// Returns total LRU evictions performed since pool creation.
    #[must_use]
    pub fn evictions(&self) -> usize {
        self.state.lock().map(|g| g.evictions).unwrap_or(0)
    }

    fn get_or_open(
        &self,
        company_id: &str,
    ) -> Result<(Arc<WriterActor>, Arc<Mutex<Connection>>), StoreError> {
        if company_id.is_empty()
            || company_id.len() > 16
            || !company_id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        {
            return Err(StoreError::InvalidCompanyId(company_id.to_owned()));
        }
        let uuid = company_id.to_owned();

        let mut guard = self.state.lock().map_err(|_| StoreError::WriterClosed)?;
        if let Some((w, r)) = guard.entries.get(&uuid) {
            let pair = (Arc::clone(w), Arc::clone(r));
            guard.order.retain(|id| id != &uuid);
            guard.order.push_back(uuid.clone());
            return Ok(pair);
        }

        if guard.entries.len() >= self.capacity
            && let Some(oldest) = guard.order.pop_front()
        {
            guard.entries.remove(&oldest);
            guard.evictions += 1;
        }

        let db_path = self.base_dir.join(format!("{uuid}.db"));
        let mut init_conn = open_connection(&db_path, &self.cfg)?;
        run_migrations(&mut init_conn, &CLIENT_MIGRATIONS)?;
        drop(init_conn);

        let writer = Arc::new(WriterActor::spawn(db_path.clone(), self.cfg)?);
        let rconn = open_reader(&db_path, &self.cfg)?;
        let reader = Arc::new(Mutex::new(rconn));

        guard.order.push_back(uuid.clone());
        guard
            .entries
            .insert(uuid, (Arc::clone(&writer), Arc::clone(&reader)));
        Ok((writer, reader))
    }
}

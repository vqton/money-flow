use std::collections::BTreeMap;
use std::fmt;
use std::sync::Mutex;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub id: u64,
    pub name: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum RepoError {
    DuplicateId(u64),
    NotFound(u64),
    BackendFailure(String),
}

impl fmt::Display for RepoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateId(id) => write!(f, "duplicate account id {id}"),
            Self::NotFound(id) => write!(f, "account {id} not found"),
            Self::BackendFailure(msg) => write!(f, "storage failure: {msg}"),
        }
    }
}

impl std::error::Error for RepoError {}

/// Clean port trait in `app`: zero SQL or storage driver types.
pub trait AccountRepository {
    fn insert(&self, account: &Account) -> Result<(), RepoError>;
    fn find_by_id(&self, id: u64) -> Result<Option<Account>, RepoError>;
}

/// In-memory adapter for fast unit tests.
#[derive(Default)]
pub struct InMemoryAccountRepo {
    rows: Mutex<BTreeMap<u64, Account>>,
}

impl AccountRepository for InMemoryAccountRepo {
    fn insert(&self, account: &Account) -> Result<(), RepoError> {
        let mut guard = self
            .rows
            .lock()
            .map_err(|_| RepoError::BackendFailure("mutex poisoned".to_string()))?;
        if guard.contains_key(&account.id) {
            return Err(RepoError::DuplicateId(account.id));
        }
        guard.insert(account.id, account.clone());
        Ok(())
    }

    fn find_by_id(&self, id: u64) -> Result<Option<Account>, RepoError> {
        let guard = self
            .rows
            .lock()
            .map_err(|_| RepoError::BackendFailure("mutex poisoned".to_string()))?;
        Ok(guard.get(&id).cloned())
    }
}

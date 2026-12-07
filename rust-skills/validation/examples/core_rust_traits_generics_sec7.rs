use std::collections::HashMap;
use std::fmt;

pub trait KeyValueStore {
    type Error: fmt::Display;
    fn read(&self, key: &str) -> Result<Option<&str>, Self::Error>;
}

pub struct MemoryStore {
    entries: HashMap<String, String>,
}

impl MemoryStore {
    pub fn new(pairs: impl IntoIterator<Item = (String, String)>) -> Self {
        Self {
            entries: pairs.into_iter().collect(),
        }
    }
}

impl KeyValueStore for MemoryStore {
    type Error = std::convert::Infallible;

    fn read(&self, key: &str) -> Result<Option<&str>, Self::Error> {
        Ok(self.entries.get(key).map(String::as_str))
    }
}

pub fn lookup_or_default<S: KeyValueStore>(store: &S, key: &str, fallback: &str) -> String {
    match store.read(key) {
        Ok(Some(val)) => val.to_string(),
        Ok(None) | Err(_) => fallback.to_string(),
    }
}

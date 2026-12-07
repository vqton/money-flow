pub trait ReadOnlyLookup {
    fn exists(&self, key: &str) -> bool;
}

pub fn ensure_present(lookup: &dyn ReadOnlyLookup, key: &str) -> Result<(), &'static str> {
    if lookup.exists(key) {
        Ok(())
    } else {
        Err("required record missing")
    }
}

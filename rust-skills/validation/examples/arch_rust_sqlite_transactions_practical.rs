/// Canonical SQLite PRAGMA initialization list applied on every connection open.
pub const REQUIRED_SQLITE_PRAGMAS: &[&str] = &[
    "PRAGMA journal_mode = WAL;",
    "PRAGMA synchronous = FULL;",
    "PRAGMA foreign_keys = ON;",
    "PRAGMA busy_timeout = 5000;",
];

pub fn validate_pragma_set(applied: &[&str]) -> bool {
    REQUIRED_SQLITE_PRAGMAS
        .iter()
        .all(|req| applied.contains(req))
}

use std::fmt;
use std::path::{Component, Path};

/// Credential wrapper that never leaks its secret value through `Debug` or `Display`.
#[derive(Clone, PartialEq, Eq)]
pub struct ApiToken(String);

impl ApiToken {
    pub fn new(raw: impl Into<String>) -> Option<Self> {
        let s = raw.into();
        if s.is_empty() { None } else { Some(Self(s)) }
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for ApiToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ApiToken([REDACTED])")
    }
}

/// Overflow-safe arithmetic for untrusted or critical quantities.
pub fn checked_line_total(qty: u64, unit_price: u64) -> Option<u64> {
    qty.checked_mul(unit_price)
}

/// Rejects path traversal (`..`, absolute roots, prefixes).
pub fn is_safe_relative_path(path: &Path) -> bool {
    !path.as_os_str().is_empty()
        && path
            .components()
            .all(|c| matches!(c, Component::Normal(_)))
}

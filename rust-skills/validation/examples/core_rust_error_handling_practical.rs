use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum LookupError {
    MissingKey(String),
    InvalidFormat(String),
}

impl fmt::Display for LookupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingKey(k) => write!(f, "missing required key: {k}"),
            Self::InvalidFormat(msg) => write!(f, "invalid value format: {msg}"),
        }
    }
}

impl std::error::Error for LookupError {}

pub fn extract_positive_u64(pairs: &[(&str, &str)], target: &str) -> Result<u64, LookupError> {
    let (_, raw_val) = pairs
        .iter()
        .find(|(k, _)| *k == target)
        .ok_or_else(|| LookupError::MissingKey(target.to_string()))?;

    let value: u64 = raw_val
        .parse()
        .map_err(|_| LookupError::InvalidFormat(format!("expected u64, got '{raw_val}'")))?;

    if value == 0 {
        return Err(LookupError::InvalidFormat("value must be > 0".to_string()));
    }
    Ok(value)
}

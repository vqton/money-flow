/// Splits a `key=value` pair into trimmed non-empty components.
///
/// Returns `None` if `'='` is absent or either side is empty after trimming.
pub fn split_kv(input: &str) -> Option<(&str, &str)> {
    let (k, v) = input.split_once('=')?;
    let key = k.trim();
    let val = v.trim();
    if key.is_empty() || val.is_empty() {
        None
    } else {
        Some((key, val))
    }
}

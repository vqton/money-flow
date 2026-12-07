/// Normalizes command-line or config flags by stripping an optional prefix.
pub fn normalize_flags(inputs: &[&str]) -> Vec<String> {
    inputs
        .iter()
        .filter_map(|raw| {
            let trimmed = raw.trim();
            let flag = trimmed.strip_prefix("--").unwrap_or(trimmed);
            (!flag.is_empty()).then(|| flag.to_ascii_lowercase())
        })
        .collect()
}

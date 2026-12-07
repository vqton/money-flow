use std::fmt;

/// Domain-agnostic storage contract using an associated type.
pub trait Repository {
    type Item;
    type Error: fmt::Display;

    fn get(&self, id: u64) -> Result<Option<&Self::Item>, Self::Error>;
}

/// Static dispatch via generic bound for zero-cost monomorphization.
pub fn render_item<R>(repo: &R, id: u64) -> String
where
    R: Repository,
    R::Item: fmt::Display,
{
    match repo.get(id) {
        Ok(Some(item)) => format!("found: {item}"),
        Ok(None) => "not found".to_string(),
        Err(err) => format!("error: {err}"),
    }
}

/// Dyn-compatible trait for heterogeneous runtime dispatch.
pub trait Formatter {
    fn format_line(&self, label: &str, value: i64) -> String;
}

pub fn format_all(formatters: &[&dyn Formatter], label: &str, value: i64) -> Vec<String> {
    formatters
        .iter()
        .map(|f| f.format_line(label, value))
        .collect()
}

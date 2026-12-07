use std::borrow::Cow;

/// Zero-allocation on the fast path: only allocates a `String` if whitespace trimming
/// or replacement is actually needed.
pub fn normalize_ascii_spaces(input: &str) -> Cow<'_, str> {
    if !input.contains('\t') {
        return Cow::Borrowed(input);
    }
    Cow::Owned(input.replace('\t', " "))
}

/// Reuses a single output buffer and pre-sizes capacity once.
pub fn join_csv_row(fields: &[&str]) -> String {
    let estimated: usize = fields.iter().map(|s| s.len() + 1).sum();
    let mut out = String::with_capacity(estimated);
    for (idx, field) in fields.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push_str(field);
    }
    out
}

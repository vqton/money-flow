pub fn first_token<'a>(line: &'a str, _fallback: &str) -> &'a str {
    line.split_whitespace().next().unwrap_or("")
}

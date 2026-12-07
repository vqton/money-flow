pub fn extract_bearer(header: Option<&str>) -> Result<&str, &'static str> {
    let Some(raw) = header else {
        return Err("missing authorization header");
    };
    let Some(token) = raw.strip_prefix("Bearer ") else {
        return Err("expected Bearer scheme");
    };
    Ok(token)
}

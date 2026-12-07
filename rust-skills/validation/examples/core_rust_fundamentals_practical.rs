pub fn parse_positive_port(raw: &str) -> Result<u16, String> {
    let port: u16 = raw.trim().parse().map_err(|e| format!("bad port: {e}"))?;
    if port == 0 {
        return Err("port must be > 0".to_owned());
    }
    Ok(port)
}

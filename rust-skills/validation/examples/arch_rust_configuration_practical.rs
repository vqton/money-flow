use std::collections::BTreeMap;

pub fn load_from_map(entries: &[(&str, &str)]) -> Result<(u16, String), String> {
    let map: BTreeMap<&str, &str> = entries.iter().copied().collect();
    let host = map.get("HOST").copied().unwrap_or("127.0.0.1").to_string();
    let port: u16 = map
        .get("PORT")
        .copied()
        .unwrap_or("8080")
        .parse()
        .map_err(|_| "invalid PORT".to_string())?;
    Ok((port, host))
}

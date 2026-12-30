use std::net::Ipv4Addr;
fn config(name: &str) -> Result<(Ipv4Addr, serde_json::Value)> {
    let p = dirs::data_local_dir()
        .ok_or("No user folder")?
        .join("XXII-ARGB")
        .join("Adapters")
        .join(format!("xxii_{name}.json"));
    let data: serde_json::Value = std::fs::read(p)
        .ok()
        .and_then(|b| {
            #[cfg(windows)]
            if name == "hue" {
                return protected::transform(&b, false).ok();
            }
            Some(b)
        })
        .and_then(|b| serde_json::from_slice(&b).ok())
        .ok_or("Setup required in Settings > Integrations")?;
    let ip = data["ip"]
        .as_str()
        .and_then(|s| s.parse::<Ipv4Addr>().ok())
        .filter(Ipv4Addr::is_private)
        .ok_or("Setup requires a private IPv4 address")?;
    Ok((ip, data))
}
fn err(e: std::io::Error) -> String {
    e.to_string()
}

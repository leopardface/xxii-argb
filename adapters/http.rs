use std::{
    io::{Read, Write},
    net::{SocketAddr, TcpStream},
    time::Duration,
};
fn stream(addr: SocketAddr) -> Result<TcpStream> {
    let timeout = Duration::from_millis(1200);
    let s =
        TcpStream::connect_timeout(&addr, timeout).map_err(|_| "Lighting service unreachable")?;
    s.set_read_timeout(Some(timeout))
        .map_err(|e| e.to_string())?;
    s.set_write_timeout(Some(timeout))
        .map_err(|e| e.to_string())?;
    Ok(s)
}
fn request(
    mut s: impl Read + Write,
    host: &str,
    method: &str,
    path: &str,
    data: serde_json::Value,
) -> Result<()> {
    let body = data.to_string();
    write!(s,"{method} /{path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",body.len()).map_err(|_|"Lighting service write failed")?;
    let mut buf = Vec::new();
    if s.take(65536).read_to_end(&mut buf).is_err() && buf.is_empty() {
        return Err("Lighting service timed out".into());
    }
    let response = String::from_utf8_lossy(&buf);
    if !response.starts_with("HTTP/1.1 2") && !response.starts_with("HTTP/1.0 2")
        || response.contains("\"error\"")
        || !response.contains("\r\n\r\n")
    {
        return Err("Lighting service rejected request. Check access and device ID.".into());
    }
    Ok(())
}

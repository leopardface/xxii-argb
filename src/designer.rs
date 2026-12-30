// Loopback-only requests to the session selected by the native host.
use serde_json::{json, Value};
type Result<T> = std::result::Result<T, String>;
fn models(value: &Value) -> Result<Vec<String>> {
    let list = value["models"]
        .as_array()
        .ok_or("Ollama returned an invalid model list.")?;
    Ok(list
        .iter()
        .filter(|v| v["remote_host"].is_null() && v["remote_model"].is_null())
        .filter_map(|v| v["name"].as_str())
        .filter(|s| {
            !s.is_empty()
                && s.len() <= 140
                && !s.to_lowercase().contains("cloud")
                && s.bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b":._-/".contains(&b))
        })
        .take(128)
        .map(str::to_owned)
        .collect())
}
fn payload(data: &Value, installed: &[String]) -> Result<Value> {
    let name = data["model"].as_str().ok_or("Select a local model.")?;
    if !installed.iter().any(|s| s == name) {
        return Err("Select an installed local Ollama model.".into());
    }
    let messages = data["messages"]
        .as_array()
        .filter(|a| a.len() == 2)
        .ok_or("Invalid design request.")?;
    if !data["format"].is_object() || data.to_string().len() > 100000 {
        return Err("Please shorten the request.".into());
    }
    for (msg, role) in messages.iter().zip(["system", "user"]) {
        if msg["role"] != role
            || !msg["content"].is_string()
            || msg.as_object().map(|o| o.len()) != Some(2)
        {
            return Err("Invalid design input.".into());
        }
    }
    Ok(
        json!({"model":name,"messages":messages,"format":data["format"],"stream":false,"keep_alive":0,"options":{"temperature":0.25,"num_predict":2048}}),
    )
}
fn recipe(v: &Value) -> Result<Value> {
    let msg = v["message"]["content"]
        .as_str()
        .filter(|s| s.len() <= 32000)
        .ok_or("The model returned no design. Try a shorter request.")?;
    let plan: Value =
        serde_json::from_str(msg).map_err(|_| "Incomplete design. Try a shorter description.")?;
    let layers = plan["layers"]
        .as_array()
        .filter(|a| (1..=12).contains(&a.len()))
        .ok_or("The model must return 1 to 12 layers.")?;
    Ok(json!({"layers":layers}))
}
fn call(port: u16, body: Option<Value>) -> Result<Value> {
    use std::{
        io::Write,
        process::{Command, Stdio},
    };
    #[cfg(windows)]
    let path =
        std::path::PathBuf::from(std::env::var_os("SystemRoot").ok_or("No Windows directory")?)
            .join("System32")
            .join("curl.exe");
    #[cfg(not(windows))]
    let path = "curl";
    let mut c = Command::new(path);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x08000000);
    }
    c.args([
        "-q",
        "--silent",
        "--fail",
        "--noproxy",
        "*",
        "--connect-timeout",
        "3",
        "--max-filesize",
        "1048576",
        "--max-time",
        if body.is_some() { "120" } else { "5" },
    ])
    .stdout(Stdio::piped())
    .stderr(Stdio::null())
    .stdin(Stdio::null());
    if body.is_some() {
        c.args([
            "-H",
            "Content-Type: application/json",
            "--data-binary",
            "@-",
            &format!("http://127.0.0.1:{port}/api/chat"),
        ])
        .stdin(Stdio::piped());
    } else {
        c.arg(format!("http://127.0.0.1:{port}/api/tags"));
    }
    let mut process = c
        .spawn()
        .map_err(|_| "Windows curl.exe is unavailable. Use offline mode.")?;
    if let Some(data) = body {
        let sent = process
            .stdin
            .take()
            .unwrap()
            .write_all(data.to_string().as_bytes());
        if sent.is_err() {
            let _ = process.kill();
            let _ = process.wait();
            return Err("Cannot send design to Ollama.".into());
        }
    }
    let response = process
        .wait_with_output()
        .map_err(|_| "Unable to contact Ollama.")?;
    if !response.status.success() {
        return Err(match response.status.code() {
            Some(28) => "Ollama timed out. Try a smaller model.",
            Some(22) => "Ollama rejected the request. Choose a model supporting structured output.",
            _ => "Start Ollama on this PC or switch to Offline.",
        }
        .into());
    }
    serde_json::from_slice(&response.stdout).map_err(|_| "Invalid reply from Ollama.".into())
}
#[cfg(windows)]
pub fn installed(port: u16) -> Result<Vec<String>> {
    models(&call(port, None)?)
}
#[cfg(windows)]
pub fn request(port: u16, data: &Value) -> Result<Value> {
    let available = installed(port)?;
    if data["list"] == true {
        return Ok(json!({"models":available}));
    }
    recipe(&call(port, Some(payload(data, &available)?))?)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn local_transport() {
        use std::io::{BufRead, BufReader, Read, Write};
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = server.local_addr().unwrap().port();
        let worker = std::thread::spawn(move || {
            for (method, body) in [
                ("GET /api/tags", json!({"models":[{"name":"unit-test"}]})),
                (
                    "POST /api/chat",
                    json!({"message":{"content":"{\"layers\":[{\"effect\":\"Solid\"}]}"}}),
                ),
            ] {
                let (mut stream, _) = server.accept().unwrap();
                let mut input = BufReader::new(&mut stream);
                let mut first = String::new();
                input.read_line(&mut first).unwrap();
                assert!(first.starts_with(method));
                let mut size = 0;
                loop {
                    let mut line = String::new();
                    assert!(input.read_line(&mut line).unwrap() > 0);
                    if line == "\r\n" {
                        break;
                    }
                    if let Some(n) = line.to_lowercase().strip_prefix("content-length:") {
                        size = n.trim().parse::<usize>().unwrap();
                    }
                }
                if method.starts_with("POST") {
                    let mut bytes = vec![0; size];
                    input.read_exact(&mut bytes).unwrap();
                    assert_eq!(
                        serde_json::from_slice::<Value>(&bytes).unwrap()["prompt"],
                        "test & #fff"
                    );
                }
                let body = body.to_string();
                write!(
                    stream,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                )
                .unwrap();
            }
        });
        assert_eq!(models(&call(port, None).unwrap()).unwrap(), ["unit-test"]);
        assert_eq!(
            recipe(&call(port, Some(json!({"prompt":"test & #fff"}))).unwrap()).unwrap()["layers"]
                [0]["effect"],
            "Solid"
        );
        worker.join().unwrap();
    }
    #[test]
    fn local_only() {
        let ids=models(&json!({"models":[{"name":"test:1b"},{"name":"test:cloud"},{"name":"remote","remote_host":"example"},{"name":"invalid model"}]})).unwrap();
        assert_eq!(ids, ["test:1b"]);
        let mut d = json!({"model":"test:1b","messages":[{"role":"system","content":"x"},{"role":"user","content":"render"}],"format":{}});
        assert_eq!(payload(&d, &ids).unwrap()["keep_alive"], 0);
        d["model"] = json!("not-installed");
        assert!(payload(&d, &ids).is_err());
    }
    #[test]
    fn reject_bad_reply() {
        assert!(recipe(&json!({"message":{"content":"not json"}})).is_err());
        assert!(recipe(&json!({"message":{"content":"{\"layers\":[]}"}})).is_err());
        let v = json!({"message":{"content":"{\"layers\":[{\"effect\":\"Solid\"}]}"}});
        assert_eq!(recipe(&v).unwrap()["layers"][0]["effect"], "Solid");
    }
}

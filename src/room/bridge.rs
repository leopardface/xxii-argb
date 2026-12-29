use super::config::Preset;
use serde_json::{json, Value};
use std::{
    io::Read,
    sync::{mpsc::Sender, Arc, Mutex},
    thread,
    time::Duration,
};
use tiny_http::{Header, Method, Request, Response, Server, StatusCode};

#[derive(Clone)]
pub struct BridgeState {
    pub name: String,
    pub power: bool,
    pub brightness: u8,
    pub color: String,
    pub effect: String,
    pub presets: Vec<Preset>,
}
pub struct Bridge {
    pub state: Arc<Mutex<BridgeState>>,
    pub active: bool,
}
fn json_response(request: Request, status: u16, body: Value) {
    let mut response = Response::from_string(body.to_string()).with_status_code(StatusCode(status));
    for (key, val) in [
        ("Content-Type", "application/json; charset=utf-8"),
        ("Cache-Control", "no-store"),
        ("Access-Control-Allow-Origin", "null"),
        ("Access-Control-Allow-Methods", "GET, POST, OPTIONS"),
        ("Access-Control-Allow-Headers", "Content-Type"),
    ] {
        if let Ok(header) = Header::from_bytes(key.as_bytes(), val.as_bytes()) {
            response.add_header(header);
        }
    }
    let _ = request.respond(response);
}
fn valid_hex(x: &str) -> bool {
    x.len() == 7 && x.starts_with('#') && x.as_bytes()[1..].iter().all(|b| b.is_ascii_hexdigit())
}
fn valid_command(data: &Value) -> bool {
    let Some(action) = data.get("action").and_then(Value::as_str) else {
        return false;
    };
    match action {
        "toggle" | "on" | "off" | "static" | "brightness_up" | "brightness_down" => true,
        "power" => data.get("on").and_then(Value::as_bool).is_some(),
        "color" => {
            data.get("color")
                .and_then(Value::as_str)
                .is_some_and(valid_hex)
                && data
                    .get("brightness")
                    .is_none_or(|v| v.as_u64().is_some_and(|n| (1..=100).contains(&n)))
        }
        "preset" => data
            .get("preset")
            .and_then(Value::as_str)
            .is_some_and(|s| s.len() <= 80),
        "effect" => data.get("effect").and_then(Value::as_str).is_some_and(|s| {
            [
                "Static",
                "Breathing",
                "Rainbow",
                "Colour Cycle",
                "Pulse",
                "Ocean",
                "Sunset",
                "Aurora",
                "Strobe (slow)",
                "Device built-in scene",
            ]
            .contains(&s)
        }),
        _ => false,
    }
}
impl Bridge {
    pub fn start(state: BridgeState, sender: Sender<Value>) -> Self {
        let state = Arc::new(Mutex::new(state));
        let copy = state.clone();
        let Ok(server) = Server::http("127.0.0.1:18765") else {
            return Self {
                state,
                active: false,
            };
        };
        thread::spawn(move || {
            while Arc::strong_count(&copy) > 1 {
                let Ok(Some(mut request)) = server.recv_timeout(Duration::from_millis(500)) else {
                    continue;
                };
                // Reject arbitrary web origins. File-based Stream Deck inspectors use Origin:null.
                if let Some(origin) = request.headers().iter().find(|h| h.field.equiv("Origin")) {
                    let o = origin.value.as_str();
                    if o != "null" && o != "http://127.0.0.1:18765" && o != "http://localhost:18765"
                    {
                        json_response(
                            request,
                            403,
                            json!({"ok":false,"error":"Blocked browser origin"}),
                        );
                        continue;
                    }
                }
                if request.method() == &Method::Options {
                    json_response(request, 200, json!({"ok":true}));
                    continue;
                }
                let path = request.url().split('?').next().unwrap_or("").to_string();
                let method = request.method().clone();
                let snapshot = match copy.lock() {
                    Ok(g) => g.clone(),
                    Err(_) => continue,
                };
                match (method, path.as_str()) {
                    (Method::Get, "/health") => json_response(
                        request,
                        200,
                        json!({"ok":true,"app":"XXII Lighting Control","bridge":"3.0","device_count":1}),
                    ),
                    (Method::Get, "/devices") => json_response(
                        request,
                        200,
                        json!({"ok":true,"devices":[{"name":snapshot.name}],"presets":snapshot.presets}),
                    ),
                    (Method::Get, "/state") => json_response(
                        request,
                        200,
                        json!({"ok":true,"name":snapshot.name,"power":snapshot.power,"brightness":snapshot.brightness,"color":snapshot.color,"effect":snapshot.effect,"presets":snapshot.presets}),
                    ),
                    (Method::Post, "/control") => {
                        let length = request
                            .headers()
                            .iter()
                            .find(|h| h.field.equiv("Content-Length"))
                            .and_then(|h| h.value.as_str().parse::<usize>().ok())
                            .unwrap_or(0);
                        if !(2..=4096).contains(&length) {
                            json_response(
                                request,
                                400,
                                json!({"ok":false,"error":"Invalid body size"}),
                            );
                            continue;
                        }
                        let mut body = Vec::new();
                        let read_ok = request
                            .as_reader()
                            .take(4097)
                            .read_to_end(&mut body)
                            .is_ok();
                        let data = serde_json::from_slice::<Value>(&body);
                        match data {
                            Ok(v) if read_ok && body.len() <= 4096 && valid_command(&v) => {
                                let queued = sender.send(v).is_ok();
                                json_response(
                                    request,
                                    if queued { 200 } else { 503 },
                                    json!({"ok":queued,"queued":queued}),
                                );
                            }
                            _ => json_response(
                                request,
                                400,
                                json!({"ok":false,"error":"Invalid command"}),
                            ),
                        }
                    }
                    _ => json_response(request, 404, json!({"ok":false,"error":"Not found"})),
                }
            }
        });
        Self {
            state,
            active: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepted_commands() {
        for action in ["on", "off", "toggle", "brightness_up", "brightness_down"] {
            assert!(valid_command(&json!({"action":action})));
        }
        assert!(valid_command(
            &json!({"action":"color","color":"#1234ab","brightness":5})
        ));
        assert!(valid_command(
            &json!({"action":"effect","effect":"Rainbow"})
        ));
    }
    #[test]
    fn rejected_commands() {
        for brightness in [json!(101), json!(0), json!(-1), json!("80")] {
            assert!(!valid_command(
                &json!({"action":"color","color":"#1234ab","brightness":brightness})
            ));
        }
        assert!(!valid_command(&json!({"action":"color","color":"#abc"})));
        assert!(!valid_command(
            &json!({"action":"effect","effect":"unknown"})
        ));
    }
}

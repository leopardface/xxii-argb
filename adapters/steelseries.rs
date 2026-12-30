#![cfg(any(windows, test))]
include!("common.rs");
include!("http.rs");
use serde_json::json;
struct Device(SocketAddr, Option<[u8; 3]>);
impl Device {
    fn post(&self, path: &str, body: serde_json::Value) -> Result<()> {
        request(stream(self.0)?, &self.0.to_string(), "POST", path, body)
    }
    fn connect(_: bool) -> Result<(Self, Vec<Output>)> {
        let root =
            std::path::PathBuf::from(std::env::var_os("ProgramData").ok_or("ProgramData missing")?)
                .join("SteelSeries");
        let addr = [
            "GG/Engine/coreProps.json",
            "SteelSeries Engine 3/coreProps.json",
        ]
        .iter()
        .find_map(|p| {
            let data: serde_json::Value =
                serde_json::from_slice(&std::fs::read(root.join(p)).ok()?).ok()?;
            data["address"]
                .as_str()?
                .parse::<SocketAddr>()
                .ok()
                .filter(|a| a.ip().is_loopback())
        })
        .ok_or("Start SteelSeries GG Engine and enable GameSense")?;
        let d = Self(addr, None);
        d.post("game_metadata",json!({"game":"XXIIARGB","game_display_name":"XXII ARGB","developer":"XXII","deinitialize_timer_length_ms":6000}))?;
        Ok((
            d,
            vec![output(
                "GameSense · keyboard and RGB zones".into(),
                "steel-all".into(),
                11,
                1,
            )],
        ))
    }
    fn write(&mut self, _: usize, rgb: &[[u8; 3]]) -> Result<()> {
        let Some(&[r, g, b]) = rgb.first() else {
            return Ok(());
        };
        if self.1 != Some([r, g, b]) {
            let handlers:Vec<_>=[("rgb-per-key-zones","all"),("rgb-zoned-device","one"),("rgb-zoned-device","two"),("rgb-zoned-device","three"),("rgb-zoned-device","four"),("rgb-zoned-device","five")].into_iter().map(|(d,z)|json!({"device-type":d,"zone":z,"mode":"color","color":{"red":r,"green":g,"blue":b}})).collect();
            self.post("bind_game_event",json!({"game":"XXIIARGB","event":"LIGHT","min_value":0,"max_value":100,"value_optional":true,"handlers":handlers}))?;
            self.1 = Some([r, g, b]);
        }
        self.post(
            "game_event",
            json!({"game":"XXIIARGB","event":"LIGHT","data":{"value":100}}),
        )
    }
}
#[test]
fn loopback_binding_and_renewal() {
    let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = server.local_addr().unwrap();
    let listener = std::thread::spawn(move || {
        for endpoint in ["bind_game_event", "game_event", "game_event"] {
            let (mut conn, _) = server.accept().unwrap();
            conn.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
            let mut request = String::new();
            use std::io::BufRead;
            let mut reader = std::io::BufReader::new(&mut conn);
            reader.read_line(&mut request).unwrap();
            assert!(request.starts_with(&format!("POST /{endpoint} ")));
            let mut len = 0;
            loop {
                let mut line = String::new();
                assert!(reader.read_line(&mut line).unwrap() > 0);
                if line == "\r\n" {
                    break;
                }
                if let Some(n) = line.strip_prefix("Content-Length: ") {
                    len = n.trim().parse().unwrap();
                }
            }
            let mut data = vec![0; len];
            reader.read_exact(&mut data).unwrap();
            let body: serde_json::Value = serde_json::from_slice(&data).unwrap();
            assert_eq!(body["game"], "XXIIARGB");
            if endpoint == "bind_game_event" {
                assert_eq!(body["handlers"][0]["color"]["green"], 37)
            }
            conn.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}")
                .unwrap();
        }
    });
    let mut d = Device(addr, None);
    for _ in 0..2 {
        d.write(0, &[[1, 37, 0]]).unwrap()
    }
    listener.join().unwrap()
}

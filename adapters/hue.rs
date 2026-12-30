#![cfg(windows)]
#[path = "../src/protected.rs"]
mod protected;
include!("common.rs");
include!("local.rs");
include!("http.rs");
use serde_json::json;
struct Device {
    addr: SocketAddr,
    host: String,
    path: String,
    tls: native_tls::TlsConnector,
}
impl Device {
    fn connect(_: bool) -> Result<(Self, Vec<Output>)> {
        let (ip, c) = config("hue")?;
        let field = |k: &str| {
            c[k].as_str()
                .filter(|s| {
                    !s.is_empty()
                        && s.bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
                })
                .ok_or("Setup requires bridge ID and application key")
        };
        let host = field("bridge")?.to_ascii_lowercase();
        let id = c["count"]
            .as_u64()
            .filter(|n| *n > 0)
            .ok_or("Setup requires a numeric light ID")?;
        let path = format!("api/{}/lights/{id}/state", field("key")?);
        let cert = std::env::current_exe()
            .map_err(err)?
            .with_file_name("SDK")
            .join("huebridge_cacert.pem");
        let pem = std::fs::read(cert)
            .map_err(|_| "Setup requires official huebridge_cacert.pem in SDK")?;
        let ca = native_tls::Certificate::from_pem(&pem)
            .map_err(|_| "Setup requires a valid Hue bridge CA certificate")?;
        let tls = native_tls::TlsConnector::builder()
            .disable_built_in_roots(true)
            .add_root_certificate(ca)
            .build()
            .map_err(|e| e.to_string())?;
        let d = Self {
            addr: (ip, 443).into(),
            host,
            path,
            tls,
        };
        d.connect_tls()?;
        Ok((
            d,
            vec![output(
                format!("Hue · light {id}"),
                format!("hue-{ip}-{id}"),
                11,
                1,
            )],
        ))
    }
    fn connect_tls(&self) -> Result<native_tls::TlsStream<TcpStream>> {
        self.tls
            .connect(&self.host, stream(self.addr)?)
            .map_err(|_| "Hue TLS verification failed. Check bridge ID and CA file.".into())
    }
    fn write(&mut self, _: usize, rgb: &[[u8; 3]]) -> Result<()> {
        let Some(&[r, g, b]) = rgb.first() else {
            return Ok(());
        };
        let peak = r.max(g).max(b);
        let data = if peak == 0 {
            json!({"on":false})
        } else {
            let [r, g, b] = [r, g, b].map(|v| {
                let x = v as f64 / 255.;
                if x > 0.04045 {
                    ((x + 0.055) / 1.055).powf(2.4)
                } else {
                    x / 12.92
                }
            });
            let x = 0.664511 * r + 0.154324 * g + 0.162028 * b;
            let y = 0.283881 * r + 0.668433 * g + 0.047685 * b;
            let sum = x + y + 0.000088 * r + 0.07231 * g + 0.986039 * b;
            json!({"on":true,"bri":peak.min(254),"xy":[x/sum,y/sum],"transitiontime":3})
        };
        request(self.connect_tls()?, &self.host, "PUT", &self.path, data)
    }
}

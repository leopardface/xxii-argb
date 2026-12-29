use super::config::DeviceConfig;
use rustuya::tokio::{Device, Discovery, Version};
use serde_json::{json, Value};
use std::{
    sync::mpsc::{self, Receiver, Sender},
    thread,
    time::{Duration, Instant},
};

#[derive(Clone)]
pub enum DeviceJob {
    Power(bool),
    Colour { hex: String, brightness: u8 },
    NativeScene { dps: u32, value: String },
    Test(u64),
    Reconfigure(DeviceConfig),
    Scan(String),
}
#[derive(Clone, Debug)]
pub enum DeviceEvent {
    Status(String, bool),
    Power(u64, bool),
    Discovered { ip: String, message: String },
}

pub struct LightingWorker {
    pub tx: Sender<DeviceJob>,
    pub rx: Receiver<DeviceEvent>,
}
impl LightingWorker {
    pub fn start(config: DeviceConfig) -> Self {
        let (tx, rx_job) = mpsc::channel::<DeviceJob>();
        let (tx_event, rx) = mpsc::channel::<DeviceEvent>();
        thread::spawn(move || run(config, rx_job, tx_event));
        Self { tx, rx }
    }
}

fn run(mut config: DeviceConfig, rx: Receiver<DeviceJob>, events: Sender<DeviceEvent>) {
    let rt = match tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()
    {
        Ok(rt) => rt,
        Err(err) => {
            let _ = events.send(DeviceEvent::Status(format!("Runtime error: {err}"), false));
            return;
        }
    };
    let mut device: Option<Device> = None;
    let mut last_activity = Instant::now();
    let mut last_mode_colour = false;
    let mut pending = None;
    loop {
        let mut job = match pending
            .take()
            .map(Ok)
            .unwrap_or_else(|| rx.recv_timeout(Duration::from_millis(500)))
        {
            Ok(job) => job,
            Err(mpsc::RecvTimeoutError::Timeout) => {
                // No continuously open idle socket / persistent background status polling.
                if last_activity.elapsed() > Duration::from_secs(3) {
                    if let Some(dev) = device.take() {
                        rt.block_on(dev.close());
                    }
                    last_mode_colour = false;
                }
                continue;
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        };
        // Coalesce stale animation frames when the device has been unreachable.
        while matches!(job, DeviceJob::Colour { .. }) {
            match rx.try_recv() {
                Ok(
                    next @ (DeviceJob::Colour { .. }
                    | DeviceJob::Power(false)
                    | DeviceJob::Reconfigure(_)),
                ) => job = next,
                Ok(other) => {
                    pending = Some(other);
                    break;
                }
                Err(_) => break,
            }
        }
        last_activity = Instant::now();
        if let DeviceJob::Reconfigure(next) = &job {
            if let Some(dev) = device.take() {
                rt.block_on(dev.close());
            }
            config = next.clone();
            last_mode_colour = false;
            let _ = events.send(DeviceEvent::Status(
                "Configuration saved. Reconnect or test the light.".into(),
                false,
            ));
            continue;
        }
        if let DeviceJob::Scan(id) = &job {
            let result = rt.block_on(async {
                let discovery = Discovery::new().map_err(|e| e.to_string())?;
                let found = discovery.scan(Duration::from_secs(6)).await;
                let count = found.len();
                let matching = found.into_iter().find(|d| &d.id == id);
                Ok::<_, String>((matching, count))
            });
            match result {
                Ok((Some(found), _)) => {
                    let ip = found.ip.to_string();
                    let _ = events.send(DeviceEvent::Discovered {
                        message: format!("Found the light at {ip}. Save to use this address."),
                        ip,
                    });
                }
                Ok((None, count)) => {
                    let _ = events.send(DeviceEvent::Status(
                        format!(
                            "Found {count} Tuya devices, but no match for your saved device ID."
                        ),
                        false,
                    ));
                }
                Err(e) => {
                    let _ = events.send(DeviceEvent::Status(format!("Scan failed: {e}"), false));
                }
            }
            continue;
        }
        if !config.ready() {
            let _ = events.send(DeviceEvent::Status(
                "Device not configured: enter IP, device ID and local key in Devices.".into(),
                false,
            ));
            continue;
        }
        let result = rt.block_on(async {
            if device.is_none() {
                let version = match config.version {
                    v if v >= 3.5 => Version::V3_5,
                    v if v >= 3.4 => Version::V3_4,
                    v if v >= 3.3 => Version::V3_3,
                    _ => Version::V3_3,
                };
                let dev = Device::builder(config.device_id.as_str(), config.local_key.as_str())
                    .address(config.ip.as_str())
                    .version(version)
                    .connect()
                    .map_err(|e| e.to_string())?;
                dev.wait_connected(Duration::from_secs(4))
                    .await
                    .map_err(|e| e.to_string())?;
                device = Some(dev);
                last_mode_colour = false;
            }
            let dev = device.as_ref().expect("connected device");
            if !dev.is_connected() {
                dev.wait_connected(Duration::from_secs(4))
                    .await
                    .map_err(|e| e.to_string())?;
                last_mode_colour = false;
            }
            match job {
                DeviceJob::Power(on) => {
                    dev.set_value(20, on).await.map_err(|e| e.to_string())?;
                }
                DeviceJob::Colour { hex, brightness } => {
                    let payload = hsv_payload(&hex, brightness)
                        .ok_or_else(|| "Invalid colour".to_string())?;
                    if !last_mode_colour {
                        dev.set_value(21, "colour")
                            .await
                            .map_err(|e| e.to_string())?;
                        last_mode_colour = true;
                    }
                    dev.set_value(24, payload)
                        .await
                        .map_err(|e| e.to_string())?;
                }
                DeviceJob::NativeScene { dps, value } => {
                    if dps < 1 || dps > 255 || value.is_empty() {
                        return Err("Invalid native scene DPS/value".to_string());
                    }
                    let mut map = serde_json::Map::new();
                    map.insert(dps.to_string(), json!(value));
                    dev.set_dps(Value::Object(map))
                        .await
                        .map_err(|e| e.to_string())?;
                    last_mode_colour = false;
                }
                DeviceJob::Test(seq) => {
                    let mut listener = dev.listener();
                    dev.query().await.map_err(|e| e.to_string())?;
                    tokio::time::timeout(Duration::from_secs(4), async {
                        while let Some(event) = listener.recv().await {
                            if let rustuya::tokio::Event::Frame(frame) = event {
                                let Ok(body) = serde_json::from_slice::<Value>(&frame.payload)
                                else {
                                    continue;
                                };
                                if body
                                    .get("dps")
                                    .or_else(|| body.pointer("/data/dps"))
                                    .is_some_and(Value::is_object)
                                {
                                    if let Some(on) = body
                                        .pointer("/dps/20")
                                        .or_else(|| body.pointer("/data/dps/20"))
                                        .and_then(Value::as_bool)
                                    {
                                        let _ = events.send(DeviceEvent::Power(seq, on));
                                    }
                                    return Ok(());
                                }
                            }
                        }
                        Err("Connection closed before the strip replied".to_string())
                    })
                    .await
                    .map_err(|_| "Connected but no device status received".to_string())??;
                }
                DeviceJob::Reconfigure(_) | DeviceJob::Scan(_) => unreachable!(),
            }
            // The Tokio worker continues driving the socket while the queue is idle.
            Ok::<(), String>(())
        });
        match result {
            Ok(()) => {
                let _ = events.send(DeviceEvent::Status(
                    format!("Connected · {}", config.name),
                    true,
                ));
            }
            Err(e) => {
                if let Some(dev) = device.take() {
                    rt.block_on(dev.close());
                }
                last_mode_colour = false;
                let _ = events.send(DeviceEvent::Status(
                    format!("Light unavailable: {e}"),
                    false,
                ));
            }
        }
    }
    if let Some(dev) = device.take() {
        rt.block_on(dev.close());
    }
}

pub fn hsv_payload(hex: &str, brightness: u8) -> Option<String> {
    let [r, g, b] = parse_hex(hex)?;
    let r = r as f32 / 255.0;
    let g = g as f32 / 255.0;
    let b = b as f32 / 255.0;
    let max = r.max(g).max(b);
    let min = r.min(g).min(b);
    let delta = max - min;
    let hue = if delta < f32::EPSILON {
        0.0
    } else if max == r {
        60.0 * ((g - b) / delta).rem_euclid(6.0)
    } else if max == g {
        60.0 * (((b - r) / delta) + 2.0)
    } else {
        60.0 * (((r - g) / delta) + 4.0)
    };
    let sat = if max < f32::EPSILON { 0.0 } else { delta / max };
    Some(format!(
        "{:04x}{:04x}{:04x}",
        hue.round() as u16,
        (sat * 1000.0).round() as u16,
        (brightness.clamp(1, 100) as u16) * 10
    ))
}
pub fn parse_hex(hex: &str) -> Option<[u8; 3]> {
    let v = hex.strip_prefix('#')?;
    if v.len() != 6 || !v.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    Some([
        u8::from_str_radix(&v[0..2], 16).ok()?,
        u8::from_str_radix(&v[2..4], 16).ok()?,
        u8::from_str_radix(&v[4..6], 16).ok()?,
    ])
}
pub fn to_hex(color: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", color[0], color[1], color[2])
}
pub fn hsv_rgb(h: f32, s: f32, v: f32) -> [u8; 3] {
    let h = h.rem_euclid(360.0);
    let c = v * s;
    let x = c * (1.0 - ((h / 60.0).rem_euclid(2.0) - 1.0).abs());
    let m = v - c;
    let (r, g, b) = match (h / 60.0) as usize {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    [
        ((r + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((g + m) * 255.0).round().clamp(0.0, 255.0) as u8,
        ((b + m) * 255.0).round().clamp(0.0, 255.0) as u8,
    ]
}
fn interpolate(a: [u8; 3], b: [u8; 3], t: f32) -> [u8; 3] {
    let t = t.clamp(0.0, 1.0);
    [0, 1, 2].map(|k| (a[k] as f32 * (1.0 - t) + b[k] as f32 * t).round() as u8)
}
/// Local ARGB preview renderer. This is deliberately not an undocumented per-pixel Tuya encoder.
pub fn pixel_frame(pattern: &str, palette: &[String], pixels: usize, phase: f32) -> Vec<[u8; 3]> {
    let cols: Vec<[u8; 3]> = palette.iter().filter_map(|x| parse_hex(x)).collect();
    let cols = if cols.is_empty() {
        vec![[235, 57, 89], [114, 70, 244], [25, 210, 227]]
    } else {
        cols
    };
    let n = pixels.clamp(1, 300);
    (0..n)
        .map(|i| {
            let position = i as f32 / n as f32;
            match pattern {
                "Rainbow" => hsv_rgb(
                    (position * 360.0 + phase * 100.0).rem_euclid(360.0),
                    1.0,
                    1.0,
                ),
                "Chase" => {
                    let b = (1.0
                        - ((position - (phase * 0.18).rem_euclid(1.0))
                            .abs()
                            .min(1.0 - (position - (phase * 0.18).rem_euclid(1.0)).abs())
                            * 7.0))
                        .clamp(0.08, 1.0);
                    cols[0].map(|v| (v as f32 * b) as u8)
                }
                "Comet" => {
                    let d = (position - (phase * 0.12).rem_euclid(1.0)).rem_euclid(1.0);
                    let b = (1.0 - d * 5.0).clamp(0.0, 1.0).powf(1.5);
                    cols[0].map(|v| (v as f32 * b) as u8)
                }
                "Wave" => {
                    let idx = ((position * cols.len() as f32 + phase * 0.2)
                        .rem_euclid(cols.len() as f32))
                    .floor() as usize;
                    let a = cols[idx % cols.len()];
                    let b = cols[(idx + 1) % cols.len()];
                    let f = (position * cols.len() as f32 + phase * 0.2).fract();
                    interpolate(a, b, 0.5 - 0.5 * (f * std::f32::consts::PI).cos())
                }
                "Gradient" => {
                    let p = (i as f32 / (n - 1).max(1) as f32 * (cols.len() - 1) as f32)
                        .clamp(0.0, (cols.len() - 1) as f32);
                    let j = p.floor() as usize;
                    interpolate(cols[j], cols[(j + 1).min(cols.len() - 1)], p.fract())
                }
                _ => cols[0],
            }
        })
        .collect()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tuya_hsv() {
        assert_eq!(hsv_payload("#ff0000", 100).as_deref(), Some("000003e803e8"));
    }
    #[test]
    fn frames() {
        assert_eq!(pixel_frame("Rainbow", &[], 30, 0.0).len(), 30);
    }
}

#[cfg(test)]
mod regressions {
    use super::*;
    #[test]
    fn invalid_hex_is_safe() {
        for s in ["#1é222", "#zzz123", "123456", "#12", "#+12345"] {
            assert_eq!(parse_hex(s), None);
        }
    }
    #[test]
    fn tuya_brightness_and_hue() {
        assert_eq!(hsv_payload("#00ff00", 5).unwrap(), "007803e80032");
        assert_eq!(hsv_payload("#0000ff", 50).unwrap(), "00f003e801f4");
        assert_eq!(hsv_payload("#ffffff", 100).unwrap(), "0000000003e8");
    }
    #[test]
    fn pattern_bounds_and_endpoints() {
        let palette = ["#fa1234".into(), "#abfe11".into()];
        for kind in ["Gradient", "Chase", "Rainbow", "Comet", "Wave"] {
            for count in [1, 5, 30, 120] {
                let frame = pixel_frame(kind, &palette, count, 3.2);
                assert_eq!(frame.len(), count);
                if kind == "Gradient" && count > 1 {
                    assert_eq!(to_hex(frame[0]), palette[0]);
                    assert_eq!(to_hex(frame[count - 1]), palette[1]);
                }
            }
        }
    }
}

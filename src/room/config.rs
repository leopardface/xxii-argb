use serde::{Deserialize, Serialize};
use std::{fs, net::Ipv4Addr, path::PathBuf};

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DeviceConfig {
    pub name: String,
    #[serde(alias = "id")]
    pub device_id: String,
    #[serde(alias = "key")]
    pub local_key: String,
    pub ip: String,
    #[serde(deserialize_with = "read_version", alias = "protocol")]
    pub version: f32,
    pub native_scene_dps: Option<u32>,
    pub native_scene_value: String,
}
impl Default for DeviceConfig {
    fn default() -> Self {
        Self {
            name: "Genio TV Backlight Strip".into(),
            device_id: String::new(),
            local_key: String::new(),
            ip: String::new(),
            version: 3.4,
            native_scene_dps: None,
            native_scene_value: String::new(),
        }
    }
}
impl DeviceConfig {
    pub fn ready(&self) -> bool {
        !self.device_id.trim().is_empty()
            && self.local_key.len() == 16
            && validate_private_ip(&self.ip)
    }
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Preset {
    pub name: String,
    pub color: String,
    pub brightness: u8,
}
impl Default for Preset {
    fn default() -> Self {
        Self {
            name: "Red".into(),
            color: "#ec4059".into(),
            brightness: 80,
        }
    }
}
fn presets() -> Vec<Preset> {
    [
        ("Red", "#ed4059", 80),
        ("Teal", "#22c0c2", 80),
        ("Purple", "#9955ff", 75),
        ("Warm", "#ffb86b", 65),
    ]
    .iter()
    .map(|(name, color, brightness)| Preset {
        name: (*name).into(),
        color: (*color).into(),
        brightness: *brightness,
    })
    .collect()
}
fn shortcuts() -> Vec<Shortcut> {
    [
        ("profile1", "Ctrl+Alt+1"),
        ("profile2", "Ctrl+Alt+2"),
        ("profile3", "Ctrl+Alt+3"),
        ("profile4", "Ctrl+Alt+4"),
        ("on", "Ctrl+Alt+8"),
        ("off", "Ctrl+Alt+9"),
        ("toggle", "Ctrl+Alt+0"),
        ("brightness_up", "Ctrl+Alt+Up"),
        ("brightness_down", "Ctrl+Alt+Down"),
    ]
    .iter()
    .map(|(action, keys)| Shortcut {
        action: (*action).into(),
        keys: (*keys).into(),
    })
    .collect()
}
#[derive(Clone, Serialize, Deserialize)]
pub struct Shortcut {
    pub action: String,
    pub keys: String,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub device: DeviceConfig,
    pub power: bool,
    pub color: String,
    pub brightness: u8,
    pub effect: String,
    pub effect_speed: f32,
    pub smooth: bool,
    pub start_minimized: bool,
    pub close_to_tray: bool,
    pub repo: String,
    pub presets: Vec<Preset>,
    pub shortcuts: Vec<Shortcut>,
    pub argb_pixels: usize,
    pub argb_palette: Vec<String>,
    pub argb_pattern: String,
    pub argb_output_enabled: bool,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            device: DeviceConfig::default(),
            power: true,
            color: "#ec4059".into(),
            brightness: 80,
            effect: "Static".into(),
            effect_speed: 36.0,
            smooth: false,
            start_minimized: false,
            close_to_tray: true,
            repo: String::new(),
            presets: presets(),
            shortcuts: shortcuts(),
            argb_pixels: 30,
            argb_palette: vec!["#ec4059".into(), "#9955ff".into(), "#24ced3".into()],
            argb_pattern: "Rainbow".into(),
            argb_output_enabled: false,
        }
    }
}

pub fn base_dir() -> PathBuf {
    #[cfg(windows)]
    {
        return std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| dirs::config_dir().unwrap_or_else(|| PathBuf::from(".")))
            .join("XXII-Lighting-Control");
    }
    #[cfg(not(windows))]
    {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("XXII-Lighting-Control")
    }
}
pub fn legacy() -> Config {
    let path = base_dir().join("config.json");
    if let Ok(bytes) = fs::read(&path) {
        if let Ok(v) = serde_json::from_slice::<Config>(&bytes) {
            return v;
        }
    }
    let mut cfg = Config::default();
    // Migrate the existing XXII Python application's settings, without putting secrets in the ZIP.
    let legacy_dir = base_dir()
        .parent()
        .unwrap_or_else(|| std::path::Path::new("."))
        .join("GalaxyLights");
    if let Ok(bytes) = fs::read(legacy_dir.join("device.json")) {
        if let Ok(v) = serde_json::from_slice::<DeviceConfig>(&bytes) {
            cfg.device = v;
        }
    }
    if let Ok(bytes) = fs::read(legacy_dir.join("presets.json")) {
        if let Ok(v) = serde_json::from_slice::<Vec<Preset>>(&bytes) {
            if !v.is_empty() {
                cfg.presets = v;
            }
        }
    }
    if let Ok(bytes) = fs::read(legacy_dir.join("shortcuts.json")) {
        if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&bytes) {
            if let Some(map) = v.as_object() {
                for binding in &mut cfg.shortcuts {
                    if let Some(keys) = map.get(&binding.action).and_then(|v| v.as_str()) {
                        binding.keys = keys.into();
                    }
                }
            }
        }
    }
    if let Ok(bytes) = fs::read(legacy_dir.join("preferences.json")) {
        if let Ok(v) = serde_json::from_slice::<serde_json::Value>(&bytes) {
            cfg.start_minimized = v
                .get("start_minimized")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
        }
    }
    cfg
}
pub fn validate_private_ip(ip: &str) -> bool {
    match ip.parse::<Ipv4Addr>() {
        Ok(v) => {
            let oct = v.octets();
            oct[0] == 10
                || (oct[0] == 172 && (16..=31).contains(&oct[1]))
                || (oct[0] == 192 && oct[1] == 168)
        }
        Err(_) => false,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn private_ips() {
        assert!(validate_private_ip("192.168.1.108"));
        assert!(validate_private_ip("10.1.1.10"));
        assert!(!validate_private_ip("127.0.0.1"));
        assert!(!validate_private_ip("8.8.8.8"));
    }
    #[test]
    fn default_no_secret() {
        let d = Config::default();
        assert!(d.device.local_key.is_empty());
    }
}

// TinyTuya writes devices.json in the directory where its wizard was run.
pub fn import_wizard(id: &str) -> Result<DeviceConfig, &'static str> {
    let home = dirs::home_dir().ok_or("Windows user folder unavailable.")?;
    let bytes = fs::read(home.join("devices.json")).map_err(|_| {
        "Place the TinyTuya devices.json file in your Windows user folder and try again."
    })?;
    select_device(&bytes, id.trim())
}

fn select_device(bytes: &[u8], id: &str) -> Result<DeviceConfig, &'static str> {
    let records: Vec<serde_json::Value> =
        serde_json::from_slice(bytes).map_err(|_| "Expected a TinyTuya devices.json list.")?;
    let row = match records.as_slice() {
        [] => return Err("The wizard file contains no devices."),
        [only] if id.is_empty() => only,
        _ if id.is_empty() => {
            return Err("Multiple devices found. Enter the strip's device ID first.")
        }
        _ => records
            .iter()
            .find(|x| x.get("id").and_then(|x| x.as_str()) == Some(id))
            .ok_or("No matching device ID in devices.json.")?,
    };
    let field = |name: &str| row.get(name).and_then(|v| v.as_str()).unwrap_or("");
    let mut device = DeviceConfig::default();
    if !field("name").trim().is_empty() {
        device.name = field("name").trim().into();
    }
    device.device_id = field("id").trim().into();
    device.local_key = field("key").into();
    if device.device_id.is_empty() || device.local_key.len() != 16 {
        return Err("The wizard file is missing the device ID or a valid local key.");
    }
    if validate_private_ip(field("ip")) {
        device.ip = field("ip").into();
    }
    if let Some(v) = row.get("version").filter(|v| !v.is_null()) {
        device.version = protocol(v).ok_or("Expected Tuya protocol 3.3, 3.4 or 3.5.")?;
    }
    Ok(device)
}
fn protocol(v: &serde_json::Value) -> Option<f32> {
    let number = v
        .as_f64()
        .map(|n| n as f32)
        .or_else(|| v.as_str()?.parse().ok())?;
    [3.3, 3.4, 3.5].contains(&number).then_some(number)
}
fn read_version<'de, D: serde::Deserializer<'de>>(d: D) -> Result<f32, D::Error> {
    protocol(&serde_json::Value::deserialize(d)?)
        .ok_or_else(|| serde::de::Error::custom("Unsupported protocol"))
}

#[cfg(test)]
mod import_tests {
    use super::*;
    #[test]
    fn import_and_reconnect() {
        let mut row = serde_json::json!({"id":"test","key":"x".repeat(16),"ip":"192.168.1.7","version":"3.4"});
        let parsed = select_device(serde_json::json!([row]).to_string().as_bytes(), "").unwrap();
        assert!(parsed.ready());
        assert_eq!(parsed.version, 3.4);
        row["ip"] = serde_json::Value::Null;
        assert!(
            !select_device(serde_json::json!([row]).to_string().as_bytes(), "test")
                .unwrap()
                .ready()
        );
        let both = serde_json::json!([row, row]).to_string();
        assert!(select_device(both.as_bytes(), "").is_err());
        assert!(select_device(both.as_bytes(), "other").is_err());
    }
    #[test]
    fn legacy_version_strings() {
        let d: DeviceConfig = serde_json::from_str(r#"{"version":"3.4","id":"test"}"#).unwrap();
        assert_eq!(d.version, 3.4);
        assert_eq!(d.device_id, "test");
    }
}

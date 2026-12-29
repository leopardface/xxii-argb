// Genio is independent of Studio projects. Only the native host reads saved keys.
mod bridge;
mod config;
#[cfg(windows)]
mod keys;
mod lighting;
mod sample;
use bridge::{Bridge, BridgeState};
use config::{Config, DeviceConfig};
use lighting::{DeviceEvent, DeviceJob as Job, LightingWorker};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value as V};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::mpsc,
    time::{Duration, Instant},
};

#[derive(Default, Serialize, Deserialize)]
struct Lamp {
    cfg: Config,
    #[serde(skip)]
    worker: Option<LightingWorker>,
    #[serde(skip)]
    status: String,
    #[serde(skip)]
    error: bool,
    #[serde(skip)]
    timer: Option<Instant>,
    #[serde(skip)]
    frame: Option<Instant>,
    #[serde(skip)]
    seq: u64,
}
impl Lamp {
    fn send(&mut self, j: Job) {
        let worker = self
            .worker
            .get_or_insert_with(|| LightingWorker::start(self.cfg.device.clone()));
        if worker.tx.send(j).is_err() {
            self.status = "Worker stopped. Restart Studio.".into();
            self.error = true;
        }
    }
    fn apply(&mut self, on: bool, power: bool) {
        if !self.cfg.device.ready() {
            return;
        }
        self.seq = self.seq.wrapping_add(1);
        self.status = "Sending…".into();
        self.error = false;
        self.frame = None;
        if power || self.cfg.power != on {
            self.send(Job::Power(on))
        }
        self.cfg.power = on;
        if !on {
            self.timer = None;
            return;
        }
        if self.cfg.effect == "Device built-in scene" {
            if let Some(dps) = self.cfg.device.native_scene_dps {
                self.send(Job::NativeScene {
                    dps,
                    value: self.cfg.device.native_scene_value.clone(),
                });
            }
        } else if let Some((hex, brightness)) = sample::sample(&self.cfg, 0.) {
            self.send(Job::Colour { hex, brightness });
            self.frame = Some(Instant::now());
        } else {
            self.send(Job::Colour {
                hex: self.cfg.color.clone(),
                brightness: self.cfg.brightness,
            });
        }
    }
    fn public(&self) -> V {
        let c = &self.cfg;
        let d = &c.device;
        json!({"name":d.name,"id":d.device_id,"ip":d.ip,"version":d.version,"hasKey":!d.local_key.is_empty(),"ready":d.ready(),
 "power":c.power,"brightness":c.brightness,"color":c.color,"effect":c.effect,"speed":c.effect_speed,"smooth":c.smooth,
 "presets":c.presets,"shortcuts":c.shortcuts,"pixels":c.argb_pixels,"pattern":c.argb_pattern,"palette":c.argb_palette,"patternOn":c.argb_output_enabled,
 "dps":d.native_scene_dps,"scene":d.native_scene_value,"status":self.status,"error":self.error,
 "timer":self.timer.map(|t|t.saturating_duration_since(Instant::now()).as_secs().div_ceil(60))})
    }
}
#[derive(Default, Serialize, Deserialize)]
pub struct Room {
    items: Vec<Lamp>,
    selected: usize,
    #[serde(default)]
    legacy_bridge: bool,
    #[serde(default)]
    shortcuts: bool,
    #[serde(skip)]
    file: PathBuf,
    #[serde(skip)]
    warning: String,
    #[serde(skip)]
    locked: bool,
    #[serde(skip)]
    scan: Option<(String, LightingWorker)>,
    #[serde(skip)]
    scan_result: V,
    #[serde(skip)]
    bridge: Option<(Bridge, mpsc::Receiver<V>)>,
    #[serde(skip)]
    last_tick: Option<Instant>,
    #[cfg(windows)]
    #[serde(skip)]
    keys: Option<keys::Hotkeys>,
}
fn string<'a>(v: &'a V, key: &str) -> &'a str {
    v[key].as_str().unwrap_or("").trim()
}
impl Room {
    pub fn new(root: &Path) -> Self {
        let file = root.join("lighting-control.json");
        let mut r = match fs::read(&file) {
            Ok(data) => serde_json::from_slice::<Self>(&data).unwrap_or_else(|_| Self {
                locked: true,
                ..Self::default()
            }),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Self {
                items: vec![Lamp {
                    cfg: config::legacy(),
                    ..Lamp::default()
                }],
                ..Self::default()
            },
            Err(_) => Self {
                locked: true,
                ..Self::default()
            },
        };
        r.file = file;
        if r.locked {
            r.warning = "Cannot read lighting-control.json. Restore it and restart Studio.".into()
        }
        if r.items.is_empty() {
            r.items.push(Lamp::default())
        }
        r.selected = r.selected.min(r.items.len() - 1);
        for l in &mut r.items {
            if l.cfg.presets.is_empty() {
                l.cfg.presets = Config::default().presets
            }
            if l.cfg.device.ready() {
                l.status = "Saved state · Test to refresh".into()
            }
        }
        if !r.locked && !r.file.exists() && r.items[0].cfg.device.ready() {
            r.save();
        }
        r.integrations();
        r
    }
    fn integrations(&mut self) {
        let c = &self.items[self.selected].cfg;
        #[cfg(windows)]
        {
            self.keys = None;
            if self.shortcuts && c.device.ready() {
                self.keys = keys::Hotkeys::new();
                if let Some(k) = &mut self.keys {
                    k.refresh(c);
                    if k.mapping.len() != c.shortcuts.iter().filter(|s| !s.keys.is_empty()).count()
                    {
                        self.warning = "Some shortcuts are invalid or already in use.".into()
                    }
                }
            }
        }
        if !self.legacy_bridge || !c.device.ready() {
            self.bridge = None;
        }
        self.update_bridge();
    }
    fn update_bridge(&mut self) {
        let c = &self.items[self.selected].cfg;
        if !self.legacy_bridge || !c.device.ready() {
            return;
        }
        let state = BridgeState {
            name: c.device.name.clone(),
            power: c.power,
            brightness: c.brightness,
            color: c.color.clone(),
            effect: c.effect.clone(),
            presets: c.presets.clone(),
        };
        if let Some((b, _)) = &self.bridge {
            if let Ok(mut s) = b.state.lock() {
                *s = state
            }
        } else {
            let (tx, rx) = mpsc::channel();
            let b = Bridge::start(state, tx);
            if !b.active {
                self.warning = "Port 18765 is busy. Close the old app and retry.".into()
            }
            self.bridge = Some((b, rx))
        }
    }
    fn save(&mut self) {
        if self.locked {
            return;
        }
        self.update_bridge();
        let tmp = self.file.with_extension("new");
        if serde_json::to_vec(self)
            .map_err(std::io::Error::other)
            .and_then(|bytes| fs::write(&tmp, bytes))
            .and_then(|_| fs::rename(tmp, &self.file))
            .is_err()
        {
            self.warning = "Could not save lighting-control.json.".into()
        }
    }
    pub fn snapshot(&self) -> V {
        json!({"items":self.items.iter().map(Lamp::public).collect::<Vec<_>>(),"selected":self.selected,"warning":self.warning,"bridge":self.legacy_bridge,"keys":self.shortcuts,"scan":self.scan_result})
    }
    pub fn command(&mut self, v: &V) -> V {
        if self.locked {
            return json!({"error":self.warning});
        }
        self.warning.clear();
        let op = string(v, "op");
        let idx = self.selected;
        let id = string(v, "id");
        match op {
            "add" => {
                if self.items.len() >= 64 {
                    return json!({"error":"Maximum of 64 lights."});
                }
                let mut l = Lamp::default();
                l.cfg.device.name = format!("Genio light {}", self.items.len() + 1);
                self.selected = self.items.len();
                self.items.push(l);
                self.integrations();
            }
            "select" => {
                if let Some(i) = v["index"]
                    .as_u64()
                    .map(|n| n as usize)
                    .filter(|&n| n < self.items.len())
                {
                    self.selected = i;
                    self.integrations();
                }
            }
            "remove" => {
                self.items.remove(idx);
                if self.items.is_empty() {
                    self.items.push(Lamp::default())
                }
                self.selected = idx.min(self.items.len() - 1);
                self.integrations();
            }
            "scan" => {
                if id.is_empty() {
                    return json!({"error":"Enter a device ID first."});
                }
                let w = LightingWorker::start(DeviceConfig::default());
                let _ = w.tx.send(Job::Scan(id.into()));
                self.scan = Some((id.into(), w));
                self.scan_result = V::Null;
                return json!({"scanning":true});
            }
            "save" | "import" => {
                let old = &self.items[idx].cfg.device;
                let mut d = if op == "import" {
                    match config::import_wizard(id) {
                        Ok(mut d) => {
                            if config::validate_private_ip(string(v, "ip")) {
                                d.ip = string(v, "ip").into()
                            }
                            d
                        }
                        Err(e) => return json!({"error":e}),
                    }
                } else {
                    let mut d = old.clone();
                    d.name = string(v, "name").chars().take(64).collect();
                    d.ip = string(v, "ip").into();
                    d.version = v["version"].as_f64().unwrap_or_default() as f32;
                    if !string(v, "key").is_empty() || d.device_id != id {
                        d.local_key = v["key"].as_str().unwrap_or_default().into()
                    }
                    d.device_id = id.into();
                    d.native_scene_dps = v["dps"]
                        .as_u64()
                        .filter(|n| (1..=255).contains(n))
                        .map(|n| n as u32);
                    d.native_scene_value = string(v, "scene").into();
                    if !d.ready() || d.name.is_empty() || ![3.3, 3.4, 3.5].contains(&d.version) {
                        return json!({"error":"Check name, private IP, device ID, 16-byte key and protocol."});
                    }
                    d
                };
                if self
                    .items
                    .iter()
                    .enumerate()
                    .any(|(i, l)| i != idx && l.cfg.device.device_id == d.device_id)
                {
                    return json!({"error":"That light is already in the list."});
                }
                let l = &mut self.items[idx];
                if d.native_scene_value.is_empty() {
                    d.native_scene_dps = None
                }
                if d.native_scene_dps.is_none() && l.cfg.effect == "Device built-in scene" {
                    l.cfg.effect = "Static".into()
                }
                l.cfg.device = d;
                l.frame = None;
                l.timer = None;
                l.error = false;
                if l.cfg.device.ready() {
                    l.status = "Checking connection…".into();
                    if l.worker.is_some() {
                        l.send(Job::Reconfigure(l.cfg.device.clone()))
                    }
                    l.seq = l.seq.wrapping_add(1);
                    l.send(Job::Test(l.seq))
                } else {
                    l.status = "Imported. Find the IP address to finish setup.".into();
                }
                self.integrations();
            }
            "all" => {
                let Some(on) = v["on"].as_bool() else {
                    return V::Null;
                };
                for l in &mut self.items {
                    l.apply(on, true)
                }
            }
            "options" => {
                self.shortcuts = v["keys"] == true;
                self.legacy_bridge = v["bridge"] == true;
                for s in &mut self.items[idx].cfg.shortcuts {
                    if let Some(k) = v["bindings"][&s.action].as_str() {
                        s.keys = k.into()
                    }
                }
                self.integrations();
            }
            _ => {
                let l = &mut self.items[idx];
                let c = &mut l.cfg;
                if !c.device.ready() {
                    return json!({"error":"Set up this light first."});
                }
                match op {
                    "test" => {
                        l.status = "Checking connection…".into();
                        l.seq = l.seq.wrapping_add(1);
                        l.send(Job::Test(l.seq));
                        return V::Null;
                    }
                    "power" => l.apply(v["on"] == true, true),
                    "timer" => {
                        l.timer = v["minutes"]
                            .as_u64()
                            .filter(|n| (1..=1440).contains(n))
                            .map(|n| Instant::now() + Duration::from_secs(n * 60));
                        return V::Null;
                    }
                    "preset" | "store" => {
                        if let Some(p) = c
                            .presets
                            .get_mut(v["index"].as_u64().unwrap_or(u64::MAX) as usize)
                        {
                            if op == "store" {
                                p.color = c.color.clone();
                                p.brightness = c.brightness;
                                p.name = string(v, "name").chars().take(32).collect()
                            } else {
                                c.color = p.color.clone();
                                c.brightness = p.brightness;
                                c.effect = "Static".into();
                                c.argb_output_enabled = false;
                                l.apply(true, true);
                            }
                        }
                    }
                    "set" => {
                        if let Some(hex) = v["color"]
                            .as_str()
                            .filter(|h| lighting::parse_hex(h).is_some())
                        {
                            c.color = hex.into();
                            c.effect = "Static".into();
                            c.argb_output_enabled = false;
                        }
                        if let Some(n) = v["brightness"].as_u64() {
                            c.brightness = n.clamp(1, 100) as u8
                        }
                        if let Some(n) = v["speed"].as_f64() {
                            c.effect_speed = n.clamp(1., 100.) as f32
                        }
                        if let Some(s) = v["smooth"].as_bool() {
                            c.smooth = s
                        }
                        if let Some(e) = v["effect"].as_str() {
                            if e == "Device built-in scene" && c.device.native_scene_dps.is_none() {
                                return json!({"error":"Configure a native scene in Edit connection first."});
                            }
                            c.argb_output_enabled = e == "Strip pattern";
                            c.effect = if c.argb_output_enabled { "Static" } else { e }.into();
                        }
                        if let Some(pattern) = v["pattern"].as_str() {
                            c.argb_pattern = pattern.into();
                            c.argb_pixels =
                                v["pixels"].as_u64().unwrap_or(30).clamp(1, 300) as usize;
                            if let Some(cols) = v["palette"].as_array() {
                                c.argb_palette = cols
                                    .iter()
                                    .filter_map(V::as_str)
                                    .filter(|s| lighting::parse_hex(s).is_some())
                                    .map(String::from)
                                    .take(8)
                                    .collect()
                            }
                        }
                        let wake = v["effect"].is_string()
                            || v["color"].is_string()
                            || l.frame.is_none() && l.status.starts_with("Saved state");
                        l.apply(true, wake);
                    }
                    _ => return V::Null,
                }
            }
        }
        self.save();
        json!({"ok":op})
    }
    fn external(&mut self, v: V) {
        let c = &self.items[self.selected].cfg;
        let a = string(&v, "action");
        let data = match a {
            "power" | "on" | "off" | "toggle" => {
                json!({"op":"power","on":match a{"power"=>v["on"]==true,"toggle"=>!c.power,_=>a=="on"}})
            }
            "brightness_up" | "brightness_down" => {
                json!({"op":"set","brightness":(c.brightness as i32+if a=="brightness_up"{5}else{-5}).clamp(1,100)})
            }
            "color" => json!({"op":"set","color":v["color"],"brightness":v["brightness"]}),
            "static" | "effect" => {
                json!({"op":"set","effect":if a=="static"{"Static"}else{string(&v,"effect")}})
            }
            "preset" => {
                json!({"op":"preset","index":c.presets.iter().position(|p|p.name.eq_ignore_ascii_case(string(&v,"preset")))})
            }
            _ => {
                if let Some(n) = a
                    .strip_prefix("profile")
                    .and_then(|s| s.parse::<usize>().ok())
                {
                    json!({"op":"preset","index":n.saturating_sub(1)})
                } else {
                    return;
                }
            }
        };
        self.command(&data);
    }
    pub fn tick(&mut self) -> bool {
        let mut changed = false;
        let mut save = false;
        #[cfg(windows)]
        while let Ok(e) = global_hotkey::GlobalHotKeyEvent::receiver().try_recv() {
            if e.state == global_hotkey::HotKeyState::Pressed {
                if let Some(a) = self
                    .keys
                    .as_ref()
                    .and_then(|k| k.mapping.get(&e.id))
                    .cloned()
                {
                    self.external(json!({"action":a}));
                    changed = true
                }
            }
        }
        for _ in 0..16 {
            if let Some(v) = self.bridge.as_ref().and_then(|(_, rx)| rx.try_recv().ok()) {
                self.external(v);
                changed = true
            } else {
                break;
            }
        }
        if let Some((id, event)) = self
            .scan
            .as_ref()
            .and_then(|(id, w)| Some((id.clone(), w.rx.try_recv().ok()?)))
        {
            self.scan_result = match event {
                DeviceEvent::Discovered { ip, message } => {
                    json!({"ip":ip,"message":message,"id":id})
                }
                DeviceEvent::Status(message, _) => json!({"message":message,"id":id}),
                _ => V::Null,
            };
            self.scan = None;
            changed = true;
        }
        let now = Instant::now();
        let minute = self.last_tick.is_none_or(|t| t.elapsed().as_secs() >= 60);
        if minute {
            self.last_tick = Some(now)
        }
        for l in &mut self.items {
            while let Some(e) = l.worker.as_ref().and_then(|w| w.rx.try_recv().ok()) {
                match e {
                    DeviceEvent::Status(msg, ok) => {
                        if l.status != msg || l.error == ok {
                            l.status = msg;
                            l.error = !ok;
                            changed = true
                        }
                    }
                    DeviceEvent::Power(seq, on) if seq == l.seq => {
                        if l.cfg.power != on {
                            l.cfg.power = on;
                            if !on {
                                l.frame = None;
                                l.timer = None
                            }
                            save = true;
                        }
                    }
                    _ => {}
                }
            }
            if let Some(t) = l.timer {
                if now >= t {
                    l.apply(false, true);
                    save = true
                } else if minute {
                    changed = true
                }
            }
            if l.frame
                .is_some_and(|t| t.elapsed().as_millis() >= if l.cfg.smooth { 250 } else { 750 })
            {
                l.frame = Some(now);
                if let Some((hex, brightness)) = sample::sample(
                    &l.cfg,
                    now.duration_since(*START.get_or_init(|| now)).as_secs_f32(),
                ) {
                    l.send(Job::Colour { hex, brightness })
                }
            }
        }
        if save {
            self.save()
        }
        save || changed
    }
}
static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture(name: &str) -> (Lamp, mpsc::Receiver<Job>, mpsc::Sender<DeviceEvent>) {
        let mut l = Lamp::default();
        l.cfg.device = DeviceConfig {
            name: name.into(),
            device_id: name.into(),
            local_key: "fixture-only-key".into(),
            ip: "192.168.1.34".into(),
            ..DeviceConfig::default()
        };
        assert!(l.cfg.device.ready());
        let (tx, commands) = mpsc::channel();
        let (events, rx) = mpsc::channel();
        l.worker = Some(LightingWorker { tx, rx });
        (l, commands, events)
    }
    fn temp(label: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!(
            "xxii-test-{}-{}-{}",
            std::process::id(),
            label,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&p).unwrap();
        p
    }
    #[test]
    fn all_handles_mixed_power_timers_and_stale_queries() {
        let path = temp("toggle");
        let (mut a, rx, events) = fixture("desk");
        let (mut b, rx2, _) = fixture("floor");
        b.cfg.effect = "Rainbow".into();
        b.cfg.power = false;
        a.timer = Some(Instant::now());
        let mut r = Room {
            file: path.join("lighting-control.json"),
            items: vec![a, b, Lamp::default()],
            ..Room::default()
        };
        assert!(!r.snapshot().to_string().contains("fixture-only-key"));
        r.command(&json!({"op":"test"}));
        let Ok(Job::Test(seq)) = rx.try_recv() else {
            panic!()
        };
        r.command(&json!({"op":"all","on":false}));
        events.send(DeviceEvent::Power(seq, true)).unwrap();
        r.tick();
        assert!(r.items[0].timer.is_none());
        assert!(!r.items[0].cfg.power);
        assert!(r.items[2].worker.is_none());
        for q in [&rx, &rx2] {
            assert!(matches!(q.try_recv(), Ok(Job::Power(false))));
            assert!(q.try_recv().is_err());
        }
        r.command(&json!({"op":"all","on":true}));
        for q in [&rx, &rx2] {
            assert!(matches!(q.try_recv(), Ok(Job::Power(true))));
            assert!(matches!(q.try_recv(), Ok(Job::Colour { .. })))
        }
        assert!(r.items[1].frame.is_some());
        r.items[0].timer = Some(Instant::now());
        assert!(r.tick());
        assert!(matches!(rx.try_recv(), Ok(Job::Power(false))));
        let loaded = Room::new(&path);
        assert_eq!(loaded.items.len(), 3);
        assert!(loaded.items[1].cfg.device.ready());
        assert!(!loaded.items[0].cfg.power);
        assert!(loaded.items.iter().all(|l| l.worker.is_none()));
        fs::remove_dir_all(path).unwrap()
    }
    #[test]
    fn key_reuse_is_device_specific() {
        let path = temp("reuse");
        let (l, rx, _) = fixture("desk");
        let mut r = Room {
            file: path.join("lighting-control.json"),
            items: vec![l],
            ..Room::default()
        };
        let mut data = json!({"op":"save","name":"name","id":"other","ip":"192.168.1.45","version":3.4,"key":""});
        assert!(r.command(&data)["error"].is_string());
        data["id"] = json!("desk");
        assert_eq!(r.command(&data)["ok"], "save");
        assert!(matches!(rx.try_recv(), Ok(Job::Reconfigure(_))));
        assert!(r.items[0].cfg.device.ready());
        assert!(!r.snapshot().to_string().contains("fixture-only-key"));
        fs::write(&r.file, b"broken").unwrap();
        let mut invalid = Room::new(&path);
        assert!(invalid.locked);
        invalid.command(&json!({"op":"add"}));
        assert_eq!(fs::read(&r.file).unwrap(), b"broken");
        fs::remove_dir_all(path).unwrap()
    }
}

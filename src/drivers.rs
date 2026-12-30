use super::*;
use std::{
    mem::*,
    sync::atomic::{AtomicI32, Ordering::SeqCst},
};
type Res<T> = Result<T, String>;
#[cfg_attr(windows, link(name = "kernel32"))]
extern "system" {
    fn LoadLibraryExW(p: *const u16, h: usize, f: u32) -> usize;
    fn GetProcAddress(h: usize, n: *const u8) -> usize;
}
unsafe fn load(name: &str, flag: u32) -> Res<usize> {
    let h = LoadLibraryExW(
        name.encode_utf16().chain([0]).collect::<Vec<_>>().as_ptr(),
        0,
        flag,
    );
    if h == 0 {
        Err(format!("Missing {} or runtime", name))
    } else {
        Ok(h)
    }
}
macro_rules! sym {
    ($h:expr,$n:expr,$t:ty) => {{
        let p = GetProcAddress($h, format!("{}\0", $n).as_ptr());
        if p == 0 {
            return Err(format!("Missing {}", $n));
        }
        transmute::<usize, $t>(p)
    }};
}
type End = unsafe extern "system" fn() -> i32;
type Paint = unsafe extern "system" fn(i32, *const u32, usize) -> i32;
pub type Pixels = Arc<std::collections::HashMap<String, Vec<[u8; 3]>>>;
thread_local! {static ACTIVE: std::cell::RefCell<Option<Pixels>>=const{std::cell::RefCell::new(None)};}
thread_local! {static PRIOR: std::cell::RefCell<Option<Pixels>>=const{std::cell::RefCell::new(None)};}
fn unchanged(key: &str, i: usize, c: [u8; 3]) -> bool {
    PRIOR.with(|v| {
        v.borrow()
            .as_ref()
            .and_then(|p| p.get(key))
            .and_then(|a| a.get(i))
            == Some(&c)
    })
}
pub fn bound(key: &str) -> bool {
    ACTIVE.with(|f| {
        f.borrow()
            .as_ref()
            .is_none_or(|frame| frame.contains_key(key))
    })
}
pub fn pixel(key: &str, i: usize) -> Option<[u8; 3]> {
    ACTIVE.with(|f| {
        f.borrow().as_ref().map(|frame| {
            frame
                .get(key)
                .and_then(|p| p.get(i))
                .copied()
                .unwrap_or_default()
        })
    })
}
struct Razer(End, Vec<(Paint, i32, usize, usize)>);
impl Drop for Razer {
    fn drop(&mut self) {
        unsafe {
            (self.0)();
        }
    }
}
impl Razer {
    unsafe fn open(h: usize) -> Res<Self> {
        let init = sym!(h, "Init", End);
        let end = sym!(h, "UnInit", End);
        let mut effects = vec![];
        for (name, kind, w, r) in [
            ("Keyboard", 2, 22, 6),
            ("Mouse", 8, 7, 9),
            ("Mousepad", 2, 15, 1),
            ("Headset", 4, 5, 1),
            ("Keypad", 2, 5, 4),
            ("ChromaLink", 1, 5, 1),
        ] {
            let f = sym!(h, format!("Create{}Effect", name), Paint);
            effects.push((f, kind, w, r));
        }
        let code = init();
        if code != 0 {
            return Err(format!("Chroma init error {}", code));
        }
        Ok(Self(end, effects))
    }
    unsafe fn paint(
        &self,
        s: Scene,
        t: f32,
        maps: &[Map],
        places: &Places,
        mask: Option<Mask>,
    ) -> Res<String> {
        let mut ok = 0;
        for (j, &(f, k, w, r)) in self.1.iter().enumerate() {
            let m = &maps[j];
            let pos = m.pos(0, j, places);
            if !bound(&m.key) {
                continue;
            }
            let mut buf = [0u32; 324];
            for i in 0..w * r {
                buf[i] = pack(m.output(s, t, i, pos, mask, 0, j))
            }
            if w == 24 {
                // Extended Chroma custom2 includes a 6x22 key override plane.
                for y in 0..6 {
                    for x in 0..22 {
                        buf[192 + y * 22 + x] = 0x01000000 | buf[(y + 1) * 24 + x + 1];
                    }
                }
            }
            if f(k, buf.as_ptr(), 0) == 0 {
                ok += 1
            }
        }
        if !maps.iter().any(|m| bound(&m.key)) {
            return Ok("SDK ready / assign a device".into());
        }
        if ok == 0 {
            Err("Chroma rejected effects".into())
        } else {
            Ok(format!(
                "SDK active   /   {ok} of {} groups accepted",
                self.1.len()
            ))
        }
    }
}
#[repr(C)]
struct Device {
    kind: u32,
    id: [u8; 128],
    serial: [u8; 128],
    model: [u8; 128],
    leds: i32,
    channels: i32,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Pos {
    id: u32,
    x: f64,
    y: f64,
}
#[repr(C)]
#[derive(Clone, Copy)]
struct Led {
    id: u32,
    rgb: [u8; 3],
    alpha: u8,
}
type Write = unsafe extern "system" fn(*const u8, i32, *const Led) -> i32;
static STATE: AtomicI32 = AtomicI32::new(0);
extern "system" fn callback(_: usize, data: *const i32) {
    if !data.is_null() {
        STATE.store(unsafe { *data }, SeqCst)
    }
}
struct Cue(End, Write, Vec<([u8; 128], Vec<Led>)>);
impl Drop for Cue {
    fn drop(&mut self) {
        unsafe {
            (self.0)();
        }
    }
}
impl Cue {
    unsafe fn open(h: usize, maps: &mut Vec<Map>) -> Res<Self> {
        let start = sym!(
            h,
            "CorsairConnect",
            extern "system" fn(extern "system" fn(usize, *const i32), usize) -> i32
        );
        let end = sym!(h, "CorsairDisconnect", End);
        let write = sym!(h, "CorsairSetLedColors", Write);
        let list = sym!(
            h,
            "CorsairGetDevices",
            extern "system" fn(&i32, i32, *mut Device, &mut i32) -> i32
        );
        let positions = sym!(
            h,
            "CorsairGetLedPositions",
            extern "system" fn(*const u8, i32, *mut Pos, &mut i32) -> i32
        );
        STATE.store(0, SeqCst);
        let c = start(callback, 0);
        if c != 0 {
            return Err(format!("iCUE connection error {c}"));
        }
        let mut me = Self(end, write, vec![]);
        for _ in 0..60 {
            if STATE.load(SeqCst) == 6 {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50))
        }
        if STATE.load(SeqCst) != 6 {
            return Err(format!("Check iCUE SDK   /   state {}", STATE.load(SeqCst)));
        }
        let mut devices: [Device; 64] = zeroed();
        let mut count = 0;
        let e = list(&-1, 64, devices.as_mut_ptr(), &mut count);
        if e != 0 {
            return Err(format!("Device list error {e}"));
        }
        for dev in devices
            .iter()
            .take(count as usize)
            .filter(|d| (1..=65536).contains(&d.leds))
        {
            let mut p = vec![zeroed::<Pos>(); dev.leds as usize];
            let mut n = 0;
            if positions(dev.id.as_ptr(), dev.leds, p.as_mut_ptr(), &mut n) == 0 && n > 0 {
                let model = String::from_utf8_lossy(&dev.model)
                    .split('\0')
                    .next()
                    .unwrap_or("")
                    .to_string();
                let mut map = Map::new(
                    if model.is_empty() {
                        "Corsair".into()
                    } else {
                        model
                    },
                    dev.kind,
                    (n as usize).min(p.len()),
                );
                map.key = format!(
                    "cue-{}",
                    dev.id
                        .iter()
                        .take_while(|&&b| b != 0)
                        .map(|b| format!("{b:02x}"))
                        .collect::<String>()
                );
                map.coords(
                    p.iter()
                        .take(n as usize)
                        .map(|l| (l.x as f32, l.y as f32))
                        .collect(),
                );
                maps.push(map);
                me.2.push((
                    dev.id,
                    p.iter()
                        .take(n as usize)
                        .map(|v| Led {
                            id: v.id,
                            rgb: [0; 3],
                            alpha: 255,
                        })
                        .collect(),
                ))
            }
        }
        if me.2.is_empty() {
            return Err("No controllable iCUE LEDs".into());
        }
        Ok(me)
    }
    unsafe fn paint(
        &mut self,
        s: Scene,
        t: f32,
        maps: &[Map],
        places: &Places,
        mask: Option<Mask>,
    ) -> Res<String> {
        let mut count = 0;
        for (j, (id, leds)) in self.2.iter_mut().enumerate() {
            let m = &maps[j];
            if !bound(&m.key) {
                continue;
            }
            let pos = m.pos(2, j, places);
            let n = leds.len();
            for (i, l) in leds.iter_mut().enumerate() {
                l.rgb = m.output(s, t, i, pos, mask, 2, j)
            }
            count += n;
            let delta: Vec<_> = leds
                .iter()
                .enumerate()
                .filter_map(|(i, l)| (!unchanged(&m.key, i, l.rgb)).then_some(*l))
                .collect();
            if delta.is_empty() {
                continue;
            }
            let e = (self.1)(id.as_ptr(), delta.len() as i32, delta.as_ptr());
            if e != 0 {
                return Err(format!("iCUE write error {e}"));
            }
        }
        Ok(format!("{} devices   /   {count} LEDs", self.2.len()))
    }
}
// x64 Automation VARIANT and DISPPARAMS. Dispatch references stay on the COM thread.
#[repr(C)]
struct Guid([u8; 16]);
#[repr(C)]
struct Var(u64, usize, usize);
#[repr(C)]
struct Args(*mut Var, *mut i32, u32, u32);
#[cfg_attr(windows, link(name = "ole32"))]
extern "system" {
    fn CoInitializeEx(a: usize, b: u32) -> i32;
    fn CoUninitialize();
    fn CLSIDFromProgID(p: *const u16, c: *mut Guid) -> i32;
    fn CoCreateInstance(c: &Guid, o: usize, f: u32, i: &Guid, v: &mut usize) -> i32;
}
#[cfg_attr(windows, link(name = "oleaut32"))]
extern "system" {
    fn SysStringLen(p: *const u16) -> u32;
    fn VariantClear(v: *mut Var) -> i32;
}
struct Obj(usize);
impl Drop for Obj {
    fn drop(&mut self) {
        unsafe {
            let release: extern "system" fn(usize) -> u32 = transmute(self.slot(2));
            release(self.0);
        }
    }
}
impl Obj {
    unsafe fn slot(&self, i: usize) -> usize {
        *(*(self.0 as *const *const usize)).add(i)
    }
    unsafe fn id(&self, name: &str) -> Res<i32> {
        let get: extern "system" fn(usize, &Guid, &*const u16, u32, u32, &mut i32) -> i32 =
            transmute(self.slot(5));
        let mut id = 0;
        let w = name.encode_utf16().chain([0]).collect::<Vec<_>>();
        if get(self.0, &Guid([0; 16]), &w.as_ptr(), 1, 0x400, &mut id) < 0 {
            return Err(format!("Aura missing {name}"));
        }
        Ok(id)
    }
    unsafe fn call(&self, id: i32, f: u16, val: Option<usize>) -> Res<Var> {
        self.call_vt(
            id,
            f,
            val,
            if f == 4 {
                17
            } else if f == 1 {
                19
            } else {
                3
            },
        )
    }
    unsafe fn call_vt(&self, id: i32, f: u16, val: Option<usize>, vt: u64) -> Res<Var> {
        let invoke: extern "system" fn(
            usize,
            i32,
            &Guid,
            u32,
            u16,
            &Args,
            *mut Var,
            usize,
            usize,
        ) -> i32 = transmute(self.slot(6));
        let mut v = Var(vt, val.unwrap_or(0), 0);
        let mut put = -3;
        let args = Args(&mut v, &mut put, val.is_some() as u32, (f == 4) as u32);
        let mut out = Var(0, 0, 0);
        let code = invoke(self.0, id, &Guid([0; 16]), 0x400, f, &args, &mut out, 0, 0);
        if code < 0 {
            VariantClear(&mut out);
            return Err(format!("Aura COM 0x{code:08X}"));
        }
        Ok(out)
    }
    unsafe fn obj(&self, name: &str, f: u16, v: Option<usize>) -> Res<Self> {
        let mut r = self.call(self.id(name)?, f, v)?;
        if r.0 as u16 == 13 && r.1 != 0 {
            let obj = Self(r.1);
            let query: extern "system" fn(usize, &Guid, &mut usize) -> i32 = transmute(obj.slot(0));
            let mut dispatch = 0;
            if query(obj.0, &DISPATCH_IID, &mut dispatch) >= 0 && dispatch != 0 {
                return Ok(Self(dispatch));
            }
            return Err(format!("Aura {name} has no automation interface"));
        }
        if r.0 as u16 != 9 || r.1 == 0 {
            VariantClear(&mut r);
            return Err(format!("Aura invalid {name}"));
        }
        Ok(Self(r.1))
    }
    unsafe fn items(&self, skip_missing: bool) -> Res<Vec<Self>> {
        let mut v = self.call(self.id("Count")?, 2, None)?;
        let n = v.1 as u32;
        VariantClear(&mut v);
        if n > 65536 {
            return Err("Invalid LED count".into());
        }
        let mut entries = Vec::new();
        for i in 0..n {
            match self.obj("Item", 2, Some(i as usize)) {
                Ok(entry) => entries.push(entry),
                Err(_) if skip_missing => continue,
                Err(err) => return Err(err),
            }
        }
        Ok(entries)
    }
    unsafe fn property(&self, name: &str) -> Res<Var> {
        self.call(self.id(name)?, 2, None)
    }
    unsafe fn label(&self) -> Option<String> {
        let mut v = self.property("Name").ok()?;
        let label = if v.0 as u16 == 8 && v.1 != 0 {
            let p = v.1 as *const u16;
            let n = SysStringLen(p);
            (n > 0).then(|| String::from_utf16_lossy(std::slice::from_raw_parts(p, n as usize)))
        } else {
            None
        };
        VariantClear(&mut v);
        label
    }
    unsafe fn kind(&self) -> u32 {
        let Ok(mut v) = self.property("Type") else {
            return 0;
        };
        let k = if matches!(v.0 as u16, 3 | 19 | 22 | 23) {
            v.1 as u32
        } else {
            0
        };
        VariantClear(&mut v);
        k
    }
}
const DISPATCH_IID: Guid = Guid([0, 4, 2, 0, 0, 0, 0, 0, 192, 0, 0, 0, 0, 0, 0, 70]);
const AURA_GPU: u32 = 0x00020000;
enum Channels {
    Rgb([i32; 3]),
    Color(i32),
}
type AuraLights = Vec<(Obj, Channels)>;
struct Aura(Vec<(Obj, i32, AuraLights)>, Obj);
impl Drop for Aura {
    fn drop(&mut self) {
        unsafe {
            if let Ok(id) = self.1.id("ReleaseControl") {
                let _ = self.1.call(id, 1, None);
            }
        }
    }
}
impl Aura {
    unsafe fn lights(d: &Obj) -> Res<(i32, AuraLights)> {
        let mut lamps = vec![];
        for l in d.obj("Lights", 2, None)?.items(false)? {
            let mode = match (l.id("Red"), l.id("Green"), l.id("Blue")) {
                (Ok(r), Ok(g), Ok(b)) => Channels::Rgb([r, g, b]),
                _ => Channels::Color(l.id("Color")?),
            };
            lamps.push((l, mode));
        }
        if lamps.is_empty() {
            return Err("No LEDs exposed".into());
        }
        Ok((d.id("Apply")?, lamps))
    }
    unsafe fn open(maps: &mut Vec<Map>) -> Res<Self> {
        let mut cls = Guid([0; 16]);
        let mut p = 0;
        if CLSIDFromProgID(
            "aura.sdk.1\0".encode_utf16().collect::<Vec<_>>().as_ptr(),
            &mut cls,
        ) < 0
            || CoCreateInstance(&cls, 0, 5, &DISPATCH_IID, &mut p) < 0
            || p == 0
        {
            return Err("Aura SDK unavailable. Check Armoury Crate and LightingService.".into());
        }
        let root = Obj(p);
        root.call(root.id("SwitchMode")?, 1, None)?;
        let mut aura = Self(vec![], root);
        let mut last_error = String::new();
        // Request the GPU class explicitly when the general collection omits it.
        for filter in [0, AURA_GPU] {
            if filter == AURA_GPU && maps.iter().any(|m| m.kind == AURA_GPU) {
                break;
            }
            let devices = match aura
                .1
                .obj("Enumerate", 1, Some(filter as usize))
                .and_then(|c| c.items(true))
            {
                Ok(ds) => ds,
                Err(err) => {
                    last_error = err;
                    continue;
                }
            };
            for d in devices {
                let mut kind = d.kind();
                let label = d.label().unwrap_or_else(|| {
                    if filter == AURA_GPU {
                        "Aura GPU".into()
                    } else {
                        format!("Aura {}", maps.len() + 1)
                    }
                });
                if filter == AURA_GPU && kind != AURA_GPU {
                    // An SDK ignoring the filter must never turn a motherboard into a GPU.
                    if kind != 0 || !label.to_ascii_lowercase().contains("4070") {
                        continue;
                    }
                    kind = AURA_GPU;
                }
                let (apply, lamps) = match Self::lights(&d) {
                    Ok(v) => v,
                    Err(e) => {
                        last_error = format!("{label} · {e}");
                        continue;
                    }
                };
                // An unusable accessory must not prevent a usable GPU from being listed.
                maps.push(Map::new(label, kind, lamps.len()));
                aura.0.push((d, apply, lamps));
            }
        }
        if aura.0.is_empty() {
            return Err(format!(
                "No Aura LEDs available. Check Aura Sync device visibility. {last_error}"
            ));
        }
        Ok(aura)
    }
    unsafe fn paint(
        &self,
        s: Scene,
        t: f32,
        maps: &[Map],
        places: &Places,
        mask: Option<Mask>,
    ) -> Res<String> {
        let mut count = 0;
        for (j, (d, apply, ls)) in self.0.iter().enumerate() {
            let m = &maps[j];
            if !bound(&m.key) {
                continue;
            }
            let pos = m.pos(1, j, places);
            count += ls.len();
            let mut changed = false;
            for (i, (l, ids)) in ls.iter().enumerate() {
                let color = m.output(s, t, i, pos, mask, 1, j);
                if unchanged(&m.key, i, color) {
                    continue;
                }
                changed = true;
                match ids {
                    Channels::Rgb(ids) => {
                        for (&id, c) in ids.iter().zip(color) {
                            l.call(id, 4, Some(c as usize))?;
                        }
                    }
                    Channels::Color(id) => {
                        l.call_vt(*id, 4, Some(pack(color) as usize), 19)?;
                    }
                }
            }
            if changed {
                d.call(*apply, 1, None)?;
            }
        }
        let gpu = if maps.iter().any(|m| m.kind == AURA_GPU) {
            "GPU detected"
        } else {
            "No GPU reported by Aura"
        };
        Ok(format!(
            "{} devices · {count} mapped LEDs · {gpu}",
            self.0.len()
        ))
    }
}
use std::{
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};
#[derive(Default)]
pub struct Hub {
    #[cfg(windows)]
    pub extra: [crate::extra::State; 9],
    pub maps: [Layout; 3],
    pub splits: Saved,
    pub usb: usb::Config,
    pub detected: Option<[u8; 6]>,
    pub edit: Option<Edit>,
    pub types: std::collections::BTreeMap<String, usize>,
    pub places: Places,
    pub scene: Scene,
    pub enabled: [bool; 3],
    pub rev: u32,
    pub razer_rev: u32,
    pub status: [(bool, String); 3],
    pub quit: bool,
    pub frame: Option<Pixels>,
    pub fps: u64,
    pub rates: [u64; 3],
    pub latency: [Option<f64>; 3],
    pub extended: bool,
    pub usb_only: bool,
    pub retry: bool,
}
pub type Shared = Arc<Mutex<Hub>>;
enum Driver {
    Hybrid(Option<Razer>, Option<usb::HubUsb>, usize, String),
    R(Razer),
    A(Aura),
    C(Cue),
}
pub fn worker(index: usize, hub: Shared, clock: Instant) -> thread::JoinHandle<()> {
    thread::spawn(move || unsafe {
        let com = index == 1 && CoInitializeEx(0, 0) >= 0;

        let mut live = None;
        let mut last = None;
        let mut dll = None;
        let mut retry_at = None;
        let mut previous: Option<Pixels> = None;
        let mut last_send = Instant::now();
        loop {
            let (on, s, rev, places) = {
                let h = hub.lock().unwrap();
                if h.quit {
                    break;
                }
                (
                    h.enabled[index],
                    h.scene,
                    (h.rev, if index == 0 { h.razer_rev } else { 0 }),
                    h.places.clone(),
                )
            };
            if retry_at.is_some_and(|at| Instant::now() >= at) && hub.lock().unwrap().retry {
                last = None;
            }
            if last != Some((on, rev)) {
                retry_at = None;
                previous = None;
                live = None;
                last = Some((on, rev));
                let mut found = vec![];
                hub.lock().unwrap().latency[index] = None;
                hub.lock().unwrap().maps[index] = Layout::default();
                if on {
                    hub.lock().unwrap().status[index] = (false, "Connecting...".into());
                    let open = (|| -> Res<Driver> {
                        let cfg = hub.lock().unwrap().usb;
                        if index == 0 && cfg.direct {
                            hub.lock().unwrap().detected = None;
                            let mut note = String::new();
                            let sdk = if hub.lock().unwrap().usb_only {
                                None
                            } else {
                                match (|| {
                                    let h = match dll {
                                        Some(h) => h,
                                        None => load("RzChromaSDK64.dll", 0x800)?,
                                    };
                                    dll = Some(h);
                                    Razer::open(h)
                                })() {
                                    Ok(mut r) => {
                                        r.1.truncate(5);
                                        Some(r)
                                    }
                                    Err(e) => {
                                        note = format!("SDK: {e}");
                                        None
                                    }
                                }
                            };
                            if sdk.is_some() {
                                found.extend(chroma().iter().take(5).cloned());
                            }
                            let offset = found.len();
                            let usb = match usb::HubUsb::open(cfg, &mut found, &hub) {
                                Ok(u) => Some(u),
                                Err(e) => {
                                    note = format!("{note} USB: {e}");
                                    None
                                }
                            };
                            if sdk.is_none() && usb.is_none() {
                                return Err(note);
                            }
                            return Ok(Driver::Hybrid(sdk, usb, offset, note));
                        }
                        if index == 1 {
                            return if com {
                                Aura::open(&mut found).map(Driver::A)
                            } else {
                                Err("COM unavailable".into())
                            };
                        }
                        let h = match dll {
                            Some(h) => h,
                            None => {
                                let h = if index == 0 {
                                    load("RzChromaSDK64.dll", 0x800)?
                                } else {
                                    load("iCUESDK.x64_2019.dll", 0xa00)?
                                };
                                dll = Some(h);
                                h
                            }
                        };
                        if index == 0 {
                            Razer::open(h).map(Driver::R)
                        } else {
                            Cue::open(h, &mut found).map(Driver::C)
                        }
                    })();
                    match open {
                        Ok(mut d) => {
                            let mut maps = if matches!(d, Driver::R(_)) {
                                chroma()
                            } else {
                                Arc::new(found)
                            };
                            let mut state = hub.lock().unwrap();
                            if index == 0 && state.extended {
                                if let Driver::R(r) | Driver::Hybrid(Some(r), _, _, _) = &mut d {
                                    let e = &mut r.1[0];
                                    e.1 = 9;
                                    e.2 = 24;
                                    e.3 = 8;
                                    Arc::make_mut(&mut maps)[0] =
                                        Map::new("Chroma Extended".into(), 1, 192);
                                }
                            }
                            for (j, m) in Arc::make_mut(&mut maps).iter_mut().enumerate() {
                                m.assign_id(index, j);
                                if let Some(&k) = state.types.get(&m.key) {
                                    m.set_type(k)
                                }
                                if let Some(parts) = state.splits.get(&m.key) {
                                    m.apply(parts)
                                }
                            }
                            state.maps[index] = maps;
                            live = Some(d)
                        }
                        Err(e) => {
                            retry_at = Some(Instant::now() + Duration::from_secs(10));
                            hub.lock().unwrap().status[index] = (false, e)
                        }
                    }
                } else {
                    hub.lock().unwrap().status[index] = (false, "Released".into())
                }
            }
            let start = Instant::now();
            if let Some(d) = &mut live {
                let t = clock.elapsed().as_secs_f32();
                let frame = hub.lock().unwrap().frame.clone();
                let full = last_send.elapsed() >= Duration::from_secs(2);
                if !full
                    && frame.as_ref().zip(previous.as_ref()).is_some_and(|(a, b)| {
                        Arc::ptr_eq(a, b)
                            || hub.lock().unwrap().maps[index]
                                .iter()
                                .all(|m| a.get(&m.key) == b.get(&m.key))
                    })
                {
                    thread::sleep(Duration::from_millis(12));
                    continue;
                }
                if full {
                    last_send = Instant::now();
                }
                PRIOR.with(|v| v.replace(if full { None } else { previous.clone() }));
                previous = frame.clone();
                ACTIVE.with(|v| v.replace(frame));
                let (maps, mask) = {
                    let h = hub.lock().unwrap();
                    (
                        h.maps[index].clone(),
                        h.edit.as_ref().filter(|e| !e.demo).map(Edit::mask),
                    )
                };
                let result = match d {
                    Driver::Hybrid(sdk, usb, offset, note) => {
                        let mut status = Vec::new();
                        if let Some(r) = sdk.as_ref() {
                            match r.paint(s, t, &maps[..*offset], &places, mask) {
                                Ok(v) => status.push(v),
                                Err(e) => status.push(e),
                            }
                        }
                        if let Some(u) = usb.as_mut() {
                            match u.paint(s, t, &maps[*offset..], &places, mask, *offset) {
                                Ok(v) => status.push(v),
                                Err(e) => {
                                    *note = format!("USB stopped: {e}; rescan to retry");
                                    *usb = None;
                                }
                            }
                        }
                        if !note.is_empty() {
                            status.push(note.clone());
                        }
                        // Keep a working SDK session alive when the USB path fails and vice versa.
                        if sdk.is_none() && usb.is_none() {
                            Err(status.join(" | "))
                        } else {
                            Ok(status.join(" | "))
                        }
                    }
                    Driver::R(r) => r.paint(s, t, &maps, &places, mask),
                    Driver::A(a) => a.paint(s, t, &maps, &places, mask),
                    Driver::C(c) => c.paint(s, t, &maps, &places, mask),
                };
                let outcome = match result {
                    Ok(v) => (true, v),
                    Err(e) => {
                        retry_at = Some(Instant::now() + Duration::from_secs(10));
                        live = None;
                        (false, e)
                    }
                };
                let mut h = hub.lock().unwrap();
                if live.is_none() {
                    h.maps[index] = Layout::default()
                }
                h.latency[index] = live.as_ref().map(|_| start.elapsed().as_secs_f64() * 1000.);
                h.status[index] = outcome;
            }
            let fps = {
                let h = hub.lock().unwrap();
                let rate = h.rates[index];
                if rate == 0 {
                    h.fps
                } else {
                    rate.min(h.fps)
                }
            };
            thread::sleep(
                Duration::from_millis(if fps > 0 && live.is_some() {
                    1000 / fps.clamp(5, 60)
                } else if live.is_some() && s.power && s.mode != 0 {
                    40
                } else {
                    150
                })
                .saturating_sub(start.elapsed()),
            );
        }
        drop(live);
        if com {
            CoUninitialize()
        }
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn extended_keyboard_frame() {
        extern "system" fn check(k: i32, p: *const u32, _: usize) -> i32 {
            let colors = unsafe { std::slice::from_raw_parts(p, 324) };
            if k == 9
                && colors[0] == 0x00030201
                && colors[191] == 0x00060504
                && colors[25] == 0x00090807
                && colors[192] == 0x01090807
                && colors[323] == 0x01000000
            {
                0
            } else {
                1
            }
        }
        let mut keyboard = Map::new("Extended".to_string(), 1, 192);
        keyboard.assign_id(0, 0);
        let mut frame = vec![[0; 3]; 192];
        frame[0] = [1, 2, 3];
        frame[191] = [4, 5, 6];
        frame[25] = [7, 8, 9];
        ACTIVE.with(|v| {
            v.replace(Some(Arc::new(std::collections::HashMap::from([(
                keyboard.key.clone(),
                frame,
            )]))))
        });
        let result = unsafe {
            Razer(end, vec![(check, 9, 24, 8)]).paint(
                Scene::default(),
                0.,
                &[keyboard],
                &Places::new(),
                None,
            )
        };
        ACTIVE.with(|v| v.replace(None));
        assert!(result.is_ok());
    }
    #[test]
    fn abi() {
        assert_eq!(size_of::<Device>(), 396);
        assert_eq!(size_of::<Pos>(), 24);
        assert_eq!(size_of::<Led>(), 8);
        assert_eq!(size_of::<Var>(), 24);
        assert_eq!(size_of::<Guid>(), 16);
    }
    extern "system" fn end() -> i32 {
        0
    }
    extern "system" fn razer(k: i32, p: *const u32, _: usize) -> i32 {
        if k == 2 && unsafe { *p == 255 && *p.add(131) == 255 } {
            0
        } else {
            1
        }
    }
    extern "system" fn cue(_: *const u8, n: i32, p: *const Led) -> i32 {
        if n == 1 && unsafe { (*p).id == 13 && (*p).rgb == [255, 0, 0] } {
            0
        } else {
            1
        }
    }
    #[test]
    fn mock_output() {
        let s = Scene {
            rgb: [255, 0, 0],
            brightness: 100,
            mode: 0,
            ..Scene::default()
        };
        unsafe {
            assert!(Razer(end, vec![(razer, 2, 22, 6)])
                .paint(s, 0., &chroma(), &Places::new(), None)
                .is_ok());
            assert!(Cue(
                end,
                cue,
                vec![(
                    [0; 128],
                    vec![Led {
                        id: 13,
                        rgb: [0; 3],
                        alpha: 255
                    }]
                )]
            )
            .paint(s, 0., &chroma(), &Places::new(), None)
            .is_ok());
        }
    }
}

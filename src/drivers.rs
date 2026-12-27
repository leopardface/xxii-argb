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
            let mut buf = [0u32; 132];
            for i in 0..w * r {
                buf[i] = pack(m.output(s, t, i, pos, mask, 0, j))
            }
            if f(k, buf.as_ptr(), 0) == 0 {
                ok += 1
            }
        }
        if ok == 0 {
            Err("Chroma rejected effects".into())
        } else {
            Ok(format!("SDK active   /   {ok} of 6 groups accepted"))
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
            let pos = m.pos(2, j, places);
            let n = leds.len();
            for (i, l) in leds.iter_mut().enumerate() {
                l.rgb = m.output(s, t, i, pos, mask, 2, j)
            }
            let e = (self.1)(id.as_ptr(), n as i32, leds.as_ptr());
            if e != 0 {
                return Err(format!("iCUE write error {e}"));
            }
            count += n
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
        let mut v = Var(if f == 4 { 17 } else { 3 }, val.unwrap_or(0), 0);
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
        if r.0 as u16 != 9 || r.1 == 0 {
            VariantClear(&mut r);
            return Err(format!("Aura invalid {name}"));
        }
        Ok(Self(r.1))
    }
    unsafe fn items(&self) -> Res<Vec<Self>> {
        let mut v = self.call(self.id("Count")?, 2, None)?;
        let n = v.1 as u32;
        VariantClear(&mut v);
        if n > 65536 {
            return Err("Invalid LED count".into());
        }
        (0..n)
            .map(|i| self.obj("Item", 2, Some(i as usize)))
            .collect()
    }
}
struct Aura(
    Vec<(Obj, i32, Vec<(Obj, [i32; 3])>)>,
    #[allow(dead_code)] Obj,
);
impl Aura {
    unsafe fn open(maps: &mut Vec<Map>) -> Res<Self> {
        let mut cls = Guid([0; 16]);
        let mut p = 0;
        let iid = Guid([0, 4, 2, 0, 0, 0, 0, 0, 192, 0, 0, 0, 0, 0, 0, 70]);
        if CLSIDFromProgID(
            "aura.sdk.1\0".encode_utf16().collect::<Vec<_>>().as_ptr(),
            &mut cls,
        ) < 0
            || CoCreateInstance(&cls, 0, 5, &iid, &mut p) < 0
        {
            return Err("Aura SDK unavailable".into());
        }
        let root = Obj(p);
        root.call(root.id("SwitchMode")?, 1, None)?;
        let mut all = vec![];
        for d in root.obj("Enumerate", 1, Some(0))?.items()? {
            let mut lights = vec![];
            for l in d.obj("Lights", 2, None)?.items()? {
                let ids = [l.id("Red")?, l.id("Green")?, l.id("Blue")?];
                lights.push((l, ids))
            }
            if !lights.is_empty() {
                let id = d.id("Apply")?;
                let mut label = format!("Aura {}", all.len() + 1);
                if let Ok(mut v) = d.id("Name").and_then(|id| d.call(id, 2, None)) {
                    if v.0 as u16 == 8 && v.1 != 0 {
                        let ptr = v.1 as *const u16;
                        let n = SysStringLen(ptr);
                        if n > 0 {
                            label = String::from_utf16_lossy(std::slice::from_raw_parts(
                                ptr, n as usize,
                            ));
                        }
                    }
                    VariantClear(&mut v);
                }
                maps.push(Map::new(label, 0, lights.len()));
                all.push((d, id, lights))
            }
        }
        if all.is_empty() {
            return Err("No Aura LEDs found".into());
        }
        Ok(Self(all, root))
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
            let pos = m.pos(1, j, places);
            count += ls.len();
            for (i, (l, ids)) in ls.iter().enumerate() {
                for (&id, c) in ids.iter().zip(m.output(s, t, i, pos, mask, 1, j)) {
                    l.call(id, 4, Some(c as usize))?;
                }
            }
            d.call(*apply, 1, None)?;
        }
        Ok(format!("{} devices   /   {count} LEDs", self.0.len()))
    }
}
use std::{
    sync::{Arc, Mutex},
    thread,
    time::{Duration, Instant},
};
#[derive(Default)]
pub struct Hub {
    pub maps: [Layout; 3],
    pub splits: Saved,
    pub edit: Option<Edit>,
    pub types: std::collections::BTreeMap<String, usize>,
    pub places: Places,
    pub scene: Scene,
    pub enabled: [bool; 3],
    pub rev: u32,
    pub status: [(bool, String); 3],
    pub quit: bool,
}
pub type Shared = Arc<Mutex<Hub>>;
enum Driver {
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
        loop {
            let (on, s, rev, places) = {
                let h = hub.lock().unwrap();
                if h.quit {
                    break;
                }
                (h.enabled[index], h.scene, h.rev, h.places.clone())
            };
            if last != Some((on, rev)) {
                live = None;
                last = Some((on, rev));
                let mut found = vec![];
                hub.lock().unwrap().maps[index] = Layout::default();
                if on {
                    hub.lock().unwrap().status[index] = (false, "Connecting...".into());
                    let open = (|| -> Res<Driver> {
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
                        Ok(d) => {
                            let mut maps = if index == 0 {
                                chroma()
                            } else {
                                Arc::new(found)
                            };
                            let mut state = hub.lock().unwrap();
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
                        Err(e) => hub.lock().unwrap().status[index] = (false, e),
                    }
                } else {
                    hub.lock().unwrap().status[index] = (false, "Released".into())
                }
            }
            let start = Instant::now();
            if let Some(d) = &mut live {
                let t = clock.elapsed().as_secs_f32();
                let (maps, mask) = {
                    let h = hub.lock().unwrap();
                    (
                        h.maps[index].clone(),
                        h.edit.as_ref().filter(|e| !e.demo).map(Edit::mask),
                    )
                };
                let result = match d {
                    Driver::R(r) => r.paint(s, t, &maps, &places, mask),
                    Driver::A(a) => a.paint(s, t, &maps, &places, mask),
                    Driver::C(c) => c.paint(s, t, &maps, &places, mask),
                };
                let outcome = match result {
                    Ok(v) => (true, v),
                    Err(e) => {
                        live = None;
                        (false, e)
                    }
                };
                let mut h = hub.lock().unwrap();
                if live.is_none() {
                    h.maps[index] = Layout::default()
                }
                h.status[index] = outcome;
            }
            thread::sleep(
                Duration::from_millis(if live.is_some() && s.power && s.mode != 0 {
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

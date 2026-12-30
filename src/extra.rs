// Studio-only adapters. Each enabled SDK owns its own thread and clock.
use crate::{
    drivers::{Pixels, Shared},
    Layout, Map,
};
use std::{
    sync::Arc,
    thread,
    time::{Duration, Instant},
};
type Result<T> = std::result::Result<T, String>;
#[derive(Default)]
pub struct State {
    pub maps: Layout,
    pub enabled: bool,
    pub running: bool,
    pub rate: u64,
    pub status: (bool, String),
    pub latency: Option<f64>,
    pub keyboard: bool,
}

#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryExW(path: *const u16, file: usize, flags: u32) -> usize;
    fn GetProcAddress(handle: usize, name: *const u8) -> usize;
    fn FreeLibrary(handle: usize) -> i32;
}
#[link(name = "ole32")]
extern "system" {
    fn CoInitializeEx(reserved: usize, mode: u32) -> i32;
    fn CoUninitialize();
}
struct Dll(usize);
impl Drop for Dll {
    fn drop(&mut self) {
        unsafe {
            FreeLibrary(self.0);
        }
    }
}
macro_rules! procaddr {
    ($dll:expr,$name:literal,$t:ty) => {{
        let addr = GetProcAddress($dll.0, concat!($name, "\0").as_ptr());
        if addr == 0 {
            return Err(format!("SDK missing {}", $name));
        }
        std::mem::transmute::<usize, $t>(addr)
    }};
}
#[link(name = "runtimeobject")]
extern "system" {
    fn RoInitialize(kind: u32) -> i32;
    fn RoUninitialize();
}
fn output(name: String, key: String, kind: u32, count: usize) -> Map {
    let mut m = Map::new(name, kind, count);
    m.key = key;
    m
}
type Handle = *mut std::ffi::c_void;
type Paint = unsafe extern "system" fn(Handle, usize, *const u8, usize, *mut u8, usize) -> i32;
struct Driver {
    _dll: Dll,
    ptr: Handle,
    write: Paint,
    close: unsafe extern "system" fn(Handle),
}
impl Drop for Driver {
    fn drop(&mut self) {
        unsafe { (self.close)(self.ptr) }
    }
}
fn message(data: &[u8]) -> String {
    String::from_utf8_lossy(data.split(|b| *b == 0).next().unwrap()).into_owned()
}
impl Driver {
    fn connect(i: usize, keyboard: bool) -> Result<(Self, Layout, String)> {
        use std::os::windows::ffi::OsStrExt;
        let (p, _guard) = crate::addons::checked(i)?;
        let path: Vec<u16> = p.as_os_str().encode_wide().chain([0]).collect();
        unsafe {
            let h = LoadLibraryExW(path.as_ptr(), 0, 0x800);
            if h == 0 {
                return Err("Cannot load adapter. Check Windows dependencies.".into());
            }
            let dll = Dll(h);
            let open = procaddr!(
                dll,
                "xxii_open_v1",
                unsafe extern "system" fn(u32, *mut u8, usize) -> Handle
            );
            let write = procaddr!(dll, "xxii_frame_v1", Paint);
            let close = procaddr!(dll, "xxii_close_v1", unsafe extern "system" fn(Handle));
            let mut buf = vec![0; 65536];
            let ptr = open(keyboard as u32, buf.as_mut_ptr(), buf.len());
            if ptr.is_null() {
                return Err(message(&buf));
            }
            let driver = Self {
                _dll: dll,
                ptr,
                write,
                close,
            };
            let outputs: Vec<(String, String, u32, usize)> =
                serde_json::from_str(&message(&buf)).map_err(|e| e.to_string())?;
            if outputs.is_empty() || outputs.iter().any(|o| !(1..=2048).contains(&o.3)) {
                return Err("Invalid adapter layout".into());
            }
            let msg = format!("Connected · {} outputs", outputs.len());
            Ok((
                driver,
                Arc::new(
                    outputs
                        .into_iter()
                        .map(|(name, key, k, n)| output(name, key, k, n))
                        .collect(),
                ),
                msg,
            ))
        }
    }
    fn paint(&mut self, i: usize, colors: &[[u8; 3]]) -> Result<()> {
        let mut buf = [0; 1024];
        if unsafe {
            (self.write)(
                self.ptr,
                i,
                colors.as_ptr().cast(),
                colors.len(),
                buf.as_mut_ptr(),
                buf.len(),
            )
        } == 0
        {
            Ok(())
        } else {
            Err(message(&buf))
        }
    }
}
pub fn start(i: usize, hub: Shared) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        let com = i == 1 && unsafe { CoInitializeEx(0, 0) >= 0 };
        let winrt = i == 3 && unsafe { RoInitialize(1) >= 0 };
        let mut session = None;
        let mut resend = Instant::now();
        let mut previous: Option<Pixels> = None;
        let mut last = None;
        let mut retry_at = None;
        let mut failures = 0u32;
        let mut manual_retry = false;

        loop {
            let (rev, keyboard, frame, fps, retry) = {
                let mut h = hub.lock().unwrap();
                if h.quit || !h.extra[i].enabled {
                    h.extra[i] = State::default();
                    break;
                }
                let x = &h.extra[i];
                (
                    h.rev,
                    x.keyboard,
                    h.frame.clone(),
                    h.fps
                        .min(if x.rate == 0 { 60 } else { x.rate })
                        .clamp(1, 60),
                    h.retry,
                )
            };
            if last != Some((rev, keyboard)) {
                last = Some((rev, keyboard));
                session = None;
                retry_at = None;
                manual_retry = false;
                failures = 0;
            }
            if session.is_none() {
                if manual_retry || retry_at.is_some_and(|when| !retry || Instant::now() < when) {
                    thread::sleep(Duration::from_millis(200));
                    continue;
                }
                previous = None;
                {
                    let mut h = hub.lock().unwrap();
                    let x = &mut h.extra[i];
                    x.status = (false, "Connecting…".into());
                    x.latency = None;
                    x.maps = Layout::default();
                }
                match Driver::connect(i, keyboard) {
                    Ok((driver, maps, msg)) => {
                        let mut h = hub.lock().unwrap();
                        let x = &mut h.extra[i];
                        x.status = (
                            true,
                            if matches!(i, 5 | 6) {
                                "UDP ready · delivery unconfirmed".into()
                            } else {
                                msg
                            },
                        );
                        x.maps = maps.clone();
                        session = Some((driver, maps));
                        continue;
                    }
                    Err(e) => {
                        // Missing SDK files cannot recover without an installation.
                        // Wait for an explicit rescan rather than polling the disk.
                        manual_retry = e.starts_with("Setup")
                            || e.starts_with("Adapter")
                            || e.starts_with("Place the official")
                            || e.starts_with("Cannot load")
                            || e.starts_with("SDK missing");
                        hub.lock().unwrap().extra[i].status = (false, e);
                        failures += 1;
                        retry_at = Some(
                            Instant::now() + Duration::from_secs((2u64 << failures.min(4)).min(30)),
                        );
                        continue;
                    }
                }
            }
            let start = Instant::now();
            let (driver, maps) = session.as_mut().unwrap();
            let delay = Duration::from_secs_f64(1.0 / fps as f64);
            if i == 3 {
                use windows::Win32::UI::WindowsAndMessaging::{
                    GetForegroundWindow, GetWindowThreadProcessId,
                };
                let mut pid = 0;
                unsafe {
                    GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut pid));
                }
                if pid != std::process::id() {
                    if previous.is_some() {
                        for j in 0..maps.len() {
                            let _ = driver.paint(j, &[]);
                        }
                    }
                    previous = None;
                    thread::sleep(Duration::from_millis(150));
                    continue;
                }
            }
            // Renew temporary GameSense and WLED realtime leases only while mapped.
            if matches!(i, 4 | 5) && start >= resend {
                previous = None;
                resend = start + Duration::from_secs(2);
            }
            let result = (|| -> Result<bool> {
                if i == 3 {
                    for (j, map) in maps.iter().enumerate() {
                        if previous.as_ref().is_some_and(|p| p.contains_key(&map.key))
                            && !frame.as_ref().is_some_and(|p| p.contains_key(&map.key))
                        {
                            driver.paint(j, &[])?;
                        }
                    }
                }
                let Some(ref current) = frame else {
                    return Ok(false);
                };
                if previous.as_ref().is_some_and(|p| Arc::ptr_eq(p, current)) {
                    return Ok(false);
                }
                let mut wrote = false;
                for (j, map) in maps.iter().enumerate() {
                    let Some(colors) = current.get(&map.key) else {
                        continue;
                    };
                    if colors.len() != map.pts.len()
                        || previous.as_ref().and_then(|p| p.get(&map.key)) == Some(colors)
                    {
                        continue;
                    }
                    driver.paint(j, colors)?;
                    wrote = true;
                }
                Ok(wrote)
            })();
            match result {
                Ok(wrote) => {
                    previous = frame;
                    if wrote {
                        failures = 0;
                        hub.lock().unwrap().extra[i].latency =
                            Some(start.elapsed().as_secs_f64() * 1000.)
                    }
                }
                Err(e) => {
                    session = None;
                    let mut h = hub.lock().unwrap();
                    let x = &mut h.extra[i];
                    x.maps = Layout::default();
                    x.latency = None;
                    x.status = (false, e);
                    failures += 1;
                    retry_at = Some(
                        Instant::now() + Duration::from_secs((2u64 << failures.min(4)).min(30)),
                    );
                }
            }
            thread::sleep(delay.saturating_sub(start.elapsed()))
        }
        drop(session);
        if winrt {
            unsafe { RoUninitialize() }
        }
        if com {
            unsafe { CoUninitialize() }
        }
    })
}

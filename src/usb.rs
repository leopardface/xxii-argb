// RZ34-0214. Windows HID buffers include a leading zero report ID.
// Wire format cross-checked with OpenRazer's accessory and common driver docs/source.
use super::*;
use std::time::{Duration, Instant};
type H = usize;
type Res<T> = Result<T, String>;
#[cfg_attr(windows, link(name = "hid"))]
extern "system" {
    fn HidD_GetHidGuid(g: &mut [u32; 4]);
    fn HidD_GetAttributes(h: H, a: &mut [u32; 3]) -> u8;
    fn HidD_GetPreparsedData(h: H, p: &mut H) -> u8;
    fn HidD_FreePreparsedData(p: H) -> u8;
    fn HidP_GetCaps(p: H, c: &mut [u16; 32]) -> i32;
    fn HidD_SetFeature(h: H, b: *const u8, n: u32) -> u8;
    fn HidD_GetFeature(h: H, b: *mut u8, n: u32) -> u8;
}
#[cfg_attr(windows, link(name = "cfgmgr32"))]
extern "system" {
    fn CM_Get_Device_Interface_List_SizeW(n: &mut u32, g: &[u32; 4], id: H, f: u32) -> u32;
    fn CM_Get_Device_Interface_ListW(g: &[u32; 4], id: H, b: *mut u16, n: u32, f: u32) -> u32;
}
#[cfg_attr(windows, link(name = "kernel32"))]
extern "system" {
    fn CreateFileW(
        p: *const u16,
        access: u32,
        share: u32,
        sec: H,
        mode: u32,
        flags: u32,
        template: H,
    ) -> H;
    fn CloseHandle(h: H) -> i32;
}
struct Handle(H);
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}
impl Handle {
    unsafe fn send(&self, data: &[u8]) -> Res<()> {
        if HidD_SetFeature(self.0, data.as_ptr(), data.len() as u32) == 0 {
            return Err(format!(
                "USB write error {}",
                std::io::Error::last_os_error().raw_os_error().unwrap_or(0)
            ));
        }
        Ok(())
    }
}
// Detect physical controller even when Synapse holds its handles.
pub unsafe fn models() -> Vec<String> {
    let mut guid = [0; 4];
    HidD_GetHidGuid(&mut guid);
    let mut n = 0;
    if CM_Get_Device_Interface_List_SizeW(&mut n, &guid, 0, 0) != 0 || n < 2 || n > 4_000_000 {
        return vec![];
    }
    let mut paths = vec![0u16; n as usize];
    if CM_Get_Device_Interface_ListW(&guid, 0, paths.as_mut_ptr(), n, 0) != 0 {
        return vec![];
    }
    model_names(&String::from_utf16_lossy(&paths))
}
fn model_names(paths: &str) -> Vec<String> {
    let paths = paths.to_ascii_lowercase();
    [
        (0x0266, "Huntsman V2 Analog"),
        (0x026c, "Huntsman V2"),
        (0x026b, "Huntsman V2 TKL"),
        (0xaa, "Basilisk V3 Pro"),
        (0xab, "Basilisk V3 Pro Wireless"),
        (0xcc, "Basilisk V3 Pro 35K"),
        (0xcd, "Basilisk V3 Pro 35K Wireless"),
        (0x0c00, "Razer Firefly"),
        (0x0c04, "Razer Firefly V2"),
        (0x0c08, "Razer Firefly V2 Pro"),
        (0xf1f, "Chroma ARGB Controller"),
    ]
    .iter()
    .filter_map(|(id, n)| {
        paths
            .contains(&format!("vid_1532&pid_{id:04x}"))
            .then(|| n.to_string())
    })
    .collect()
}
unsafe fn interfaces() -> Res<(Handle, Handle)> {
    let mut guid = [0; 4];
    HidD_GetHidGuid(&mut guid);
    let mut n = 0;
    if CM_Get_Device_Interface_List_SizeW(&mut n, &guid, 0, 0) != 0 || n < 2 || n > 4_000_000 {
        return Err("HID list unavailable".into());
    }
    let mut paths = vec![0u16; n as usize];
    if CM_Get_Device_Interface_ListW(&guid, 0, paths.as_mut_ptr(), n, 0) != 0 {
        return Err("USB list changed. Scan again".into());
    }
    let mut command = None;
    let mut pixels = None;
    let mut seen = false;
    let mut failure = String::new();
    for raw in paths.split(|c| *c == 0).filter(|p| !p.is_empty()) {
        let path = String::from_utf16_lossy(raw).to_ascii_lowercase();
        if !path.contains("vid_1532&pid_0f1f") {
            continue;
        }
        seen = true;
        if !(path.contains("mi_00") || path.contains("mi_01")) {
            continue;
        }
        let terminated = raw.iter().copied().chain([0]).collect::<Vec<_>>();
        let h = CreateFileW(terminated.as_ptr(), 0xc0000000, 3, 0, 3, 0, 0);
        if h == usize::MAX {
            failure = format!(
                "Windows HID open failed ({})",
                std::io::Error::last_os_error()
            );
            continue;
        }
        let file = Handle(h);
        let mut a = [12, 0, 0];
        if HidD_GetAttributes(h, &mut a) == 0 || a[1] != 0x0f1f1532 {
            continue;
        }
        let mut pp = 0;
        if HidD_GetPreparsedData(h, &mut pp) == 0 {
            continue;
        }
        let mut caps = [0u16; 32];
        let result = HidP_GetCaps(pp, &mut caps);
        HidD_FreePreparsedData(pp);
        if result < 0 {
            continue;
        }
        if caps[4] == 91 {
            if command.is_some() {
                return Err("Connect one Razer hub".into());
            }
            command = Some(file)
        } else if caps[4] == 321 {
            if pixels.is_some() {
                return Err("Connect one Razer hub".into());
            }
            pixels = Some(file)
        }
    }
    let missing = if pixels.is_none() {
        "RGB data"
    } else {
        "control"
    };
    match (command, pixels) {
        (Some(a), Some(b)) => Ok((a, b)),
        _ if seen => Err(format!("Razer hub detected but {missing} interface unavailable. {failure} Check for a competing controller app, then rescan.")),
        _ => Err("No Razer USB 1532:0F1F".into()),
    }
}
// Non-persistent custom frame mode, addressed only to the 0F1F controller.
fn custom_frame_command() -> [u8; 91] {
    let mut b = [0; 91];
    b[2] = 0x3f;
    b[6] = 12;
    b[7] = 0x0f;
    b[8] = 0x02;
    b[11] = 0x08;
    b[89] = b[3..89].iter().fold(0, |a, b| a ^ b);
    b
}
fn query_command() -> [u8; 91] {
    let mut b = [0; 91];
    b[2] = 0x1f;
    b[6] = 13;
    b[7] = 15;
    b[8] = 0x88;
    b[9] = 6;
    b[89] = b[3..89].iter().fold(0, |v, a| v ^ a);
    b
}
fn sizes(reply: &[u8; 91]) -> Option<[u8; 6]> {
    if reply[1] != 2 || reply[7] != 15 || reply[8] != 0x88 || reply[9] != 6 {
        return None;
    }
    let counts = std::array::from_fn(|i| reply[11 + i * 2]);
    if counts.iter().any(|&n| n > 80) {
        return None;
    }
    Some(counts)
}
fn frame(port: u8, colors: &[[u8; 3]]) -> [u8; 321] {
    assert!(port < 6 && (1..=80).contains(&colors.len()));
    let mut buf = [0; 321];
    buf[1] = if port == 5 { 0x84 } else { 4 };
    buf[2] = port;
    buf[3] = port;
    buf[5] = colors.len() as u8 - 1;
    for (p, c) in buf[6..].chunks_exact_mut(3).zip(colors) {
        p.copy_from_slice(c)
    }
    buf
}
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Config {
    pub direct: bool,
    pub counts: [Option<u8>; 6],
}
impl Config {
    pub fn resolve(self, auto: [u8; 6]) -> Res<[u8; 6]> {
        let counts: [u8; 6] = std::array::from_fn(|i| self.counts[i].unwrap_or(auto[i]));
        if counts.iter().any(|&n| n > 80) || counts.iter().map(|&n| n as usize).sum::<usize>() > 240
        {
            return Err("Maximum 80/port, 240 total".into());
        }
        Ok(counts)
    }
    pub fn encode(self) -> String {
        let mut s = format!("usb {}", self.direct as u8);
        for n in self.counts {
            s += &format!(" {}", n.unwrap_or(255))
        }
        s.push('\n');
        s
    }
    pub fn parse(s: &str) -> Option<Self> {
        let data = s
            .strip_prefix("usb ")?
            .split_whitespace()
            .map(str::parse::<u8>)
            .collect::<Result<Vec<_>, _>>()
            .ok()?;
        if data.len() != 7 || data[0] > 1 || data[1..].iter().any(|&n| n > 80 && n != 255) {
            return None;
        }
        Some(Self {
            direct: data[0] == 1,
            counts: std::array::from_fn(|i| (data[i + 1] != 255).then_some(data[i + 1])),
        })
    }
}
pub struct HubUsb {
    ctl: Handle,
    rgb: Handle,
    ports: Vec<u8>,
    last: Vec<[u8; 321]>,
    sent: Option<Instant>,
}
impl HubUsb {
    pub unsafe fn open(cfg: Config, maps: &mut Vec<Map>, shared: &drivers::Shared) -> Res<Self> {
        let (ctl, rgb) = interfaces()?;
        let mut detected = None;
        for _ in 0..3 {
            if let Err(e) = ctl.send(&query_command()) {
                if cfg.counts.iter().flatten().any(|n| *n > 0) {
                    break;
                }
                return Err(format!("Hub size query failed. {e}"));
            }
            std::thread::sleep(std::time::Duration::from_millis(12));
            let mut r = [0; 91];
            if HidD_GetFeature(ctl.0, r.as_mut_ptr(), 91) != 0 {
                detected = sizes(&r);
                if detected.is_some() {
                    break;
                }
            }
        }
        shared.lock().unwrap().detected = detected;
        let counts = cfg.resolve(detected.unwrap_or_default())?;
        let mut ports = vec![];
        for (i, n) in counts.into_iter().enumerate() {
            if n > 0 {
                let mut m = Map::new(format!("ARGB strip / Port {}", i + 1), 0, n as usize);
                m.set_type(2);
                m.key = format!("usb-0f1f-{i}-{n}");
                maps.push(m);
                ports.push(i as u8)
            }
        }
        if ports.is_empty() {
            return Err(if detected.is_some() {
                "Hub found, no enabled ports. Set the LED count on the wired port."
            } else {
                "Hub found, port counts unavailable. Enter the LED count on the wired port."
            }
            .into());
        }
        Ok(Self {
            ctl,
            rgb,
            ports,
            last: Vec::new(),
            sent: None,
        })
    }
    pub unsafe fn paint(
        &mut self,
        s: Scene,
        t: f32,
        maps: &[Map],
        places: &Places,
        mask: Option<Mask>,
        offset: usize,
    ) -> Res<String> {
        if !maps.iter().any(|m| drivers::bound(&m.key)) {
            return Ok("USB ready / assign a port".into());
        }
        let mut total = 0;
        let mut pixels = [[[0u8; 3]; 80]; 6];
        let mut lengths = [80usize; 6];
        for (j, (&port, m)) in self.ports.iter().zip(maps).enumerate() {
            lengths[port as usize] = m.pts.len().min(80);
            let pos = m.pos(0, j + offset, places);
            for i in 0..m.pts.len().min(80) {
                pixels[port as usize][i] = m.output(s, t, i, pos, mask, 0, j + offset);
                total += 1;
            }
        }
        // Preserve the six-header commit sequence, but respect each wired port's end index.
        // Acquire frame mode only on the first mapped write. Avoid repeated mode switches during animation.
        let frames = port_frames(&pixels, lengths);
        if self.last.is_empty() {
            self.ctl
                .send(&custom_frame_command())
                .map_err(|e| format!("Cannot set hub lighting mode. {e}"))?;
            std::thread::sleep(Duration::from_millis(15));
        }
        if frames != self.last {
            // Keep the last change even if a solid colour arrives during the throttle window.
            if let Some(sent) = self.sent {
                std::thread::sleep(Duration::from_millis(50).saturating_sub(sent.elapsed()));
            }
            self.sent = Some(Instant::now());
            for f in &frames {
                std::thread::sleep(Duration::from_millis(1));
                self.rgb.send(f)?;
            }
            self.last = frames;
        }
        Ok(format!("USB   /   {} ports   /   {total} LEDs", maps.len()))
    }
}
fn port_frames(pixels: &[[[u8; 3]; 80]; 6], lengths: [usize; 6]) -> Vec<[u8; 321]> {
    (0..6)
        .map(|port| frame(port, &pixels[port as usize][..lengths[port as usize]]))
        .collect()
}
#[cfg(test)]
mod tests {
    #[test]
    fn firefly_paths_are_case_insensitive_and_deduplicated() {
        let paths =
            "HID#VID_1532&PID_0C04&MI_00\0hid#vid_1532&pid_0c04&mi_01\0HID#VID_0001&PID_0C00";
        assert_eq!(super::model_names(paths), vec!["Razer Firefly V2"]);
        assert_eq!(
            super::model_names("HID#VID_1532&PID_0C00"),
            vec!["Razer Firefly"]
        );
    }

    #[test]
    fn active_ports_use_their_own_lengths_and_final_commit() {
        let mut pixels = [[[0u8; 3]; 80]; 6];
        pixels[3][65] = [123, 45, 6];
        pixels[3][66] = [255; 3];
        let rows = port_frames(&pixels, [80, 8, 80, 66, 80, 2]);
        assert_eq!(rows.len(), 6);
        assert_eq!(rows[1][5], 7);
        assert_eq!(rows[3][5], 65);
        assert_eq!(&rows[3][201..207], &[123, 45, 6, 0, 0, 0]);
        assert!(rows[..5].iter().all(|row| row[1] == 4));
        assert_eq!(&rows[5][1..6], &[0x84, 5, 5, 0, 1]);
    }
    use super::*;
    #[test]
    fn volatile_custom_frame_mode() {
        let b = custom_frame_command();
        assert_eq!(&b[..12], &[0, 0, 0x3f, 0, 0, 0, 12, 15, 2, 0, 0, 8]);
        assert!(b[12..89].iter().all(|v| *v == 0));
        assert_eq!(b[89], 9);
    }
    #[test]
    fn port_66() {
        let mut reply = query_command();
        reply[1] = 2;
        reply[15] = 66;
        let auto = sizes(&reply).unwrap();
        assert_eq!(auto, [0, 0, 66, 0, 0, 0]);
        let mut rgb = [[1, 2, 3]; 66];
        rgb[65] = [8, 9, 10];
        let b = frame(2, &rgb);
        assert_eq!(&b[..9], &[0, 4, 2, 2, 0, 65, 1, 2, 3]);
        assert_eq!(&b[201..204], &[8, 9, 10]);
        assert_eq!(frame(5, &rgb)[1], 132)
    }
    #[test]
    fn port_limits() {
        let mut cfg = Config::default();
        cfg.direct = true;
        cfg.counts[3] = Some(66);
        assert_eq!(Config::parse(&cfg.encode()), Some(cfg));
        assert!(cfg.resolve([60; 6]).is_err());
        assert_eq!(cfg.resolve([0; 6]).unwrap()[3], 66)
    }
}

// Subscribe once instead of repeatedly enumerating all HID paths.
#[cfg(windows)]
pub mod changes {
    use std::sync::atomic::{AtomicBool, Ordering};
    static DIRTY: AtomicBool = AtomicBool::new(false);
    type Callback = unsafe extern "system" fn(usize, usize, u32, usize, u32) -> u32;
    #[link(name = "cfgmgr32")]
    extern "system" {
        fn CM_Register_Notification(
            filter: *const u32,
            ctx: usize,
            cb: Callback,
            handle: *mut usize,
        ) -> u32;
        fn CM_Unregister_Notification(handle: usize) -> u32;
    }
    unsafe extern "system" fn event(_: usize, _: usize, _: u32, _: usize, _: u32) -> u32 {
        DIRTY.store(true, Ordering::Release);
        0
    }
    pub struct Watch(usize);
    impl Watch {
        pub fn start() -> Option<Self> {
            unsafe {
                // CM_NOTIFY_FILTER has a 16-byte header and WCHAR[200] union.
                let mut filter = [0u32; 104];
                filter[0] = 416;
                let mut guid = [0; 4];
                super::HidD_GetHidGuid(&mut guid);
                filter[4..8].copy_from_slice(&guid);
                let mut h = 0;
                (CM_Register_Notification(filter.as_ptr(), 0, event, &mut h) == 0).then(|| Self(h))
            }
        }
        pub fn dirty(&self) -> bool {
            DIRTY.swap(false, Ordering::AcqRel)
        }
    }
    impl Drop for Watch {
        fn drop(&mut self) {
            unsafe {
                CM_Unregister_Notification(self.0);
            }
        }
    }
}

// Read-only, on demand. A USB device revision is not necessarily its firmware version.
#[cfg(windows)]
pub unsafe fn revisions() -> Vec<String> {
    let mut guid = [0; 4];
    HidD_GetHidGuid(&mut guid);
    let mut n = 0;
    if CM_Get_Device_Interface_List_SizeW(&mut n, &guid, 0, 0) != 0 || !(2..=4_000_000).contains(&n)
    {
        return vec![];
    }
    let mut paths = vec![0; n as usize];
    if CM_Get_Device_Interface_ListW(&guid, 0, paths.as_mut_ptr(), n, 0) != 0 {
        return vec![];
    }
    let mut items = std::collections::BTreeSet::new();
    for path in paths
        .split_inclusive(|x| *x == 0)
        .filter(|p| p.len() > 1 && p.last() == Some(&0))
    {
        let h = CreateFileW(path.as_ptr(), 0, 3, 0, 3, 0, 0);
        if h == usize::MAX {
            continue;
        }
        let handle = Handle(h);
        let mut a = [12, 0, 0];
        if HidD_GetAttributes(handle.0, &mut a) == 0 {
            continue;
        }
        let vendor = a[1] & 65535;
        let product = a[1] >> 16;
        if matches!(
            vendor,
            0x1532
                | 0x046d
                | 0x1b1c
                | 0x1038
                | 0x0b05
                | 0x1462
                | 0x048d
                | 0x2516
                | 0x0951
                | 0x03f0
                | 0x1e71
                | 0x0cf2
                | 0x264a
                | 0x1b20
        ) {
            items.insert(format!(
                "{vendor:04X}:{product:04X} rev {:04X}",
                a[2] & 65535
            ));
        }
    }
    items.into_iter().collect()
}

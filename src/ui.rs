use super::{drivers::*, *};
use std::{cell::RefCell, fs, path::PathBuf, time::Instant};
type H = usize;
#[repr(C)]
struct Class {
    style: u32,
    proc: unsafe extern "system" fn(H, u32, H, isize) -> isize,
    extra: u64,
    instance: H,
    icon: H,
    cursor: H,
    bg: H,
    menu: H,
    name: *const u16,
}
#[repr(C)]
struct Rect(i32, i32, i32, i32);
#[cfg_attr(windows, link(name = "user32"))]
extern "system" {
    fn GetClientRect(h: H, r: &mut Rect) -> i32;
    fn RegisterClassW(c: &Class) -> u16;
    fn CreateWindowExW(
        e: u32,
        c: *const u16,
        t: *const u16,
        s: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        p: H,
        m: H,
        i: H,
        l: H,
    ) -> H;
    fn AdjustWindowRect(r: &mut Rect, s: u32, m: i32) -> i32;
    fn LoadCursorW(i: H, id: H) -> H;
    fn GetMessageW(m: *mut usize, h: H, a: u32, b: u32) -> i32;
    fn DispatchMessageW(m: *const usize) -> isize;
    fn DefWindowProcW(h: H, m: u32, w: H, l: isize) -> isize;
    fn SetTimer(h: H, id: H, ms: u32, f: H) -> H;
    fn PostQuitMessage(code: i32);
    fn BeginPaint(h: H, p: *mut usize) -> H;
    fn EndPaint(h: H, p: *mut usize) -> i32;
    fn InvalidateRect(h: H, r: H, b: i32) -> i32;
    fn FillRect(d: H, r: &Rect, b: H) -> i32;
    fn SetCapture(h: H) -> H;
    fn ReleaseCapture() -> i32;
    fn IsIconic(h: H) -> i32;
    fn GetSystemMetrics(id: i32) -> i32;
    fn ShowWindow(h: H, cmd: i32) -> i32;
}
#[cfg_attr(windows, link(name = "kernel32"))]
extern "system" {
    fn GetModuleHandleW(a: H) -> H;
}
#[cfg_attr(windows, link(name = "dwmapi"))]
extern "system" {
    fn DwmSetWindowAttribute(h: H, id: u32, v: &i32, n: u32) -> i32;
}
#[cfg_attr(windows, link(name = "gdi32"))]
extern "system" {
    fn GetTextExtentPoint32W(d: H, p: *const u16, n: i32, v: &mut [i32; 2]) -> i32;
    fn CreateCompatibleDC(d: H) -> H;
    fn CreateCompatibleBitmap(d: H, w: i32, h: i32) -> H;
    fn SelectObject(d: H, o: H) -> H;
    fn DeleteObject(o: H) -> i32;
    fn DeleteDC(d: H) -> i32;
    fn SetMapMode(d: H, mode: i32) -> i32;
    fn SetWindowExtEx(d: H, x: i32, y: i32, o: H) -> i32;
    fn SetViewportExtEx(d: H, x: i32, y: i32, o: H) -> i32;
    fn SetViewportOrgEx(d: H, x: i32, y: i32, o: H) -> i32;
    fn BitBlt(d: H, x: i32, y: i32, w: i32, h: i32, s: H, a: i32, b: i32, op: u32) -> i32;
    fn CreateSolidBrush(c: u32) -> H;
    fn GetStockObject(i: i32) -> H;
    fn RoundRect(d: H, x: i32, y: i32, r: i32, b: i32, w: i32, h: i32) -> i32;
    fn SetBkMode(d: H, m: i32) -> i32;
    fn SetTextColor(d: H, c: u32) -> u32;
    fn TextOutW(d: H, x: i32, y: i32, t: *const u16, n: i32) -> i32;
    fn CreateFontW(
        h: i32,
        w: i32,
        e: i32,
        o: i32,
        b: i32,
        i: u32,
        u: u32,
        s: u32,
        c: u32,
        p: u32,
        l: u32,
        q: u32,
        f: u32,
        n: *const u16,
    ) -> H;
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
const W: i32 = 1100;
const HEIGHT: i32 = 650;
const WHITE: u32 = 0xf3f3fc;
const DIM: u32 = 0xa2a6bb;
const BG: u32 = 0x101215;
const PANEL: u32 = 0x191d21;
const TILE: u32 = 0x2a3036;
const ACC: u32 = 0x71efad;
fn color(c: u32) -> u32 {
    c.swap_bytes() >> 8
}
struct Canvas(H);
impl Canvas {
    unsafe fn rect(&self, x: i32, y: i32, w: i32, h: i32, c: u32, r: i32) {
        if w < 1 {
            return;
        }
        let b = CreateSolidBrush(color(c));
        if r == 0 {
            FillRect(self.0, &Rect(x, y, x + w, y + h), b);
        } else {
            let prev = SelectObject(self.0, b);
            RoundRect(self.0, x, y, x + w, y + h, r, r);
            SelectObject(self.0, prev);
        }
        DeleteObject(b);
    }
    unsafe fn text(&self, x: i32, y: i32, size: i32, c: u32, s: &str) {
        let f = CreateFontW(
            -size,
            0,
            0,
            0,
            if size >= 15 { 600 } else { 400 },
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            wide("Segoe UI").as_ptr(),
        );
        let old = SelectObject(self.0, f);
        SetTextColor(self.0, color(c));
        let w = wide(s);
        TextOutW(self.0, x, y, w.as_ptr(), w.len() as i32 - 1);
        SelectObject(self.0, old);
        DeleteObject(f);
    }
}
struct App {
    hub: Shared,
    clock: Instant,
    profiles: [Scene; 3],
    slot: usize,
    file: PathBuf,
    drag: Option<usize>,
    saved: bool,
    selected: Option<(usize, usize)>,
    moving: Option<(usize, usize, i32, i32)>,
    demo: [Layout; 3],
}
thread_local! {static APP:RefCell<Option<App>>=const{RefCell::new(None)};}
const SWATCH: [u32; 9] = [
    0xff284a, 0xff8122, 0xffd42e, 0x37ee92, 0x23d9ff, 0x3674ff, 0x8554ff, 0xff48cc, 0xffffff,
];
impl App {
    fn save(&mut self) {
        let h = self.hub.lock().unwrap();
        self.profiles[self.slot] = h.scene;
        let mut s = format!(
            "{} {} {} {}\n",
            self.slot, h.enabled[0] as u8, h.enabled[1] as u8, h.enabled[2] as u8
        );
        for p in self.profiles {
            s += &p.encode();
            s.push('\n')
        }
        for (key, k) in &h.types {
            s += &format!("type {key} {k}\n")
        }
        for ((v, j), (x, y)) in &h.places {
            s += &format!("{v} {j} {x} {y}\n")
        }
        self.saved = fs::write(&self.file, s).is_ok();
    }
    fn click(&mut self, x: i32, y: i32, drag: bool) {
        let hit = |a, b, w, h| x >= a && x < a + w && y >= b && y < b + h;
        let mut h = self.hub.lock().unwrap();
        let mut s = h.scene;
        if !drag {
            self.drag = None;
            self.moving = None;
            for i in 0..3 {
                if hit(242 + i * 91, 16, 84, 34) {
                    self.profiles[self.slot] = s;
                    self.slot = i as usize;
                    s = self.profiles[self.slot]
                }
                if hit(18 + i * 254, 569, 246, 64) {
                    self.selected = None;
                    h.enabled[i as usize] ^= true
                }
            }
            if hit(538, 16, 88, 34) {
                h.places.clear()
            }
            if hit(636, 16, 126, 34) {
                self.selected = None;
                h.rev = h.rev.wrapping_add(1)
            }
            if hit(781, 16, 112, 34) {
                s.power = !s.power;
                for list in h.maps.iter_mut().chain(self.demo.iter_mut()) {
                    for m in std::sync::Arc::make_mut(list) {
                        m.flash = None
                    }
                }
            }
            if hit(903, 16, 179, 34) {
                updates()
            }
            if hit(946, 575, 122, 34) {
                s.reverse = !s.reverse
            }
            for i in 0..24 {
                if hit(793 + i % 3 * 96, 103 + i / 3 * 33, 90, 29) {
                    s.mode = i as usize
                }
            }
            for i in 0..9 {
                if hit(794 + i * 32, 388, 25, 21) {
                    let [_, r, g, b] = SWATCH[i as usize].to_be_bytes();
                    s.rgb = [r, g, b];
                    if !matches!(s.mode, 0 | 1 | 4 | 5 | 17 | 20 | 22) {
                        s.mode = 0
                    }
                }
            }
            self.drag = (0..5).find(|i| hit(866, 418 + *i as i32 * 30, 172, 25));
            if hit(19, 68, 754, 54) {
                let demo = h.maps.iter().all(|l| l.is_empty());
                let layouts = if demo { &mut self.demo } else { &mut h.maps };
                if hit(24, 71, 56, 43) {
                    let keys: Vec<_> = layouts
                        .iter()
                        .enumerate()
                        .flat_map(|(v, ms)| (0..ms.len()).map(move |j| (v, j)))
                        .collect();
                    let at = keys.iter().position(|k| Some(*k) == self.selected);
                    if !keys.is_empty() {
                        self.selected = Some(
                            keys[match at {
                                None => 0,
                                Some(i) if x < 52 => (i + keys.len() - 1) % keys.len(),
                                Some(i) => (i + 1) % keys.len(),
                            }],
                        );
                    }
                }
                if let Some((v, j)) = self.selected {
                    if j < layouts[v].len() {
                        if hit(648, 77, 112, 34) {
                            let t = self.clock.elapsed().as_secs_f32();
                            let stop = layouts[v][j].flashing(t);
                            for list in layouts.iter_mut() {
                                for m in std::sync::Arc::make_mut(list) {
                                    m.flash = None
                                }
                            }
                            if !stop {
                                std::sync::Arc::make_mut(&mut layouts[v])[j].flash = Some(t)
                            }
                        }
                        for k in 0..TYPES.len() {
                            if hit(253 + 55 * k as i32, 77, 51, 34) {
                                let map = &mut std::sync::Arc::make_mut(&mut layouts[v])[j];
                                map.set_type(k);
                                let key = map.key.clone();
                                if !demo {
                                    if k == 0 {
                                        h.types.remove(&key);
                                    } else {
                                        h.types.insert(key, k);
                                    }
                                }
                                break;
                            }
                        }
                    }
                }
            }
            if hit(19, 122, 754, 434) {
                let maps = self.visible(&h.maps);
                for (v, j) in order(&maps, self.selected).into_iter().rev() {
                    let m = &maps[v][j];
                    let (px, py) = m.pos(v, j, &h.places);
                    let (w, hh) = m.size();
                    if hit(18 + px, 66 + py - 21, w, hh + 21) {
                        self.selected = Some((v, j));
                        self.moving = Some((v, j, x - px, y - py));
                        break;
                    }
                }
            }
        }
        if let Some((v, j, dx, dy)) = self.moving {
            h.places
                .insert((v, j), ((x - dx).clamp(0, 754), (y - dy).clamp(0, 550)));
        }
        if let Some(i) = self.drag {
            let k = (x - 874).clamp(0, 156);
            if i < 3 {
                s.rgb[i] = ((k * 255 + 78) / 156) as u8;
                if !matches!(s.mode, 0 | 1 | 4 | 5 | 17 | 20 | 22) {
                    s.mode = 0
                }
            } else if i == 3 {
                s.brightness = ((k * 100 + 78) / 156) as u8
            } else {
                s.speed = ((k * 100 + 78) / 156) as u8
            }
        }
        h.scene = s;
    }
    fn visible(&self, maps: &[Layout; 3]) -> [Layout; 3] {
        if maps.iter().all(|l| l.is_empty()) {
            self.demo.clone()
        } else {
            maps.clone()
        }
    }
    unsafe fn draw(&self, c: Canvas) {
        let (s, en, status, maps, places) = {
            let h = self.hub.lock().unwrap();
            (
                h.scene,
                h.enabled,
                h.status.clone(),
                h.maps.clone(),
                h.places.clone(),
            )
        };
        let demo = maps.iter().all(|l| l.is_empty());
        let maps = self.visible(&maps);
        let t = self.clock.elapsed().as_secs_f32();
        c.rect(0, 0, W, HEIGHT, BG, 0);
        for i in 0..4 {
            c.rect(20 + 7 * i, 22, 4, 21, if i == 0 { WHITE } else { ACC }, 4)
        }
        c.text(61, 18, 21, WHITE, "XXII");
        c.text(118, 24, 13, DIM, "ARGB STUDIO");
        for i in 0..3 {
            c.button(
                242 + i * 91,
                16,
                84,
                34,
                &format!("Scene {}", i + 1),
                self.slot == i as usize,
            )
        }
        c.button(538, 16, 88, 34, "Reset grid", false);
        c.button(636, 16, 126, 34, "Scan devices", false);
        c.button(
            781,
            16,
            112,
            34,
            if s.power { "Blackout" } else { "Lights on" },
            !s.power,
        );
        c.button(903, 16, 179, 34, "Check for updates", false);
        c.rect(18, 66, 754, 490, 0x23262b, 14);
        for i in 1..38 {
            c.rect(
                18 + i * 20,
                67,
                1,
                488,
                if i % 5 == 0 { 0x404449 } else { 0x292d32 },
                0,
            )
        }
        for i in 1..25 {
            c.rect(
                19,
                66 + i * 20,
                752,
                1,
                if i % 5 == 0 { 0x404449 } else { 0x292d32 },
                0,
            )
        }
        for (v, j) in order(&maps, self.selected) {
            let map = &maps[v][j];
            let origin = map.pos(v, j, &places);
            let (x, y) = (18 + origin.0, 66 + origin.1);
            let (w, h) = map.size();
            let selected = self.selected == Some((v, j));
            let accent = if selected { ACC } else { 0x59616a };
            let title = if demo {
                format!("Demo   /   {}", map.name)
            } else if v == 0 {
                format!("Chroma   /   {}", map.name)
            } else {
                format!(
                    "{}  ·  {} LEDs",
                    map.name.chars().take(23).collect::<String>(),
                    map.pts.len()
                )
            };
            let title = if w < 150 {
                format!(
                    "{}  ·  {}",
                    map.name.chars().take(10).collect::<String>(),
                    map.pts.len()
                )
            } else {
                title
            };
            if map.kind != 2 {
                c.text(x, y - 20, 13, if selected { ACC } else { 0xd0d5da }, &title)
            }
            let round = match map.kind {
                2 | 8 | 256 | 2004 => 120,
                4 => 24,
                _ => 12,
            };
            c.rect(x - 1, y - 1, w + 2, h + 2, accent, round);
            c.rect(x, y, w, h, 0x0b0d10, round);
            if map.kind == 2003 {
                c.rect(x + 3, y + 3, w - 6, h - 6, 0x191d23, 110);
                for (dx, dy) in [(4, 4), (104, 4), (4, 104), (104, 104)] {
                    c.rect(x + dx, y + dy, 7, 7, 0x484f56, 7)
                }
                for i in 0..7 {
                    let a = i as f32 * std::f32::consts::TAU / 7.;
                    c.rect(
                        x + 43 + (a.cos() * 25.) as i32,
                        y + 43 + (a.sin() * 25.) as i32,
                        30,
                        30,
                        0x323943,
                        29,
                    );
                }
                c.rect(x + 40, y + 40, 36, 36, 0x0b0d10, 36);
                c.rect(x + 46, y + 46, 24, 24, 0x424952, 24);
            }
            if map.kind == 4 {
                c.rect(x + 20, y - 6, 44, 14, 0x101215, 6)
            }
            if map.kind == 1 {
                c.rect(x + 6, y + h - 28, w - 12, 22, 0x17191c, 7)
            }
            for i in (0..map.pts.len()).step_by(map.pts.len().div_ceil(800).max(1)) {
                let (u, vv) = map.pts[i];
                let [r, g, b] = map.sample(s, t, i, origin);
                let col = u32::from_be_bytes([0, r, g, b]);
                let (px, py) = (
                    x + 9 + (u * (w - 18) as f32) as i32,
                    y + 9 + (vv * (h - 18) as f32) as i32,
                );
                match map.kind {
                    1 => {
                        let py = y + 10 + (vv * 78.) as i32;
                        let mut kw = 11;
                        if v == 0 {
                            let row = i / 22;
                            let k = i % 22;
                            if (row == 0 && [1, 6, 11, 16, 20, 21].contains(&k))
                                || (row == 5 && (5..11).contains(&k))
                                || (row == 3 && (15..18).contains(&k))
                            {
                                continue;
                            }
                            if row == 5 && k == 4 {
                                kw = 92
                            }
                        }
                        c.rect(px - 5, py - 5, kw, 12, col, 3);
                        c.rect(
                            px - 4,
                            py - 4,
                            kw - 2,
                            10,
                            ((col & 0xfcfcfc) >> 2) + 0x070707,
                            2,
                        );
                        c.rect(px - 2, py - 2, 3, 2, col, 0)
                    }
                    2 => {
                        if (u - 0.5).abs() > 0.38 && (vv - 0.5).abs() > 0.28 {
                            continue;
                        }
                        if v != 0 || u == 0. || u == 1. || i == 10 || i == 45 {
                            c.rect(px - 2, py - 2, 5, 5, col, 5)
                        }
                    }
                    4 => c.rect(px - 4, py - 3, 9, 6, col, 4),
                    _ => {
                        let k = if map.pts.len() > 64 {
                            5
                        } else if map.pts.len() > 50 {
                            8
                        } else {
                            10
                        };
                        c.rect(px - k / 2, py - k / 2, k, k, col, 4)
                    }
                }
            }
            if map.kind == 2 {
                c.rect(x + 33, y + 3, 2, 36, 0x33383d, 0);
                c.rect(x + 29, y + 11, 10, 20, 0x4c545a, 9);
                c.rect(x + 31, y + 13, 6, 16, 0x131619, 6);
                let [r, g, b] = map.sample(s, t, map.pts.len() / 2, origin);
                c.rect(x + 25, y + 62, 18, 16, u32::from_be_bytes([0, r, g, b]), 16);
                c.rect(x + 29, y + 65, 10, 9, 0x101316, 10)
            }
        }
        c.rect(20, 68, 750, 52, 0x191c20, 9);
        c.button(25, 77, 25, 34, "‹", false);
        c.button(53, 77, 25, 34, "›", false);
        if let Some((v, m)) = self
            .selected
            .and_then(|(v, j)| maps[v].get(j).map(|m| (v, m)))
        {
            let group = if demo {
                "Demo"
            } else {
                ["Chroma group", "ASUS", "iCUE"][v]
            };
            c.text(
                87,
                74,
                15,
                WHITE,
                &m.name.chars().take(17).collect::<String>(),
            );
            c.text(
                87,
                95,
                13,
                DIM,
                &format!(
                    "{}  ·  {} {}",
                    group,
                    m.pts.len(),
                    if demo || v == 0 { "pts" } else { "LEDs" }
                ),
            );
            for (k, name) in TYPES.iter().enumerate() {
                c.button(253 + 55 * k as i32, 77, 51, 34, name, m.choice == k)
            }
            let active = m.flashing(t);
            c.button(
                648,
                77,
                112,
                34,
                if active {
                    "Stop test"
                } else if demo {
                    "Preview flash"
                } else {
                    "Flash test"
                },
                active,
            );
        } else {
            c.text(
                91,
                85,
                14,
                ACC,
                if demo { "DEMO LAYOUT" } else { "LIVE LAYOUT" },
            );
            c.text(
                219,
                85,
                14,
                WHITE,
                "Select a device to set its type or test its lights",
            );
            c.text(
                609,
                85,
                13,
                DIM,
                if demo {
                    "Preview only"
                } else {
                    "Drag to arrange"
                },
            );
        }
        for i in 0..3 {
            let x = 18 + i as i32 * 254;
            c.rect(x, 569, 246, 64, PANEL, 14);
            c.text(
                x + 13,
                577,
                15,
                WHITE,
                ["Razer Chroma", "ASUS Aura", "Corsair iCUE"][i],
            );
            c.rect(x + 194, 579, 36, 18, if en[i] { ACC } else { TILE }, 18);
            c.rect(x + if en[i] { 214 } else { 196 }, 581, 14, 14, BG, 14);
            c.text(
                x + 13,
                603,
                13,
                if !en[i] {
                    DIM
                } else if status[i].0 {
                    ACC
                } else {
                    0xffbf71
                },
                if en[i] {
                    &status[i].1
                } else {
                    "Vendor control"
                },
            )
        }
        c.rect(781, 66, 301, 567, PANEL, 16);
        c.text(795, 75, 18, WHITE, "Effects");
        c.text(1000, 79, 13, ACC, "24 presets");
        for (i, name) in MODES.iter().enumerate() {
            let n = i as i32;
            c.button(
                793 + n % 3 * 96,
                103 + n / 3 * 33,
                90,
                29,
                name,
                s.mode == i,
            )
        }
        let [r, g, b] = s.rgb;
        c.text(795, 368, 13, DIM, "Base colour");
        c.text(1004, 368, 13, WHITE, &format!("#{r:02X}{g:02X}{b:02X}"));
        for (i, v) in SWATCH.iter().enumerate() {
            c.rect(794 + i as i32 * 32, 388, 25, 21, *v, 7)
        }
        for (i, n) in [r, g, b, s.brightness, s.speed].into_iter().enumerate() {
            let y = 430 + i as i32 * 30;
            let len = n as i32 * 156 / if i < 3 { 255 } else { 100 };
            c.text(
                794,
                y - 9,
                13,
                DIM,
                ["Red", "Green", "Blue", "Brightness", "Speed"][i],
            );
            c.rect(874, y - 3, 156, 6, TILE, 6);
            c.rect(
                874,
                y - 3,
                len,
                6,
                [0xff5464, 0x5fee94, 0x669aff, ACC, ACC][i],
                6,
            );
            c.rect(868 + len, y - 6, 12, 12, WHITE, 12);
            c.text(1042, y - 9, 13, WHITE, &n.to_string())
        }
        c.text(
            795,
            583,
            14,
            if self.saved { DIM } else { 0xff7777 },
            if self.saved {
                "v0.3.0   ·   Auto save"
            } else {
                "Save failed"
            },
        );
        c.button(
            946,
            575,
            122,
            34,
            if s.reverse {
                "← Reverse"
            } else {
                "Forward →"
            },
            false,
        );
    }
}
fn order(maps: &[Layout; 3], selected: Option<(usize, usize)>) -> Vec<(usize, usize)> {
    let mut a = vec![];
    for v in [1, 2, 0] {
        for j in (0..maps[v].len()).rev() {
            a.push((v, j))
        }
    }
    a.sort_by_key(|&(v, j)| (maps[v][j].kind == 2, Some((v, j)) == selected));
    a
}
impl Canvas {
    unsafe fn button(&self, x: i32, y: i32, w: i32, h: i32, title: &str, on: bool) {
        self.rect(x, y, w, h, if on { ACC } else { TILE }, 9);
        let mut dim = [0i32; 2];
        let label = wide(title);
        let f = CreateFontW(
            -14,
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            1,
            0,
            0,
            5,
            0,
            wide("Segoe UI").as_ptr(),
        );
        let old = SelectObject(self.0, f);
        GetTextExtentPoint32W(self.0, label.as_ptr(), label.len() as i32 - 1, &mut dim);
        SelectObject(self.0, old);
        DeleteObject(f);
        self.text(
            x + (w - dim[0]) / 2,
            y + (h - dim[1]) / 2,
            14,
            if on { BG } else { WHITE },
            title,
        )
    }
}
fn demo() -> [Layout; 3] {
    let mut c = chroma().as_ref().clone();
    c.truncate(3);
    [
        c.into(),
        vec![Map::new("LED strip".into(), 0, 58)].into(),
        vec![Map::new("Accent strip".into(), 0, 16)].into(),
    ]
}
#[cfg(windows)]
fn updates() {
    use std::os::windows::process::CommandExt;
    let exe = std::env::current_exe().unwrap();
    let _ = std::process::Command::new(
        std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap())
            .join("System32/WindowsPowerShell/v1.0/powershell.exe"),
    )
    .args([
        "-NoProfile",
        "-NonInteractive",
        "-STA",
        "-Command",
        "& ([scriptblock]::Create($env:XXII_UPDATE))",
    ])
    .env("XXII_UPDATE", include_str!("update.ps1"))
    .env("XXII_APP", exe)
    .env("XXII_PID", std::process::id().to_string())
    .creation_flags(0x08000000)
    .spawn();
}
#[cfg(not(windows))]
fn updates() {}
#[derive(Debug, Clone, Copy)]
struct View {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}
impl View {
    fn fit(width: i32, height: i32) -> Self {
        let scale = (width as f64 / W as f64).min(height as f64 / HEIGHT as f64);
        let w = ((W as f64 * scale).round() as i32).max(1);
        let h = ((HEIGHT as f64 * scale).round() as i32).max(1);
        Self {
            x: (width - w) / 2,
            y: (height - h) / 2,
            w,
            h,
        }
    }
    fn point(self, x: i32, y: i32) -> (i32, i32) {
        (
            ((x - self.x) * W).div_euclid(self.w),
            ((y - self.y) * HEIGHT).div_euclid(self.h),
        )
    }
}
unsafe fn bounds(h: H) -> (i32, i32) {
    let mut r = Rect(0, 0, 0, 0);
    GetClientRect(h, &mut r);
    (r.2.max(1), r.3.max(1))
}
unsafe extern "system" fn proc(h: H, m: u32, w: H, l: isize) -> isize {
    match m {
        36 => {
            let mm = l as *mut i32;
            *mm.add(6) = 815;
            *mm.add(7) = 520;
            0
        }
        5 => {
            InvalidateRect(h, 0, 0);
            0
        }
        2 => {
            PostQuitMessage(0);
            0
        }
        20 => 1,
        275 => {
            if IsIconic(h) == 0 {
                InvalidateRect(h, 0, 0);
            }
            0
        }
        513 | 512 if m == 513 || w & 1 != 0 => {
            if m == 513 {
                SetCapture(h);
            }
            APP.with(|v| {
                if let Some(a) = v.borrow_mut().as_mut() {
                    let (width, height) = bounds(h);
                    let (x, y) =
                        View::fit(width, height).point(l as i16 as i32, (l >> 16) as i16 as i32);
                    a.click(x, y, m == 512)
                }
            });
            InvalidateRect(h, 0, 0);
            0
        }
        514 => {
            ReleaseCapture();
            APP.with(|v| {
                if let Some(a) = v.borrow_mut().as_mut() {
                    a.drag = None;
                    a.moving = None;
                    a.save()
                }
            });
            0
        }
        15 => {
            let mut p = [0usize; 16];
            let dc = BeginPaint(h, p.as_mut_ptr());
            let b = CreateCompatibleDC(dc);
            let (width, height) = bounds(h);
            let view = View::fit(width, height);
            let bm = CreateCompatibleBitmap(dc, width, height);
            let prev = SelectObject(b, bm);
            SelectObject(b, GetStockObject(8));
            SetBkMode(b, 1);
            Canvas(b).rect(0, 0, width, height, BG, 0);
            SetMapMode(b, 8);
            SetWindowExtEx(b, W, HEIGHT, 0);
            SetViewportExtEx(b, view.w, view.h, 0);
            SetViewportOrgEx(b, view.x, view.y, 0);
            APP.with(|v| {
                if let Some(a) = v.borrow().as_ref() {
                    a.draw(Canvas(b))
                }
            });
            SetMapMode(b, 1);
            SetViewportOrgEx(b, 0, 0, 0);
            BitBlt(dc, 0, 0, width, height, b, 0, 0, 0xcc0020);
            SelectObject(b, prev);
            DeleteObject(bm);
            DeleteDC(b);
            EndPaint(h, p.as_mut_ptr());
            0
        }
        _ => DefWindowProcW(h, m, w, l),
    }
}
pub unsafe fn run() {
    let clock = Instant::now();
    let hub = Shared::default();
    let mut file = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default());
    file.push("XXII-ARGB");
    let _ = fs::create_dir_all(&file);
    file.push("scenes.txt");
    let mut a = App {
        hub: hub.clone(),
        clock,
        file,
        profiles: [Scene::default(); 3],
        slot: 0,
        drag: None,
        saved: true,
        selected: None,
        moving: None,
        demo: demo(),
    };
    a.profiles[1].mode = 1;
    a.profiles[2].mode = 4;
    a.profiles[2].rgb = [255, 27, 56];
    {
        let mut h = hub.lock().unwrap();
        h.enabled = [true; 3];
        if let Ok(txt) = fs::read_to_string(&a.file) {
            let mut lines = txt.lines();
            let vals: Vec<_> = lines.next().unwrap_or("").split_whitespace().collect();
            if vals.len() == 4 {
                a.slot = vals[0].parse::<usize>().unwrap_or(0).min(2);
                for i in 0..3 {
                    h.enabled[i] = vals[i + 1] == "1";
                    if let Some(p) = lines.next().and_then(Scene::parse) {
                        a.profiles[i] = p
                    }
                }
            }
            for l in lines {
                if let Some(t) = l.strip_prefix("type ") {
                    if let Some((key, k)) = t.split_once(' ') {
                        if let Ok(k) = k.parse::<usize>() {
                            if k < TYPES.len() {
                                h.types.insert(key.into(), k);
                            }
                        }
                    }
                    continue;
                }
                let vals: Vec<i32> = l
                    .split_whitespace()
                    .filter_map(|k| k.parse().ok())
                    .collect();
                if let [v, j, x, y] = vals[..] {
                    if (0..3).contains(&v) && (0..1024).contains(&j) {
                        h.places.insert((v as usize, j as usize), (x, y));
                    }
                }
            }
        }
        h.scene = a.profiles[a.slot];
    }
    APP.with(|v| *v.borrow_mut() = Some(a));
    let name = wide("XXII ARGB Studio");
    let i = GetModuleHandleW(0);
    let class = Class {
        style: 0,
        proc,
        extra: 0,
        instance: i,
        icon: 0,
        cursor: LoadCursorW(0, 32512),
        bg: 0,
        menu: 0,
        name: name.as_ptr(),
    };
    RegisterClassW(&class);
    let style = 0xcf0000;
    let mut r = Rect(0, 0, W, HEIGHT);
    AdjustWindowRect(&mut r, style, 0);
    let width = (r.2 - r.0).min(GetSystemMetrics(0));
    let height = (r.3 - r.1).min(GetSystemMetrics(1) - 48);
    let h = CreateWindowExW(
        0,
        name.as_ptr(),
        name.as_ptr(),
        style,
        (GetSystemMetrics(0) - width) / 2,
        (GetSystemMetrics(1) - height).max(0) / 2,
        width,
        height,
        0,
        0,
        i,
        0,
    );
    if h == 0 {
        return;
    }
    DwmSetWindowAttribute(h, 20, &1, 4);
    ShowWindow(h, 1);
    SetTimer(h, 1, 45, 0);
    let jobs = [0, 1, 2].map(|n| worker(n, hub.clone(), clock));
    let mut message = [0usize; 8];
    while GetMessageW(message.as_mut_ptr(), 0, 0, 0) > 0 {
        DispatchMessageW(message.as_ptr());
    }
    APP.with(|v| v.borrow_mut().as_mut().unwrap().save());
    hub.lock().unwrap().quit = true;
    for j in jobs {
        let _ = j.join();
    }
}
#[test]
fn mouse_controls() {
    let mut a = App {
        hub: Shared::default(),
        clock: Instant::now(),
        profiles: [Scene::default(); 3],
        slot: 0,
        file: PathBuf::new(),
        drag: None,
        saved: true,
        selected: None,
        moving: None,
        demo: demo(),
    };
    a.click(800, 115, false);
    a.click(874, 520, false);
    a.click(1030, 520, true);
    a.click(34, 585, false);
    a.click(800, 32, false);
    {
        let h = a.hub.lock().unwrap();
        assert_eq!(h.scene.mode, 0);
        assert_eq!(h.scene.brightness, 100);
        assert!(h.enabled[0]);
        assert!(!h.scene.power)
    }
    a.click(350, 25, false);
    assert_eq!(a.slot, 1);
    a.click(251, 25, false);
    assert!(!a.hub.lock().unwrap().scene.power);
    a.click(100, 190, false);
    a.click(180, 240, true);
    assert_eq!(a.hub.lock().unwrap().places[&(0, 0)], (127, 142));
}

#[test]
fn resize_hits() {
    for (w, h) in [
        (815, 520),
        (1100, 650),
        (1920, 1080),
        (860, 1024),
        (2560, 1080),
    ] {
        let view = View::fit(w, h);
        assert!(view.x >= 0 && view.y >= 0 && view.w <= w && view.h <= h);
        for (x, y) in [(704, 94), (332, 94), (916, 521), (56, 582)] {
            let (u, v) = view.point(
                view.x + (x * view.w + W / 2) / W,
                view.y + (y * view.h + HEIGHT / 2) / HEIGHT,
            );
            assert!((x - u).abs() <= 2 && (y - v).abs() <= 2)
        }
    }
}
#[test]
fn selection_test() {
    let mut a = App {
        hub: Shared::default(),
        clock: Instant::now(),
        file: PathBuf::new(),
        profiles: [Scene::default(); 3],
        slot: 0,
        drag: None,
        saved: true,
        selected: None,
        moving: None,
        demo: demo(),
    };
    let mut m = Map::new("LEDs".into(), 0, 12);
    m.assign_id(1, 0);
    a.hub.lock().unwrap().maps[1] = vec![m.clone(), Map::new("other".into(), 0, 6)].into();
    a.click(65, 90, false);
    a.click(332, 94, false);
    a.click(704, 94, false);
    {
        let h = a.hub.lock().unwrap();
        let fan = &h.maps[1][0];
        assert_eq!(fan.choice, 1);
        assert_ne!(fan.pts, m.pts);
        assert_eq!(fan.pts.len(), 12);
        assert_eq!(h.types[&m.key], 1);
        let t = fan.flash.unwrap();
        let s = Scene {
            power: false,
            ..Scene::default()
        };
        assert_eq!(h.maps[1][1].sample(s, t, 0, (0, 0)), [0; 3]);
        for i in 0..3 {
            assert_eq!(fan.sample(s, t + i as f32 + 0.1, 0, (0, 0)), [165; 3]);
            assert_eq!(fan.sample(s, t + i as f32 + 0.7, 0, (0, 0)), [0; 3]);
        }
        assert_eq!(fan.sample(s, t + 3.1, 0, (0, 0)), [0; 3]);
    }
    a.click(704, 94, false);
    a.click(267, 94, false);
    let h = a.hub.lock().unwrap();
    assert!(h.maps[1][0].flash.is_none());
    assert_eq!(h.maps[1][0].pts, m.pts);
    assert!(h.types.is_empty());
}

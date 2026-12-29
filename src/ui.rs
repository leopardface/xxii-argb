#[path = "editor.rs"]
mod editor;
#[path = "ports.rs"]
mod ports;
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
    fn SetProcessDPIAware() -> i32;
    fn ScreenToClient(h: H, p: &mut [i32; 2]) -> i32;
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
    fn LoadIconW(i: H, id: H) -> H;
    fn DrawIconEx(dc: H, x: i32, y: i32, icon: H, w: i32, h: i32, frame: u32, brush: H, flags: u32) -> i32;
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
    fn SaveDC(h: H) -> i32;
    fn RestoreDC(h: H, s: i32) -> i32;
    fn IntersectClipRect(h: H, x: i32, y: i32, r: i32, b: i32) -> i32;
    fn SetWindowOrgEx(h: H, x: i32, y: i32, o: H) -> i32;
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
const SIDE: i32 = 164;
const SHELL_W: i32 = W + SIDE;
const HEIGHT: i32 = 650;
const WHITE: u32 = 0xf3f3fc;
const DIM: u32 = 0xa2a6bb;
const BG: u32 = 0x101013;
const PANEL: u32 = 0x19191d;
const TILE: u32 = 0x29292e;
const ACC: u32 = 0xff4055;
fn color(c: u32) -> u32 {
    c.swap_bytes() >> 8
}
#[derive(Clone, Copy)]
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
fn grid_point(z: i32, x: i32, y: i32) -> (i32, i32) {
    (18 + (x - 18) * 100 / z, 122 + (y - 122) * 100 / z)
}
struct App {
    page: usize,
    zoom: i32,
    ports: Option<usb::Config>,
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
        s += &format!("zoom {}\n", self.zoom);
        s += &h.usb.encode();
        for (key, parts) in &h.splits {
            s += &encode(key, parts)
        }
        for (key, k) in &h.types {
            s += &format!("type {key} {k}\n")
        }
        for ((v, j), (x, y)) in &h.places {
            s += &format!("{v} {j} {x} {y}\n")
        }
        self.saved = fs::write(&self.file, s).is_ok();
    }
    fn deck_poll(&mut self) {
        let dir = self.file.with_file_name("deck-commands");
        let _ = fs::create_dir_all(&dir);
        let mut files: Vec<_> = match fs::read_dir(&dir) {
            Ok(v) => v
                .filter_map(Result::ok)
                .map(|e| e.path())
                .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("cmd"))
                .collect(),
            Err(_) => return,
        };
        files.sort();
        for path in files.into_iter().take(32) {
            let Ok(cmd) = fs::read_to_string(&path) else {
                continue;
            };
            if fs::remove_file(&path).is_err() {
                continue;
            }
            {
                let mut h = self.hub.lock().unwrap();
                match cmd.trim() {
                    "profile1" | "profile2" | "profile3" => {
                        let i = (cmd.trim().as_bytes()[7] - b'1') as usize;
                        self.profiles[self.slot] = h.scene;
                        self.slot = i;
                        h.scene = self.profiles[i];
                    }
                    "on" => h.scene.power = true,
                    "off" => h.scene.power = false,
                    "toggle" => h.scene.power = !h.scene.power,
                    _ => continue,
                }
                h.edit = None;
                for list in h.maps.iter_mut() {
                    for m in std::sync::Arc::make_mut(list) {
                        m.flash = None;
                        for d in &mut m.children {
                            d.flash = None;
                        }
                    }
                }
            }
            self.save();
        }
        let power = self.hub.lock().unwrap().scene.power;
        let state = format!("{} {}", self.slot + 1, power as u8);
        let path = self.file.with_file_name("deck-state.txt");
        if fs::read_to_string(&path).ok().as_deref() != Some(state.as_str()) {
            let _ = fs::write(path, state);
        }
    }
    fn shell_click(&mut self, x: i32, y: i32, drag: bool) {
        if x < 0 {
            if !drag && self.ports.is_none() && self.hub.lock().unwrap().edit.is_none() {
                if (76..316).contains(&y) {
                    self.page = ((y - 76) / 40) as usize;
                } else if (476..516).contains(&y) {
                    self.click(800, 32, false);
                } else if (550..590).contains(&y) {
                    self.page = 6;
                }
            }
            return;
        }
        let modal = self.ports.is_some() || self.hub.lock().unwrap().edit.is_some();
        if modal || self.page == 1 || y < 60 {
            self.click(x, y, drag);
            return;
        }
        match self.page {
            0 if !drag && (100..150).contains(&y) => self.page = 1,
            2 if x >= 781 && y < 634 => self.click(x, y, drag),
            3 if (569..634).contains(&y) && x < 773 => self.click(x, y, drag),
            4 if !drag && (120..180).contains(&y) => {
                for i in 0..3 {
                    if (30 + i * 220..230 + i * 220).contains(&x) {
                        self.click(250 + i * 91, 32, false);
                    }
                }
            }
            6 if !drag && (100..145).contains(&y) => self.click(950, 32, false),
            6 if !drag && (160..205).contains(&y) => self.click(150, 585, false),
            _ => {}
        }
    }
    unsafe fn shell_draw(&self, c: Canvas) {
        self.draw(c);
        let modal = self.ports.is_some() || self.hub.lock().unwrap().edit.is_some();
        if !modal && self.page != 1 {
            if self.page == 2 {
                c.rect(0, 60, 780, 590, BG, 0);
            } else if self.page == 3 {
                c.rect(0, 60, W, 505, BG, 0);
                c.rect(775, 565, 325, 85, BG, 0);
            } else {
                c.rect(0, 60, W, 590, BG, 0);
            }
            let headings = [
                "Home",
                "Layout",
                "Effects",
                "Devices",
                "Profiles",
                "Stream Deck",
                "Settings",
            ];
            c.text(30, 75, 24, WHITE, headings[self.page]);
            match self.page {
                0 => {
                    c.button(30, 110, 240, 36, "Open lighting layout", true);
                    c.text(
                        30,
                        170,
                        16,
                        DIM,
                        "Arrange devices and preview your lighting in Layout.",
                    );
                }
                2 => {
                    c.text(
                        30,
                        120,
                        17,
                        DIM,
                        "Choose an effect, colour, brightness and speed on the right.",
                    );
                }
                3 => {
                    c.text(
                        30,
                        120,
                        17,
                        DIM,
                        "Enable vendor integrations or configure Razer USB below.",
                    );
                }
                4 => {
                    for i in 0..3 {
                        c.button(
                            30 + i * 220,
                            120,
                            200,
                            60,
                            &format!("Profile {}", i + 1),
                            self.slot == i as usize,
                        );
                    }
                }
                5 => {
                    c.text(
                        30,
                        125,
                        17,
                        WHITE,
                        "Install the bundled plugin using streamdeck\\Install.cmd",
                    );
                    c.text(
                        30,
                        165,
                        16,
                        DIM,
                        "Available actions: profiles 1–3, lights on, off and toggle.",
                    );
                }
                6 => {
                    c.button(30, 100, 260, 45, "Check for updates", false);
                    c.button(30, 160, 260, 45, "Razer USB settings", false);
                }
                _ => {}
            }
        }
        c.rect(-SIDE, 0, SIDE, HEIGHT, 0x121215, 0);
        #[cfg(windows)]
        {
            let logo = LoadIconW(GetModuleHandleW(0), super::APP_ICON as H);
            DrawIconEx(c.0, -SIDE + 10, 14, logo, 44, 44, 0, 0, 3);
        }
        c.text(-SIDE + 61, 17, 17, WHITE, "XXII ARGB");
        c.text(-SIDE + 61, 40, 12, DIM, "STUDIO");
        for (i, label) in [
            "Home",
            "Layout",
            "Effects",
            "Devices",
            "Profiles",
            "Stream Deck",
        ]
        .iter()
        .enumerate()
        {
            let y = 76 + i as i32 * 40;
            c.rect(
                -SIDE + 8,
                y,
                148,
                34,
                if self.page == i { 0x39191f } else { 0x19191d },
                7,
            );
            c.text(
                -SIDE + 20,
                y + 8,
                15,
                if self.page == i { ACC } else { WHITE },
                label,
            );
        }
        let power = self.hub.lock().unwrap().scene.power;
        c.button(
            -SIDE + 8,
            476,
            148,
            34,
            if power { "Lights on" } else { "Lights off" },
            power,
        );
        c.button(-SIDE + 8, 550, 148, 34, "Settings", self.page == 6);
        c.text(-SIDE + 15, 610, 13, DIM, "v0.10.0 beta 1");
    }
    fn click(&mut self, x: i32, y: i32, drag: bool) {
        let hit = |a, b, w, h| x >= a && x < a + w && y >= b && y < b + h;
        let mut h = self.hub.lock().unwrap();
        if let Some(mut cfg) = self.ports {
            if !drag {
                match cfg.controls(x, y, h.detected.unwrap_or_default()) {
                    1 => {
                        h.usb = cfg;
                        h.enabled[0] = true;
                        h.rev = h.rev.wrapping_add(1);
                        self.ports = None;
                        self.selected = None;
                    }
                    2 => self.ports = None,
                    _ => self.ports = Some(cfg),
                }
            }
            return;
        }
        if let Some(mut edit) = h.edit.take() {
            let action = edit.click_panel(x, y, drag);
            if action == 0 {
                h.edit = Some(edit)
            } else if action != 2 {
                let maps = if edit.demo {
                    &mut self.demo
                } else {
                    &mut h.maps
                };
                if let Some(m) = std::sync::Arc::make_mut(&mut maps[edit.v])
                    .get_mut(edit.j)
                    .filter(|m| m.key == edit.key)
                {
                    if action == 3 {
                        m.apply(&[]);
                        self.selected = Some((edit.v, edit.j));
                        if !edit.demo {
                            h.splits.remove(&edit.key);
                        }
                    } else {
                        m.apply(&edit.parts);
                        self.selected = Some((edit.v, split_id(edit.j, edit.at)));
                        if !edit.demo {
                            h.splits.insert(edit.key, edit.parts);
                        }
                    }
                }
            }
            return;
        }
        let mut s = h.scene;
        if !drag {
            self.drag = None;
            self.moving = None;
            if hit(121, 573, 86, 28) {
                self.ports = Some(h.usb);
                return;
            }
            if hit(111, 16, 119, 34) {
                self.zoom = if x < 146 {
                    (self.zoom - 10).max(40)
                } else if x >= 196 {
                    (self.zoom + 10).min(100)
                } else {
                    100
                };
                return;
            }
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
                        m.flash = None;
                        for d in &mut m.children {
                            d.flash = None
                        }
                    }
                }
            }
            if hit(903, 16, 179, 34) {
                updates()
            }
            if hit(946, 575, 122, 34) {
                s.reverse = !s.reverse
            }
            for i in 0..MODES.len() as i32 {
                if hit(793 + i % 3 * 96, 103 + i / 3 * 26, 90, 23) {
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
                    let keys = keys(layouts);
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
                    if let Some(m) = lookup(layouts, v, j) {
                        if hit(258, 77, 162, 34) {
                            let edit = Edit::new(v, j, &layouts[v][parent(j)], demo);
                            for list in layouts.iter_mut() {
                                for d in std::sync::Arc::make_mut(list) {
                                    d.flash = None;
                                    for item in &mut d.children {
                                        item.flash = None
                                    }
                                }
                            }
                            h.edit = Some(edit);
                            return;
                        }
                        if hit(648, 77, 112, 34) {
                            let t = self.clock.elapsed().as_secs_f32();
                            let stop = m.flashing(t);
                            for list in layouts.iter_mut() {
                                for d in std::sync::Arc::make_mut(list) {
                                    d.flash = None;
                                    for item in &mut d.children {
                                        item.flash = None
                                    }
                                }
                            }
                            let root = &mut std::sync::Arc::make_mut(&mut layouts[v])[parent(j)];
                            let selected = if let Some(i) = child(j) {
                                &mut root.children[i]
                            } else {
                                root
                            };
                            if !stop {
                                selected.flash = Some(t)
                            }
                        } else if hit(430, 77, 146, 34) && child(j).is_some() {
                            let root = &mut std::sync::Arc::make_mut(&mut layouts[v])[parent(j)];
                            let mut parts = root.parts();
                            let p = &mut parts[child(j).unwrap()];
                            p.turn = (p.turn + 1) % 4;
                            root.apply(&parts);
                            let key = root.key.clone();
                            if !demo {
                                h.splits.insert(key, parts);
                            }
                        }
                    }
                }
            }
            if hit(19, 122, 754, 434) {
                let (x, y) = grid_point(self.zoom, x, y);
                let hit = |a, b, w, h| x >= a && x < a + w && y >= b && y < b + h;
                let maps = self.visible(&h.maps);
                for (v, j) in order(&maps, self.selected).into_iter().rev() {
                    let m = lookup(&maps, v, j).unwrap();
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
            let (x, y) = grid_point(self.zoom, x, y);
            let (w, hh) = lookup(&self.visible(&h.maps), v, j)
                .map(Map::size)
                .unwrap_or((0, 0));
            let pos = (
                (x - dx).clamp(12, 75400 / self.zoom - w - 12),
                (y - dy).clamp(79, 56 + 43400 / self.zoom - hh - 12),
            );
            if let Some(i) = child(j) {
                let demo = h.maps.iter().all(|l| l.is_empty());
                let maps = if demo { &mut self.demo } else { &mut h.maps };
                if let Some(m) = std::sync::Arc::make_mut(&mut maps[v]).get_mut(parent(j)) {
                    if let Some(d) = m.children.get_mut(i) {
                        d.part.as_mut().unwrap().xy = pos;
                    }
                    let key = m.key.clone();
                    let parts = m.parts();
                    if !demo {
                        h.splits.insert(key, parts);
                    }
                }
            } else {
                h.places.insert((v, j), pos);
            }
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
        if let Some(cfg) = self.ports {
            let h = self.hub.lock().unwrap();
            cfg.draw_ports(c, h.detected, &h.status[0].1);
            return;
        }
        if let Some(edit) = {
            let h = self.hub.lock().unwrap();
            h.edit.clone()
        } {
            edit.panel(c);
            return;
        }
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
        c.button(111, 16, 32, 34, "−", false);
        c.button(146, 16, 48, 34, &format!("{}%", self.zoom), false);
        c.button(197, 16, 33, 34, "+", false);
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
        c.rect(18, 66, 754, 490, 0x17171b, 14);
        let saved = SaveDC(c.0);
        IntersectClipRect(c.0, 18, 122, 772, 556);
        let z = self.zoom;
        SetWindowExtEx(c.0, SHELL_W * 100 / z, HEIGHT * 100 / z, 0);
        SetWindowOrgEx(c.0, 18 - (SIDE + 18) * 100 / z, 122 - 12200 / z, 0);
        for i in 1..(3800 / z + 2) {
            c.rect(
                18 + i * 20,
                67,
                1,
                1250,
                if i % 5 == 0 { 0x39393f } else { 0x252529 },
                0,
            )
        }
        for i in 1..(2500 / z + 2) {
            c.rect(
                19,
                66 + i * 20,
                1900,
                1,
                if i % 5 == 0 { 0x39393f } else { 0x252529 },
                0,
            )
        }
        if demo && maps[0].iter().any(|m| m.name == "ROG Strix 4070 Ti") {
            c.rect(45, 132, 600, 423, 0x45454b, 12);
            c.rect(49, 136, 592, 415, 0x1b1b20, 10);
            c.text(57, 532, 13, DIM, "CORSAIR 4000D - schematic");
        }
        for (v, j) in order(&maps, self.selected) {
            let map = lookup(&maps, v, j).unwrap();
            let origin = map.pos(v, j, &places);
            let (x, y) = (18 + origin.0, 66 + origin.1);
            let (w, h) = map.size();
            let selected = self.selected == Some((v, j));
            let accent = if selected { ACC } else { 0x59616a };
            let title = if demo {
                format!("Demo   /   {}", map.name)
            } else if v == 0 && !maps[v][parent(j)].key.starts_with("usb-") {
                format!("Chroma   /   {}", map.name)
            } else {
                format!(
                    "{}  ·  {} LEDs",
                    map.name.chars().take(23).collect::<String>(),
                    map.pts.len()
                )
            };
            let title = if w == 30 {
                format!("#{}", child(j).unwrap_or(0) + 1)
            } else if w < 150 {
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
                2 | 8 | 256 | 2004 | 2005 => 120,
                4 => 24,
                _ => 12,
            };
            c.rect(x - 1, y - 1, w + 2, h + 2, accent, round);
            c.rect(x, y, w, h, 0x0b0d10, round);
            if map.kind == 2005 {
                c.rect(x + 20, y + 20, 76, 76, 0x20272b, 76);
                c.text(x + 37, y + 48, 15, WHITE, "PUMP")
            }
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
                c.rect(x + 20, y - 6, 44, 14, 0x101013, 6)
            }
            if map.kind == 1 {
                c.rect(x + 6, y + 142, w - 12, h - 148, 0x17191c, 12);
                c.text(x + w / 2 - 40, y + 174, 12, DIM, "WRIST REST");
                c.rect(x + 4, y + h - 5, w - 8, 2, 0x414148, 1)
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
                        let py = y + 15 + (vv * 105.) as i32;
                        let mut kw = 17;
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
                                kw = 112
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
                c.rect(x + w / 2, y + 3, 2, 36, 0x33383d, 0);
                c.rect(x + w / 2 - 5, y + 11, 10, 20, 0x4c545a, 9);
                c.rect(x + w / 2 - 3, y + 13, 6, 16, 0x131619, 6);
                let [r, g, b] = map.sample(s, t, map.pts.len() / 2, origin);
                c.rect(
                    x + w / 2 - 9,
                    y + h - 38,
                    18,
                    16,
                    u32::from_be_bytes([0, r, g, b]),
                    16,
                );
                c.rect(x + w / 2 - 5, y + h - 35, 10, 9, 0x101316, 10)
            }
        }
        RestoreDC(c.0, saved);
        c.rect(20, 68, 750, 52, 0x1c1c21, 9);
        c.button(25, 77, 25, 34, "‹", false);
        c.button(53, 77, 25, 34, "›", false);
        if let Some((v, m, direct)) = self.selected.and_then(|(v, j)| {
            lookup(&maps, v, j).map(|m| (v, m, maps[v][parent(j)].key.starts_with("usb-")))
        }) {
            let group = if direct {
                "Razer USB"
            } else if demo {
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
                    if demo || v == 0 && !direct {
                        "pts"
                    } else {
                        "LEDs"
                    }
                ),
            );
            c.button(258, 77, 162, 34, "Edit / split LEDs", false);
            if let Some(p) = m.part {
                c.button(
                    430,
                    77,
                    146,
                    34,
                    &format!("Rotate    {}°", p.turn * 90),
                    false,
                )
            } else {
                c.text(447, 86, 13, DIM, "Original layout")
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
                ["Razer", "ASUS Aura", "Corsair iCUE"][i],
            );
            if i == 0 {
                c.button(121, 573, 86, 28, "Razer USB", false)
            }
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
        c.text(1000, 79, 13, ACC, "30 presets");
        for (i, name) in MODES.iter().enumerate() {
            let n = i as i32;
            c.button(
                793 + n % 3 * 96,
                103 + n / 3 * 26,
                90,
                23,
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
                "v0.10.0 beta 1   ·   Auto save"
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
    let mut a = keys(maps);
    a.sort_by_key(|&(v, j)| {
        (
            lookup(maps, v, j).unwrap().kind == 2,
            Some((v, j)) == selected,
        )
    });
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
        self.text(x + (w - dim[0]) / 2, y + (h - dim[1]) / 2, 14, WHITE, title)
    }
}
fn pc_demo() -> [Layout; 3] {
    let maps = [
        ("Front fan 1", 2003, 16),
        ("Front fan 2", 2003, 16),
        ("Front fan 3", 2003, 16),
        ("Top fan", 2003, 16),
        ("Rear fan", 2003, 16),
        ("CPU pump", 2005, 18),
        ("RAM 1", 2001, 10),
        ("RAM 2", 2001, 10),
        ("RAM 3", 2001, 10),
        ("RAM 4", 2001, 10),
        ("ROG Strix 4070 Ti", 2006, 16),
    ]
    .into_iter()
    .map(|(n, k, c)| Map::new(n.into(), k, c))
    .collect::<Vec<_>>();
    [maps.into(), Vec::new().into(), Vec::new().into()]
}
#[cfg(test)]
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
pub(crate) fn updates() {
    check_updates("stable", None);
}
#[cfg(windows)]
pub(crate) fn check_updates(
    channel: &str,
    studio: Option<tao::event_loop::EventLoopProxy<String>>,
) {
    use std::io::{BufRead, BufReader};
    use std::os::windows::process::CommandExt;
    use std::process::{Command, Stdio};
    let exe = std::env::current_exe().unwrap();
    let mut command = Command::new(
        std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap())
            .join("System32/WindowsPowerShell/v1.0/powershell.exe"),
    );
    command.args([
        "-NoProfile",
        "-NonInteractive",
        "-STA",
        "-Command",
        "& ([scriptblock]::Create($env:XXII_UPDATE))",
    ])
    .env("XXII_UPDATE", include_str!("update.ps1"))
    .env("XXII_CHANNEL", channel)
    .env("XXII_APP", exe)
    .env("XXII_PID", std::process::id().to_string())
    .env("XXII_STUDIO", if studio.is_some() { "1" } else { "0" })
    .creation_flags(0x08000000);
    if studio.is_some() {
        command.stdout(Stdio::piped());
    }
    if let Ok(mut child) = command.spawn() {
        std::thread::spawn(move || {
            // A normal window close can hide Studio. The updater requests a
            // graceful exit through its own pipe after approval and verification.
            if let (Some(proxy), Some(out)) = (studio, child.stdout.take()) {
                for line in BufReader::new(out).lines().map_while(Result::ok) {
                    if line.trim() == "XXII_READY_TO_RESTART" {
                        let _ = proxy.send_event(r#"{"cmd":"quit"}"#.to_string());
                        break;
                    }
                }
            }
            let _ = child.wait();
        });
    }
}
#[cfg(not(windows))]
pub(crate) fn updates() {}
#[derive(Debug, Clone, Copy)]
struct View {
    x: i32,
    y: i32,
    w: i32,
    h: i32,
}
impl View {
    fn fit(width: i32, height: i32) -> Self {
        // Use the entire client area, with the same transform for painting and input.
        let w = width.max(1);
        let h = height.max(1);
        Self {
            x: (width - w) / 2,
            y: (height - h) / 2,
            w,
            h,
        }
    }
    fn point(self, x: i32, y: i32) -> (i32, i32) {
        (
            ((x - self.x) * SHELL_W).div_euclid(self.w) - SIDE,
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
            *mm.add(6) = 1000;
            *mm.add(7) = 600;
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
            APP.with(|v| {
                if let Some(a) = v.borrow_mut().as_mut() {
                    a.deck_poll();
                }
            });
            if IsIconic(h) == 0 {
                InvalidateRect(h, 0, 0);
            }
            0
        }
        522 => {
            let mut p = [l as i16 as i32, (l >> 16) as i16 as i32];
            ScreenToClient(h, &mut p);
            let (width, height) = bounds(h);
            let (x, y) = View::fit(width, height).point(p[0], p[1]);
            if (18..772).contains(&x) && (122..556).contains(&y) {
                APP.with(|v| {
                    if let Some(a) = v.borrow_mut().as_mut() {
                        if a.page == 1
                            && a.ports.is_none()
                            && a.hub.lock().unwrap().edit.is_none()
                            && a.moving.is_none()
                        {
                            a.zoom =
                                (a.zoom + 10 * ((w >> 16) as i16).signum() as i32).clamp(40, 100);
                            a.save();
                        }
                    }
                });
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
                    a.shell_click(x, y, m == 512)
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
            SetWindowExtEx(b, SHELL_W, HEIGHT, 0);
            SetWindowOrgEx(b, -SIDE, 0, 0);
            SetViewportExtEx(b, view.w, view.h, 0);
            SetViewportOrgEx(b, view.x, view.y, 0);
            APP.with(|v| {
                if let Some(a) = v.borrow().as_ref() {
                    a.shell_draw(Canvas(b))
                }
            });
            SetMapMode(b, 1);
            SetWindowOrgEx(b, 0, 0, 0);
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
    SetProcessDPIAware();
    let preview = std::env::args().any(|a| a == "--preview");
    let clock = Instant::now();
    let hub = Shared::default();
    let mut file = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default());
    file.push(if preview {
        "XXII-ARGB-Preview"
    } else {
        "XXII-ARGB"
    });
    let _ = fs::create_dir_all(&file);
    file.push("scenes.txt");
    let mut a = App {
        page: 1,
        hub: hub.clone(),
        clock,
        file,
        profiles: [Scene::default(); 3],
        slot: 0,
        drag: None,
        saved: true,
        selected: None,
        moving: None,
        demo: pc_demo(),
        zoom: 100,
        ports: None,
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
                if let Some(n) = l.strip_prefix("zoom ") {
                    a.zoom = n.parse::<i32>().unwrap_or(100).clamp(40, 100);
                    continue;
                }
                if let Some(cfg) = usb::Config::parse(l) {
                    h.usb = cfg;
                    continue;
                }
                if let Some((key, parts)) = decode(l) {
                    h.splits.insert(key, parts);
                    continue;
                }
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
        if preview {
            for (j, pos) in [
                (480, 80),
                (480, 215),
                (480, 350),
                (65, 80),
                (200, 80),
                (65, 220),
                (200, 220),
                (235, 220),
                (270, 220),
                (305, 220),
                (65, 370),
            ]
            .into_iter()
            .enumerate()
            {
                h.places.entry((0, j)).or_insert(pos);
            }
        }
        h.scene = a.profiles[a.slot];
    }
    APP.with(|v| *v.borrow_mut() = Some(a));
    let name = wide(if preview {
        "XXII ARGB Studio - Offline PC Preview"
    } else {
        "XXII ARGB Studio"
    });
    let i = GetModuleHandleW(0);
    let class = Class {
        style: 0,
        proc,
        extra: 0,
        instance: i,
        icon: LoadIconW(i, super::APP_ICON as H),
        cursor: LoadCursorW(0, 32512),
        bg: 0,
        menu: 0,
        name: name.as_ptr(),
    };
    RegisterClassW(&class);
    let style = 0xcf0000;
    let mut r = Rect(0, 0, SHELL_W, HEIGHT);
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
    let jobs: Vec<_> = if preview {
        Vec::new()
    } else {
        (0..3).map(|n| worker(n, hub.clone(), clock)).collect()
    };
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
        page: 1,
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
        zoom: 100,
        ports: None,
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
                view.x + ((x + SIDE) * view.w + SHELL_W / 2) / SHELL_W,
                view.y + (y * view.h + HEIGHT / 2) / HEIGHT,
            );
            assert!((x - u).abs() <= 2 && (y - v).abs() <= 2)
        }
    }
}
#[test]
fn selection_test() {
    let mut a = App {
        page: 1,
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
        zoom: 100,
        ports: None,
    };
    let mut m = Map::new("LEDs".into(), 0, 12);
    m.assign_id(1, 0);
    a.hub.lock().unwrap().maps[1] = vec![m.clone(), Map::new("other".into(), 0, 6)].into();
    a.click(65, 90, false);
    a.click(332, 94, false);
    a.click(506, 170, false);
    a.click(935, 220, false);
    a.click(990, 600, false);
    a.click(704, 94, false);
    {
        let h = a.hub.lock().unwrap();
        let fan = &h.maps[1][0].children[0];
        assert_eq!(fan.part.unwrap().kind, 0);
        assert_ne!(fan.pts, m.pts);
        assert_eq!(fan.pts.len(), 12);
        assert_eq!(h.splits[&m.key][0].kind, 0);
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
    a.click(70, 590, false);
    let h = a.hub.lock().unwrap();
    assert!(h.maps[1][0].flash.is_none());
    assert_eq!(h.maps[1][0].pts, m.pts);
    assert!(h.types.is_empty());
}
#[test]
fn split_apply_cancel_and_restore() {
    let mut a = App {
        page: 1,
        hub: Shared::default(),
        clock: Instant::now(),
        file: PathBuf::new(),
        profiles: [Scene::default(); 3],
        slot: 0,
        drag: None,
        saved: true,
        selected: Some((1, 0)),
        moving: None,
        demo: demo(),
        zoom: 100,
        ports: None,
    };
    let mut m = Map::new("header".into(), 0, 32);
    m.assign_id(1, 0);
    a.hub.lock().unwrap().maps[1] = vec![m].into();
    for (x, y) in [(322, 93), (260, 139), (880, 593)] {
        a.click(x, y, false)
    }
    {
        let h = a.hub.lock().unwrap();
        assert!(h.edit.is_none());
        assert!(h.maps[1][0].children.is_empty())
    }
    for (x, y) in [(322, 93), (260, 139), (990, 593), (490, 95)] {
        a.click(x, y, false)
    }
    {
        let h = a.hub.lock().unwrap();
        assert_eq!(h.maps[1][0].children.len(), 4);
        assert_eq!(h.maps[1][0].children[0].part.unwrap().turn, 1)
    }
    a.click(305, 92, false);
    a.click(66, 595, false);
    let h = a.hub.lock().unwrap();
    assert!(h.splits.is_empty());
    assert!(h.maps[1][0].children.is_empty())
}

#[test]
fn zoom_and_port_controls() {
    let mut a = App {
        page: 1,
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
        zoom: 100,
        ports: None,
    };
    for _ in 0..8 {
        a.click(122, 30, false)
    }
    assert_eq!(a.zoom, 40);
    assert_eq!(grid_point(40, 58, 162), (118, 222));
    a.click(58, 162, false);
    assert_eq!(a.selected, Some((0, 0)));
    a.click(523, 310, true);
    assert!(a.hub.lock().unwrap().places[&(0, 0)].0 > 754);
    a.click(168, 25, false);
    assert_eq!(a.zoom, 100);
    a.click(140, 584, false);
    a.click(520, 170 + 58 * 4, false);
    a.click(950, 590, false);
    let h = a.hub.lock().unwrap();
    assert!(h.usb.direct);
    assert_eq!(h.usb.counts[4], Some(66));
    assert!(h.enabled[0])
}

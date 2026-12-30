#![windows_subsystem = "windows"]
#[cfg(any(windows,test))]
mod local_ai;
#[cfg(any(windows,test))]
mod designer;
#[cfg(windows)]
mod protected;
#[cfg(any(windows,test))]
mod addons;
#[cfg(windows)]
mod extra;
#[cfg(any(windows,test))]
mod classic_fx;
#[cfg(windows)]
mod worker;
#[cfg(any(windows,test))]
mod native_frame;
#[cfg(any(windows,test))]
mod motion;
#[cfg(any(windows,test))]
mod background;
#[cfg(windows)]
mod performance;
// Resource ID assigned to assets/xxii.ico in build.rs.
#[cfg(any(windows,test))]
const APP_ICON: u16 = 1;
#[cfg(any(windows, test))]
mod drivers;
#[cfg(any(windows,test))]
mod room;
#[cfg(any(windows,test))]
mod fps;
mod layout;
#[cfg(any(windows, test))]
mod spectrum;
#[cfg(windows)]
mod loopback;
mod parts;
mod usb;
use layout::*;
use parts::*;
#[cfg(windows)]
mod studio;
#[cfg(any(windows,test))]
mod tray_settings;
#[cfg(any(windows, test))]
mod ui;
#[cfg(windows)]
fn main() {
    #[cfg(windows)] if std::env::args().nth(1).as_deref()==Some("--render-worker"){return worker::serve()}
    // Keep two copies of Studio from fighting for the same lighting endpoints.
    #[link(name = "kernel32")]
    extern "system" {
        fn CreateMutexW(attr: usize, owner: i32, name: *const u16) -> usize;
        fn GetLastError() -> u32;
    }
    let preview = std::env::args().any(|v| v == "--preview");
    let name: Vec<u16> = if preview {
        r"Local\XXII-ARGB-Preview"
    } else {
        r"Local\XXII-ARGB-Studio"
    }
    .encode_utf16()
    .chain([0])
    .collect();
    unsafe {
        let handle = CreateMutexW(0, 0, name.as_ptr());
        if handle != 0 && GetLastError() == 183 {
            let title = windows::core::w!("XXII ARGB");
            let _ = windows::Win32::UI::WindowsAndMessaging::MessageBoxW(
                None,
                windows::core::w!("Studio is already open. Check the taskbar or system tray."),
                title,
                Default::default(),
            );
            return;
        }
    }
    if std::env::args().any(|v| v == "--classic") {
        unsafe { ui::run() }
    } else {
        studio::run()
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
struct Scene {
    mode: usize,
    rgb: [u8; 3],
    brightness: u8,
    speed: u8,
    reverse: bool,
    power: bool,
}
impl Default for Scene {
    fn default() -> Self {
        Self {
            mode: 3,
            rgb: [122, 80, 255],
            brightness: 65,
            speed: 35,
            reverse: false,
            power: true,
        }
    }
}
const MODES: [&str; 30] = [
    "Solid",
    "Breathe",
    "Cycle",
    "Rainbow",
    "Comet",
    "Ripple",
    "Aurora",
    "Wildfire",
    "Ocean",
    "Plasma",
    "Neon rain",
    "Starlight",
    "Lava",
    "Ice cave",
    "Sunset",
    "Radar",
    "Pinwheel",
    "Heartbeat",
    "Candy",
    "Toxic fog",
    "Eclipse",
    "Vortex",
    "Twin tails",
    "Glacier",
    "Galaxy Wave",
    "Firestorm",
    "Ice Flow",
    "Red Pulse",
    "Neon Circuit",
    "Lightning",
];
impl Scene {
    #[cfg(test)]
    fn pixel(self, t: f32, i: usize, n: usize) -> [u8; 3] {
        self.xy(t, i as f32 / n.max(1) as f32, 0.5)
    }
    fn xy(self, t: f32, x: f32, y: f32) -> [u8; 3] {
        if !self.power {
            return [0; 3];
        }
        let p = t * (0.05 + self.speed as f32 * 0.007);
        let x = if self.reverse { 1. - x } else { x };
        let tau = std::f32::consts::TAU;
        let wave = |a: f32| 0.5 + 0.5 * (tau * a).cos();
        let trail = |a: f32| (1. - a.rem_euclid(1.)).powi(6);
        let hue = |h: f32| {
            [0., 4., 2.]
                .map(|z| (((h.rem_euclid(1.) * 6. + z) % 6. - 3.).abs() - 1.).clamp(0., 1.) * 255.)
        };
        let base = self.rgb.map(|v| v as f32);
        let r = (x - 0.5).hypot(y - 0.5);
        let a = (y - 0.5).atan2(x - 0.5) / tau;
        let seed = ((x * 73.).floor() * 13.7 + (y * 42.).floor() * 23.1).sin() * 19.;
        let cloud = wave(x * 1.5 + p + 0.42 * wave(y + p * 0.7));
        let (rgb, b) = match self.mode {
            1 => (base, 0.05 + 0.95 * wave(p)),
            2 => (hue(p), 1.),
            3 => (hue(p - x), 1.),
            4 => (base, 0.04 + 0.96 * trail(p - x)),
            5 => (base, 0.06 + 0.94 * wave(p - 2. * x)),
            6 => (hue(0.38 + 0.39 * cloud), 0.32 + 0.68 * wave(y + cloud - p)),
            7 => (
                hue(0.012 + 0.12 * cloud),
                0.18 + 0.82 * wave(2. * y + p * 2. + seed * 0.024),
            ),
            8 => (
                hue(0.48 + 0.17 * wave(x + p)),
                0.3 + 0.7 * wave(y * 3. + cloud - p),
            ),
            9 => (hue(cloud + wave(r * 3. - p) + p * 0.3), 0.86),
            10 => (
                [25., 255., 115.],
                0.035 + 0.965 * trail(p - y + (x * 35.).floor().sin()),
            ),
            11 => (
                [180., 211., 255.],
                0.04 + 0.96 * wave(seed + p * 0.7).powi(16),
            ),
            12 => ([255., cloud * 60., 12.], 0.1 + 0.9 * cloud.powi(3)),
            13 => (
                [120. + 135. * cloud, 220., 255.],
                0.2 + 0.8 * wave(seed + p),
            ),
            14 => (hue(0.78 + 0.32 * y + 0.06 * wave(p + x)), 0.96),
            15 => ([35., 255., 138.], 0.055 + 0.945 * trail(p - a)),
            16 => (hue(a * 4. - p), 0.36 + 0.64 * wave(a * 4. - p)),
            17 => (
                base,
                0.08 + 0.92 * wave(p).powi(24).max(0.7 * wave(p - 0.18).powi(30)),
            ),
            18 => (
                [
                    255.,
                    48. + 180. * wave(6. * (x + y) - p),
                    125. + 124. * wave(6. * (x + y) - p),
                ],
                1.,
            ),
            19 => (
                hue(0.21 + 0.14 * cloud),
                0.14 + 0.86 * wave(x - cloud + y - p),
            ),
            20 => (base, 0.04 + 0.96 * wave(r * 2. - p).powi(7)),
            21 => (
                hue(a + 3. * r - p),
                0.3 + 0.7 * wave(a * 2. + 6. * r - 2. * p),
            ),
            22 => (base, 0.05 + 0.95 * trail(p - x).max(trail(p + x))),
            23 => (
                hue(0.52 + 0.13 * wave(p + y)),
                0.18 + 0.82 * wave(5. * x - y + p).powi(4),
            ),
            24 => (hue(x * 0.85 + y * 0.45 - p), 0.75 + 0.25 * wave(x + y - p)),
            25 => (
                hue(0.015 + 0.10 * cloud),
                0.22 + 0.78 * wave(y * 2. - p * 2. + cloud).powi(2),
            ),
            26 => (
                hue(0.49 + 0.13 * wave(x + y - p)),
                0.4 + 0.6 * wave(x * 2. + y - p),
            ),
            27 => ([255., 12., 35.], 0.12 + 0.88 * wave(p - x * 0.7 - y * 0.3)),
            28 => (
                hue(if wave(x * 2. - p) > 0.5 { 0.48 } else { 0.78 }),
                0.18 + 0.82 * trail(p - x - y * 0.6),
            ),
            29 => {
                let flash = wave(p * 2. - x * 0.3 - y * 0.2).powi(12);
                (
                    [35. + 220. * flash, 45. + 210. * flash, 130. + 125. * flash],
                    0.25 + 0.75 * flash,
                )
            }
            _ => (base, 1.),
        };
        rgb.map(|v| (v * b * self.brightness as f32 / 100.).round() as u8)
    }
    fn encode(self) -> String {
        format!(
            "{} {} {} {} {} {} {} {}",
            self.mode,
            self.rgb[0],
            self.rgb[1],
            self.rgb[2],
            self.brightness,
            self.speed,
            self.reverse as u8,
            self.power as u8
        )
    }
    fn parse(s: &str) -> Option<Self> {
        let [m, r, g, b, l, v, d, on]: [u8; 8] = s
            .split_whitespace()
            .map(str::parse)
            .collect::<Result<Vec<_>, _>>()
            .ok()?
            .try_into()
            .ok()?;
        if m as usize >= MODES.len() || l > 100 || v > 100 || on > 1 || d > 1 {
            return None;
        }
        Some(Self {
            mode: m as usize,
            rgb: [r, g, b],
            brightness: l,
            speed: v,
            reverse: d != 0,
            power: on != 0,
        })
    }
}
fn pack([r, g, b]: [u8; 3]) -> u32 {
    u32::from_le_bytes([r, g, b, 0])
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn profiles() {
        let s = Scene::default();
        assert_eq!(Some(s), Scene::parse(&s.encode()));
        assert_eq!(None, Scene::parse("99 1 1 1 2 3 1 1"))
    }
    #[test]
    fn channels() {
        assert_eq!(pack([1, 2, 3]), 0x030201);
        let mut s = Scene::default();
        s.mode = 0;
        s.brightness = 100;
        assert_eq!(s.pixel(1., 2, 3), s.rgb)
    }
    #[test]
    fn new_effects() {
        for mode in 24..MODES.len() {
            let mut s = Scene::default();
            s.mode = mode;
            assert_eq!(Scene::parse(&s.encode()), Some(s));
            let c = s.xy(1.2, 0.2, 0.4);
            assert!(c.iter().all(|v| *v <= 166));
            s.reverse = true;
            assert_eq!(c, s.xy(1.2, 0.8, 0.4));
            s.power = false;
            assert_eq!(s.xy(1.2, 0.2, 0.4), [0; 3]);
        }
    }
    #[test]
    fn effects() {
        let mut s = Scene::default();
        for i in 0..6 {
            s.mode = i;
            s.power = false;
            assert_eq!(s.pixel(0., 0, 0), [0; 3]);
            s.power = true;
            s.reverse = false;
            let c = s.pixel(2., 1, 8);
            s.reverse = true;
            assert_eq!(c, s.pixel(2., 7, 8));
            assert!(c.iter().all(|v| *v <= 166));
            if i >= 3 {
                assert_ne!(c, s.pixel(2., 0, 8))
            }
        }
    }
}

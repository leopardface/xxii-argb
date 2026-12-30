#![cfg(windows)]
include!("common.rs");
include!("sdk.rs");
use std::{thread, time::Duration};
struct Logitech {
    _dll: Dll,
    shutdown: unsafe extern "system" fn(),
    set: unsafe extern "system" fn(i32, i32, i32) -> bool,
    bitmap: unsafe extern "system" fn(*const u8) -> bool,
    keyboard: bool,
}
impl Drop for Logitech {
    fn drop(&mut self) {
        unsafe { (self.shutdown)() }
    }
}
impl Logitech {
    unsafe fn open(keyboard: bool) -> Result<Self> {
        let dll = Dll::open("LogitechLedEnginesWrapper.dll")?;
        let init = procaddr!(
            dll,
            "LogiLedInitWithName",
            unsafe extern "system" fn(*const u8) -> bool
        );
        let shutdown = procaddr!(dll, "LogiLedShutdown", unsafe extern "system" fn());
        let set = procaddr!(
            dll,
            "LogiLedSetLighting",
            unsafe extern "system" fn(i32, i32, i32) -> bool
        );
        let bitmap = procaddr!(
            dll,
            "LogiLedSetLightingFromBitmap",
            unsafe extern "system" fn(*const u8) -> bool
        );
        if !init(b"XXII ARGB Studio\0".as_ptr()) {
            return Err("Open G HUB and allow game lighting integrations".into());
        }
        thread::sleep(Duration::from_millis(150));
        Ok(Self {
            _dll: dll,
            shutdown,
            set,
            bitmap,
            keyboard,
        })
    }
}

type Device = Logitech;
impl Logitech {
    fn connect(keyboard: bool) -> Result<(Self, Vec<Output>)> {
        let l = unsafe { Self::open(keyboard)? };
        let m = if keyboard {
            output("G HUB · keyboard matrix".into(), "logi-21x6".into(), 5, 126)
        } else {
            output("G HUB · all lights".into(), "logi-all".into(), 11, 1)
        };
        Ok((l, vec![m]))
    }
    fn write(&mut self, _: usize, rgb: &[[u8; 3]]) -> Result<()> {
        let Some([r, g, b]) = rgb.first().copied() else {
            return Ok(());
        };
        let l = self;
        let ok = if l.keyboard {
            if rgb.len() != 126 {
                return Err("Logitech keyboard requires 126 cells".into());
            }
            let mut image = [0u8; 504];
            for (to, [r, g, b]) in image.chunks_exact_mut(4).zip(rgb) {
                to.copy_from_slice(&[*b, *g, *r, 255])
            }
            unsafe { (l.bitmap)(image.as_ptr()) }
        } else {
            let pct = |n: u8| (n as i32 * 100 + 127) / 255;
            unsafe { (l.set)(pct(r), pct(g), pct(b)) }
        };
        if ok {
            Ok(())
        } else {
            Err("G HUB rejected lighting. Check permissions and keyboard mode.".into())
        }
    }
}

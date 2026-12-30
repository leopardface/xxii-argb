#![cfg(windows)]
include!("common.rs");
include!("sdk.rs");
struct Device {
    _dll: Dll,
    ids: Vec<i32>,
    enable: unsafe extern "C" fn(bool, i32) -> bool,
    set: unsafe extern "C" fn(u8, u8, u8, i32) -> bool,
}
impl Drop for Device {
    fn drop(&mut self) {
        for id in &self.ids {
            unsafe {
                (self.enable)(false, *id);
            }
        }
    }
}
impl Device {
    fn connect(_: bool) -> Result<(Self, Vec<Output>)> {
        unsafe {
            let dll = Dll::open("SDKDLL.dll")?;
            let plug = procaddr!(dll, "IsDevicePlug", unsafe extern "C" fn(i32) -> bool);
            let enable = procaddr!(
                dll,
                "EnableLedControl",
                unsafe extern "C" fn(bool, i32) -> bool
            );
            let set = procaddr!(
                dll,
                "SetFullLedColor",
                unsafe extern "C" fn(u8, u8, u8, i32) -> bool
            );
            let mut d = Self {
                _dll: dll,
                ids: Vec::new(),
                enable,
                set,
            };
            let mut maps = vec![];
            for (id, name) in [
                (0, "MasterKeys L"),
                (1, "MasterKeys S"),
                (4, "MasterMouse L"),
                (5, "MasterMouse S"),
                (6, "MasterKeys M"),
                (8, "MM520"),
                (9, "MM530"),
                (10, "MK750"),
                (11, "CK372"),
                (12, "CK550/552"),
                (13, "CK551"),
                (14, "MM830"),
                (15, "CK530"),
                (16, "MK850"),
                (17, "SK630"),
                (18, "SK650"),
                (19, "SK621"),
                (20, "MK730"),
            ] {
                if plug(id) && enable(true, id) {
                    d.ids.push(id);
                    maps.push(output(
                        format!("Cooler Master · {name}"),
                        format!("cm-{id}"),
                        11,
                        1,
                    ))
                }
            }
            Ok((d, maps))
        }
    }
    fn write(&mut self, i: usize, rgb: &[[u8; 3]]) -> Result<()> {
        if let Some(&[r, g, b]) = rgb.first() {
            if !unsafe { (self.set)(r, g, b, self.ids[i]) } {
                return Err("Cooler Master rejected colour".into());
            }
        }
        Ok(())
    }
}

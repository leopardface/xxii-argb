#![cfg(windows)]
include!("common.rs");
include!("sdk.rs");
// Legacy RGB Fusion GLedApi v1 motherboard divisions. No firmware, save or calibration calls.
struct Device {
    _dll: Dll,
    set: unsafe extern "C" fn(*mut u8, i32) -> u32,
    apply: unsafe extern "C" fn(i32) -> u32,
}
impl Device {
    fn connect(_: bool) -> Result<(Self, Vec<Output>)> {
        unsafe {
            let dll = Dll::open("GLedApi.dll")?;
            let init = procaddr!(dll, "dllexp_InitAPI", unsafe extern "C" fn() -> u32);
            let count = procaddr!(dll, "dllexp_GetMaxDivision", unsafe extern "C" fn() -> i32);
            let set = procaddr!(
                dll,
                "dllexp_SetLedData",
                unsafe extern "C" fn(*mut u8, i32) -> u32
            );
            let apply = procaddr!(dll, "dllexp_Apply", unsafe extern "C" fn(i32) -> u32);
            let layout = procaddr!(
                dll,
                "dllexp_GetLedLayout",
                unsafe extern "C" fn(*mut u8, i32) -> u32
            );
            let code = init();
            if code != 0 {
                return Err(format!("RGB Fusion SDK initialisation failed ({code})"));
            }
            let n = count();
            if !(1..=32).contains(&n) {
                return Err("No compatible RGB Fusion motherboard zones".into());
            }
            let mut zones = vec![0; n as usize];
            if layout(zones.as_mut_ptr(), n) != 0 {
                return Err("Could not read RGB Fusion zones".into());
            }
            let key = zones.iter().map(|x| format!("{x:02x}")).collect::<String>();
            Ok((
                Device {
                    _dll: dll,
                    set,
                    apply,
                },
                vec![output(
                    "Gigabyte · motherboard zones".into(),
                    format!("fusion-{key}"),
                    0,
                    n as usize,
                )],
            ))
        }
    }
    fn write(&mut self, _: usize, colors: &[[u8; 3]]) -> Result<()> {
        if colors.is_empty() {
            return Ok(());
        }
        let mut frame = vec![0u8; 16 * colors.len()];
        for (zone, &[r, g, b]) in frame.chunks_exact_mut(16).zip(colors) {
            zone[1] = 4;
            zone[2] = 100;
            zone[4..7].copy_from_slice(&[b, g, r]);
        }
        unsafe {
            let result = (self.set)(frame.as_mut_ptr(), frame.len() as i32);
            if result != 0 {
                return Err(format!("RGB Fusion rejected zone data ({result})"));
            }
            let code = (self.apply)(-1);
            if code != 0 {
                return Err(format!("RGB Fusion apply failed ({code})"));
            }
        }
        Ok(())
    }
}

#![cfg(windows)]
include!("common.rs");
include!("sdk.rs");
use windows::core::BSTR;
#[link(name = "oleaut32")]
extern "system" {
    fn SafeArrayGetDim(p: usize) -> u32;
    fn SafeArrayGetLBound(p: usize, d: u32, v: *mut i32) -> i32;
    fn SafeArrayGetUBound(p: usize, d: u32, v: *mut i32) -> i32;
    fn SafeArrayGetVartype(p: usize, v: *mut u16) -> i32;
    fn SafeArrayGetElement(p: usize, index: *const i32, v: *mut usize) -> i32;
    fn SafeArrayDestroy(p: usize) -> i32;
}
struct Array(usize);
impl Drop for Array {
    fn drop(&mut self) {
        if self.0 != 0 {
            unsafe {
                SafeArrayDestroy(self.0);
            }
        }
    }
}
impl Array {
    fn strings(&self) -> Result<Vec<BSTR>> {
        let (mut low, mut high, mut ty) = (0, 0, 0);
        unsafe {
            if self.0 == 0
                || SafeArrayGetDim(self.0) != 1
                || SafeArrayGetVartype(self.0, &mut ty) < 0
                || ty != 8
                || SafeArrayGetLBound(self.0, 1, &mut low) < 0
                || SafeArrayGetUBound(self.0, 1, &mut high) < 0
                || high.saturating_sub(low) > 127
            {
                return Err("Mystic Light returned an unsupported device list".into());
            }
            let mut list = vec![];
            for i in low..=high {
                let mut ptr = 0;
                if SafeArrayGetElement(self.0, &i, &mut ptr) < 0 {
                    return Err("Could not read MSI device type".into());
                }
                let name = BSTR::from_raw(ptr as *const u16);
                if !name.is_empty() && !list.contains(&name) {
                    list.push(name)
                }
            }
            Ok(list)
        }
    }
}
struct Msi {
    _dll: Dll,
    release: unsafe extern "system" fn() -> i32,
    set: unsafe extern "system" fn(*const u16, u32, u32, u32) -> i32,
    types: Vec<BSTR>,
}
impl Drop for Msi {
    fn drop(&mut self) {
        unsafe {
            (self.release)();
        }
    }
}
impl Msi {
    unsafe fn open() -> Result<Self> {
        let dll = Dll::open("MysticLight_SDK_x64.dll")?;
        type Simple = unsafe extern "system" fn() -> i32;
        let init = procaddr!(dll, "MLAPI_Initialize", Simple);
        let release = procaddr!(dll, "MLAPI_Release", Simple);
        let info = procaddr!(
            dll,
            "MLAPI_GetDeviceInfo",
            unsafe extern "system" fn(*mut usize, *mut usize) -> i32
        );
        let set = procaddr!(
            dll,
            "MLAPI_SetLedColorsSync",
            unsafe extern "system" fn(*const u16, u32, u32, u32) -> i32
        );
        let code = init();
        if code != 0 {
            return Err(format!(
                "MSI init {code}. Check MSI Center and Mystic Light."
            ));
        }
        let mut m = Self {
            _dll: dll,
            release,
            set,
            types: vec![],
        };
        let (mut names, mut counts) = (Array(0), Array(0));
        let code = info(&mut names.0, &mut counts.0);
        if code != 0 {
            return Err(format!("MSI device scan failed ({code})"));
        }
        m.types = names.strings()?;
        if m.types.is_empty() {
            return Err("No Mystic Light devices reported".into());
        }
        Ok(m)
    }
}

type Device = Msi;
impl Msi {
    fn connect(_: bool) -> Result<(Self, Vec<Output>)> {
        let m = unsafe { Self::open()? };
        let outputs = m
            .types
            .iter()
            .map(|name| {
                let id = name.to_string();
                let key = id
                    .as_bytes()
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect::<String>();
                output(format!("Mystic Light · {id}"), format!("msi-{key}"), 11, 1)
            })
            .collect();
        Ok((m, outputs))
    }
    fn write(&mut self, i: usize, colors: &[[u8; 3]]) -> Result<()> {
        let Some([r, g, b]) = colors.first().copied() else {
            return Ok(());
        };
        let code = unsafe { (self.set)(self.types[i].as_ptr(), r.into(), g.into(), b.into()) };
        if code == 0 {
            Ok(())
        } else {
            Err(format!(
                "MSI rejected colour ({code}). Select a static style."
            ))
        }
    }
}

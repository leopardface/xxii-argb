#[link(name = "kernel32")]
extern "system" {
    fn LoadLibraryExW(path: *const u16, file: usize, flags: u32) -> usize;
    fn GetProcAddress(handle: usize, name: *const u8) -> usize;
    fn FreeLibrary(handle: usize) -> i32;
}
struct Dll(usize);
impl Drop for Dll {
    fn drop(&mut self) {
        unsafe {
            FreeLibrary(self.0);
        }
    }
}
impl Dll {
    fn open(file: &str) -> Result<Self> {
        use std::os::windows::ffi::OsStrExt;
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let folder = exe
            .parent()
            .ok_or("Missing application directory")?
            .join("SDK");
        let path = folder.join(file);
        if !path.is_file() {
            return Err(format!("Place the official x64 {file} in the SDK folder beside XXII-ARGB.exe, then rescan."));
        }
        let path: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
        let handle = unsafe { LoadLibraryExW(path.as_ptr(), 0, 0x900) };
        if handle == 0 {
            return Err(format!(
                "Cannot load {file}. Check its x64 runtime and dependencies."
            ));
        }
        Ok(Self(handle))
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

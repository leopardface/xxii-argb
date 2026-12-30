// User-scoped Windows DPAPI, no UI and no machine-wide sharing.
#[repr(C)]
struct Blob {
    size: u32,
    data: *mut u8,
}
#[link(name = "crypt32")]
extern "system" {
    fn CryptProtectData(
        input: *const Blob,
        description: *const u16,
        entropy: usize,
        reserved: usize,
        prompt: usize,
        flags: u32,
        out: *mut Blob,
    ) -> i32;
    fn CryptUnprotectData(
        input: *const Blob,
        description: usize,
        entropy: usize,
        reserved: usize,
        prompt: usize,
        flags: u32,
        out: *mut Blob,
    ) -> i32;
}
#[link(name = "kernel32")]
extern "system" {
    fn LocalFree(p: *mut u8) -> usize;
}
pub fn transform(bytes: &[u8], seal: bool) -> Result<Vec<u8>, String> {
    if bytes.is_empty() || bytes.len() > 16384 {
        return Err("Invalid protected connection data".into());
    }
    let input = Blob {
        size: bytes.len() as u32,
        data: bytes.as_ptr().cast_mut(),
    };
    let mut out = Blob {
        size: 0,
        data: std::ptr::null_mut(),
    };
    unsafe {
        let ok = if seal {
            CryptProtectData(&input, std::ptr::null(), 0, 0, 0, 1, &mut out)
        } else {
            CryptUnprotectData(&input, 0, 0, 0, 0, 1, &mut out)
        };
        if ok == 0 || out.data.is_null() {
            return Err(
                "Setup required. Windows could not access the protected connection.".into(),
            );
        }
        let result = std::slice::from_raw_parts(out.data, out.size as usize).to_vec();
        LocalFree(out.data);
        Ok(result)
    }
}

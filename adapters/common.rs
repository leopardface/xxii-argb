// Stable DLL boundary. All allocations are released by the DLL that created them.
// One host thread owns a handle for its entire lifetime.
type Result<T> = std::result::Result<T, String>;
type Output = (String, String, u32, usize);
fn output(name: String, key: String, kind: u32, n: usize) -> Output {
    (name, key, kind, n)
}
struct Session {
    device: Device,
    outputs: Vec<Output>,
}
unsafe fn reply(buf: *mut u8, len: usize, msg: &str) {
    let out = std::slice::from_raw_parts_mut(buf, len);
    out.fill(0);
    let n = msg.len().min(len - 1);
    out[..n].copy_from_slice(&msg.as_bytes()[..n])
}
#[no_mangle]
unsafe extern "system" fn xxii_open_v1(mode: u32, buf: *mut u8, len: usize) -> *mut Session {
    let f = || -> Result<Session> {
        let (device, outputs) = Device::connect(mode != 0)?;
        if outputs.is_empty() {
            return Err(
                "No compatible outputs found. Check the vendor software and rescan.".into(),
            );
        }
        let data = serde_json::to_string(&outputs).map_err(|e| e.to_string())?;
        if data.len() >= len {
            return Err("Too many outputs".into());
        }
        reply(buf, len, &data);
        Ok(Session { device, outputs })
    };
    match std::panic::catch_unwind(f).unwrap_or_else(|_| Err("Adapter failed at startup".into())) {
        Ok(s) => Box::into_raw(Box::new(s)),
        Err(e) => {
            reply(buf, len, &e);
            std::ptr::null_mut()
        }
    }
}
#[no_mangle]
unsafe extern "system" fn xxii_frame_v1(
    ptr: *mut Session,
    i: usize,
    pixels: *const u8,
    n: usize,
    buf: *mut u8,
    len: usize,
) -> i32 {
    let f = || -> Result<()> {
        let session = &mut *ptr;
        let output = session.outputs.get(i).ok_or("Unknown output")?;
        if n != 0 && n != output.3 {
            return Err("Incorrect frame size".into());
        }
        let colors = if n == 0 {
            &[][..]
        } else {
            std::slice::from_raw_parts(pixels.cast::<[u8; 3]>(), n)
        };
        session.device.write(i, colors)
    };
    match std::panic::catch_unwind(f).unwrap_or_else(|_| Err("Adapter frame failed".into())) {
        Ok(()) => 0,
        Err(e) => {
            reply(buf, len, &e);
            1
        }
    }
}
#[no_mangle]
unsafe extern "system" fn xxii_close_v1(ptr: *mut Session) {
    drop(Box::from_raw(ptr));
}

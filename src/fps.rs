// Optional read-only RTSS v2 telemetry. No DLL loading, process hooks or OSD writes.
// The application array is described by the header, never assume an entry stride.
fn reading(read: impl Fn(usize) -> Option<u32>, pid: u32, now: u32) -> Option<u32> {
    if pid == 0 || read(0)? != u32::from_be_bytes(*b"RTSS") || read(4)? >> 16 != 2 {
        return None;
    }
    let stride = read(8)? as usize;
    let base = read(12)? as usize;
    let count = read(16)? as usize;
    if !(280..=1024 * 1024).contains(&stride) || base < 20 || count > 1024 {
        return None;
    }
    for i in 0..count {
        let pos = base + i * stride;
        if read(pos)? != pid {
            continue;
        }
        let start = read(pos + 268)?;
        let end = read(pos + 272)?;
        let frames = read(pos + 276)? as u64;
        let elapsed = end.wrapping_sub(start) as u64;
        if now.wrapping_sub(end) > 5000 || elapsed == 0 || elapsed > 10000 || frames == 0 {
            return None;
        }
        let fps = (frames * 1000 + elapsed / 2) / elapsed;
        return (1..=10000).contains(&fps).then_some(fps as u32);
    }
    None
}

#[cfg(windows)]
pub fn foreground() -> Option<u32> {
    use windows::{
        core::w,
        Win32::{
            Foundation::CloseHandle,
            System::Memory::*,
            UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId},
        },
    };
    #[link(name = "kernel32")]
    extern "system" {
        fn GetTickCount() -> u32;
    }
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut pid));
        if pid == std::process::id() || pid == 0 {
            return None;
        }
        let handle = OpenFileMappingW(FILE_MAP_READ.0, false, w!("RTSSSharedMemoryV2")).ok()?;
        let view = MapViewOfFile(handle, FILE_MAP_READ, 0, 0, 0);
        let _ = CloseHandle(handle);
        if view.Value.is_null() {
            return None;
        }
        let mut info = MEMORY_BASIC_INFORMATION::default();
        let result = if VirtualQuery(Some(view.Value), &mut info, std::mem::size_of_val(&info)) > 0
        {
            reading(
                |offset| {
                    if offset % 4 != 0 || offset + 4 > info.RegionSize {
                        return None;
                    }
                    Some(
                        view.Value
                            .cast::<u8>()
                            .add(offset)
                            .cast::<u32>()
                            .read_volatile(),
                    )
                },
                pid,
                GetTickCount(),
            )
        } else {
            None
        };
        let _ = UnmapViewOfFile(view);
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rtss_bounds_and_freshness() {
        let mut data = [0u32; 160];
        data[..5].copy_from_slice(&[0x52545353, 0x2000e, 288, 40, 2]);
        let p = 82;
        data[p] = 9;
        data[p + 67..p + 70].copy_from_slice(&[5500, 6000, 72]);
        let check = |pid, now| reading(|i| data.get(i / 4).copied(), pid, now);
        assert_eq!(check(9, 6040), Some(144));
        assert_eq!(check(10, 6040), None);
        assert_eq!(check(9, 13000), None);
        assert_eq!(reading(|i| data[..100].get(i / 4).copied(), 9, 6100), None);
    }
}

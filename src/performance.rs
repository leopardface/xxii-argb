// System-wide counters, sampled only while the editor is open.
use std::collections::HashMap;
#[repr(C)]
#[derive(Default)]
struct Memory {
    len: u32,
    load: u32,
    rest: [u64; 7],
}
#[link(name = "kernel32")]
extern "system" {
    fn GetSystemTimes(idle: *mut u64, kernel: *mut u64, user: *mut u64) -> i32;
    fn GlobalMemoryStatusEx(m: *mut Memory) -> i32;
}
#[repr(C)]
struct Item {
    name: *const u16,
    status: u32,
    value: f64,
}
#[link(name = "pdh")]
extern "system" {
    fn PdhOpenQueryW(src: usize, data: usize, q: *mut usize) -> u32;
    fn PdhAddEnglishCounterW(q: usize, path: *const u16, data: usize, c: *mut usize) -> u32;
    fn PdhCollectQueryData(q: usize) -> u32;
    fn PdhGetFormattedCounterArrayW(
        c: usize,
        fmt: u32,
        size: *mut u32,
        n: *mut u32,
        p: *mut Item,
    ) -> u32;
    fn PdhCloseQuery(q: usize) -> u32;
}
#[derive(Default)]
pub struct Meter {
    last: Option<(u64, u64)>,
    query: usize,
    counter: usize,
}
impl Drop for Meter {
    fn drop(&mut self) {
        if self.query != 0 {
            unsafe {
                PdhCloseQuery(self.query);
            }
        }
    }
}
impl Meter {
    unsafe fn gpu(&mut self) -> Option<f64> {
        if self.query == 0 {
            let path: Vec<u16> = r"\GPU Engine(*)\Utilization Percentage"
                .encode_utf16()
                .chain([0])
                .collect();
            if PdhOpenQueryW(0, 0, &mut self.query) != 0
                || PdhAddEnglishCounterW(self.query, path.as_ptr(), 0, &mut self.counter) != 0
            {
                return None;
            }
        }
        if self.counter == 0 || PdhCollectQueryData(self.query) != 0 {
            return None;
        }
        let (mut size, mut n) = (0, 0);
        PdhGetFormattedCounterArrayW(self.counter, 0x200, &mut size, &mut n, std::ptr::null_mut());
        if size == 0 || size > 16_000_000 {
            return None;
        }
        let mut buf = vec![0u64; (size as usize).div_ceil(8)];
        let p = buf.as_mut_ptr().cast::<Item>();
        if PdhGetFormattedCounterArrayW(self.counter, 0x200, &mut size, &mut n, p) != 0
            || n as usize > buf.len() * 8 / size_of::<Item>()
        {
            return None;
        }
        let mut engines = HashMap::new();
        for i in std::slice::from_raw_parts(p, n as usize) {
            if i.status > 1 || i.name.is_null() || !i.value.is_finite() {
                continue;
            }
            let name = windows::core::PCWSTR(i.name).to_string().ok()?;
            *engines
                .entry(name.split_once("luid_")?.1.to_string())
                .or_insert(0.) += i.value;
        }
        engines
            .into_values()
            .reduce(f64::max)
            .map(|x| x.clamp(0., 100.))
    }
    pub fn sample(&mut self) -> (Option<f64>, Option<u32>, Option<f64>) {
        unsafe {
            let (mut idle, mut kernel, mut user) = (0, 0, 0);
            let mut cpu = None;
            if GetSystemTimes(&mut idle, &mut kernel, &mut user) != 0 {
                let total = kernel + user;
                if let Some((t, i)) = self.last.replace((total, idle)) {
                    if total > t {
                        cpu = Some(
                            (100. - 100. * idle.saturating_sub(i) as f64 / (total - t) as f64)
                                .clamp(0., 100.),
                        )
                    }
                }
            }
            let mut mem = Memory {
                len: size_of::<Memory>() as u32,
                ..Default::default()
            };
            (
                cpu,
                (GlobalMemoryStatusEx(&mut mem) != 0).then_some(mem.load),
                self.gpu(),
            )
        }
    }
}

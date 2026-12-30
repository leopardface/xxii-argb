#![cfg(windows)]
include!("common.rs");
use std::time::Duration;
use windows::{
    Devices::{
        Enumeration::DeviceInformation,
        Lights::{LampArray, LampArrayKind},
    },
    UI::Color,
};
struct Lamp {
    array: LampArray,
    enabled: bool,
    indices: Vec<i32>,
    interval: Duration,
    last: Option<std::time::Instant>,
}
impl Lamp {
    fn disable(&mut self) {
        if self.enabled {
            let _ = self.array.SetIsEnabled(false);
            self.enabled = false;
        }
    }
    fn scan() -> windows::core::Result<(Device, Vec<Output>)> {
        let found =
            DeviceInformation::FindAllAsyncAqsFilter(&LampArray::GetDeviceSelector()?)?.get()?;
        let mut lamps = vec![];
        let mut maps = vec![];
        for i in 0..found.Size()?.min(128) {
            let info = found.GetAt(i)?;
            let id = info.Id()?;
            let Ok(array) = LampArray::FromIdAsync(&id).and_then(|op| op.get()) else {
                continue;
            };
            let n = array.LampCount().unwrap_or(0);
            if !(1..=2048).contains(&n) {
                continue;
            }
            let kind = match array.LampArrayKind().ok() {
                Some(LampArrayKind::Keyboard) => 5,
                Some(LampArrayKind::Mouse) => 6,
                _ => 11,
            };
            let uid = id
                .to_string_lossy()
                .bytes()
                .fold(14695981039346656037u64, |a, b| {
                    (a ^ b as u64).wrapping_mul(1099511628211)
                });
            let name = info.Name()?.to_string_lossy();
            let interval = Duration::from_nanos(
                array.MinUpdateInterval()?.Duration.clamp(0, 2_000_000) as u64 * 100,
            );
            maps.push(output(
                format!("Windows · {name}"),
                format!("lamp-{uid:016x}-{n}"),
                kind,
                n as usize,
            ));
            lamps.push(Self {
                array,
                enabled: false,
                indices: (0..n).collect(),
                interval,
                last: None,
            });
        }
        Ok((Device(lamps), maps))
    }
    fn paint(&mut self, rgb: &[[u8; 3]]) -> windows::core::Result<()> {
        if !self.enabled {
            self.array.SetIsEnabled(true)?;
            self.enabled = true
        }
        let colors: Vec<_> = rgb
            .iter()
            .map(|&[r, g, b]| Color {
                A: 255,
                R: r,
                G: g,
                B: b,
            })
            .collect();
        self.array.SetColorsForIndices(&colors, &self.indices)
    }
}
impl Drop for Lamp {
    fn drop(&mut self) {
        self.disable()
    }
}

struct Device(Vec<Lamp>);
impl Device {
    fn connect(_: bool) -> Result<(Self, Vec<Output>)> {
        Lamp::scan().map_err(|e| format!("LampArray unavailable: {e}"))
    }
    fn write(&mut self, i: usize, colors: &[[u8; 3]]) -> Result<()> {
        let l = &mut self.0[i];
        if colors.is_empty() {
            l.disable();
            return Ok(());
        }
        if let Some(t) = l.last {
            std::thread::sleep(l.interval.saturating_sub(t.elapsed()));
        }
        l.last = Some(std::time::Instant::now());
        l.paint(colors)
            .map_err(|e| format!("Windows lighting: {e}"))
    }
}

// WASAPI shared loopback. COM interfaces stay on their owning worker thread.
use crate::spectrum::{Analyzer, BANDS};
use std::{
    sync::{
        mpsc::{self, Receiver, RecvTimeoutError},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};
use windows::{
    core::GUID,
    Win32::{Media::Audio::*, System::Com::*},
};
type Levels = Option<[f32; BANDS]>;
type Shared = Arc<Mutex<Levels>>;
pub struct Monitor {
    latest: Shared,
    _stop: mpsc::Sender<()>,
}
impl Monitor {
    pub fn start() -> Self {
        let latest = Shared::default();
        let copy = latest.clone();
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || unsafe {
            if CoInitializeEx(None, COINIT_MULTITHREADED).is_err() {
                return;
            }
            while capture(&copy, &rx).is_none() {
                *copy.lock().unwrap() = None;
                if !matches!(
                    rx.recv_timeout(Duration::from_secs(2)),
                    Err(RecvTimeoutError::Timeout)
                ) {
                    break;
                }
            }
            CoUninitialize();
        });
        Self { latest, _stop: tx }
    }
    pub fn read(&self) -> Levels {
        *self.latest.lock().unwrap()
    }
}
unsafe fn device_id(d: &IMMDevice) -> Option<String> {
    let raw = d.GetId().ok()?;
    let id = raw.to_string().ok();
    CoTaskMemFree(Some(raw.0.cast()));
    id
}
struct Format {
    rate: u32,
    bytes: usize,
    stride: usize,
    float: bool,
}
impl Format {
    unsafe fn from_mix(raw: *const WAVEFORMATEX) -> Option<Self> {
        let f = raw.read_unaligned();
        let tag = if f.wFormatTag == 0xfffe && f.cbSize >= 22 {
            let guid = raw
                .cast::<WAVEFORMATEXTENSIBLE>()
                .read_unaligned()
                .SubFormat;
            if guid == GUID::from_u128(0x00000003_0000_0010_8000_00aa00389b71) {
                3
            } else if guid == GUID::from_u128(0x00000001_0000_0010_8000_00aa00389b71) {
                1
            } else {
                return None;
            }
        } else {
            f.wFormatTag
        };
        let bits = f.wBitsPerSample;
        let bytes = usize::from(bits / 8);
        let stride = usize::from(f.nBlockAlign);
        let rate = f.nSamplesPerSec;
        if !matches!((tag, bits), (3, 32) | (1, 16 | 24 | 32))
            || stride == 0
            || stride != bytes * usize::from(f.nChannels)
            || !(8000..=384000).contains(&rate)
        {
            return None;
        }
        Some(Self {
            rate,
            bytes,
            stride,
            float: tag == 3,
        })
    }
    fn decode(&self, s: &[u8]) -> f32 {
        let x = match self.bytes {
            2 => i16::from_le_bytes([s[0], s[1]]) as f32 / 32768.,
            3 => i32::from_le_bytes([0, s[0], s[1], s[2]]) as f32 / 2147483648.,
            _ => {
                let b = [s[0], s[1], s[2], s[3]];
                if self.float {
                    f32::from_le_bytes(b)
                } else {
                    i32::from_le_bytes(b) as f32 / 2147483648.
                }
            }
        };
        if x.is_finite() {
            x.clamp(-1., 1.)
        } else {
            0.
        }
    }
    fn stereo(&self, frame: &[u8]) -> [f32; 2] {
        let mut pair = [0f32; 2];
        for (i, s) in frame.chunks_exact(self.bytes).enumerate() {
            pair[i % 2] += self.decode(s);
        }
        if self.stride == self.bytes {
            pair[1] = pair[0];
        }
        pair
    }
}
// None retries after endpoint loss or a change of default output. Some ends the worker.
unsafe fn capture(shared: &Shared, stop: &Receiver<()>) -> Option<()> {
    let list: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL).ok()?;
    let device = list.GetDefaultAudioEndpoint(eRender, eMultimedia).ok()?;
    let original = device_id(&device)?;
    let client: IAudioClient = device.Activate(CLSCTX_ALL, None).ok()?;
    let mix = client.GetMixFormat().ok()?;
    if mix.is_null() {
        return None;
    }
    let setup = Format::from_mix(mix).and_then(|f| {
        client
            .Initialize(
                AUDCLNT_SHAREMODE_SHARED,
                AUDCLNT_STREAMFLAGS_LOOPBACK,
                1_000_000,
                0,
                mix,
                None,
            )
            .ok()?;
        Some(f)
    });
    CoTaskMemFree(Some(mix.cast()));
    let fmt = setup?;
    let reader: IAudioCaptureClient = client.GetService().ok()?;
    let mut fft = Analyzer::new(fmt.rate);
    client.Start().ok()?;
    let mut checked = Instant::now();
    let mut last = checked;
    let mut sent = last;
    let mut pending = false;
    let mut quiet = true;
    *shared.lock().unwrap() = Some([0.; BANDS]);
    while let Err(RecvTimeoutError::Timeout) = stop.recv_timeout(Duration::from_millis(9)) {
        if checked.elapsed() >= Duration::from_secs(2) {
            let current = list.GetDefaultAudioEndpoint(eRender, eMultimedia).ok()?;
            if device_id(&current)? != original {
                let _ = client.Stop();
                return None;
            }
            checked = Instant::now();
        }
        while reader.GetNextPacketSize().ok()? > 0 {
            let (mut data, mut frames, mut flags) = (std::ptr::null_mut(), 0, 0);
            reader
                .GetBuffer(&mut data, &mut frames, &mut flags, None, None)
                .ok()?;
            if frames == 0 {
                break;
            }
            if flags & AUDCLNT_BUFFERFLAGS_DATA_DISCONTINUITY.0 as u32 != 0 {
                fft.clear();
            }
            if data.is_null() || flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 {
                for _ in 0..frames {
                    fft.push([0.; 2])
                }
            } else {
                let buf = std::slice::from_raw_parts(data, frames as usize * fmt.stride);
                for frame in buf.chunks_exact(fmt.stride) {
                    fft.push(fmt.stereo(frame));
                }
            }
            reader.ReleaseBuffer(frames).ok()?;
            last = Instant::now();
            pending = true;
        }
        if pending && sent.elapsed() >= Duration::from_millis(18) {
            let spectrum = fft.levels();
            *shared.lock().unwrap() = Some(spectrum);
            sent = Instant::now();
            pending = false;
            quiet = false;
        } else if !quiet && last.elapsed() > Duration::from_millis(75) {
            fft.clear();
            quiet = true;
            *shared.lock().unwrap() = Some([0.; BANDS]);
        }
    }
    let _ = client.Stop();
    Some(())
}

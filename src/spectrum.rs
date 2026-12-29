// One bass band and 16 logarithmic treble columns, measured in linear RMS.
// Keep both stereo channels through the FFT so out-of-phase sounds don't disappear.
use std::f32::consts::TAU;
pub const BANDS: usize = 17;
pub struct Analyzer {
    ring: Vec<[f32; 2]>,
    cursor: usize,
    window: Vec<f32>,
    twiddle: Vec<(f32, f32)>,
    slots: Vec<usize>,
    indices: Vec<usize>,
    work: Vec<(f32, f32)>,
}
impl Analyzer {
    pub fn new(rate: u32) -> Self {
        let n = (rate as usize / 30).next_power_of_two().clamp(1024, 16384);
        let slots = (0..=n / 2)
            .map(|k| {
                let hz = k as f32 * rate as f32 / n as f32;
                if (30.0..=180.0).contains(&hz) {
                    0
                } else if (2000.0..16000.0).contains(&hz) {
                    1 + (((hz / 2000.0).log2() * 16.0 / 3.0) as usize).min(15)
                } else {
                    BANDS
                }
            })
            .collect();
        Self {
            ring: vec![[0.; 2]; n],
            cursor: 0,
            window: (0..n)
                .map(|i| 0.5 - 0.5 * (TAU * i as f32 / n as f32).cos())
                .collect(),
            twiddle: (0..n / 2)
                .map(|i| (-TAU * i as f32 / n as f32).sin_cos())
                .collect(),
            indices: (0..n)
                .map(|i| i.reverse_bits() >> (usize::BITS - n.ilog2()))
                .collect(),
            slots,
            work: vec![(0., 0.); n],
        }
    }
    pub fn clear(&mut self) {
        self.ring.fill([0.; 2]);
    }
    pub fn push(&mut self, frame: [f32; 2]) {
        self.ring[self.cursor] = frame;
        self.cursor = (self.cursor + 1) & (self.ring.len() - 1);
    }
    pub fn levels(&mut self) -> [f32; BANDS] {
        let n = self.work.len();
        let mut energy = [0f32; BANDS];
        for ch in 0..2 {
            for i in 0..n {
                self.work[self.indices[i]] = (
                    self.window[i] * self.ring[(self.cursor + i) & (n - 1)][ch],
                    0.,
                );
            }
            let mut step = 2;
            while step <= n {
                for block in self.work.chunks_exact_mut(step) {
                    for j in 0..step / 2 {
                        let (s, c) = self.twiddle[j * (n / step)];
                        let (u, v) = block[j + step / 2];
                        let (a, b) = (u * c - v * s, u * s + v * c);
                        let (x, y) = block[j];
                        block[j] = (x + a, y + b);
                        block[j + step / 2] = (x - a, y - b);
                    }
                }
                step *= 2;
            }
            for (&slot, &(x, y)) in self.slots.iter().zip(&self.work) {
                if slot < BANDS {
                    energy[slot] += x * x + y * y;
                }
            }
        }
        // Single-sided power times two, divided by two channels and Hann RMS.
        energy.map(|e| (e / 0.375).sqrt() / n as f32)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn tone(rate: u32, f: f32) -> [f32; BANDS] {
        let mut a = Analyzer::new(rate);
        for i in 0..rate / 5 {
            let x = 0.5 * (TAU * f * i as f32 / rate as f32).sin();
            a.push([x, -x]);
        }
        a.levels()
    }
    #[test]
    fn bass_and_treble_are_isolated() {
        for rate in [44100, 48000, 96000, 192000] {
            let b = tone(rate, 75.);
            assert!(b[0] > 0.33 && b[1..].iter().all(|v| *v < 0.001));
            let t = tone(rate, 5500.);
            assert!(t[0] < 0.001 && t[8] > 0.30);
            assert!(tone(rate, 900.).iter().all(|v| *v < 0.001));
        }
    }
    #[test]
    fn silence_clears_history() {
        let mut a = Analyzer::new(48000);
        for i in 0..4000 {
            a.push([(TAU * i as f32 / 600.).sin(); 2])
        }
        assert!(a.levels()[0] > 0.6);
        a.clear();
        assert_eq!(a.levels(), [0.; BANDS]);
    }
}

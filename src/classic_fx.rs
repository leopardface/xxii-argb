// Original Studio wave functions. Preserve the 3-D coordinates, offsets and fade floors.
use std::f64::consts::TAU;
fn wave(t: f64) -> f64 {
    0.5 + 0.5 * (TAU * t).cos()
}
fn trail(t: f64) -> f64 {
    (1. - t.rem_euclid(1.)).powi(6)
}
fn hue(h: f64) -> [f64; 3] {
    [0., 4., 2.].map(|i| 255. * (((h.rem_euclid(1.) * 6. + i) % 6. - 3.).abs() - 1.).clamp(0., 1.))
}
pub fn pixel(
    id: i32,
    p: f64,
    pt: [f64; 4],
    first: [f64; 3],
    second: [f64; 3],
    black: bool,
    radial: bool,
) -> [f64; 3] {
    let [dx, dy, mut z, u] = pt;
    let r = (dx * dx + dy * dy + z * z).sqrt();
    let a = dy.atan2(dx) / TAU;
    let (x, y) = if radial && !matches!(id, 15 | 16 | 20 | 21 | 33) {
        z = 0.;
        (0.5 + r, 0.5 + r)
    } else {
        (0.5 + dx, 0.5 + dy)
    };
    let seed = ((x * 73.).floor() * 13.7 + (y * 42.).floor() * 23.1).sin() * 19.;
    let cloud = wave(x * 1.5 + p + 0.42 * wave(y + p * 0.7));
    let (c, b, floor) = match id {
        1 => (first, wave(p), 0.05),
        2 => (hue(p), 1., 0.),
        3 => (hue(p - x), 1., 0.),
        4 => (first, trail(p - x), 0.04),
        5 => (first, wave(p - 2. * x), 0.06),
        6 => (
            hue(0.38 + 0.39 * cloud),
            0.32 + 0.68 * wave(y + cloud - p),
            0.,
        ),
        7 => (
            hue(0.012 + 0.12 * cloud),
            0.18 + 0.82 * wave(2. * y + p * 2. + seed * 0.024),
            0.,
        ),
        8 => (
            hue(0.48 + 0.17 * wave(x + p)),
            0.3 + 0.7 * wave(y * 3. + cloud - p),
            0.,
        ),
        9 => (hue(cloud + wave(r * 3. - p) + p * 0.3), 0.86, 0.),
        10 => (
            [25., 255., 115.],
            trail(p - y + (x * 35.).floor().sin()),
            0.035,
        ),
        11 => ([180., 211., 255.], wave(seed + p * 0.7).powi(16), 0.04),
        12 => ([255., cloud * 60., 12.], 0.1 + 0.9 * cloud.powi(3), 0.),
        13 => (
            [120. + 135. * cloud, 220., 255.],
            0.2 + 0.8 * wave(seed + p),
            0.,
        ),
        14 => (hue(0.78 + 0.32 * y + 0.06 * wave(p + x)), 0.96, 0.),
        15 => ([35., 255., 138.], trail(p - a), 0.055),
        16 => (hue(a * 4. - p), wave(a * 4. + 6. * r - 2. * p), 0.36),
        17 => (
            first,
            wave(p).powi(24).max(0.7 * wave(p - 0.18).powi(30)),
            0.08,
        ),
        18 => {
            let w = wave(6. * (x + y) - p);
            ([255., 48. + 180. * w, 125. + 124. * w], 1., 0.)
        }
        19 => (
            hue(0.21 + 0.14 * cloud),
            0.14 + 0.86 * wave(x - cloud + y - p),
            0.,
        ),
        20 => (first, wave(r * 2. - p).powi(7), 0.04),
        21 => (hue(a + 3. * r - p), wave(a * 2. + 6. * r - 2. * p), 0.3),
        22 => (first, trail(p - x).max(trail(p + x)), 0.05),
        23 => (
            hue(0.52 + 0.13 * wave(p + y)),
            0.18 + 0.82 * wave(5. * x - y + p).powi(4),
            0.,
        ),
        24 => (
            hue(x * 0.85 + y * 0.45 + z - p),
            0.75 + 0.25 * wave(x + y - p),
            0.,
        ),
        25 => (
            hue(0.015 + 0.1 * cloud),
            0.22 + 0.78 * wave(y * 2. - p * 2. + cloud).powi(2),
            0.,
        ),
        26 => (
            hue(0.49 + 0.13 * wave(x + y - p)),
            0.4 + 0.6 * wave(x * 2. + y - p),
            0.,
        ),
        27 => ([255., 12., 35.], wave(p - x * 0.7 - y * 0.3), 0.12),
        28 => (
            hue(if wave(x * 2. - p) > 0.5 { 0.48 } else { 0.78 }),
            trail(p - x - y * 0.6),
            0.18,
        ),
        29 => {
            let q = wave(p * 2. - x * 0.3 - y * 0.2).powi(12);
            ([35. + 220. * q, 45. + 210. * q, 130. + 125. * q], q, 0.25)
        }
        31 => (first, trail(p - u), 0.08),
        32 => (first, wave(seed + p * (1. + u)).powi(30), 0.02),
        33 => (hue(r - p), wave(2. * r - p).powi(5), 0.08),
        40 => {
            let w = wave(x + y * 0.2 + z - p);
            (
                std::array::from_fn(|i| first[i] + (second[i] - first[i]) * w),
                1.,
                0.,
            )
        }
        _ => (first, 1., 0.),
    };
    let level = if floor > 0. && black {
        ((b - 0.035) / 0.965).max(0.)
    } else {
        floor + (1. - floor) * b
    };
    c.map(|n| n * level)
}

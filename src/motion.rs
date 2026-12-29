// Native samples and the preview use this same source. High byte = palette coordinate,
// low byte = light. Distances are in the editor's normalised case space.
use std::f64::consts::TAU;
fn f(x: f64) -> f64 {
    x - x.floor()
}
fn band(x: f64, w: f64) -> f64 {
    (1. - x.abs() / w).max(0.)
}
fn seed(x: f64) -> f64 {
    f((x * 93.37 + 7.1).sin() * 43758.5453)
}
fn pulse(x: f64) -> f64 {
    0.5 + 0.5 * (TAU * x).cos()
}
#[no_mangle]
pub extern "C" fn motion(id: i32, x: f64, y: f64, z: f64, u: f64, t: f64, bass: f64) -> i32 {
    let r = (x * x + y * y + z * z).sqrt();
    let a = y.atan2(x) / TAU;
    let (h, v) = match id {
        56 => {
            let n = (t * 2.).floor();
            let age = f(t * 2.);
            let bolt = |p: f64| {
                (seed(n) - 0.5) * 0.56 + 0.06 * (p * 18. + n).sin() + 0.025 * (p * 48.).sin()
            };
            let mut hit = band(x - bolt(y), 0.11);
            for i in 0..4 {
                let j = i as f64;
                let dy = y + 0.38 - j * 0.17;
                if (0.0..0.32).contains(&dy) {
                    hit = hit.max(
                        band(
                            x - bolt(y - dy)
                                - dy * (seed(n + j + 1.) - 0.5) * 3.
                                - 0.02 * (dy * 73.).sin(),
                            0.08,
                        ) * (1. - dy * 2.),
                    );
                }
            }
            (
                hit,
                hit * band(y + 0.6 - age * 1.9, 0.72) * (0.55 + 0.45 * pulse(age * 4.)),
            )
        }
        57 => {
            let s = pulse(
                1.6 * x + y + 0.33 * (8. * y + t * 4.).sin() + 0.25 * (9. * x - t * 5.).cos() + t,
            );
            (s, 0.3 + 0.7 * s.sqrt())
        }
        58 => {
            let q = pulse(3. * a + 2. * t + 1.45 * (r + 0.01).ln());
            (
                f(r * 3. + t + a),
                q.sqrt() * ((r - 0.045) * 15.).clamp(0., 1.),
            )
        }
        59 => {
            let j = f(t * 2. - u - 0.04 * (u * 71. + (t * 19.).floor()).sin());
            (1. - j * 3., band(j, 0.27).powi(2))
        }
        60 => {
            let mut best: f64 = 0.;
            for i in 0..3 {
                let k = i as f64;
                let d = y + 0.24
                    - 0.19 * k
                    - 0.14 * (x * 7. + t * 2. + k).sin()
                    - 0.07 * (x * 15. - t * 3.).sin();
                best = best.max(band(d, 0.22) * (0.55 + 0.45 * pulse(x * 8. + k + t)));
            }
            (pulse(x + y + t * 0.28), best)
        }
        61 => {
            // Equal masses on parallel tracks exchange velocities on contact.
            let mut best = 0.;
            let mut hue = 0.;
            for j in 0..4 {
                let k = j as f64;
                let lane = k * 0.22 - 0.34;
                let q = f(t * (0.57 + k * 0.09) + k * 0.27) * 2. - 1.;
                let dx = (f(t * 0.45 + k * 0.23) * 2. - 1.).abs() * 0.48;
                for side in [-1., 1.] {
                    let px = side * (0.035 + dx);
                    let py = lane + 0.28 * q * q;
                    let b = band((x - px).hypot(y - py), 0.15);
                    if b > best {
                        best = b;
                        hue = (k + if side > 0. { 1. } else { 0. }) / 4.;
                    }
                }
            }
            (hue, best)
        }
        62 => {
            let age = bass;
            (age, band(r - age * 0.96, 0.15) * (1. - age).clamp(0., 1.))
        }
        63 => {
            let mut v: f64 = 0.;
            let mut h = 0.;
            for i in 0..12 {
                let k = i as f64;
                let d = f(t * (0.52 + seed(k) * 0.76) + seed(k + 2.)) * 1.7 - 0.68 - y;
                let b = band(x - seed(k + 4.) + 0.5 + 0.12 * y, 0.13) * band(d - 0.11, 0.18);
                if b > v {
                    v = b;
                    h = seed(k + 5.);
                }
            }
            (h, v)
        }
        64 => {
            let d = x
                - 0.28 * (t * 3.).sin()
                - 0.11 * (y * 12. + t * 6.).sin()
                - 0.05 * (y * 34. - t * 11.).sin();
            (
                (0.5 + 4. * d).clamp(0., 1.),
                0.5 + 0.28 * pulse(y * 6. + t * 4. + x) + 0.22 * band(d, 0.11),
            )
        }
        65 => {
            let d = f(t - u);
            (f(u + t * 0.4), band(d, 0.25).max(band(f(d + 0.5), 0.09)))
        }
        _ => (0., 0.),
    };
    ((h.clamp(0., 1.) * 255.).round() as i32) * 256 + (v.clamp(0., 1.) * 255.).round() as i32
}

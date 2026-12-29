// A plan is built once per routing/profile change. Colour tables preserve
// the editor's exact stop interpolation without parsing gradients each tick.
use serde::Deserialize;
use serde_json::{json, Value};
type Colour = [f64; 3];
#[derive(Deserialize)]
pub struct Plan {
    routes: std::collections::HashMap<String, Vec<usize>>,
    layers: Vec<Layer>,
    count: usize,
}
#[derive(Deserialize)]
struct Layer {
    mode: i32,
    first: Colour,
    second: Colour,
    black: bool,
    radial: bool,
    speed: f64,
    alpha: f64,
    brightness: f64,
    transparent: bool,
    blend: String,
    palette: Vec<Colour>,
    pts: Vec<Option<[f64; 4]>>,
}
impl Plan {
    pub fn animated(&self) -> bool {
        self.layers.iter().any(|l| !matches!(l.mode, 0 | 30))
    }
    pub fn frame(&self, t: f64, impact: Option<f64>) -> Value {
        let mut rgb = vec![[0.; 3]; self.count];
        for layer in &self.layers {
            for (out, p) in rgb.iter_mut().zip(&layer.pts) {
                let Some([x, y, z, u]) = *p else { continue };
                let c = if matches!(layer.mode, 0 | 30) {
                    [x, y, z]
                } else if layer.mode < 56 {
                    crate::classic_fx::pixel(
                        layer.mode,
                        t * layer.speed,
                        [x, y, z, u],
                        layer.first,
                        layer.second,
                        layer.black,
                        layer.radial,
                    )
                    .map(|n| n * layer.brightness)
                } else if u < 0. {
                    [0.; 3]
                } else {
                    let age = impact.map_or(2., |at| (t - at) * layer.speed.abs());
                    let code = crate::motion::motion(layer.mode, x, y, z, u, t * layer.speed, age);
                    layer.palette[(code >> 8) as usize]
                        .map(|v| v * (code & 255) as f64 / 255. * layer.brightness)
                };
                if layer.transparent && c.iter().all(|n| *n < 0.5) {
                    continue;
                }
                for (a, b) in out.iter_mut().zip(c) {
                    let next = match layer.blend.as_str() {
                        "Add" => (*a + b).min(255.),
                        "Multiply" => *a * b / 255.,
                        "Screen" => 255. - (255. - *a) * (255. - b) / 255.,
                        _ => b,
                    };
                    *a += (next - *a) * layer.alpha;
                }
            }
        }
        let packed: Vec<_> = rgb
            .into_iter()
            .map(|c| {
                c.into_iter()
                    .fold(0u32, |v, n| v << 8 | n.round().clamp(0., 255.) as u32)
            })
            .collect();
        let mut out = json!({});
        for (key, route) in &self.routes {
            out[key] = json!(route
                .iter()
                .map(|i| i
                    .checked_sub(1)
                    .and_then(|n| packed.get(n))
                    .copied()
                    .unwrap_or_default())
                .collect::<Vec<_>>())
        }
        out
    }
}

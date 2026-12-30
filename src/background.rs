use rquickjs::{Context, Function, Runtime};
use serde_json::Value;
use std::time::Instant;

// Store packed RGB in RAM only. Quantise a repeating scene at its configured LED rate.
// A hardware or profile change discards the cycle before rendering another frame.
struct Cycle {
    period: f64,
    frames: Vec<Option<Vec<(String, Vec<u32>)>>>,
}
impl Cycle {
    fn new(spec: &Value) -> Option<Self> {
        let period = spec["period"].as_f64()?;
        if !(0.2..=21.).contains(&period) {
            return None;
        }
        let count = (period * spec["fps"].as_f64()?).round().clamp(4., 600.) as usize;
        if spec["pixels"].as_u64()?.saturating_mul(count as u64) > 1_000_000 {
            return None;
        }
        Some(Self {
            period,
            frames: vec![None; count],
        })
    }
    fn position(&self, time: f64) -> usize {
        ((time / self.period).fract() * self.frames.len() as f64) as usize % self.frames.len()
    }
    fn recall(&self, t: f64) -> Option<Value> {
        let mut out = serde_json::json!({});
        for (key, rgb) in self.frames[self.position(t)].as_ref()? {
            out[key] = serde_json::json!(rgb);
        }
        Some(serde_json::json!({"frame":out}))
    }
    fn record(&mut self, t: f64, out: &Value) {
        if let Some(f) = out.as_object() {
            let i = self.position(t);
            self.frames[i] = Some(
                f.iter()
                    .map(|(k, v)| {
                        (
                            k.clone(),
                            v.as_array()
                                .into_iter()
                                .flatten()
                                .map(|c| c.as_u64().unwrap_or_default() as u32)
                                .collect(),
                        )
                    })
                    .collect(),
            );
        }
    }
}
pub struct Engine {
    ctx: Context,
    plan: std::cell::RefCell<Option<crate::native_frame::Plan>>,
    impact: std::cell::Cell<Option<f64>>,
    cache: std::cell::RefCell<Option<Cycle>>,
    epoch: Instant,
    offset: f64,
}
impl Engine {
    pub fn new(offset: f64) -> Option<Self> {
        let rt = Runtime::new().ok()?;
        rt.set_memory_limit(128 * 1024 * 1024);
        rt.set_max_stack_size(1024 * 1024);
        let ctx = Context::full(&rt).ok()?;
        ctx.with(|c| -> rquickjs::Result<()> {
            let native = Function::new(
                c.clone(),
                |id: i32, x: f64, y: f64, z: f64, u: f64, t: f64, b: f64| {
                    crate::motion::motion(id, x, y, z, u, t, b)
                },
            )?;
            c.globals().set("nativeMotion", native)?;
            c.eval::<(), _>(include_str!("background.js"))?;
            Ok(())
        })
        .ok()?;
        Some(Self {
            ctx,
            cache: Default::default(),
            epoch: Instant::now(),
            plan: Default::default(),
            impact: Default::default(),
            offset,
        })
    }
    pub fn step(&self, input: &Value, paint: bool) -> Option<Value> {
        let time = self.offset + self.epoch.elapsed().as_secs_f64();
        if input.get("commands").is_some()
            || input.get("hardware").is_some()
            || input.get("init").is_some()
            || input.get("app").is_some()
        {
            self.cache.replace(None);
        }
        if paint && input.as_object().is_some_and(|m| m.is_empty()) {
            if let Some(v) = self.cache.borrow().as_ref().and_then(|c| c.recall(time)) {
                return Some(v);
            }
            if let Some(plan) = self.plan.borrow().as_ref() {
                return Some(if plan.animated() {
                    serde_json::json!({"frame":plan.frame(time,self.impact.get())})
                } else {
                    serde_json::json!({})
                });
            }
        }
        let mut response: Value = self.ctx.with(|c| {
            let f: Function = c.globals().get("step").ok()?;
            let result: rquickjs::Result<String> = f.call((input.to_string(), time, paint));
            if result.is_err() {
                eprintln!("Background engine error {:?}", c.catch());
            }
            serde_json::from_str(&result.ok()?).ok()
        })?;
        if let Some(t) = response["impact"].as_f64() {
            self.impact.set(Some(t));
        }
        let fresh = response.get("plan").is_some();
        if response["flags"].is_object() && !paint {
            self.plan.replace(None);
        }
        if fresh {
            self.cache.replace(Cycle::new(&response["cycle"]));
            *self.plan.borrow_mut() = serde_json::from_value(response["plan"].take()).ok()?;
        }
        if paint {
            if let Some(plan) = self.plan.borrow().as_ref() {
                if fresh || plan.animated() {
                    response["frame"] = plan.frame(time, self.impact.get());
                }
            }
        }
        if let Some(c) = self.cache.borrow_mut().as_mut() {
            c.record(time, &response["frame"]);
        }
        Some(response)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn sleeping_frames_and_commands() {
        let engine = Engine::new(0.).unwrap();
        let mut init = json!({"init":true,"active":0,"room":{"items":[]},"hardware":{"outputs":[{"key":"port","n":5}]},"project":{
    "slot":0,"groups":{},"on":true,"settings":{"vendors":[true,false,false],"live":true},
    "devices":[{"name":"Strip","kind":"strip","id":"a","w":300,"h":24,"n":5,"x":0,"y":0,"z":0,"rx":0,"ry":0,"rz":0,"start":0,"out":"port","remap":{}}],
    "profiles":[{"name":"A","layers":[{"on":true,"mode":0,"alpha":100,"brightness":100,"speed":25,"origin":50,"density":100,"angle":0,"a":"#ff0000","b":"#0033ff"}]}]}});
        let r = engine.step(&init, true).unwrap();
        assert_eq!(r["frame"]["port"][0], 16711680);
        assert_eq!(r["idle"], true);
        let mut limited = init.clone();
        limited["project"]["devices"][0]["caps"] = json!({"0":50,"1":0});
        let other = Engine::new(0.).unwrap();
        let out = other.step(&limited, true).unwrap();
        assert_eq!(out["frame"]["port"][0], 128 << 16);
        assert_eq!(out["frame"]["port"][1], 0);
        assert_eq!(out["frame"]["port"][2], 16711680);
        limited["project"]["settings"]["returnProfile"] = json!(true);
        let mut game = limited["project"]["profiles"][0].clone();
        game["exe"] = json!("TEST.exe");
        limited["project"]["profiles"]
            .as_array_mut()
            .unwrap()
            .push(game);
        other.step(&limited, true).unwrap();
        assert_eq!(
            other.step(&json!({"app":"test.exe"}), true).unwrap()["save"]["slot"],
            1
        );
        assert_eq!(
            other.step(&json!({"app":"desktop.exe"}), true).unwrap()["save"]["slot"],
            0
        );
        assert!(engine.step(&json!({}), true).unwrap()["frame"].is_null());
        let off = engine.step(&json!({"commands":["toggle"]}), true).unwrap();
        assert_eq!(off["frame"]["port"][0], 0);
        assert_eq!(off["status"]["on"], false);
        for id in 0..78 {
            init["project"]["profiles"][0]["layers"][0]["mode"] = json!(id);
            let out = engine
                .step(&init, true)
                .unwrap_or_else(|| panic!("mode {id}"));
            assert_eq!(out["frame"]["port"].as_array().unwrap().len(), 5);
        }
    }
}

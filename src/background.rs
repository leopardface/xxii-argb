use rquickjs::{Context, Function, Runtime};
use serde_json::Value;
use std::time::Instant;

pub struct Engine {
    ctx: Context,
    plan: std::cell::RefCell<Option<crate::native_frame::Plan>>,
    impact: std::cell::Cell<Option<f64>>,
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
            epoch: Instant::now(),
            plan: Default::default(),
            impact: Default::default(),
            offset,
        })
    }
    pub fn step(&self, input: &Value, paint: bool) -> Option<Value> {
        let time = self.offset + self.epoch.elapsed().as_secs_f64();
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
        if fresh {
            *self.plan.borrow_mut() = serde_json::from_value(response["plan"].take()).ok()?;
        }
        if paint {
            if let Some(plan) = self.plan.borrow().as_ref() {
                if fresh || plan.animated() {
                    response["frame"] = plan.frame(time, self.impact.get());
                }
            }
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
        assert!(engine.step(&json!({}), true).unwrap()["frame"].is_null());
        let off = engine.step(&json!({"commands":["toggle"]}), true).unwrap();
        assert_eq!(off["frame"]["port"][0], 0);
        assert_eq!(off["status"]["on"], false);
        for id in 0..66 {
            init["project"]["profiles"][0]["layers"][0]["mode"] = json!(id);
            let out = engine
                .step(&init, true)
                .unwrap_or_else(|| panic!("mode {id}"));
            assert_eq!(out["frame"]["port"].as_array().unwrap().len(), 5);
        }
    }
}

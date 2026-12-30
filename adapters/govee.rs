#![cfg(any(windows, test))]
#[cfg(windows)]
#[path = "../src/protected.rs"]
mod protected;
include!("common.rs");
include!("local.rs");
use serde_json::json;
struct Device(std::net::UdpSocket, Option<bool>);
impl Device {
    fn connect(_: bool) -> Result<(Self, Vec<Output>)> {
        let (ip, _) = config("govee")?;
        let s = std::net::UdpSocket::bind("0.0.0.0:0").map_err(err)?;
        s.connect((ip, 4003)).map_err(err)?;
        Ok((
            Self(s, None),
            vec![output("Govee · LAN".into(), format!("govee-{ip}"), 11, 1)],
        ))
    }
    fn send(&self, cmd: &str, data: serde_json::Value) -> Result<()> {
        self.0
            .send(
                json!({"msg":{"cmd":cmd,"data":data}})
                    .to_string()
                    .as_bytes(),
            )
            .map_err(err)?;
        Ok(())
    }
    fn write(&mut self, _: usize, rgb: &[[u8; 3]]) -> Result<()> {
        let Some(&[r, g, b]) = rgb.first() else {
            return Ok(());
        };
        let max = r.max(g).max(b) as u32;
        let on = max > 0;
        if self.1 != Some(on) {
            self.send("turn", json!({"value":on as u8}))?;
            self.1 = Some(on);
        }
        if on {
            let ch = |c: u8| c as u32 * 255 / max;
            self.send("brightness", json!({"value":(max*100/255).max(1)}))?;
            self.send(
                "colorwc",
                json!({"color":{"r":ch(r),"g":ch(g),"b":ch(b)},"colorTemInKelvin":0}),
            )?;
        }
        Ok(())
    }
}
#[test]
fn lan_colour_and_blackout() {
    let receiver = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    receiver
        .set_read_timeout(Some(std::time::Duration::from_secs(1)))
        .unwrap();
    let sender = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    sender.connect(receiver.local_addr().unwrap()).unwrap();
    let mut lamp = Device(sender, None);
    lamp.write(0, &[[128, 0, 0]]).unwrap();
    lamp.write(0, &[[0, 0, 0]]).unwrap();
    let next = || {
        let mut data = [0; 512];
        let n = receiver.recv(&mut data).unwrap();
        serde_json::from_slice::<serde_json::Value>(&data[..n]).unwrap()["msg"].clone()
    };
    assert_eq!(next()["data"]["value"], 1);
    assert_eq!(next()["data"]["value"], 50);
    assert_eq!(next()["data"]["color"]["r"], 255);
    assert_eq!(next()["data"]["value"], 0);
}

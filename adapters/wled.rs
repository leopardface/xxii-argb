#![cfg(any(windows, test))]
#[cfg(windows)]
#[path = "../src/protected.rs"]
mod protected;
include!("common.rs");
include!("local.rs");
struct Device(std::net::UdpSocket);
impl Device {
    fn connect(_: bool) -> Result<(Self, Vec<Output>)> {
        let (ip, c) = config("wled")?;
        let n = c["count"]
            .as_u64()
            .filter(|n| (1..=490).contains(n))
            .ok_or("Setup requires 1–490 LEDs")? as usize;
        let s = std::net::UdpSocket::bind("0.0.0.0:0").map_err(err)?;
        s.connect((ip, 21324)).map_err(err)?;
        Ok((
            Self(s),
            vec![output("WLED · DRGB".into(), format!("wled-{ip}-{n}"), 0, n)],
        ))
    }
    fn write(&mut self, _: usize, rgb: &[[u8; 3]]) -> Result<()> {
        let mut buf = vec![2, 5];
        buf.extend_from_slice(rgb.as_flattened());
        self.0.send(&buf).map_err(err)?;
        Ok(())
    }
}
#[test]
fn drgb_packet() {
    let receiver = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    receiver
        .set_read_timeout(Some(std::time::Duration::from_secs(1)))
        .unwrap();
    let sender = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    sender.connect(receiver.local_addr().unwrap()).unwrap();
    Device(sender).write(0, &[[1, 2, 3], [255, 0, 9]]).unwrap();
    let mut buf = [0; 32];
    let n = receiver.recv(&mut buf).unwrap();
    assert_eq!(&buf[..n], &[2, 5, 1, 2, 3, 255, 0, 9]);
}

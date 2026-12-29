use super::*;
#[derive(Clone, Debug)]
pub struct Map {
    pub name: String,
    pub children: Vec<Map>,
    pub part: Option<Part>,
    pub key: String,
    pub choice: usize,
    pub flash: Option<f32>,
    original: Option<(u32, Vec<(f32, f32)>)>,
    pub kind: u32,
    pub pts: Vec<(f32, f32)>,
}
pub const TYPES: [&str; 7] = ["Auto", "Fan", "Strip", "Ring", "Panel", "RAM", "Mat"];
pub type Layout = std::sync::Arc<Vec<Map>>;
pub type Places = std::collections::BTreeMap<(usize, usize), (i32, i32)>;
impl Map {
    pub fn new(name: String, kind: u32, n: usize) -> Self {
        let pts = (0..n)
            .map(|i| {
                let f = i as f32 / n.max(1) as f32;
                match kind {
                    1 | 2 | 16 => {
                        let w = match kind {
                            1 => 22,
                            2 => 7,
                            _ => 5,
                        };
                        (
                            (i % w) as f32 / (w - 1) as f32,
                            (i / w) as f32 / ((n.div_ceil(w)).saturating_sub(1).max(1)) as f32,
                        )
                    }
                    4 => {
                        let a = f * 4.;
                        match a as u32 {
                            0 => (a, 0.),
                            1 => (1., a - 1.),
                            2 => (3. - a, 1.),
                            _ => (0., 4. - a),
                        }
                    }
                    2001 => (0.5, i as f32 / n.saturating_sub(1).max(1) as f32),
                    2002 => {
                        let cols = (n as f32).sqrt().ceil() as usize;
                        (
                            (i % cols) as f32 / (cols - 1).max(1) as f32,
                            (i / cols) as f32 / (n.div_ceil(cols) - 1).max(1) as f32,
                        )
                    }
                    8 | 256 | 2003 | 2004 | 2005 => {
                        let a = f * std::f32::consts::TAU;
                        (0.5 + 0.5 * a.sin(), 0.5 - 0.5 * a.cos())
                    }
                    _ => (i as f32 / n.saturating_sub(1).max(1) as f32, 0.5),
                }
            })
            .collect();
        Self {
            key: String::new(),
            children: vec![],
            part: None,
            name,
            kind,
            pts,
            choice: 0,
            flash: None,
            original: None,
        }
    }
    pub fn set_type(&mut self, k: usize) {
        if k >= TYPES.len() || self.choice == k {
            return;
        }
        if let Some((kind, pts)) = self.original.take() {
            self.kind = kind;
            self.pts = pts
        }
        self.choice = k;
        if k > 0 {
            let kind = [0, 2003, 0, 2004, 2002, 2001, 4][k];
            let new = Self::new(String::new(), kind, self.pts.len());
            self.original = Some((self.kind, std::mem::replace(&mut self.pts, new.pts)));
            self.kind = kind;
        }
    }
    pub fn flashing(&self, t: f32) -> bool {
        self.flash
            .is_some_and(|start| (0.0..3.0).contains(&(t - start)))
    }
    pub fn assign_id(&mut self, v: usize, j: usize) {
        if self.key.is_empty() {
            let name = self
                .name
                .as_bytes()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>();
            self.key = format!("{v}-{j}-{name}-{}", self.pts.len())
        }
    }
    pub fn coords(&mut self, p: Vec<(f32, f32)>) {
        if p.len() != self.pts.len() || p.iter().any(|(x, y)| !x.is_finite() || !y.is_finite()) {
            return;
        }
        let (mut lo, mut hi) = ((f32::MAX, f32::MAX), (f32::MIN, f32::MIN));
        for &(x, y) in &p {
            lo = (lo.0.min(x), lo.1.min(y));
            hi = (hi.0.max(x), hi.1.max(y))
        }
        if lo == hi {
            return;
        }
        let scale = |a: f32, b: f32, c: f32| if b == c { 0.5 } else { (a - b) / (c - b) };
        self.pts = p
            .into_iter()
            .map(|(x, y)| (scale(x, lo.0, hi.0), scale(y, lo.1, hi.1)))
            .collect()
    }
    pub fn size(&self) -> (i32, i32) {
        let (w, h) = match self.kind {
            1 => (430, 230),
            2 => (100, 150),
            4 => (234, 151),
            8 | 256 => (88, 88),
            2003 | 2004 | 2005 => (116, 116),
            2002 => (144, 144),
            2001 => (30, 134),
            2006 => (310, 45),
            16 => (88, 77),
            _ => (if self.pts.len() > 24 { 560 } else { 202 }, 22),
        };
        if self.part.is_some_and(|p| p.turn % 2 == 1) {
            (h.min(386), w.min(386))
        } else {
            (w, h)
        }
    }
    pub fn pos(&self, v: usize, j: usize, places: &Places) -> (i32, i32) {
        if let Some(p) = self.part {
            return self.bound(p.xy);
        }
        if self.key.starts_with("usb-") && !places.contains_key(&(v, j)) {
            return self.bound((50, 99 + 62 * j as i32));
        }
        let (x, y) = places
            .get(&(v, j))
            .copied()
            .unwrap_or_else(|| match (v, j) {
                (0, 0) => (47, 92),
                (0, 1) => (529, 109),
                (0, 2) => (446, 84),
                (0, 3) => (45, 280),
                (0, 4) => (192, 284),
                (0, 5) => (468, 334),
                (1, 0) => (53, 419),
                (2, 0) if v == 2 && self.kind == 1 => (38, 238),
                (2, 0) => (435, 338),
                _ => (
                    30 + (j as i32 * 157) % 476,
                    55 + (j as i32 * 72 + v as i32 * 97) % 421,
                ),
            });
        self.bound((x, y))
    }
    pub fn bound(&self, (x, y): (i32, i32)) -> (i32, i32) {
        let (w, h) = self.size();
        (x.clamp(12, 1873 - w), y.clamp(79, 1129 - h))
    }
    pub fn sample(&self, s: Scene, t: f32, i: usize, origin: (i32, i32)) -> [u8; 3] {
        if self.flashing(t) {
            return if (t - self.flash.unwrap()).fract() < 0.5 {
                [165; 3]
            } else {
                [0; 3]
            };
        }
        let (x, y) = self.pts[i];
        let (w, h) = self.size();
        s.xy(
            t,
            (origin.0 as f32 + 9. + x * (w - 18) as f32) / 754.,
            (origin.1 as f32 + 9. + y * (h - 18) as f32) / 490.,
        )
    }
}
pub fn chroma() -> Layout {
    std::sync::Arc::new(
        [
            ("Huntsman V2 - standard SDK", 1, 132),
            ("Basilisk V3 Pro - SDK grid", 2, 63),
            ("Mouse mat", 4, 15),
            ("Headset", 8, 5),
            ("Keypad", 16, 20),
            ("Chroma Link", 0, 5),
        ]
        .into_iter()
        .map(|(n, k, c)| Map::new(n.into(), k, c))
        .collect(),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mapping() {
        let mut m = Map::new("Corsair".into(), 0, 3);
        m.coords(vec![(10., 5.), (30., 10.), (50., 15.)]);
        assert_eq!(m.pts, vec![(0., 0.), (0.5, 0.5), (1., 1.)]);
        let s = Scene::default();
        assert_ne!(
            m.sample(s, 0., 1, (100, 100)),
            m.sample(s, 0., 1, (350, 100))
        );
        for k in [0, 1, 2, 4, 8, 16, 256] {
            let map = Map::new("Test".into(), k, 65);
            let mut p = Places::new();
            p.insert((1, 1), (1500, 1500));
            let (x, y) = map.pos(1, 1, &p);
            let (w, h) = map.size();
            assert!(x + w <= 1885 && y + h <= 1141)
        }
    }
    #[test]
    fn all_presets() {
        let mut results = std::collections::HashSet::new();
        for mode in 0..MODES.len() {
            let s = Scene {
                mode,
                ..Scene::default()
            };
            let frame: Vec<_> = (0..48)
                .map(|i| s.xy(i as f32 * 0.13, (i % 8) as f32 / 8., (i / 8) as f32 / 6.))
                .collect();
            assert!(frame.iter().flatten().all(|&x| x <= 166));
            assert!(results.insert(frame));
            assert_eq!(Scene::parse(&s.encode()), Some(s));
        }
    }
}

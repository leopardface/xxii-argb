use super::*;
pub const KINDS: [&str; 7] = ["Fan", "CPU pump", "Strip", "RAM", "Ring", "Panel", "Mat"];
const IDS: [u32; 7] = [2003, 2005, 0, 2001, 2004, 2002, 4];
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Part {
    pub n: usize,
    pub kind: usize,
    pub turn: usize,
    pub xy: (i32, i32),
}
impl Part {
    pub fn new(kind: usize, n: usize, i: usize) -> Self {
        let k = i as i32;
        Self {
            n,
            kind,
            turn: 0,
            xy: if kind == 3 {
                (155 + 95 * (k % 6), 115 + 185 * ((k / 6) % 2))
            } else if kind == 2 {
                (60, 100 + 49 * (k % 8))
            } else {
                (42 + 168 * (k % 4), 108 + 183 * ((k / 4) % 2))
            },
        }
    }
    pub fn map(self, i: usize) -> Map {
        let mut m = Map::new(
            format!("{} {}", KINDS[self.kind], i + 1),
            IDS[self.kind],
            self.n,
        );
        m.part = Some(self);
        for p in &mut m.pts {
            for _ in 0..self.turn {
                *p = (1. - p.1, p.0);
            }
        }
        m
    }
}
pub type Saved = std::collections::BTreeMap<String, Vec<Part>>;
pub fn encode(key: &str, parts: &[Part]) -> String {
    let mut s = format!("split {key}");
    for p in parts {
        s += &format!(" {}:{}:{}:{}:{}", p.kind, p.n, p.turn, p.xy.0, p.xy.1)
    }
    s.push('\n');
    s
}
pub fn decode(line: &str) -> Option<(String, Vec<Part>)> {
    let mut fields = line.strip_prefix("split ")?.split_whitespace();
    let key = fields.next()?.to_string();
    let mut parts = vec![];
    for item in fields {
        let [k, n, r, x, y]: [usize; 5] = item
            .split(':')
            .map(str::parse)
            .collect::<Result<Vec<_>, _>>()
            .ok()?
            .try_into()
            .ok()?;
        if k >= KINDS.len()
            || !(1..=65536).contains(&n)
            || r > 3
            || x > 1885
            || y > 1141
            || parts.len() >= 64
        {
            return None;
        }
        parts.push(Part {
            kind: k,
            n,
            turn: r,
            xy: (x as i32, y as i32),
        })
    }
    (!parts.is_empty()).then_some((key, parts))
}
pub fn split_id(j: usize, i: usize) -> usize {
    j + 65536 * (i + 1)
}
pub fn parent(j: usize) -> usize {
    j % 65536
}
pub fn child(j: usize) -> Option<usize> {
    (j / 65536).checked_sub(1)
}
pub fn lookup(maps: &[Layout; 3], v: usize, j: usize) -> Option<&Map> {
    let m = maps[v].get(parent(j))?;
    match child(j) {
        Some(i) => m.children.get(i),
        None => Some(m),
    }
}
pub fn keys(maps: &[Layout; 3]) -> Vec<(usize, usize)> {
    let mut out = vec![];
    for (v, list) in maps.iter().enumerate() {
        for (j, m) in list.iter().enumerate() {
            if m.children.is_empty() {
                out.push((v, j))
            } else {
                for i in 0..m.children.len() {
                    out.push((v, split_id(j, i)))
                }
            }
        }
    }
    out
}
impl Map {
    pub fn parts(&self) -> Vec<Part> {
        self.children.iter().filter_map(|m| m.part).collect()
    }
    pub fn apply(&mut self, parts: &[Part]) {
        if parts.iter().map(|p| p.n).sum::<usize>() > self.pts.len() {
            return;
        }
        self.children = parts.iter().enumerate().map(|(i, p)| p.map(i)).collect();
        self.flash = None;
    }
    pub fn output(
        &self,
        s: Scene,
        t: f32,
        i: usize,
        pos: (i32, i32),
        mask: Option<Mask>,
        v: usize,
        j: usize,
    ) -> [u8; 3] {
        if let Some(rgb) = drivers::pixel(&self.key, i) {
            return rgb;
        }
        if let Some(m) = mask {
            return m.color(v, j, i);
        }
        if self.children.is_empty() {
            return self.sample(s, t, i, pos);
        }
        let mut a = 0;
        for m in &self.children {
            if i < a + m.pts.len() {
                return m.sample(s, t, i - a, m.bound(m.part.unwrap().xy));
            }
            a += m.pts.len()
        }
        [0; 3]
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Mask {
    pub v: usize,
    pub j: usize,
    pub start: usize,
    pub end: usize,
}
impl Mask {
    pub fn color(self, v: usize, j: usize, i: usize) -> [u8; 3] {
        if v == self.v && j == self.j && (self.start..self.end).contains(&i) {
            [135, 165, 180]
        } else {
            [0; 3]
        }
    }
}
#[derive(Clone)]
pub struct Edit {
    pub v: usize,
    pub j: usize,
    pub key: String,
    pub name: String,
    pub total: usize,
    pub parts: Vec<Part>,
    pub at: usize,
    pub demo: bool,
    pub slider: bool,
}
impl Edit {
    pub fn new(v: usize, j: usize, m: &Map, demo: bool) -> Self {
        let mut parts = m.parts();
        if parts.is_empty() {
            let kind = match m.choice {
                1 => 0,
                3 => 4,
                4 => 5,
                5 => 3,
                6 => 6,
                _ => 2,
            };
            parts.push(Part::new(kind, 1, 0))
        }
        Self {
            v,
            j: parent(j),
            key: m.key.clone(),
            name: m.name.clone(),
            total: m.pts.len(),
            parts,
            at: child(j).unwrap_or(0),
            demo,
            slider: false,
        }
    }
    pub fn free(&self) -> usize {
        self.total - self.parts.iter().map(|p| p.n).sum::<usize>()
    }
    pub fn mask(&self) -> Mask {
        let start = self.parts[..self.at].iter().map(|p| p.n).sum();
        Mask {
            v: self.v,
            j: self.j,
            start,
            end: start + self.parts[self.at].n,
        }
    }
    pub fn count(&mut self, n: usize) {
        let old = self.parts[self.at].n;
        let mut extra = n.saturating_sub(old + self.free());
        for p in self.parts[self.at + 1..].iter_mut().rev() {
            let d = extra.min(p.n - 1);
            p.n -= d;
            extra -= d
        }
        self.parts[self.at].n = n.saturating_sub(extra).max(1)
    }
    pub fn preset(&mut self, ram: bool) {
        if self.total < 4 {
            return;
        }
        self.parts = (0..4)
            .map(|i| {
                Part::new(
                    if ram {
                        3
                    } else if i == 3 {
                        1
                    } else {
                        0
                    },
                    self.total / 4 + usize::from(i < self.total % 4),
                    i,
                )
            })
            .collect();
        self.at = 0
    }
    pub fn add(&mut self) {
        if self.parts.len() >= 64 {
            return;
        }
        let n = self.parts[self.at].n;
        if self.free() == 0 {
            if n < 2 {
                return;
            }
            self.count(n.div_ceil(2))
        }
        let i = self.at + 1;
        self.parts.insert(
            i,
            Part::new(self.parts[self.at].kind, n.min(self.free()), i),
        );
        self.at = i
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn three_fans_and_pump() {
        let mut root = Map::new("header".into(), 0, 36);
        root.assign_id(1, 0);
        let mut e = Edit::new(1, 0, &root, false);
        assert_eq!(e.mask().end, 1);
        e.preset(false);
        for i in 0..4 {
            e.at = i;
            e.count(if i == 3 { 12 } else { 8 });
            let mask = e.mask();
            assert_eq!(mask.start, i * 8);
            for index in 0..36 {
                let light = root.output(Scene::default(), 0., index, (0, 0), Some(mask), 1, 0);
                assert_eq!(
                    light != [0; 3],
                    (8 * i..if i == 3 { 36 } else { 8 * i + 8 }).contains(&index)
                );
                assert_eq!(mask.color(1, 1, index), [0; 3]);
                assert_eq!(mask.color(2, 0, index), [0; 3]);
            }
        }
        assert_eq!(e.free(), 0);
        e.count(11);
        root.apply(&e.parts);
        assert_eq!(root.children[3].kind, 2005);
        let s = Scene {
            mode: 0,
            ..Scene::default()
        };
        assert_eq!(root.output(s, 0., 35, (0, 0), None, 1, 0), [0; 3]);
        root.children[2].flash = Some(0.);
        for i in 0..35 {
            assert_eq!(
                root.output(s, 0., i, (0, 0), None, 1, 0) == [165; 3],
                (16..24).contains(&i)
            )
        }
        let data = encode(&root.key, &root.parts());
        assert_eq!(decode(&data), Some((root.key.clone(), e.parts)));
    }
    #[test]
    fn ram_rotation_and_limits() {
        let root = Map::new("ram".into(), 0, 32);
        let mut e = Edit::new(2, 0, &root, false);
        e.preset(true);
        assert!(e.parts.iter().all(|p| p.kind == 3 && p.n == 8));
        let vertical = e.parts[0].map(0);
        e.parts[0].turn = 1;
        let horizontal = e.parts[0].map(0);
        assert_eq!(vertical.size(), (30, 134));
        assert_eq!(horizontal.size(), (134, 30));
        assert_eq!(horizontal.pts[0], (1., 0.5));
        e.count(50);
        assert_eq!(e.parts[0].n, 29);
        assert_eq!(e.free(), 0);
        e.count(0);
        assert_eq!(e.parts[0].n, 1);
        e.add();
        assert_eq!(e.parts.len(), 5);
        assert_eq!(e.mask().start, 1);
        assert!(decode("split id 7:4:1:1:2").is_none());
    }
}

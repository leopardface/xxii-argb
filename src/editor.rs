use super::*;
impl Edit {
    pub(super) fn click_panel(&mut self, x: i32, y: i32, drag: bool) -> u8 {
        let hit = |a, b, w, h| x >= a && x < a + w && y >= b && y < b + h;
        if !drag {
            self.slider = hit(482, 357, 568, 34);
            if hit(947, 579, 116, 43) {
                return 1;
            }
            if hit(830, 579, 108, 43) {
                return 2;
            }
            if hit(37, 579, 151, 43) {
                return 3;
            }
            if hit(36, 115, 171, 39) {
                self.preset(true)
            }
            if hit(216, 115, 191, 39) {
                self.preset(false)
            }
            if hit(917, 200, 138, 38) {
                self.count(self.parts[self.at].n + self.free())
            }
            if hit(36, 501, 179, 40) {
                self.add()
            }
            if hit(223, 501, 179, 40) && self.parts.len() > 1 {
                self.parts.remove(self.at);
                self.at = self.at.min(self.parts.len() - 1)
            }
            if hit(319, 167, 40, 31) {
                self.at = self.at.saturating_sub(1)
            }
            if hit(365, 167, 40, 31) {
                self.at = (self.at + 1).min(self.parts.len() - 1)
            }
            let page = self.at / 6 * 6;
            for i in 0..6 {
                if hit(36, 204 + i * 48, 370, 43) && page + (i as usize) < self.parts.len() {
                    self.at = page + i as usize
                }
            }
            for k in 0..KINDS.len() {
                if hit(
                    476 + (k as i32 % 4) * 147,
                    154 + (k as i32 / 4) * 46,
                    138,
                    38,
                ) {
                    let p = &mut self.parts[self.at];
                    p.kind = k;
                }
            }
            for (i, d) in [-10, -1, 1, 10].into_iter().enumerate() {
                if hit([475, 548, 916, 989][i], 288, 65, 43) {
                    self.count(self.parts[self.at].n.saturating_add_signed(d))
                }
            }
            for k in 0..4 {
                if hit(476 + 99 * k, 462, 91, 38) {
                    self.parts[self.at].turn = k as usize
                }
            }
        }
        if self.slider {
            let max = self.total - self.mask().start - (self.parts.len() - self.at - 1);
            self.count(1 + ((x - 486).clamp(0, 560) as usize * (max - 1) + 280) / 560)
        }
        0
    }
    pub(super) unsafe fn panel(&self, c: Canvas) {
        let p = self.parts[self.at];
        let m = self.mask();
        c.rect(0, 0, W, HEIGHT, BG, 0);
        c.text(31, 19, 23, WHITE, "Split output");
        c.text(
            199,
            25,
            15,
            DIM,
            &format!(
                "{}   /   {} LEDs",
                self.name.chars().take(32).collect::<String>(),
                self.total
            ),
        );
        c.text(
            766,
            23,
            15,
            ACC,
            if self.demo {
                "DEMO    /    Preview only"
            } else {
                "LIVE    /    Only the selected LEDs are on"
            },
        );
        c.rect(18, 69, 407, 488, PANEL, 18);
        c.rect(439, 69, 643, 488, PANEL, 18);
        c.text(37, 84, 16, WHITE, "Quick layouts");
        c.button(36, 115, 171, 39, "4 RAM sticks", false);
        c.button(216, 115, 191, 39, "3 fans + CPU pump", false);
        c.text(
            37,
            172,
            14,
            DIM,
            &format!(
                "Wiring order    ·    {} of {}",
                self.at + 1,
                self.parts.len()
            ),
        );
        c.button(319, 167, 40, 31, "‹", false);
        c.button(365, 167, 40, 31, "›", false);
        let mut offset = 0;
        for (i, item) in self.parts.iter().enumerate() {
            if i / 6 == self.at / 6 {
                let y = 204 + (i % 6) as i32 * 48;
                let active = self.at == i;
                c.rect(36, y, 370, 43, if active { 0x204436 } else { TILE }, 9);
                c.text(
                    49,
                    y + 11,
                    15,
                    if active { ACC } else { WHITE },
                    &format!("{:02}    {}", i + 1, KINDS[item.kind]),
                );
                c.text(
                    198,
                    y + 12,
                    14,
                    DIM,
                    &format!("{}–{}", offset + 1, offset + item.n),
                );
                c.text(331, y + 12, 14, WHITE, &format!("{}°", item.turn * 90));
            }
            offset += item.n
        }
        c.button(36, 501, 179, 40, "+ Add device", false);
        c.button(223, 501, 179, 40, "Remove", false);
        c.text(
            476,
            91,
            21,
            WHITE,
            &format!("Device {:02}    /    {}", self.at + 1, KINDS[p.kind]),
        );
        c.text(476, 128, 14, DIM, "Device type");
        for (k, name) in KINDS.iter().enumerate() {
            c.button(
                476 + (k as i32 % 4) * 147,
                154 + (k as i32 / 4) * 46,
                138,
                38,
                name,
                p.kind == k,
            )
        }
        c.button(917, 200, 138, 38, "Use remaining", false);
        c.text(476, 257, 15, WHITE, "LED count");
        c.text(
            772,
            257,
            15,
            ACC,
            &format!("Illuminated range     {} – {}", m.start + 1, m.end),
        );
        for (i, n) in ["−10", "−1", "+1", "+10"].iter().enumerate() {
            c.button([475, 548, 916, 989][i], 288, 65, 43, n, false)
        }
        c.text(715, 292, 24, WHITE, &format!("{} LEDs", p.n));
        c.rect(486, 371, 560, 6, TILE, 5);
        let max = self.total - m.start - (self.parts.len() - self.at - 1);
        let filled = (560 * (p.n - 1) / (max - 1).max(1)) as i32;
        c.rect(486, 371, filled, 6, ACC, 5);
        c.rect(478 + filled, 366, 16, 16, WHITE, 16);
        c.text(
            476,
            397,
            13,
            DIM,
            "Increasing the count can take LEDs from later devices.",
        );
        c.text(476, 434, 15, WHITE, "Rotation");
        for k in 0..4 {
            c.button(
                476 + 99 * k,
                462,
                91,
                38,
                &format!("{}°", k * 90),
                p.turn == k as usize,
            )
        }
        let shape = p.map(self.at);
        let (w, h) = shape.size();
        let ratio = 96.0 / w.max(h) as f32;
        for (u, v) in shape.pts.iter().step_by(p.n.div_ceil(150)) {
            let x = 970 + ((u - 0.5) * (w - 18) as f32 * ratio) as i32;
            let y = 481 + ((v - 0.5) * (h - 18) as f32 * ratio) as i32;
            c.rect(x - 3, y - 3, 7, 7, ACC, 6)
        }
        c.text(
            476,
            521,
            13,
            DIM,
            if self.total < 4 {
                "This output needs at least four LEDs for the quick layouts."
            } else {
                "Set counts in cable order. Select each row to check its range."
            },
        );
        c.button(37, 579, 151, 43, "Restore original", false);
        c.text(
            214,
            591,
            15,
            if self.free() > 0 { 0xffbf71 } else { DIM },
            &format!(
                "{} of {} assigned   ·   {} unused LEDs stay off",
                self.total - self.free(),
                self.total,
                self.free()
            ),
        );
        c.button(830, 579, 108, 43, "Cancel", false);
        c.button(947, 579, 116, 43, "Apply", true);
    }
}

use super::*;
impl usb::Config {
    pub(super) fn controls(&mut self, x: i32, y: i32, auto: [u8; 6]) -> u8 {
        let hit = |a, b, w, h| x >= a && x < a + w && y >= b && y < b + h;
        if hit(932, 573, 132, 44) && (!self.direct || self.resolve(auto).is_ok()) {
            return 1;
        }
        if hit(800, 573, 121, 44) {
            return 2;
        }
        if hit(540, 23, 244, 40) {
            self.direct = false
        }
        if hit(793, 23, 265, 40) {
            self.direct = true
        }
        for i in 0..6 {
            let row = 161 + i as i32 * 58;
            let n = self.counts[i].unwrap_or(auto[i]);
            for (j, v) in [
                None,
                Some(66),
                Some(n.saturating_sub(10)),
                Some(n.saturating_sub(1)),
                Some((n + 1).min(80)),
                Some((n + 10).min(80)),
                Some(0),
            ]
            .into_iter()
            .enumerate()
            {
                if hit(409 + j as i32 * 93, row, 84, 37) {
                    self.counts[i] = v;
                    self.direct = true
                }
            }
        }
        0
    }
    pub(super) unsafe fn draw_ports(self, c: Canvas, detected: Option<[u8; 6]>, status: &str) {
        let auto = detected.unwrap_or_default();
        c.rect(0, 0, W, HEIGHT, BG, 0);
        c.text(34, 25, 23, WHITE, "Razer lighting");
        c.button(540, 23, 244, 40, "Chroma SDK", !self.direct);
        c.button(793, 23, 265, 40, "SDK + USB controller", self.direct);
        c.text(35,77,15,DIM,"Choose USB for the Razer Chroma Addressable RGB Controller. Chroma Link has five virtual zones.");
        c.rect(20, 112, 1060, 402, PANEL, 16);
        for (x, name) in [
            (43, "Output"),
            (152, "Detected"),
            (273, "LED count"),
            (409, "Set the count for each physical port"),
        ] {
            c.text(x, 126, 14, DIM, name)
        }
        for i in 0..6 {
            let row = 161 + i as i32 * 58;
            let n = self.counts[i].unwrap_or(auto[i]);
            c.text(43, row + 7, 16, WHITE, &format!("Port {}", i + 1));
            c.text(
                152,
                row + 7,
                16,
                DIM,
                &detected
                    .map(|d| d[i].to_string())
                    .unwrap_or_else(|| "—".into()),
            );
            c.text(
                273,
                row + 7,
                16,
                ACC,
                &if self.counts[i].is_none() && detected.is_none() {
                    "Auto".into()
                } else {
                    n.to_string()
                },
            );
            for (j, name) in ["Auto", "66 LEDs", "−10", "−1", "+1", "+10", "Off"]
                .iter()
                .enumerate()
            {
                c.button(
                    409 + j as i32 * 93,
                    row,
                    84,
                    37,
                    name,
                    matches!(
                        (j, self.counts[i]),
                        (0, None) | (1, Some(66)) | (6, Some(0))
                    ),
                )
            }
        }
        let note=match self.resolve(auto){Ok(arr)=>format!("{} / 240 LEDs assigned    ·    80 maximum per port    ·    Auto reads counts on connection",arr.iter().map(|&n|n as u32).sum::<u32>()),Err(e)=>e};
        c.text(35, 528, 15, ACC, &note);
        c.text(35, 572, 15, WHITE, &format!("Current status    {}", status));
        c.text(
            35,
            600,
            14,
            DIM,
            "Disable controller lighting in Synapse if it conflicts. USB mode is experimental.",
        );
        c.button(800, 573, 121, 44, "Cancel", false);
        c.button(
            932,
            573,
            132,
            44,
            if self.direct && self.resolve(auto).is_err() {
                "Over limit"
            } else {
                "Apply & scan"
            },
            true,
        );
    }
}

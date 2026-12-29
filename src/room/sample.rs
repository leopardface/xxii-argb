use super::{lighting, Config};
pub(super) fn sample(cfg: &Config, elapsed: f32) -> Option<(String, u8)> {
    let argb_active = cfg.argb_output_enabled && cfg.effect == "Static";
    let phase = elapsed * (0.25 + cfg.effect_speed / 100.0 * 3.75);
    let (color, brightness) = if argb_active {
        let pixels =
            lighting::pixel_frame(&cfg.argb_pattern, &cfg.argb_palette, cfg.argb_pixels, phase);
        if pixels.is_empty() {
            return None;
        }
        let sample = pixels[((phase * 2.0).max(0.0) as usize) % pixels.len()];
        (
            lighting::to_hex(if sample == [0; 3] {
                lighting::parse_hex(&cfg.argb_palette.first().cloned().unwrap_or_default())
                    .unwrap_or([255, 0, 0])
            } else {
                sample
            }),
            ((sample.into_iter().max().unwrap_or(0) as u16 * cfg.brightness as u16 / 255) as u8)
                .max(1),
        )
    } else {
        let (hue, brightness) = match cfg.effect.as_str() {
            "Rainbow" => (phase * 75.0, cfg.brightness),
            "Colour Cycle" => (phase * 22.5, cfg.brightness),
            "Breathing" => (
                0.0,
                ((phase.sin() * 0.5 + 0.5) * cfg.brightness as f32).max(1.0) as u8,
            ),
            "Pulse" => (0.0, if phase.sin() > 0.1 { cfg.brightness } else { 8 }),
            "Ocean" => (185.0 + phase.sin() * 20.0, cfg.brightness),
            "Sunset" => (20.0 + phase.sin() * 25.0, cfg.brightness),
            "Aurora" => (120.0 + phase.sin() * 100.0, cfg.brightness),
            "Strobe (slow)" => (0.0, if phase.sin() > 0.0 { cfg.brightness } else { 1 }),
            _ => return None,
        };
        let color = if matches!(cfg.effect.as_str(), "Breathing" | "Pulse" | "Strobe (slow)") {
            cfg.color.clone()
        } else {
            lighting::to_hex(lighting::hsv_rgb(hue, 0.95, 1.0))
        };
        (color, brightness.max(1))
    };
    Some((color, brightness))
}

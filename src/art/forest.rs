//! Generated backdrop art: the sky gradient and the pine and fog strips
//! (`docs/GAME_DESIGN.md` section 11).
//!
//! The pines are generated from a fixed seed at startup instead of drawn by hand: the
//! strips are wide, and generated art is the same on every run and costs no download.

/// Sky from the top of the level down to the horizon (charcoal to fog, section 11).
const SKY_TOP: [u8; 3] = [0x16, 0x17, 0x1c];
const SKY_HORIZON: [u8; 3] = [0x3a, 0x3f, 0x4b];

/// One parallax row. `follow` is how much of the camera's motion it copies: 1.0 would
/// pin it to the screen (infinitely far), 0.0 to the world.
pub struct Layer {
    pub name: &'static str,
    pub follow: f32,
    /// Horizontal drift in px/s, for fog.
    pub drift: f32,
    pub z: f32,
    pub width: u32,
    pub height: u32,
    pub color: [u8; 4],
    pub trees: TreeStyle,
}

#[derive(Clone, Copy)]
pub enum TreeStyle {
    Pines {
        seed: u32,
        min_h: u32,
        max_h: u32,
        gap: u32,
    },
    Fog,
}

/// Far to near. Farther rows are lighter: they fade into the fog.
pub const LAYERS: [Layer; 4] = [
    Layer {
        name: "Far pines",
        follow: 0.8,
        drift: 0.0,
        z: -9.0,
        width: 160,
        height: 150,
        color: [0x31, 0x35, 0x40, 255],
        trees: TreeStyle::Pines {
            seed: 11,
            min_h: 70,
            max_h: 140,
            gap: 14,
        },
    },
    Layer {
        name: "Fog band",
        follow: 0.7,
        drift: 4.0,
        z: -8.5,
        width: 128,
        height: 40,
        color: [0xb3, 0xb8, 0xc7, 36],
        trees: TreeStyle::Fog,
    },
    Layer {
        name: "Mid pines",
        follow: 0.6,
        drift: 0.0,
        z: -8.0,
        width: 192,
        height: 130,
        color: [0x28, 0x2b, 0x34, 255],
        trees: TreeStyle::Pines {
            seed: 23,
            min_h: 60,
            max_h: 120,
            gap: 22,
        },
    },
    Layer {
        name: "Near pines",
        follow: 0.35,
        drift: 0.0,
        z: -7.0,
        width: 224,
        height: 110,
        color: [0x1f, 0x21, 0x28, 255],
        trees: TreeStyle::Pines {
            seed: 37,
            min_h: 50,
            max_h: 104,
            gap: 36,
        },
    },
];

/// A 2-wide vertical gradient, `rows` tall, with a 2x2 ordered dither, so the steps
/// between the few distinct colors read as pixel-art shading instead of hard bands.
/// It is made at the level's exact height: stretching it would make uneven rows.
pub fn sky_pixels(rows: u32) -> Vec<u8> {
    let rows = rows.max(2);
    let mut out = Vec::with_capacity((2 * rows * 4) as usize);
    for y in 0..rows {
        for x in 0..2u32 {
            let t = y as f32 / (rows - 1) as f32;
            let bias = [0.0, 0.5, 0.75, 0.25][((y % 2) * 2 + x % 2) as usize] / 6.0;
            let step = ((t * 6.0).floor() / 6.0 + bias).min(1.0);
            for c in 0..3 {
                let v = SKY_TOP[c] as f32 + (SKY_HORIZON[c] as f32 - SKY_TOP[c] as f32) * step;
                out.push(v.round() as u8);
            }
            out.push(255);
        }
    }
    out
}

/// Small deterministic generator (xorshift), so the forest is identical on every run.
fn next(state: &mut u32) -> u32 {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
    *state
}

/// Pixels of one strip, top row first. Shapes wrap at the edges so it tiles seamlessly.
pub fn layer_pixels(layer: &Layer) -> Vec<u8> {
    let (w, h) = (layer.width as i32, layer.height as i32);
    let mut alpha = vec![0u8; (w * h) as usize];
    let mut plot = |x: i32, y: i32, a: u8| {
        if (0..h).contains(&y) {
            let i = (y * w + x.rem_euclid(w)) as usize;
            alpha[i] = alpha[i].max(a);
        }
    };
    match layer.trees {
        TreeStyle::Pines {
            seed,
            min_h,
            max_h,
            gap,
        } => {
            let mut rng = seed;
            let mut x = 0;
            while x < w {
                let tree_h = (min_h + next(&mut rng) % (max_h - min_h + 1)) as i32;
                draw_pine(&mut plot, x, h - 1, tree_h);
                x += gap as i32 + (next(&mut rng) % gap) as i32;
            }
            // Forest floor under the trunks, so pits do not show a gap in the forest.
            for y in h - 6..h {
                (0..w).for_each(|x| plot(x, y, 255));
            }
        }
        TreeStyle::Fog => {
            for x in 0..w {
                let phase = x as f32 / w as f32 * std::f32::consts::TAU;
                let top = (h as f32 * (0.35 + 0.15 * (phase * 2.0).sin())) as i32;
                for y in top..h {
                    // Thicker toward the middle of the band, thin at its edges.
                    let edge = (y - top).min(h - 1 - y) as f32 / 6.0;
                    plot(x, y, (edge.min(1.0) * 255.0) as u8);
                }
            }
        }
    }
    let [r, g, b, a] = layer.color;
    alpha
        .into_iter()
        .flat_map(|cover| [r, g, b, (cover as u16 * a as u16 / 255) as u8])
        .collect()
}

/// A pine with three stacked tiers, its trunk base at (`cx`, `base`).
fn draw_pine(plot: &mut impl FnMut(i32, i32, u8), cx: i32, base: i32, height: i32) {
    let tier = (height / 3).max(4);
    for dy in 0..height {
        let y = base - height + dy;
        // Each tier widens as it goes down, then the next one starts narrower again.
        let in_tier = dy % tier;
        let half = (dy / 6) + in_tier / 2 + 1;
        (cx - half..=cx + half).for_each(|x| plot(x, y, 255));
    }
    (base - 4..=base).for_each(|y| plot(cx, y, 255));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_have_the_declared_size() {
        for layer in &LAYERS {
            let px = layer_pixels(layer);
            assert_eq!(
                px.len(),
                (layer.width * layer.height * 4) as usize,
                "{}",
                layer.name
            );
        }
        assert_eq!(sky_pixels(272).len(), 2 * 272 * 4);
    }

    #[test]
    fn the_forest_is_the_same_every_run() {
        assert_eq!(layer_pixels(&LAYERS[0]), layer_pixels(&LAYERS[0]));
        let mut a = 7;
        let mut b = 7;
        assert_eq!(next(&mut a), next(&mut b));
    }
}

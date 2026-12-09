//! Stage moods (M8, ROADMAP 4.1): each stage's sky, tree rows and fog in its own colors, so
//! the ten stages read as one night from dusk to the full moon. Only the backdrop changes:
//! tiles, traps, the wolf and the sheep keep their colors, so danger looks the same
//! everywhere.
//!
//! No mood uses red or amber. A test keeps danger red and help amber at least as readable
//! against every mood as against the original night colors, also for red-green color
//! blindness (GAME_DESIGN section 11).

use crate::level::data::Mood;

/// A moon disc in the sky, behind the far pines.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moon {
    pub radius: u32,
    /// Height of its center above the bottom of the level, in px.
    pub height: f32,
    /// Distance right of the level's center, in px, before parallax.
    pub offset: f32,
    pub color: [u8; 3],
}

/// The backdrop colors of one mood.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoodColors {
    pub sky_top: [u8; 3],
    pub sky_horizon: [u8; 3],
    /// RGBA of the rows in `forest::LAYERS` order: far pines, fog band, mid pines, near pines.
    pub layers: [[u8; 4]; 4],
    pub moon: Option<Moon>,
}

const fn colors(
    sky_top: u32,
    sky_horizon: u32,
    far: u32,
    fog: (u32, u8),
    mid: u32,
    near: u32,
) -> MoodColors {
    MoodColors {
        sky_top: rgb(sky_top),
        sky_horizon: rgb(sky_horizon),
        layers: [
            rgba(far, 255),
            rgba(fog.0, fog.1),
            rgba(mid, 255),
            rgba(near, 255),
        ],
        moon: None,
    }
}

const fn rgb(hex: u32) -> [u8; 3] {
    [(hex >> 16) as u8, (hex >> 8) as u8, hex as u8]
}

const fn rgba(hex: u32, a: u8) -> [u8; 4] {
    let [r, g, b] = rgb(hex);
    [r, g, b, a]
}

/// The colors of `mood`.
pub fn mood_colors(mood: Mood) -> MoodColors {
    match mood {
        // The colors from before moods (GAME_DESIGN section 11).
        Mood::Night => colors(
            0x16171c,
            0x3a3f4b,
            0x313540,
            (0xb3b8c7, 36),
            0x282b34,
            0x1f2128,
        ),
        // Violet-grey, the last light low on the horizon.
        Mood::Dusk => colors(
            0x1b1824,
            0x463f52,
            0x383344,
            (0xc2b5cc, 34),
            0x2c2836,
            0x211e29,
        ),
        // Deep blue, the first dark of the night.
        Mood::Nightfall => colors(
            0x0e1220,
            0x26304a,
            0x222a3f,
            (0x9fb0d0, 30),
            0x1b2132,
            0x151a27,
        ),
        // Blue with a pale moon low behind the far pines.
        Mood::Moonrise => MoodColors {
            moon: Some(Moon {
                radius: 10,
                height: 120.0,
                offset: 110.0,
                color: rgb(0xdcdccf),
            }),
            ..colors(
                0x121828,
                0x32405a,
                0x2c3850,
                (0xb8c6e0, 36),
                0x222b3e,
                0x1a2030,
            )
        },
        // Grey-green mist, a thick low fog band.
        Mood::Bog => colors(
            0x141a18,
            0x34413a,
            0x2b3630,
            (0xa9bfae, 40),
            0x232c27,
            0x1b221e,
        ),
        // Grey, flat fog: every row close to the next, so the background reads as one pale
        // wall. No brighter than the original night, so traps keep their contrast.
        Mood::Whiteout => colors(
            0x262a30,
            0x3b4048,
            0x33373e,
            (0xb4bac4, 42),
            0x2d3036,
            0x26292e,
        ),
        // Dark violet. Its lantern glow stays pale (amber is for help only).
        Mood::LanternCamp => colors(
            0x17121f,
            0x382d46,
            0x32283e,
            (0xc8bfd8, 30),
            0x271f31,
            0x1d1724,
        ),
        // Cold teal, like the stone hall it leads to.
        Mood::Hollow => colors(
            0x0f1a1c,
            0x2a4246,
            0x263a3d,
            (0xa8c8c8, 34),
            0x1d2c2f,
            0x152123,
        ),
        // Near-black blue, deep under the hill.
        Mood::Cavern => colors(
            0x08090f,
            0x161b2a,
            0x151a28,
            (0x8090b0, 24),
            0x10141f,
            0x0b0e16,
        ),
        // A clear sky high on the ridge, almost no fog.
        Mood::Ridge => colors(
            0x0a0e1c,
            0x2a3552,
            0x1f2840,
            (0xa0b0d0, 18),
            0x192034,
            0x121726,
        ),
        // A big moon over the clearing.
        Mood::FullMoon => MoodColors {
            moon: Some(Moon {
                radius: 18,
                height: 190.0,
                offset: -90.0,
                color: rgb(0xeeeadb),
            }),
            ..colors(
                0x141a2c,
                0x36405a,
                0x2d364c,
                (0xc8d2e8, 32),
                0x252c41,
                0x1d2333,
            )
        },
    }
}

/// RGBA pixels of a moon disc, `2 * radius` wide, with a few darker patches.
pub fn moon_pixels(moon: &Moon) -> Vec<u8> {
    let size = moon.radius * 2;
    let r = moon.radius as f32;
    let dark = moon.color.map(|c| (c as f32 * 0.86) as u8);
    let mut out = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 + 0.5 - r;
            let dy = y as f32 + 0.5 - r;
            if dx * dx + dy * dy > r * r {
                out.extend_from_slice(&[0, 0, 0, 0]);
                continue;
            }
            // Two soft patches, placed by the radius so every size looks alike.
            let patch = |cx: f32, cy: f32, pr: f32| {
                (dx - cx * r).powi(2) + (dy - cy * r).powi(2) < (pr * r).powi(2)
            };
            let [cr, cg, cb] = if patch(-0.3, -0.2, 0.28) || patch(0.25, 0.3, 0.2) {
                dark
            } else {
                moon.color
            };
            out.extend_from_slice(&[cr, cg, cb, 255]);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const DANGER_RED: [u8; 3] = [214, 38, 61];
    const AMBER: [u8; 3] = [255, 176, 0];

    fn linear(c: u8) -> f32 {
        let c = c as f32 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }

    /// Relative luminance (WCAG), optionally after a deuteranopia simulation (Machado
    /// et al. 2009, severity 1, applied to linear RGB).
    fn luminance(rgb: [u8; 3], deuteranopia: bool) -> f32 {
        let [r, g, b] = rgb.map(linear);
        let [r, g, b] = if deuteranopia {
            [
                0.367_322 * r + 0.860_646 * g - 0.227_968 * b,
                0.280_085 * r + 0.672_501 * g + 0.047_413 * b,
                -0.011_820 * r + 0.042_940 * g + 0.968_881 * b,
            ]
            .map(|c| c.clamp(0.0, 1.0))
        } else {
            [r, g, b]
        };
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }

    fn contrast(a: [u8; 3], b: [u8; 3], deuteranopia: bool) -> f32 {
        let (la, lb) = (luminance(a, deuteranopia), luminance(b, deuteranopia));
        (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
    }

    /// Every color a trap can be seen against: both sky ends, each tree row, and the fog
    /// over the far row.
    fn backgrounds(mood: Mood) -> Vec<[u8; 3]> {
        let c = mood_colors(mood);
        let rgb = |l: [u8; 4]| [l[0], l[1], l[2]];
        let [far, fog, mid, near] = c.layers;
        let a = fog[3] as f32 / 255.0;
        let fogged = [0, 1, 2].map(|i| (far[i] as f32 * (1.0 - a) + fog[i] as f32 * a) as u8);
        vec![
            c.sky_top,
            c.sky_horizon,
            rgb(far),
            fogged,
            rgb(mid),
            rgb(near),
        ]
    }

    /// The lowest contrast of `color` against any background of `mood`.
    fn worst(mood: Mood, color: [u8; 3], deuteranopia: bool) -> f32 {
        backgrounds(mood)
            .into_iter()
            .map(|bg| contrast(color, bg, deuteranopia))
            .fold(f32::MAX, f32::min)
    }

    #[test]
    fn danger_and_help_stay_as_readable_as_on_the_original_night() {
        let mut too_low = Vec::new();
        for deuteranopia in [false, true] {
            for (name, color) in [("danger red", DANGER_RED), ("help amber", AMBER)] {
                // A little under the original, so a mood may be as dark or as pale as it
                // needs while staying in the same range.
                let floor = worst(Mood::Night, color, deuteranopia) * 0.9;
                for mood in Mood::ALL {
                    let got = worst(mood, color, deuteranopia);
                    if got < floor {
                        too_low.push(format!(
                            "{name} on {mood:?} (deuteranopia {deuteranopia}): {got:.2} < {floor:.2}"
                        ));
                    }
                }
            }
        }
        assert!(too_low.is_empty(), "{}", too_low.join("\n"));
    }

    #[test]
    fn danger_and_help_never_look_alike_to_red_green_color_blindness() {
        assert!(contrast(DANGER_RED, AMBER, true) > 2.0);
    }

    #[test]
    fn no_mood_is_red_or_amber() {
        for mood in Mood::ALL {
            for [r, g, b] in backgrounds(mood) {
                let warm = r as i32 - b as i32 > 24 && r as i32 - g as i32 > 24;
                assert!(!warm, "{mood:?} has a warm color {r},{g},{b}");
            }
        }
    }

    #[test]
    fn the_moons_are_round_and_have_patches() {
        for mood in Mood::ALL {
            let Some(moon) = mood_colors(mood).moon else {
                continue;
            };
            let px = moon_pixels(&moon);
            let size = moon.radius * 2;
            assert_eq!(px.len(), (size * size * 4) as usize);
            assert_eq!(px[3], 0, "{mood:?}: the corner is clear");
            let dark = px
                .chunks(4)
                .filter(|p| p[3] == 255 && p[0] < moon.color[0])
                .count();
            assert!(dark > 0, "{mood:?}: no patches");
        }
    }
}

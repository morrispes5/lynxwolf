//! Stage moods (M8, ROADMAP 4.1): each stage's sky, tree rows and fog in its own colors, so
//! the first ten stages read as one night from dusk to the full moon. Only the backdrop changes:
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
        // Act II (M14). Slate storm clouds over rain-dark pines; a heavy fog band.
        Mood::Storm => colors(
            0x101418,
            0x2e363e,
            0x262d34,
            (0xa6b0ba, 40),
            0x1e242a,
            0x171b20,
        ),
        // A clear polar night: navy above, a green-teal glow low on the horizon.
        Mood::Aurora => colors(
            0x0a0f1e,
            0x1f4a48,
            0x1e3a3e,
            (0x9ee0c8, 26),
            0x172a30,
            0x111d24,
        ),
        // Old forest under a thick canopy: dark moss green from top to bottom.
        Mood::Deepwood => colors(
            0x0c140f,
            0x23362a,
            0x1f2f24,
            (0x9cc4a4, 30),
            0x18241c,
            0x121b15,
        ),
        // Grey-violet haze. Cold ash, not fire: nothing warm, so red and amber stay alone.
        Mood::Ashfall => colors(
            0x1a1a20,
            0x3c3a44,
            0x34323b,
            (0xbab4c4, 38),
            0x2a2830,
            0x212026,
        ),
        // The moon is covered: a dim grey ring, a near-black sky.
        Mood::Eclipse => MoodColors {
            moon: Some(Moon {
                radius: 14,
                height: 170.0,
                offset: 60.0,
                color: rgb(0x4a4e5a),
            }),
            ..colors(
                0x07080d,
                0x1c2030,
                0x181b28,
                (0x8a90a8, 22),
                0x12141e,
                0x0c0e15,
            )
        },
        // First light (stage 20): indigo above, a cold pale band on the horizon. Cool on
        // purpose, so no sky colour comes near the warning red or the help amber.
        Mood::Dawn => MoodColors {
            moon: Some(Moon {
                radius: 10,
                height: 120.0,
                offset: -150.0,
                color: rgb(0xd8dcea),
            }),
            ..colors(
                0x0e1428,
                0x3c4a74,
                0x222a44,
                (0x9aa6c8, 22),
                0x1a2036,
                0x131828,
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
#[path = "mood_tests.rs"]
mod tests;

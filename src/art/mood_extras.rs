//! The rest of a mood (M8, ROADMAP 4.1), past the backdrop colors in `mood.rs`:
//! - a light tint on tiles and props, so the ground sits in the same light as the sky;
//! - stars over the ridge;
//! - a cave backdrop (stalactites and stalagmites instead of pines) for the cavern;
//! - the dawn sky behind the win screen.
//!
//! Traps, the wolf and the sheep are never tinted, so danger looks the same everywhere.

use super::forest::sky_pixels;
use super::rgba_image;
use crate::config::VIEW_HEIGHT;
use crate::level::data::Mood;
use bevy::prelude::*;

/// What a mood adds past its colors.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Extras {
    /// Multiplies tile and prop colors (255 keeps a channel as drawn).
    pub tint: [u8; 3],
    /// A star field high in the sky.
    pub stars: bool,
    /// Cave shapes in the backdrop rows instead of pines.
    pub cave: bool,
}

/// The extras of `mood`. Tints stay light: the ground must read as ground on every stage.
pub fn extras(mood: Mood) -> Extras {
    let tint = match mood {
        Mood::Night => [255, 255, 255],
        Mood::Dusk => [240, 228, 250],
        Mood::Nightfall => [228, 232, 252],
        Mood::Moonrise => [236, 240, 255],
        Mood::Bog => [222, 240, 226],
        Mood::Whiteout => [236, 238, 242],
        Mood::LanternCamp => [242, 236, 250],
        Mood::Hollow => [222, 240, 240],
        Mood::Cavern => [212, 220, 240],
        Mood::Ridge => [230, 236, 255],
        Mood::FullMoon => [236, 242, 255],
        Mood::Storm => [226, 232, 240],
        Mood::Aurora => [222, 244, 240],
        Mood::Deepwood => [220, 240, 224],
        Mood::Ashfall => [236, 232, 240],
        Mood::Eclipse => [214, 218, 236],
        Mood::Dawn => [230, 234, 250],
    };
    Extras {
        tint,
        stars: has_stars(mood),
        cave: mood == Mood::Cavern,
    }
}

/// Moods with a clear sky: the ridge, and Act II's aurora, eclipse and dawn.
pub fn has_stars(mood: Mood) -> bool {
    matches!(
        mood,
        Mood::Ridge | Mood::Aurora | Mood::Eclipse | Mood::Dawn
    )
}

/// The tint of `mood` as a sprite color, times `shade` (fake ground's telegraph shading).
pub fn tint_color(mood: Mood, shade: f32) -> Color {
    let [r, g, b] = extras(mood).tint.map(|c| c as f32 / 255.0 * shade);
    Color::srgb(r, g, b)
}

/// The star field's tile, in px.
pub const STARS_SIZE: UVec2 = UVec2::new(160, 96);

/// A tile of the star field: a few pale single-pixel stars and fewer brighter crosses,
/// placed from a fixed seed so the sky is the same on every run.
pub fn star_pixels() -> Vec<u8> {
    let (w, h) = (STARS_SIZE.x as i32, STARS_SIZE.y as i32);
    let mut out = vec![0u8; (w * h * 4) as usize];
    let mut put = |x: i32, y: i32, a: u8| {
        let i = ((y.rem_euclid(h) * w + x.rem_euclid(w)) * 4) as usize;
        out[i..i + 4].copy_from_slice(&[220, 228, 240, a]);
    };
    let mut state = 0x5eed_u32;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state
    };
    for i in 0..22 {
        let (x, y) = ((next() % w as u32) as i32, (next() % h as u32) as i32);
        if i % 6 == 0 {
            // A brighter star: a small cross.
            put(x, y, 230);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                put(x + dx, y + dy, 90);
            }
        } else {
            put(x, y, 110 + (next() % 90) as u8);
        }
    }
    out
}

/// The dawn after the last stage: night blue at the top, a soft lilac-rose horizon. No
/// orange: the win screen's death count is drawn in help amber over it.
pub const DAWN_TOP: [u8; 3] = [0x1b, 0x20, 0x3a];
pub const DAWN_HORIZON: [u8; 3] = [0x52, 0x42, 0x5e];

/// The dawn sky as a 2 px wide gradient the height of the view, to be stretched across.
pub fn dawn_image() -> Image {
    let rows = VIEW_HEIGHT as u32;
    rgba_image(2, rows, sky_pixels(rows, DAWN_TOP, DAWN_HORIZON))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tints_stay_light_so_ground_reads_as_ground() {
        for mood in Mood::ALL {
            let tint = extras(mood).tint;
            assert!(tint.iter().all(|c| *c >= 200), "{mood:?}: {tint:?}");
        }
        assert_eq!(
            extras(Mood::Night).tint,
            [255; 3],
            "dev levels look as drawn"
        );
    }

    #[test]
    fn only_the_ridge_has_stars_and_only_the_cavern_is_a_cave() {
        for mood in Mood::ALL {
            assert_eq!(extras(mood).stars, has_stars(mood), "{mood:?}");
            assert_eq!(extras(mood).cave, mood == Mood::Cavern, "{mood:?}");
        }
    }

    #[test]
    fn the_star_field_is_sparse_and_pale() {
        let px = star_pixels();
        assert_eq!(px.len(), (STARS_SIZE.x * STARS_SIZE.y * 4) as usize);
        let lit = px.chunks(4).filter(|p| p[3] > 0).count();
        assert!((15..=60).contains(&lit), "{lit}");
        assert_eq!(px, star_pixels(), "the same sky every run");
    }
}

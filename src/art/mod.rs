//! `ArtPlugin`: original pixel art drawn over the gameplay placeholders.
//!
//! Gameplay spawns plain colored rectangles, so it runs headless in tests with no
//! textures. This plugin, added only by the real app, decodes the `.pix` art at startup
//! and "dresses" those entities when they appear: it swaps in images, animates the wolf
//! and the sheep, tiles the ground, places the scenery props and builds the parallax
//! forest behind the level.

mod actors;
pub mod ambient;
mod ambient_draw;
mod backdrop;
mod death_fx;
mod decor;
mod effects;
mod elements;
mod forest;
mod gates;
pub mod gear;
mod marks;
pub mod mood;
pub mod mood_extras;
mod objects;
pub mod pix;
mod secrets;
mod sheep_anim;
mod skin_motes;
pub mod skins;
mod terrain;
mod traps;

use std::collections::HashMap;

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

/// The art files, built into the binary so the web build needs no extra requests.
const SHEETS: [(&str, &str); 20] = [
    (
        "actions",
        include_str!("../../assets/art/expressions/actions.pix"),
    ),
    (
        "icons",
        include_str!("../../assets/art/expressions/icons.pix"),
    ),
    (
        "effects",
        include_str!("../../assets/art/expressions/effects.pix"),
    ),
    (
        "portraits",
        include_str!("../../assets/art/expressions/portraits.pix"),
    ),
    ("wolf", include_str!("../../assets/art/wolf.pix")),
    ("sheep", include_str!("../../assets/art/sheep.pix")),
    ("tiles", include_str!("../../assets/art/tiles.pix")),
    ("rocky", include_str!("../../assets/art/rocky.pix")),
    ("logs", include_str!("../../assets/art/logs.pix")),
    ("traps", include_str!("../../assets/art/traps.pix")),
    ("elements", include_str!("../../assets/art/elements.pix")),
    ("logo", include_str!("../../assets/art/logo.pix")),
    ("decor", include_str!("../../assets/art/decor.pix")),
    ("ambient", include_str!("../../assets/art/ambient.pix")),
    ("objects", include_str!("../../assets/art/objects.pix")),
    ("medals", include_str!("../../assets/art/medals.pix")),
    ("scrapbook", include_str!("../../assets/art/scrapbook.pix")),
    ("totems", include_str!("../../assets/art/totems.pix")),
    ("shop", include_str!("../../assets/art/shop.pix")),
    ("trophies", include_str!("../../assets/art/trophies.pix")),
];

/// The base sheets and the Wild Trails coats.
fn all_sheets() -> impl Iterator<Item = &'static (&'static str, &'static str)> {
    SHEETS.iter().chain(skins::SKIN_SHEETS.iter())
}

/// Every sprite some system asks for by name.
fn used_keys() -> impl Iterator<Item = &'static str> {
    actors::KEYS
        .into_iter()
        .chain(terrain::KEYS)
        .chain(traps::KEYS)
        .chain(effects::keys())
        .chain(death_fx::DIE.frames.iter().copied())
        .chain(decor::KEYS)
        .chain(ambient_draw::KEYS)
        .chain(objects::KEYS)
        .chain(marks::keys())
        .chain(gear::keys())
        .chain(elements::keys())
        .chain(
            crate::trophies::TROPHIES
                .iter()
                .map(|t| trophy_icon(t.goal)),
        )
        .chain([
            secrets::CRACK,
            secrets::PAGE,
            "medals/cleared",
            "medals/flawless",
            "medals/secret",
            "medals/ways",
            LOGO,
            "portraits/wolf_clear",
            "portraits/sheep_smirk",
            "portraits/wolf",
            "portraits/sheep",
            ICON_SOUND,
            ICON_TROPHY,
            ICON_RETRY,
            ICON_CHECKPOINT,
            CUP,
            CUP_DIM,
        ])
}

/// The seven Wolf Tales have their own emblems on the shelf and the unlock toast.
pub fn trophy_icon(goal: crate::trophies::Goal) -> &'static str {
    use crate::trophies::Goal;
    match goal {
        Goal::AvoidCoins => "trophies/leaf",
        Goal::Deaths(100) => "trophies/skull",
        Goal::SameTrap => "trophies/spikes",
        Goal::SheepBites => "trophies/bite",
        Goal::AllPages => "trophies/lens",
        Goal::AllCoins => "trophies/coins",
        Goal::PerfectCampaign => "trophies/crown",
        _ => CUP,
    }
}

/// A trophy won, and one still open.
pub const CUP: &str = "trophies/cup";
pub const CUP_DIM: &str = "trophies/cup_dim";
/// The wolf-head emblem (title screen; `favicon.svg` is drawn from it).
pub const LOGO: &str = "logo/logo";
/// Next to the sound and music volumes on the settings screen.
pub const ICON_SOUND: &str = "icons/audio";
/// Next to the board's title.
pub const ICON_TROPHY: &str = "icons/trophy";
/// On the pause menu's restart row.
pub const ICON_RETRY: &str = "icons/retry";
/// On the stage select cells of cleared stages.
pub const ICON_CHECKPOINT: &str = "icons/checkpoint";

/// Every decoded sprite, keyed `"<sheet>/<name>"` (for example `"wolf/run_0"`).
#[derive(Resource, Debug, Default)]
pub struct Art {
    images: HashMap<String, Handle<Image>>,
}

impl Art {
    /// The image for `key`, if that sprite exists. Missing art is logged once at
    /// startup by [`load_art`]; callers then keep the placeholder.
    pub fn get(&self, key: &str) -> Option<Handle<Image>> {
        self.images.get(key).cloned()
    }
}

/// Decodes the pixel art and dresses gameplay entities with it.
pub struct ArtPlugin;

impl Plugin for ArtPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Art>()
            .add_systems(Startup, load_art)
            .add_plugins((
                actors::plugin,
                effects::plugin,
                terrain::plugin,
                traps::plugin,
                elements::plugin,
                backdrop::plugin,
                decor::plugin,
                ambient_draw::plugin,
                death_fx::plugin,
                skins::plugin,
                skin_motes::plugin,
                objects::plugin,
                marks::plugin,
                secrets::plugin,
                gear::plugin,
            ));
    }
}

/// Builds a GPU-only RGBA image from raw pixels.
pub fn rgba_image(width: u32, height: u32, rgba: Vec<u8>) -> Image {
    Image::new(
        Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

fn load_art(mut art: ResMut<Art>, mut images: ResMut<Assets<Image>>) {
    for (sheet, src) in all_sheets() {
        match pix::parse(src) {
            Ok(sprites) => {
                for sprite in sprites {
                    let handle = images.add(rgba_image(sprite.width, sprite.height, sprite.rgba));
                    art.images
                        .insert(format!("{sheet}/{}", sprite.name), handle);
                }
            }
            // The game stays playable with placeholders, so log instead of failing.
            Err(err) => error!("art/{sheet}.pix: {err}"),
        }
    }
    for key in used_keys() {
        if !art.images.contains_key(key) {
            error!("missing sprite {key}");
        }
    }
}

/// The decoded sprite at `key`, straight from the built-in sheets (for tests).
#[cfg(test)]
pub(crate) fn sprite(key: &str) -> Option<pix::PixSprite> {
    let (sheet, name) = key.split_once('/')?;
    let (_, src) = all_sheets().find(|(s, _)| *s == sheet)?;
    pix::parse(src).ok()?.into_iter().find(|s| s.name == name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_sprite_the_code_uses_exists() {
        for key in used_keys() {
            assert!(
                sprite(key).is_some(),
                "{key} missing or its sheet fails to parse"
            );
        }
    }

    #[test]
    fn frames_match_their_hitboxes() {
        // Same height as the body, so feet sit on the floor; even widths keep the
        // sprite on whole pixels when centered on the hitbox.
        for key in actors::KEYS {
            let s = sprite(key).unwrap();
            let expected = if key.contains("wolf") {
                (20, 18)
            } else {
                (14, 10)
            };
            assert_eq!((s.width, s.height), expected, "{key}");
        }
        for key in terrain::KEYS.into_iter().chain(traps::KEYS) {
            let s = sprite(key).unwrap();
            assert_eq!(s.width, 16, "{key}");
        }
        // Props are centered on a tile: an even width keeps them on whole pixels. Only the
        // tent (it covers a tile on each side, `DecorKind::reach`) and the lantern glow are
        // wider.
        for key in decor::KEYS {
            let s = sprite(key).unwrap();
            let max = if matches!(key, "decor/tent" | "decor/glow") {
                48
            } else {
                16
            };
            assert!(
                s.width.is_multiple_of(2) && s.width <= max,
                "{key} is {} wide",
                s.width
            );
        }
    }

    /// `favicon.svg` is drawn from the logo. After editing `logo.pix`, refresh it with
    /// `LYNXWOLF_WRITE_FAVICON=1 cargo test favicon`.
    #[test]
    fn favicon_matches_the_logo() {
        let expected = pix::svg(&sprite(LOGO).unwrap());
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/favicon.svg");
        if std::env::var_os("LYNXWOLF_WRITE_FAVICON").is_some() {
            std::fs::write(path, &expected).unwrap();
        }
        let actual = std::fs::read_to_string(path).unwrap_or_default();
        assert!(
            actual == expected,
            "favicon.svg is stale; see this test's doc comment"
        );
    }
}

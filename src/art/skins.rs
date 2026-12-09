//! The Wild Trails coats (`assets/art/wild_trails/`): six recoloured wolves, each with a
//! landscape (sky, ridge, grove) and a strip of motes.
//!
//! Every system draws the wolf by its base keys (`wolf/idle_0`, `actions/wolf_chomp_0`,
//! `wolf/die_0` ...). Changing the coat re-points those keys at the chosen sheet, so the
//! animation, death and catch code never needs to know which coat is on.

use bevy::prelude::*;

use super::Art;
use crate::settings::{Settings, WolfSkin};

/// The coat sheets, named after the coat; `<coat>_scene` and `<coat>_motes` hold the
/// landscape layers and motes. `grey` is the base wolf again under a name nothing
/// re-points, so the settings preview can always show the grey wolf.
pub(super) const SKIN_SHEETS: [(&str, &str); 19] = [
    ("grey", include_str!("../../assets/art/wolf.pix")),
    (
        "bracken",
        include_str!("../../assets/art/wild_trails/bracken.pix"),
    ),
    (
        "cinder",
        include_str!("../../assets/art/wild_trails/cinder.pix"),
    ),
    (
        "glacier",
        include_str!("../../assets/art/wild_trails/glacier.pix"),
    ),
    (
        "orchid",
        include_str!("../../assets/art/wild_trails/orchid.pix"),
    ),
    (
        "dune",
        include_str!("../../assets/art/wild_trails/dune.pix"),
    ),
    (
        "tempest",
        include_str!("../../assets/art/wild_trails/tempest.pix"),
    ),
    (
        "bracken_scene",
        include_str!("../../assets/art/wild_trails/bracken_landscape.pix"),
    ),
    (
        "cinder_scene",
        include_str!("../../assets/art/wild_trails/cinder_landscape.pix"),
    ),
    (
        "glacier_scene",
        include_str!("../../assets/art/wild_trails/glacier_landscape.pix"),
    ),
    (
        "orchid_scene",
        include_str!("../../assets/art/wild_trails/orchid_landscape.pix"),
    ),
    (
        "dune_scene",
        include_str!("../../assets/art/wild_trails/dune_landscape.pix"),
    ),
    (
        "tempest_scene",
        include_str!("../../assets/art/wild_trails/tempest_landscape.pix"),
    ),
    (
        "bracken_motes",
        include_str!("../../assets/art/wild_trails/bracken_motes.pix"),
    ),
    (
        "cinder_motes",
        include_str!("../../assets/art/wild_trails/cinder_motes.pix"),
    ),
    (
        "glacier_motes",
        include_str!("../../assets/art/wild_trails/glacier_motes.pix"),
    ),
    (
        "orchid_motes",
        include_str!("../../assets/art/wild_trails/orchid_motes.pix"),
    ),
    (
        "dune_motes",
        include_str!("../../assets/art/wild_trails/dune_motes.pix"),
    ),
    (
        "tempest_motes",
        include_str!("../../assets/art/wild_trails/tempest_motes.pix"),
    ),
];

/// The wolf frames every coat has, by name in its sheet.
pub const WOLF_FRAMES: [&str; 9] = [
    "idle_0", "idle_1", "run_0", "run_1", "jump", "fall", "die_0", "die_1", "die_2",
];
/// The catch bite: (base key, frame name in a coat sheet).
pub const CHOMP_FRAMES: [(&str, &str); 4] = [
    ("actions/wolf_chomp_0", "chomp_0"),
    ("actions/wolf_chomp_1", "chomp_1"),
    ("actions/wolf_chomp_2", "chomp_2"),
    ("actions/wolf_chomp_3", "chomp_3"),
];
/// Frames in each `<coat>_motes` strip.
pub const MOTE_FRAMES: usize = 6;
/// Layers in each `<coat>_scene` sheet, back to front.
pub const SCENE_LAYERS: [&str; 3] = ["sky", "ridge", "grove"];

/// Which coat the art currently shows, and the grey wolf's own frames to go back to.
#[derive(Resource, Default)]
pub(super) struct WornSkin {
    shown: Option<WolfSkin>,
    grey: Vec<(String, Handle<Image>)>,
}

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<WornSkin>()
        .add_systems(Update, wear_skin.run_if(resource_exists::<Settings>));
}

/// Every (base key, coat key) pair a coat replaces. The grey wolf maps onto itself.
pub fn swaps(skin: WolfSkin) -> Vec<(String, String)> {
    let sheet = skin.sheet();
    let wolf = WOLF_FRAMES
        .iter()
        .map(|f| (format!("wolf/{f}"), format!("{sheet}/{f}")));
    let chomp = CHOMP_FRAMES.iter().map(|(base, f)| {
        let to = if skin == WolfSkin::Grey {
            (*base).to_owned()
        } else {
            format!("{sheet}/{f}")
        };
        ((*base).to_owned(), to)
    });
    wolf.chain(chomp).collect()
}

/// Keeps the base wolf keys pointing at the chosen coat. Runs only when the coat changes.
fn wear_skin(settings: Res<Settings>, mut art: ResMut<Art>, mut worn: ResMut<WornSkin>) {
    let skin = settings.skin;
    if worn.shown == Some(skin) || art.images.is_empty() {
        return;
    }
    if worn.grey.is_empty() {
        worn.grey = swaps(WolfSkin::Grey)
            .into_iter()
            .filter_map(|(base, _)| art.get(&base).map(|h| (base, h)))
            .collect();
    }
    for (base, handle) in &worn.grey {
        art.images.insert(base.clone(), handle.clone());
    }
    if skin != WolfSkin::Grey {
        for (base, coat) in swaps(skin) {
            match art.get(&coat) {
                Some(handle) => {
                    art.images.insert(base, handle);
                }
                // A missing frame keeps the grey one rather than a gap.
                None => warn!("coat {} has no {coat}", skin.label()),
            }
        }
    }
    worn.shown = Some(skin);
}

/// The coat's standing frame, by a key that is never re-pointed: for the settings preview,
/// which may be drawn before [`wear_skin`] runs in the same frame.
pub fn preview_key(skin: WolfSkin) -> String {
    match skin {
        WolfSkin::Grey => "grey/idle_0".to_owned(),
        _ => format!("{}/idle_0", skin.sheet()),
    }
}

/// The landscape layer `layer` of `skin`'s scene; the grey wolf has none of its own.
pub fn scene_key(skin: WolfSkin, layer: &str) -> Option<String> {
    (skin != WolfSkin::Grey).then(|| format!("{}_scene/{layer}", skin.sheet()))
}

/// Mote frame `i` of `skin`; the grey wolf has none of its own.
pub fn mote_key(skin: WolfSkin, i: usize) -> Option<String> {
    (skin != WolfSkin::Grey).then(|| format!("{}_motes/mote_{}", skin.sheet(), i % MOTE_FRAMES))
}

/// The colours at the top of `skin`'s sky and the bottom of its grove, to fill the view
/// above and below the 3x scene (it is 240 px tall, the view 270).
pub fn scene_edges(skin: WolfSkin) -> Option<(Color, Color)> {
    let name = format!("{}_scene", skin.sheet());
    let (_, src) = SKIN_SHEETS.iter().find(|(s, _)| *s == name)?;
    let sprites = super::pix::parse(src).ok()?;
    let layer = |n: &str| sprites.iter().find(|s| s.name == n);
    let top = layer("sky")?.pixel(0, 0)?;
    let grove = layer("grove")?;
    let bottom = grove.pixel(0, grove.height - 1)?;
    let color = |[r, g, b, _]: [u8; 4]| Color::srgb_u8(r, g, b);
    Some((color(top), color(bottom)))
}

#[cfg(test)]
#[path = "skins_tests.rs"]
mod tests;

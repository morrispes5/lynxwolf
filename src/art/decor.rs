//! Draws the scenery props that level files place (`crate::level::decor`) and makes the
//! owls blink.

use bevy::prelude::*;
use bevy::sprite::Anchor;

use super::Art;
use super::mood_extras::tint_color;
use crate::level::ActiveStage;
use crate::level::data::Mood;
use crate::level::decor::{Decor, DecorKind};

/// Every sprite this module asks for.
pub const KEYS: [&str; 27] = [
    "decor/grass",
    "decor/fern",
    "decor/rock",
    "decor/mushrooms",
    "decor/stump",
    OWL_OPEN,
    OWL_SHUT,
    "decor/lantern",
    "decor/signpost",
    "decor/vines",
    "decor/moss",
    "decor/tent",
    "decor/pillar",
    "decor/crystals",
    "decor/bones",
    GLOW,
    "decor/reeds",
    "decor/flowers",
    "decor/cairn",
    "decor/fence",
    "decor/snag",
    "decor/drift",
    "decor/cobweb",
    "decor/thorns",
    "decor/monolith",
    "decor/cinders",
    "decor/birch",
];

const OWL_OPEN: &str = "decor/owl_0";
const GLOW: &str = "decor/glow";
/// The lamp's center above the lantern's feet, in px.
const LAMP_HEIGHT: f32 = 20.0;
const GLOW_ALPHA: f32 = 0.35;
const OWL_SHUT: &str = "decor/owl_1";

/// An owl blinks once in this many seconds, for [`BLINK_S`].
const BLINK_EVERY_S: f32 = 4.5;
const BLINK_S: f32 = 0.15;

pub fn plugin(app: &mut App) {
    app.add_systems(Update, (dress_props, blink_owls));
}

fn sprite_key(kind: DecorKind) -> &'static str {
    match kind {
        DecorKind::Grass => KEYS[0],
        DecorKind::Fern => KEYS[1],
        DecorKind::Rock => KEYS[2],
        DecorKind::Mushrooms => KEYS[3],
        DecorKind::Stump => KEYS[4],
        DecorKind::Owl => OWL_OPEN,
        DecorKind::Lantern => KEYS[7],
        DecorKind::Signpost => KEYS[8],
        DecorKind::Vines => KEYS[9],
        DecorKind::Moss => KEYS[10],
        DecorKind::Tent => KEYS[11],
        DecorKind::Pillar => KEYS[12],
        DecorKind::Crystals => KEYS[13],
        DecorKind::Bones => KEYS[14],
        DecorKind::Reeds => KEYS[16],
        DecorKind::Flowers => KEYS[17],
        DecorKind::Cairn => KEYS[18],
        DecorKind::Fence => KEYS[19],
        DecorKind::Snag => KEYS[20],
        DecorKind::Drift => KEYS[21],
        DecorKind::Cobweb => KEYS[22],
        DecorKind::Thorns => KEYS[23],
        DecorKind::Monolith => KEYS[24],
        DecorKind::Cinders => KEYS[25],
        DecorKind::Birch => KEYS[26],
    }
}

fn dress_props(
    mut commands: Commands,
    art: Res<Art>,
    stage: Option<Res<ActiveStage>>,
    props: Query<(Entity, &Decor), Added<Decor>>,
) {
    let tint = tint_color(stage.map_or(Mood::Night, |s| s.mood), 1.0);
    for (entity, decor) in &props {
        let Some(image) = art.get(sprite_key(decor.0)) else {
            continue;
        };
        let anchor = if decor.0.hangs() {
            Anchor::TOP_CENTER
        } else {
            Anchor::BOTTOM_CENTER
        };
        commands.entity(entity).insert((
            Sprite {
                color: tint,
                ..Sprite::from_image(image)
            },
            anchor,
        ));
        // A lantern's pale light, a soft halo behind the lamp (not amber: amber means help).
        if decor.0 == DecorKind::Lantern
            && let Some(glow) = art.get(GLOW)
        {
            commands.entity(entity).with_child((
                Sprite {
                    color: Color::srgba(1.0, 1.0, 1.0, GLOW_ALPHA),
                    ..Sprite::from_image(glow)
                },
                Transform::from_xyz(0.0, LAMP_HEIGHT, -0.1),
            ));
        }
    }
}

/// Whether an owl standing at `x` has its eyes shut at `t` seconds. The phase comes from
/// its position, so two owls in one stage do not blink together.
pub fn owl_blinking(x: f32, t: f32) -> bool {
    let phase = (x * 0.37).rem_euclid(BLINK_EVERY_S);
    (t + phase).rem_euclid(BLINK_EVERY_S) < BLINK_S
}

fn blink_owls(time: Res<Time>, art: Res<Art>, mut owls: Query<(&Decor, &Transform, &mut Sprite)>) {
    let t = time.elapsed_secs();
    for (decor, transform, mut sprite) in &mut owls {
        if decor.0 != DecorKind::Owl {
            continue;
        }
        let key = if owl_blinking(transform.translation.x, t) {
            OWL_SHUT
        } else {
            OWL_OPEN
        };
        let Some(image) = art.get(key) else {
            continue;
        };
        // Assign only on a change, so the sprite is not marked changed every frame.
        if sprite.image != image {
            sprite.image = image;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_kind_has_a_sprite_key() {
        for kind in DecorKind::ALL {
            assert!(KEYS.contains(&sprite_key(kind)), "{kind:?}");
        }
    }

    #[test]
    fn owls_blink_briefly_and_not_together() {
        let shut = (0..450)
            .filter(|i| owl_blinking(40.0, *i as f32 * 0.01))
            .count();
        assert!((14..=16).contains(&shut), "{shut} of 450 frames shut");
        let together = (0..4500)
            .filter(|i| {
                let t = *i as f32 * 0.001;
                owl_blinking(40.0, t) && owl_blinking(200.0, t)
            })
            .count();
        assert_eq!(together, 0);
    }
}

//! Draws the helpful objects (`crate::objects`): swaps the placeholder rectangles for the
//! art in `assets/art/objects.pix`, flips levers, swings a rung bell and hides open doors.

use bevy::prelude::*;
use bevy::sprite::SpriteImageMode;

use super::Art;
use super::actors::dress;
use crate::objects::{BELL_LURE_S, BellLure, Door, Lever, Object, ObjectKind, Rope};
use crate::physics::Position;

/// Every sprite this module asks for.
pub const KEYS: [&str; 10] = [
    SPRING, LEVER_OFF, LEVER_ON, DOOR, CAGE, BELL[0], BELL[1], ROPE, CRATE, BURROW,
];

const SPRING: &str = "objects/spring";
const LEVER_OFF: &str = "objects/lever_off";
const LEVER_ON: &str = "objects/lever_on";
const DOOR: &str = "objects/door";
const CAGE: &str = "objects/cage";
const BELL: [&str; 2] = ["objects/bell_0", "objects/bell_1"];
const ROPE: &str = "objects/rope";
const BURROW: &str = "objects/burrow";
pub(super) const CRATE: &str = "objects/crate";

/// A rung bell swings this long, alternating frames.
const SWING_S: f32 = 0.8;
const SWING_FRAME_S: f32 = 0.1;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (dress_objects, show_levers, show_doors, swing_bells),
    );
}

/// The art for an object kind; tiled kinds keep their size and repeat the image.
fn key(kind: ObjectKind) -> (&'static str, bool) {
    match kind {
        ObjectKind::Spring => (SPRING, false),
        ObjectKind::Lever { .. } => (LEVER_OFF, false),
        ObjectKind::Door { .. } => (DOOR, true),
        ObjectKind::Cage { .. } => (CAGE, false),
        ObjectKind::Bell => (BELL[0], false),
        ObjectKind::Rope { .. } => (ROPE, true),
        ObjectKind::Burrow { .. } => (BURROW, false),
    }
}

fn dress_objects(
    art: Res<Art>,
    mut objects: Query<(&Object, &mut Sprite, Has<Rope>), Added<Object>>,
    mut crates: Query<&mut Sprite, (Added<crate::objects::Crate>, Without<Object>)>,
) {
    for (object, mut sprite, _) in &mut objects {
        let (key, tiled) = key(object.kind);
        let Some(image) = art.get(key) else {
            continue;
        };
        if tiled {
            // Keep the placeholder's size: a door is several tiles tall, a rope as long
            // as the level says.
            let size = sprite.custom_size;
            dress(&mut sprite, image);
            sprite.custom_size = size;
            sprite.image_mode = SpriteImageMode::Tiled {
                tile_x: false,
                tile_y: true,
                stretch_value: 1.0,
            };
        } else {
            dress(&mut sprite, image);
        }
    }
    for mut sprite in &mut crates {
        if let Some(image) = art.get(CRATE) {
            dress(&mut sprite, image);
        }
    }
}

fn show_levers(art: Res<Art>, mut levers: Query<(&Lever, &mut Sprite), Changed<Lever>>) {
    for (lever, mut sprite) in &mut levers {
        let key = if lever.on { LEVER_ON } else { LEVER_OFF };
        if let Some(image) = art.get(key)
            && sprite.image != image
        {
            sprite.image = image;
        }
    }
}

fn show_doors(mut doors: Query<(&Door, &mut Visibility), Changed<Door>>) {
    for (door, mut visibility) in &mut doors {
        visibility.set_if_neq(if door.open {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

/// Which bell frame shows `since` seconds after it was rung.
pub fn bell_frame(since: f32) -> usize {
    if (0.0..SWING_S).contains(&since) {
        1 - ((since / SWING_FRAME_S) as usize % 2)
    } else {
        0
    }
}

fn swing_bells(
    art: Res<Art>,
    lure: Res<BellLure>,
    mut bells: Query<(&Object, &Position, &mut Sprite)>,
) {
    for (object, pos, mut sprite) in &mut bells {
        if object.kind != ObjectKind::Bell {
            continue;
        }
        let since = match lure.at {
            Some(at) if at == pos.0 => BELL_LURE_S - lure.left_s,
            _ => f32::MAX,
        };
        if let Some(image) = art.get(BELL[bell_frame(since)])
            && sprite.image != image
        {
            sprite.image = image;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rung_bell_swings_then_rests() {
        assert_eq!(bell_frame(0.0), 1);
        assert_eq!(bell_frame(0.15), 0);
        assert_eq!(bell_frame(0.25), 1);
        assert_eq!(bell_frame(SWING_S + 0.01), 0);
        assert_eq!(bell_frame(f32::MAX), 0);
    }
}

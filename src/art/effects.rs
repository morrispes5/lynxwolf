//! One-shot art: short frame strips that play once over the level and then remove
//! themselves. The checkpoint sparkle, dust when the wolf lands from a real fall, and a
//! chomp accent when it catches the sheep. Frames come from `assets/art/expressions/`.

use bevy::prelude::*;

use super::Art;
use crate::level::checkpoint::Checkpoint;
use crate::physics::aabb::Contacts;
use crate::physics::{Position, Velocity};
use crate::player::{Facing, Player};
use crate::sheep::StageCleared;

/// Frames played once, `frame_s` seconds each.
#[derive(Clone, Copy, Debug)]
pub struct Strip {
    pub frames: &'static [&'static str],
    pub frame_s: f32,
}

impl Strip {
    /// The frame to show `elapsed` seconds in, or `None` once the strip is over.
    pub fn frame(&self, elapsed: f32) -> Option<&'static str> {
        if elapsed < 0.0 {
            return None;
        }
        self.frames.get((elapsed / self.frame_s) as usize).copied()
    }
}

pub const SPARKLE: Strip = Strip {
    frames: &[
        "effects/checkpoint_0",
        "effects/checkpoint_1",
        "effects/checkpoint_2",
        "effects/checkpoint_3",
    ],
    frame_s: 0.075,
};
pub const DUST: Strip = Strip {
    frames: &[
        "effects/landing_0",
        "effects/landing_1",
        "effects/landing_2",
        "effects/landing_3",
    ],
    frame_s: 0.05,
};
pub const CHOMP: Strip = Strip {
    frames: &[
        "effects/chomp_0",
        "effects/chomp_1",
        "effects/chomp_2",
        "effects/chomp_3",
    ],
    frame_s: 0.055,
};

/// Every frame this module draws, for the startup check and the tests.
pub fn keys() -> impl Iterator<Item = &'static str> {
    [SPARKLE, DUST, CHOMP]
        .into_iter()
        .flat_map(|strip| strip.frames.iter().copied())
}

/// A fall faster than this (px/s) raises dust; stepping off a small ledge does not.
const DUST_FALL_SPEED: f32 = 150.0;
/// The chomp accent sits this far in front of the wolf's center, where its jaws are.
const CHOMP_AHEAD_PX: f32 = 12.0;

#[derive(Component)]
struct OneShot {
    strip: Strip,
    elapsed: f32,
}

/// Whether the wolf was in the air last frame, and how fast it was falling then.
#[derive(Component, Default)]
struct Airborne {
    was: bool,
    fall_speed: f32,
}

pub(super) fn plugin(app: &mut App) {
    app.add_message::<StageCleared>().add_systems(
        Update,
        (watch_wolf, on_landing, on_checkpoint, on_clear, advance).chain(),
    );
}

/// Sprite parts of a one-shot effect, or `None` if its art is missing.
pub(super) fn one_shot(art: &Art, strip: Strip, at: Vec3, flip: bool) -> Option<impl Bundle> {
    let image = art.get(strip.frames.first()?)?;
    Some((
        OneShot {
            strip,
            elapsed: 0.0,
        },
        Sprite {
            flip_x: flip,
            ..Sprite::from_image(image)
        },
        Transform::from_translation(at),
    ))
}

fn watch_wolf(mut commands: Commands, wolves: Query<Entity, Added<Player>>) {
    for entity in &wolves {
        commands.entity(entity).insert(Airborne::default());
    }
}

/// True when a body that was falling at `fall_speed` has just touched the floor hard enough.
pub fn lands_hard(was_airborne: bool, fall_speed: f32, on_floor: bool) -> bool {
    was_airborne && on_floor && fall_speed >= DUST_FALL_SPEED
}

type WolfLanding<'a> = (
    &'a Position,
    &'a Transform,
    &'a Velocity,
    &'a Contacts,
    &'a mut Airborne,
);

fn on_landing(
    mut commands: Commands,
    art: Res<Art>,
    mut wolves: Query<WolfLanding<'_>, With<Player>>,
) {
    for (position, transform, velocity, contacts, mut airborne) in &mut wolves {
        if lands_hard(airborne.was, airborne.fall_speed, contacts.floor) {
            // The dust in the frames sits on the row the wolf's feet stand on when both
            // are centered at the same point. The physics position, not the transform:
            // the transform still shows the last frame in the air here.
            let at = position.0.extend(transform.translation.z + 0.5);
            if let Some(dust) = one_shot(&art, DUST, at, false) {
                commands.spawn(dust);
            }
        }
        airborne.was = !contacts.floor;
        if airborne.was {
            airborne.fall_speed = (-velocity.0.y).max(0.0);
        }
    }
}

fn on_checkpoint(
    mut commands: Commands,
    art: Res<Art>,
    flags: Query<(Entity, &Checkpoint), Changed<Checkpoint>>,
) {
    for (entity, flag) in &flags {
        if flag.reached
            && let Some(sparkle) = one_shot(&art, SPARKLE, Vec3::new(2.0, 14.0, 2.0), false)
        {
            commands.entity(entity).with_child(sparkle);
        }
    }
}

fn on_clear(
    mut commands: Commands,
    art: Res<Art>,
    mut cleared: MessageReader<StageCleared>,
    wolves: Query<(&Position, &Transform, &Facing), With<Player>>,
) {
    if cleared.read().count() == 0 {
        return;
    }
    for (position, transform, facing) in &wolves {
        let ahead = match facing {
            Facing::Left => -CHOMP_AHEAD_PX,
            Facing::Right => CHOMP_AHEAD_PX,
        };
        let at = (position.0 + Vec2::new(ahead, 2.0)).extend(transform.translation.z + 1.0);
        if let Some(chomp) = one_shot(&art, CHOMP, at, false) {
            commands.spawn(chomp);
        }
    }
}

fn advance(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    mut shots: Query<(Entity, &mut OneShot, &mut Sprite)>,
) {
    for (entity, mut shot, mut sprite) in &mut shots {
        shot.elapsed += time.delta_secs();
        match shot.strip.frame(shot.elapsed) {
            Some(key) => {
                if let Some(image) = art.get(key)
                    && sprite.image != image
                {
                    sprite.image = image;
                }
            }
            None => commands.entity(entity).despawn(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_strip_plays_once() {
        assert_eq!(DUST.frame(0.0), Some("effects/landing_0"));
        assert_eq!(DUST.frame(0.06), Some("effects/landing_1"));
        assert_eq!(DUST.frame(0.199), Some("effects/landing_3"));
        assert_eq!(DUST.frame(0.2), None);
        assert_eq!(DUST.frame(-1.0), None);
    }

    #[test]
    fn only_a_real_fall_raises_dust() {
        assert!(lands_hard(true, 230.0, true), "a full jump");
        assert!(!lands_hard(true, 60.0, true), "a small step down");
        assert!(!lands_hard(false, 230.0, true), "already standing");
        assert!(!lands_hard(true, 230.0, false), "still in the air");
    }
}

//! Wolf and sheep sprites: swap in the drawn frames and pick one each frame from motion.
//! Short actions play over that, like the wolf's chomp when it catches the sheep. The
//! sheep's own frames and actions are in `sheep_anim.rs`.

use bevy::prelude::*;

use super::Art;
use super::effects::Strip;
#[cfg(test)]
use super::sheep_anim::{LAUGH, sheep_frame};
use super::sheep_anim::{animate_sheep, dress_sheep, start_bleat, start_laugh};
use crate::physics::Velocity;
use crate::physics::aabb::Contacts;
use crate::player::{Facing, Player, WolfEye};
use crate::sheep::StageCleared;

const CHOMP: Strip = Strip {
    frames: &[
        "actions/wolf_chomp_0",
        "actions/wolf_chomp_1",
        "actions/wolf_chomp_2",
        "actions/wolf_chomp_3",
    ],
    frame_s: 0.065,
};
/// Every frame this module draws, for the startup check and the tests.
pub const KEYS: [&str; 22] = [
    "actions/wolf_chomp_0",
    "actions/wolf_chomp_1",
    "actions/wolf_chomp_2",
    "actions/wolf_chomp_3",
    "actions/sheep_bleat_0",
    "actions/sheep_bleat_1",
    "actions/sheep_bleat_2",
    "actions/sheep_bleat_3",
    "wolf/idle_0",
    "wolf/idle_1",
    "wolf/run_0",
    "wolf/run_1",
    "wolf/jump",
    "wolf/fall",
    "sheep/idle_0",
    "sheep/idle_1",
    "sheep/run_0",
    "sheep/run_1",
    "sheep/look_0",
    "sheep/look_1",
    "sheep/laugh_0",
    "sheep/laugh_1",
];

/// Below this horizontal speed (px/s) a body counts as standing still.
pub(super) const STILL_SPEED: f32 = 8.0;
/// Seconds per run frame.
pub(super) const RUN_FRAME_S: f32 = 0.1;
/// Seconds per idle breath frame.
const IDLE_FRAME_S: f32 = 0.5;
/// Seconds since this sprite was dressed; drives frame cycling.
#[derive(Component, Debug, Default)]
pub(super) struct AnimClock(pub f32);

/// The motion frame on screen, for what sits on the wolf's head (`gear.rs`).
#[derive(Component, Debug)]
pub(super) struct ShownFrame(pub &'static str);

/// A short action playing over the motion frames: which strip, and seconds since it
/// started.
#[derive(Component, Debug, Default)]
pub(super) struct Action(pub Option<(Strip, f32)>);

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (
            dress_wolf,
            hide_placeholder_eye,
            dress_sheep,
            start_chomp,
            start_bleat,
            start_laugh,
            animate_wolf,
            animate_sheep,
        )
            .chain(),
    );
}

/// Which frame the wolf shows, from its velocity, whether it stands on something and
/// how long the animation has run.
pub fn wolf_frame(velocity: Vec2, on_floor: bool, t: f32) -> &'static str {
    if !on_floor {
        return if velocity.y > 0.0 {
            "wolf/jump"
        } else {
            "wolf/fall"
        };
    }
    if velocity.x.abs() > STILL_SPEED {
        return alternate(t, RUN_FRAME_S, "wolf/run_0", "wolf/run_1");
    }
    alternate(t, IDLE_FRAME_S, "wolf/idle_0", "wolf/idle_1")
}

pub(super) fn alternate(t: f32, frame_s: f32, a: &'static str, b: &'static str) -> &'static str {
    if (t / frame_s).floor() as i64 % 2 == 0 {
        a
    } else {
        b
    }
}

/// Puts a drawn image on a placeholder rectangle at its natural size.
pub(super) fn dress(sprite: &mut Sprite, image: Handle<Image>) {
    sprite.image = image;
    sprite.custom_size = None;
    sprite.color = Color::WHITE;
}

/// Changes the image only when it differs, so unchanged frames do not re-trigger
/// sprite change detection.
pub(super) fn show(sprite: &mut Mut<Sprite>, art: &Art, key: &str) {
    if let Some(image) = art.get(key)
        && sprite.image != image
    {
        sprite.image = image;
    }
}

fn dress_wolf(
    mut commands: Commands,
    art: Res<Art>,
    mut wolves: Query<(Entity, &mut Sprite), Added<Player>>,
) {
    let Some(image) = art.get("wolf/idle_0") else {
        return;
    };
    for (entity, mut sprite) in &mut wolves {
        dress(&mut sprite, image.clone());
        commands.entity(entity).insert((
            AnimClock::default(),
            Action::default(),
            ShownFrame("wolf/idle_0"),
        ));
    }
}

/// The drawn wolf has its own amber eye, so the placeholder dot goes away.
fn hide_placeholder_eye(art: Res<Art>, mut eyes: Query<&mut Visibility, Added<WolfEye>>) {
    if art.get("wolf/idle_0").is_none() {
        return;
    }
    for mut visibility in &mut eyes {
        *visibility = Visibility::Hidden;
    }
}

/// The catch: the wolf bites where the sheep was (the sheep itself is gone by now).
fn start_chomp(
    mut cleared: MessageReader<StageCleared>,
    mut wolves: Query<&mut Action, With<Player>>,
) {
    if cleared.read().count() == 0 {
        return;
    }
    for mut action in &mut wolves {
        action.0 = Some((CHOMP, 0.0));
    }
}

/// Advances an action; returns its frame while it plays.
pub(super) fn action_frame(action: &mut Action, dt: f32) -> Option<&'static str> {
    let (strip, elapsed) = action.0.as_mut()?;
    *elapsed += dt;
    let frame = strip.frame(*elapsed);
    if frame.is_none() {
        action.0 = None;
    }
    frame
}

type WolfParts<'a> = (
    &'a Velocity,
    &'a Contacts,
    &'a Facing,
    &'a mut Sprite,
    &'a mut AnimClock,
    &'a mut Action,
    &'a mut ShownFrame,
);

pub(super) fn animate_wolf(
    time: Res<Time>,
    art: Res<Art>,
    mut wolves: Query<WolfParts<'_>, With<Player>>,
) {
    for (velocity, contacts, facing, mut sprite, mut clock, mut action, mut shown) in &mut wolves {
        clock.0 += time.delta_secs();
        let frame = action_frame(&mut action, time.delta_secs())
            .unwrap_or_else(|| wolf_frame(velocity.0, contacts.floor, clock.0));
        show(&mut sprite, &art, frame);
        shown.0 = frame;
        let flip = *facing == Facing::Left;
        if sprite.flip_x != flip {
            sprite.flip_x = flip;
        }
    }
}

#[cfg(test)]
#[path = "actors_tests.rs"]
mod tests;

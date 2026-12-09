//! The sheep's frames: it blinks while it stands, glances back over its shoulder while it
//! flees, bleats as its trick starts and laughs when the wolf dies nearby. Shared helpers
//! (the clock, actions, `show`) are in `actors.rs`.

use bevy::prelude::*;

use super::Art;
use super::actors::{
    Action, AnimClock, RUN_FRAME_S, STILL_SPEED, action_frame, alternate, dress, show,
};
use super::death_fx::LastPose;
use super::effects::Strip;
use crate::death::PlayerDied;
use crate::physics::Velocity;
use crate::player::Player;
use crate::sheep::ai::RunnerState;
use crate::sheep::{Sheep, SheepBrain};

const BLEAT: Strip = Strip {
    frames: &[
        "actions/sheep_bleat_0",
        "actions/sheep_bleat_1",
        "actions/sheep_bleat_2",
        "actions/sheep_bleat_3",
    ],
    frame_s: 0.09,
};
/// The sheep laughs at the wolf's death: three shakes of its head.
pub const LAUGH: Strip = Strip {
    frames: &[
        "sheep/laugh_0",
        "sheep/laugh_1",
        "sheep/laugh_0",
        "sheep/laugh_1",
        "sheep/laugh_0",
        "sheep/laugh_1",
    ],
    frame_s: 0.11,
};

/// The sheep blinks for this long once per `BLINK_EVERY_S`.
const BLINK_S: f32 = 0.15;
const BLINK_EVERY_S: f32 = 2.6;
/// A fleeing sheep glances back for `LOOK_S` once per `LOOK_EVERY_S`.
const LOOK_S: f32 = 0.3;
const LOOK_EVERY_S: f32 = 1.4;
/// The sheep only laughs at a death this close (px), so it is on screen.
const LAUGH_RANGE: f32 = 240.0;

/// Whether the sheep was running last frame, to catch the moment its trick starts.
#[derive(Component, Debug, Default)]
pub(super) struct WasRunning(bool);

/// Which frame the sheep shows. It blinks now and then while it stands still, and glances
/// back over its shoulder now and then while it flees.
pub fn sheep_frame(velocity: Vec2, fleeing: bool, t: f32) -> &'static str {
    if velocity.x.abs() > STILL_SPEED {
        if fleeing && t.rem_euclid(LOOK_EVERY_S) > LOOK_EVERY_S - LOOK_S {
            return alternate(t, RUN_FRAME_S, "sheep/look_0", "sheep/look_1");
        }
        return alternate(t, RUN_FRAME_S, "sheep/run_0", "sheep/run_1");
    }
    if t.rem_euclid(BLINK_EVERY_S) < BLINK_S {
        "sheep/idle_1"
    } else {
        "sheep/idle_0"
    }
}

pub(super) fn dress_sheep(
    mut commands: Commands,
    art: Res<Art>,
    mut sheep: Query<(Entity, &mut Sprite), Added<Sheep>>,
) {
    let Some(image) = art.get("sheep/idle_0") else {
        return;
    };
    for (entity, mut sprite) in &mut sheep {
        dress(&mut sprite, image.clone());
        // Facing left: toward a wolf arriving from the start of the stage.
        sprite.flip_x = true;
        commands.entity(entity).insert((
            AnimClock::default(),
            Action::default(),
            WasRunning::default(),
        ));
    }
}

/// The runner sheep bleats as it bolts (the same moment `audio::cues` plays the bleat).
pub(super) fn start_bleat(mut sheep: Query<(&SheepBrain, &mut WasRunning, &mut Action)>) {
    for (brain, mut was_running, mut action) in &mut sheep {
        let running = matches!(brain.0, RunnerState::Fleeing(_) | RunnerState::Cornered(_));
        if running && !was_running.0 {
            action.0 = Some((BLEAT, 0.0));
        }
        was_running.0 = running;
    }
}

/// The sheep laughs when the wolf dies near it, standing still and not mid-trick. The
/// wolf's death taunt in words comes with the hints (M9).
pub(super) fn start_laugh(
    mut deaths: MessageReader<PlayerDied>,
    wolves: Query<&LastPose, With<Player>>,
    mut sheep: Query<(&Transform, &Velocity, &mut Action), With<Sheep>>,
) {
    if deaths.read().count() == 0 {
        return;
    }
    // The wolf has already respawned: where it died is its last drawn place.
    let wolf = wolves.iter().next().map(|w| w.at.truncate());
    for (transform, velocity, mut action) in &mut sheep {
        let near = wolf.is_some_and(|w| w.distance(transform.translation.truncate()) < LAUGH_RANGE);
        if near && action.0.is_none() && velocity.0.x.abs() <= STILL_SPEED {
            action.0 = Some((LAUGH, 0.0));
        }
    }
}

type SheepParts<'a> = (
    &'a Velocity,
    Option<&'a SheepBrain>,
    &'a mut Sprite,
    &'a mut AnimClock,
    &'a mut Action,
);

pub(super) fn animate_sheep(
    time: Res<Time>,
    art: Res<Art>,
    mut sheep: Query<SheepParts<'_>, With<Sheep>>,
) {
    for (velocity, brain, mut sprite, mut clock, mut action) in &mut sheep {
        clock.0 += time.delta_secs();
        let fleeing = brain.is_some_and(|b| matches!(b.0, RunnerState::Fleeing(_)));
        let frame = action_frame(&mut action, time.delta_secs())
            .unwrap_or_else(|| sheep_frame(velocity.0, fleeing, clock.0));
        show(&mut sprite, &art, frame);
        // Keep the last direction while standing still.
        if velocity.0.x.abs() > STILL_SPEED {
            let flip = velocity.0.x < 0.0;
            if sprite.flip_x != flip {
                sprite.flip_x = flip;
            }
        }
    }
}

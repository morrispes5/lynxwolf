//! `PlayerPlugin`: the grey wolf. Input, run, jump, falling out of the level, and respawning
//! at the last checkpoint after any death.

pub mod input;
pub mod tuning;

use bevy::prelude::*;

use crate::audio::{Cue, Sfx};
use crate::coats::{ActiveSkill, tuned};
use crate::config::palette;
use crate::death::{DeathCause, PlayerDied};
use crate::level::LevelBounds;
use crate::physics::aabb::Contacts;
use crate::physics::{Body, Gravity, LastGround, PhysicsSet, Position, PreviousPosition, Velocity};
use input::{InputState, read_keyboard};
use tuning::{JumpInput, JumpState, MovementTuning, horizontal_speed, step_jump};

/// Marks the player entity.
#[derive(Component, Debug)]
pub struct Player;

/// Where the player respawns: the stage spawn at first, then the last checkpoint touched.
#[derive(Component, Clone, Copy, Debug)]
pub struct SpawnPoint(pub Vec2);

/// Temporary effects traps put on the wolf. Traps set them; the wolf's control reads them,
/// counts them down, and a respawn clears them.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq)]
pub struct ControlEffects {
    /// Seconds left with left and right swapped (fog patch).
    pub inverted_s: f32,
    /// Seconds left unable to move or jump (decoy sheep).
    pub stunned_s: f32,
}

impl ControlEffects {
    /// Input axis after effects: zero while stunned, flipped while inverted.
    pub fn apply(&self, axis: f32) -> f32 {
        if self.stunned_s > 0.0 {
            0.0
        } else if self.inverted_s > 0.0 {
            -axis
        } else {
            axis
        }
    }

    /// Counts the timers down by `dt` seconds.
    pub fn tick(&mut self, dt: f32) {
        self.inverted_s = (self.inverted_s - dt).max(0.0);
        self.stunned_s = (self.stunned_s - dt).max(0.0);
    }
}

/// Which way the wolf looks, for the sprite.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facing {
    Left,
    Right,
}

/// Marks the placeholder eye sprite so it can follow [`Facing`]. The art plugin hides it
/// once the wolf has a drawn sprite with its own eye.
#[derive(Component, Debug)]
pub struct WolfEye;

/// How far below the level the wolf may fall before it counts as out of bounds, in px.
const FALL_OUT_MARGIN: f32 = 64.0;

/// Registers player input, movement, and respawn systems.
pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Sfx>()
            .init_resource::<InputState>()
            .init_resource::<MovementTuning>()
            .add_systems(PreUpdate, read_keyboard.after(bevy::input::InputSystems))
            .add_systems(FixedUpdate, control_player.in_set(PhysicsSet::Control))
            .add_systems(FixedUpdate, detect_fall.in_set(PhysicsSet::Interact))
            .add_systems(FixedUpdate, respawn_on_death.in_set(PhysicsSet::Resolve))
            .add_systems(Update, update_facing);
    }
}

/// Spawns the wolf at `spawn`. A grey box with an amber eye is the M1 placeholder art.
pub fn spawn_player(commands: &mut Commands, spawn: Vec2, tuning: &MovementTuning) -> Entity {
    let eye_offset = eye_offset(Facing::Right, tuning);
    commands
        .spawn((
            Name::new("Wolf"),
            Player,
            ControlEffects::default(),
            SpawnPoint(spawn),
            Facing::Right,
            JumpState::default(),
            Body {
                half: tuning.hitbox / 2.0,
            },
            Gravity,
            Position(spawn),
            PreviousPosition(spawn),
            Sprite::from_color(palette::WOLF_GREY, tuning.hitbox),
            Transform::from_xyz(spawn.x, spawn.y, 10.0),
            children![(
                WolfEye,
                Sprite::from_color(palette::AMBER, Vec2::splat(2.0)),
                Transform::from_translation(eye_offset.extend(1.0)),
            )],
        ))
        .id()
}

fn eye_offset(facing: Facing, tuning: &MovementTuning) -> Vec2 {
    let x = tuning.hitbox.x / 2.0 - 3.0;
    let y = tuning.hitbox.y / 2.0 - 4.0;
    match facing {
        Facing::Right => Vec2::new(x, y),
        Facing::Left => Vec2::new(-x, y),
    }
}

fn control_player(
    time: Res<Time>,
    tuning: Res<MovementTuning>,
    skill: Option<Res<ActiveSkill>>,
    mut input: ResMut<InputState>,
    mut players: Query<PlayerControl<'_>, With<Player>>,
    mut sfx: MessageWriter<Sfx>,
) {
    let dt = time.delta_secs();
    let pressed = std::mem::take(&mut input.jump_pressed);
    let tuning = tuned(skill.and_then(|s| s.0), *tuning);

    for (mut vel, mut jump_state, contacts, mut facing, mut effects) in &mut players {
        let grounded = contacts.floor;
        let stunned = effects.stunned_s > 0.0;
        let axis = effects.apply(input.axis);
        effects.tick(dt);
        let jump = JumpInput {
            pressed: pressed && !stunned,
            held: input.jump_held && !stunned,
        };
        vel.0.x = horizontal_speed(vel.0.x, axis, grounded, dt, &tuning);
        vel.0.y = step_jump(&mut jump_state, vel.0.y, grounded, jump, dt, &tuning);
        if jump_state.took_off {
            sfx.write(Sfx(Cue::Jump));
        }
        if axis > 0.0 {
            facing.set_if_neq(Facing::Right);
        } else if axis < 0.0 {
            facing.set_if_neq(Facing::Left);
        }
    }
}

/// What the control system changes on the wolf.
type PlayerControl<'a> = (
    &'a mut Velocity,
    &'a mut JumpState,
    &'a Contacts,
    &'a mut Facing,
    &'a mut ControlEffects,
);

fn detect_fall(
    bounds: Res<LevelBounds>,
    players: Query<(&Position, &LastGround), With<Player>>,
    mut deaths: MessageWriter<PlayerDied>,
) {
    for (pos, last_ground) in &players {
        if pos.0.y < bounds.min.y - FALL_OUT_MARGIN {
            deaths.write(PlayerDied {
                cause: DeathCause::Fell {
                    last_ground: last_ground.0,
                },
            });
        }
    }
}

/// Everything a respawn resets on the wolf.
type RespawnState<'a> = (
    &'a SpawnPoint,
    &'a mut Position,
    &'a mut PreviousPosition,
    &'a mut Velocity,
    &'a mut JumpState,
    &'a mut LastGround,
    &'a mut ControlEffects,
);

fn respawn_on_death(
    mut deaths: MessageReader<PlayerDied>,
    mut players: Query<RespawnState<'_>, With<Player>>,
) {
    // Several deaths in one tick still mean one respawn.
    if deaths.read().count() == 0 {
        return;
    }
    for (spawn, mut pos, mut prev, mut vel, mut jump, mut last_ground, mut effects) in &mut players
    {
        last_ground.0 = None;
        *effects = ControlEffects::default();
        pos.0 = spawn.0;
        // Also reset the previous position so the sprite teleports instead of sliding back.
        prev.0 = spawn.0;
        vel.0 = Vec2::ZERO;
        *jump = JumpState::default();
    }
}

fn update_facing(
    tuning: Res<MovementTuning>,
    players: Query<&Facing, With<Player>>,
    mut eyes: Query<(&ChildOf, &mut Transform), With<WolfEye>>,
) {
    for (child_of, mut eye) in &mut eyes {
        if let Ok(facing) = players.get(child_of.parent()) {
            let offset = eye_offset(*facing, &tuning);
            eye.translation.x = offset.x;
            eye.translation.y = offset.y;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effects_flip_or_freeze_input_and_wear_off() {
        let mut fx = ControlEffects {
            inverted_s: 0.5,
            stunned_s: 0.0,
        };
        assert_eq!(fx.apply(1.0), -1.0);
        fx.tick(0.6);
        assert_eq!(fx.apply(1.0), 1.0);
        fx.stunned_s = 1.0;
        fx.inverted_s = 1.0;
        assert_eq!(fx.apply(-1.0), 0.0, "stun wins over inversion");
        fx.tick(2.0);
        assert_eq!(fx, ControlEffects::default());
    }
}

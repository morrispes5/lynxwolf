//! `PlayerPlugin`: the grey wolf. Input, run, jump, falling out of the level, and respawning
//! at the last checkpoint after any death.

pub mod input;
pub mod tuning;

use bevy::prelude::*;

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

/// Which way the wolf looks, for the sprite.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Facing {
    Left,
    Right,
}

/// Marks the eye sprite so it can follow [`Facing`].
#[derive(Component, Debug)]
struct WolfEye;

/// How far below the level the wolf may fall before it counts as out of bounds, in px.
const FALL_OUT_MARGIN: f32 = 64.0;

/// Registers player input, movement, and respawn systems.
pub struct PlayerPlugin;

impl Plugin for PlayerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InputState>()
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
    mut input: ResMut<InputState>,
    mut players: Query<(&mut Velocity, &mut JumpState, &Contacts, &mut Facing), With<Player>>,
) {
    let dt = time.delta_secs();
    let jump = JumpInput {
        pressed: input.jump_pressed,
        held: input.jump_held,
    };
    input.jump_pressed = false;

    for (mut vel, mut jump_state, contacts, mut facing) in &mut players {
        let grounded = contacts.floor;
        vel.0.x = horizontal_speed(vel.0.x, input.axis, grounded, dt, &tuning);
        vel.0.y = step_jump(&mut jump_state, vel.0.y, grounded, jump, dt, &tuning);
        if input.axis > 0.0 {
            facing.set_if_neq(Facing::Right);
        } else if input.axis < 0.0 {
            facing.set_if_neq(Facing::Left);
        }
    }
}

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
);

fn respawn_on_death(
    mut deaths: MessageReader<PlayerDied>,
    mut players: Query<RespawnState<'_>, With<Player>>,
) {
    // Several deaths in one tick still mean one respawn.
    if deaths.read().count() == 0 {
        return;
    }
    for (spawn, mut pos, mut prev, mut vel, mut jump, mut last_ground) in &mut players {
        last_ground.0 = None;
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

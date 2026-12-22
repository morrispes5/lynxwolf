//! `ObjectsPlugin`: helpful objects placed by level files (ROADMAP 6.1): springs, levers
//! with their doors and cages, bells that lure the sheep, and crates on ropes. Gameplay
//! spawns plain rectangles; `crate::art` dresses them.

pub mod data;
pub mod logic;
mod systems;
pub mod validate;

use bevy::prelude::*;

use crate::audio::Sfx;
use crate::config::{TILE_SIZE, palette};
use crate::level::StageEntity;
use crate::physics::aabb::Aabb;
use crate::physics::{PhysicsSet, Position, Solid};
use crate::sheep::catch::CatchMethod;
pub use data::{ObjectDef, ObjectKind};
pub use logic::{BELL_LURE_S, BELL_REACH_TILES};

/// A spring's box: lower than a tile, so it reads as something to land on.
pub const SPRING_SIZE: Vec2 = Vec2::new(14.0, 8.0);
/// A spring launches as high as a default hay bale: 1.4 times the jump speed.
pub const SPRING_BOOST: f32 = 1.4;
/// The part of a lever, a bell or a rope the wolf has to touch.
pub const SENSOR_HALF: Vec2 = Vec2::new(6.0, 8.0);
/// The dark middle of a burrow: the wolf has to walk well into it.
pub const BURROW_HALF: Vec2 = Vec2::new(3.0, 6.0);
pub const CAGE_SIZE: Vec2 = Vec2::new(24.0, 18.0);
pub const CRATE_SIZE: Vec2 = Vec2::new(16.0, 16.0);
/// How fast a cage or a crate falls, px per second.
pub const DROP_SPEED: f32 = 360.0;

/// Objects sit with the traps, in front of the ground and the props.
const OBJECT_Z: f32 = 0.6;

/// Where to put an object, converted to world space by the level loader.
#[derive(Clone, Copy, Debug)]
pub struct ObjectPlacement {
    pub kind: ObjectKind,
    /// Center of its tile (`ObjectDef::at`).
    pub tile: Vec2,
    /// Top of the highest floor below it: where a cage or a crate lands.
    pub floor_y: f32,
}

/// A placed object.
#[derive(Component, Clone, Copy, Debug)]
pub struct Object {
    pub kind: ObjectKind,
}

/// A lever's state. Whether the wolf touched it last tick, so holding still on it does
/// not flip it every tick.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lever {
    pub on: bool,
    pub touching: bool,
}

/// A door: open while a lever with its id is on.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Door {
    pub open: bool,
    pub half: Vec2,
}

/// Something that hangs and drops: a cage, or a rope's crate.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Dropper {
    pub home: Vec2,
    /// Where its center is once it has landed.
    pub landed_y: f32,
    pub state: logic::DropState,
}

/// A cage (also a [`Dropper`]).
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Cage;

/// A rope's crate (also a [`Dropper`]); once down it is a box to stand on.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Crate;

/// A rope: the wolf bites it to drop its crate.
#[derive(Component, Clone, Copy, Debug)]
pub struct Rope {
    pub crate_entity: Entity,
    /// Its sensor: from the ceiling down to the crate.
    pub half: Vec2,
}

/// Whether the wolf touched a bell last tick.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Bell {
    pub touching: bool,
}

/// A burrow's mouth. Whether the wolf was in it last tick: it digs in only on the way in,
/// not when it has just come out.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Burrow {
    pub inside: bool,
}

/// Sent when a cage or a crate hits the floor, so the sheep can check whether it was under.
#[derive(Message, Clone, Copy, Debug)]
pub struct ObjectLanded {
    /// The object's box where it landed.
    pub area: Aabb,
    /// How a sheep under it counts as caught.
    pub method: CatchMethod,
}

/// The bell that was rung last and how long its pull lasts. Read by the sheep's brain.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct BellLure {
    /// World position of the bell.
    pub at: Option<Vec2>,
    pub left_s: f32,
}

impl BellLure {
    /// The bell a sheep at `sheep` (world px) walks to, if one is ringing within reach.
    pub fn pull(&self, sheep: Vec2) -> Option<Vec2> {
        self.at
            .filter(|at| self.left_s > 0.0 && logic::within_reach(sheep, *at))
    }
}

/// The system that drops cages and crates. A catch under a landing one runs after it in
/// the same phase, before the physics pushes the sheep out of a crate that just turned solid.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DropSet;

/// The system that rings bells. The catch check runs after it, so a bell touched in the
/// same tick as the sheep always counts as a lure.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RingSet;

pub struct ObjectsPlugin;

impl Plugin for ObjectsPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Sfx>()
            .add_message::<ObjectLanded>()
            .init_resource::<BellLure>()
            .add_systems(
                FixedUpdate,
                (
                    systems::open_doors,
                    systems::drop_things.in_set(DropSet),
                    systems::fade_lure,
                )
                    .in_set(PhysicsSet::Control),
            )
            .add_systems(
                FixedUpdate,
                (
                    systems::launch_on_springs,
                    systems::flip_levers,
                    systems::ring_bells.in_set(RingSet),
                    systems::bite_ropes,
                    systems::enter_burrows,
                )
                    .in_set(PhysicsSet::Interact),
            )
            .add_systems(
                FixedUpdate,
                systems::reset_on_death.in_set(PhysicsSet::Resolve),
            );
    }
}

/// Spawns one object.
pub fn spawn_object(commands: &mut Commands, placement: ObjectPlacement) {
    let kind = placement.kind;
    let tile = placement.tile;
    let bottom = tile.y - TILE_SIZE / 2.0;
    let top = tile.y + TILE_SIZE / 2.0;
    let name = Name::new(format!("Object: {}", kind.id()));
    let base = (name, StageEntity, Object { kind });
    match kind {
        ObjectKind::Spring => {
            let at = Vec2::new(tile.x, bottom + SPRING_SIZE.y / 2.0);
            commands.spawn((
                base,
                Solid {
                    half: SPRING_SIZE / 2.0,
                },
                Position(at),
                Sprite::from_color(palette::HAY, SPRING_SIZE),
                Transform::from_translation(at.extend(OBJECT_Z)),
            ));
        }
        ObjectKind::Lever { .. } => {
            commands.spawn((
                base,
                Lever::default(),
                Position(tile),
                Sprite::from_color(palette::WOOD, SENSOR_HALF * 2.0),
                Transform::from_translation(tile.extend(OBJECT_Z)),
            ));
        }
        ObjectKind::Door { height, .. } => {
            let half = Vec2::new(TILE_SIZE / 2.0, f32::from(height) * TILE_SIZE / 2.0);
            let at = Vec2::new(tile.x, bottom + half.y);
            commands.spawn((
                base,
                Door { open: false, half },
                Solid { half },
                Position(at),
                Sprite::from_color(palette::WOOD, half * 2.0),
                Transform::from_translation(at.extend(OBJECT_Z)),
            ));
        }
        ObjectKind::Cage { .. } => {
            let home = Vec2::new(tile.x, top - CAGE_SIZE.y / 2.0);
            commands.spawn((
                base,
                Cage,
                dropper(home, placement.floor_y + CAGE_SIZE.y / 2.0),
                Position(home),
                Sprite::from_color(palette::WOLF_GREY.with_alpha(0.6), CAGE_SIZE),
                Transform::from_translation(home.extend(OBJECT_Z)),
            ));
        }
        ObjectKind::Bell => {
            commands.spawn((
                base,
                Bell::default(),
                Position(tile),
                Sprite::from_color(palette::AMBER_DIM, SENSOR_HALF * 2.0),
                Transform::from_translation(tile.extend(OBJECT_Z)),
            ));
        }
        ObjectKind::Burrow { .. } => {
            commands.spawn((
                base,
                Burrow::default(),
                Position(tile),
                Sprite::from_color(palette::WOOD, Vec2::splat(TILE_SIZE)),
                Transform::from_translation(tile.extend(OBJECT_Z)),
            ));
        }
        ObjectKind::Rope { length } => {
            // The crate hangs in the tile under the rope's last segment.
            let rope_px = f32::from(length) * TILE_SIZE;
            let crate_home = Vec2::new(tile.x, top - rope_px - CRATE_SIZE.y / 2.0);
            let crate_entity = commands
                .spawn((
                    Name::new("Object: crate"),
                    StageEntity,
                    Crate,
                    dropper(crate_home, placement.floor_y + CRATE_SIZE.y / 2.0),
                    Position(crate_home),
                    Sprite::from_color(palette::WOOD, CRATE_SIZE),
                    Transform::from_translation(crate_home.extend(OBJECT_Z)),
                ))
                .id();
            let half = Vec2::new(4.0, (rope_px + CRATE_SIZE.y) / 2.0);
            let at = Vec2::new(tile.x, top - half.y);
            commands.spawn((
                base,
                Rope { crate_entity, half },
                Position(at),
                Sprite::from_color(palette::WOOD, Vec2::new(2.0, rope_px)),
                rope_anchor(rope_px),
                Transform::from_translation(at.extend(OBJECT_Z - 0.05)),
            ));
        }
    }
}

/// The rope's `Position` is the center of its sensor (rope and crate together), and the
/// transform follows it, so the line is drawn half a crate higher than that center to keep
/// it hanging from the ceiling.
fn rope_anchor(rope_px: f32) -> bevy::sprite::Anchor {
    bevy::sprite::Anchor(Vec2::new(0.0, -(CRATE_SIZE.y / 2.0) / rope_px))
}

fn dropper(home: Vec2, landed_y: f32) -> Dropper {
    Dropper {
        home,
        landed_y,
        state: logic::DropState::Up,
    }
}

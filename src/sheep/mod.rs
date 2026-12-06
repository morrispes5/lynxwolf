//! `SheepPlugin`: the trickster sheep at the end of each stage. Touching it clears the stage.

pub mod ai;

use bevy::prelude::*;

use crate::config::{TILE_SIZE, palette};
use crate::death::PlayerDied;
use crate::level::{ActiveStage, LevelBounds, StageEntity};
use crate::physics::aabb::{Aabb, Contacts};
use crate::physics::{Body, Gravity, PhysicsSet, Position, PreviousPosition, Solid, Velocity};
use crate::player::Player;
use ai::{RunnerSenses, RunnerState, SheepKind, step_runner};

/// The goal of the stage.
#[derive(Component, Clone, Copy, Debug)]
pub struct Sheep {
    pub kind: SheepKind,
    /// Where it starts and where it goes back to when the wolf dies.
    pub home: Vec2,
}

/// Behavior state, kept separate so a reset is a one-line overwrite.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct SheepBrain(pub RunnerState);

/// Sent when the wolf catches the real sheep. It names the stage that was cleared, because
/// by the time a reader sees it the player may already have switched levels.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct StageCleared {
    /// Id of the cleared level.
    pub stage: u32,
    /// False for dev levels, whose clears are not saved.
    pub counted: bool,
}

/// Sheep collision box: smaller than a tile so it fits through one-tile gaps.
const SHEEP_SIZE: Vec2 = Vec2::new(12.0, 10.0);

/// Registers sheep AI and the catch check.
pub struct SheepPlugin;

impl Plugin for SheepPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<StageCleared>()
            .add_systems(FixedUpdate, think.in_set(PhysicsSet::Control))
            .add_systems(FixedUpdate, catch_sheep.in_set(PhysicsSet::Interact))
            .add_systems(FixedUpdate, reset_on_death.in_set(PhysicsSet::Resolve));
    }
}

/// Spawns the sheep standing on the floor of tile center `tile`.
pub fn spawn_sheep(commands: &mut Commands, kind: SheepKind, tile: Vec2) {
    let home = tile - Vec2::new(0.0, (TILE_SIZE - SHEEP_SIZE.y) / 2.0);
    commands.spawn((
        Name::new("Sheep"),
        StageEntity,
        Sheep { kind, home },
        SheepBrain::default(),
        Body {
            half: SHEEP_SIZE / 2.0,
        },
        Gravity,
        Position(home),
        PreviousPosition(home),
        Sprite::from_color(palette::SHEEP_WHITE, SHEEP_SIZE),
        Transform::from_translation(home.extend(5.0)),
    ));
}

/// True if there is no floor just past the sheep's front foot, so walking on means falling.
fn ledge_ahead(body: Aabb, dir: f32, solids: &[Aabb]) -> bool {
    let probe = Aabb::new(
        Vec2::new(
            body.center.x + dir * (body.half.x + 2.0),
            body.min().y - 2.0,
        ),
        Vec2::splat(1.0),
    );
    !solids.iter().any(|s| s.overlaps(&probe))
}

fn think(
    time: Res<Time>,
    solids: Query<(&Position, &Solid)>,
    wolves: Query<&Position, (With<Player>, Without<Sheep>)>,
    mut sheep: Query<(
        &Sheep,
        &mut SheepBrain,
        &Position,
        &Body,
        &Contacts,
        &mut Velocity,
    )>,
) {
    let Some(wolf) = wolves.iter().next() else {
        return;
    };
    let solid_boxes: Vec<Aabb> = solids.iter().map(|(p, s)| Aabb::new(p.0, s.half)).collect();
    for (sheep, mut brain, pos, body, contacts, mut vel) in &mut sheep {
        let me = Aabb::new(pos.0, body.half);
        let on_ground = contacts.floor;
        let senses = RunnerSenses {
            dx_to_wolf: wolf.0.x - pos.0.x,
            distance: wolf.0.distance(pos.0),
            blocked_left: contacts.left || (on_ground && ledge_ahead(me, -1.0, &solid_boxes)),
            blocked_right: contacts.right || (on_ground && ledge_ahead(me, 1.0, &solid_boxes)),
        };
        let (state, vx) = step_runner(brain.0, senses, time.delta_secs(), &sheep.kind);
        brain.0 = state;
        vel.0.x = vx;
    }
}

fn catch_sheep(
    mut commands: Commands,
    wolves: Query<(&Position, &Body), With<Player>>,
    sheep: Query<(Entity, &Position, &Body), With<Sheep>>,
    stage: Res<ActiveStage>,
    mut cleared: MessageWriter<StageCleared>,
) {
    for (wolf_pos, wolf_body) in &wolves {
        let wolf = Aabb::new(wolf_pos.0, wolf_body.half);
        for (entity, pos, body) in &sheep {
            if wolf.overlaps(&Aabb::new(pos.0, body.half)) {
                commands.entity(entity).despawn();
                // `ActiveStage` is the level this sheep belongs to: levels load in `Update`,
                // so during `FixedUpdate` both are from the same load.
                cleared.write(StageCleared {
                    stage: stage.id,
                    counted: stage.counted,
                });
            }
        }
    }
}

fn reset_on_death(
    bounds: Res<LevelBounds>,
    mut deaths: MessageReader<PlayerDied>,
    mut sheep: Query<(
        &Sheep,
        &mut SheepBrain,
        &mut Position,
        &mut PreviousPosition,
        &mut Velocity,
    )>,
) {
    let died = deaths.read().count() > 0;
    for (sheep, mut brain, mut pos, mut prev, mut vel) in &mut sheep {
        // A sheep that fell out of the level also goes home, so the stage stays winnable.
        if died || pos.0.y < bounds.min.y - TILE_SIZE * 4.0 {
            brain.0 = RunnerState::default();
            pos.0 = sheep.home;
            prev.0 = sheep.home;
            vel.0 = Vec2::ZERO;
        }
    }
}

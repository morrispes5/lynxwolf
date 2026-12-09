//! `SheepPlugin`: the trickster sheep at the end of each stage. Catching it clears the stage:
//! touching a runner, or landing on a wolf in disguise.

pub mod ai;
pub mod catch;
pub mod jokes;

use bevy::prelude::*;

use crate::config::{TILE_SIZE, palette};
use crate::death::{DeathCause, PlayerDied};
use crate::level::{ActiveStage, LevelBounds, StageEntity};
use crate::objects::logic::lured_vx;
use crate::objects::{BellLure, DropSet, ObjectLanded, RingSet};
use crate::physics::aabb::{Aabb, Contacts};
use crate::physics::stomp::{Contact, STOMP_BOUNCE, contact};
use crate::physics::{Body, Gravity, PhysicsSet, Position, PreviousPosition, Solid, Velocity};
use crate::player::Player;
use crate::player::tuning::MovementTuning;
use ai::{RunnerSenses, RunnerState, SheepKind, step_runner};
pub use catch::CatchMethod;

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
    /// How the sheep was caught.
    pub how: CatchMethod,
}

/// Sheep collision box: smaller than a tile so it fits through one-tile gaps.
const SHEEP_SIZE: Vec2 = Vec2::new(12.0, 10.0);

/// Registers sheep AI and the catch check.
pub struct SheepPlugin;

impl Plugin for SheepPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<StageCleared>()
            .add_message::<ObjectLanded>()
            .add_systems(FixedUpdate, think.in_set(PhysicsSet::Control))
            // Right after the drop, so a crate that just turned solid has not pushed the
            // sheep out yet. Its despawn applies before the touch check: one catch, one
            // message.
            .add_systems(
                FixedUpdate,
                catch_under_objects
                    .in_set(PhysicsSet::Control)
                    .after(DropSet),
            )
            .add_systems(
                FixedUpdate,
                catch_sheep.in_set(PhysicsSet::Interact).after(RingSet),
            )
            .add_systems(FixedUpdate, reset_on_death.in_set(PhysicsSet::Resolve));
    }
}

/// Spawns the sheep standing on the floor of tile center `tile`.
pub fn spawn_sheep(commands: &mut Commands, kind: SheepKind, tile: Vec2) -> Entity {
    let home = tile - Vec2::new(0.0, (TILE_SIZE - SHEEP_SIZE.y) / 2.0);
    commands
        .spawn((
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
        ))
        .id()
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
    lure: Option<Res<BellLure>>,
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
        // A ringing bell in reach wins over fleeing: the Runner walks to it.
        if let (SheepKind::Runner { return_speed, .. }, Some(bell)) =
            (sheep.kind, lure.as_ref().and_then(|l| l.pull(pos.0.x)))
        {
            brain.0 = RunnerState::Grazing;
            let vx = lured_vx(pos.0.x, bell.x, return_speed);
            // It still stops at a wall or a drop, like any walking sheep.
            let blocked = (vx < 0.0 && senses.blocked_left) || (vx > 0.0 && senses.blocked_right);
            vel.0.x = if blocked { 0.0 } else { vx };
            continue;
        }
        let (state, vx) = step_runner(brain.0, senses, time.delta_secs(), &sheep.kind);
        brain.0 = state;
        vel.0.x = vx;
    }
}

type Chaser<'a> = (
    &'a Position,
    &'a PreviousPosition,
    &'a Body,
    &'a mut Velocity,
);
type Goal<'a> = (Entity, &'a Sheep, &'a Position, &'a Body, &'a mut Sprite);

fn catch_sheep(
    mut commands: Commands,
    tuning: Res<MovementTuning>,
    mut wolves: Query<Chaser<'_>, (With<Player>, Without<Sheep>)>,
    mut sheep: Query<Goal<'_>, Without<Player>>,
    (stage, lure): (Res<ActiveStage>, Res<BellLure>),
    mut cleared: MessageWriter<StageCleared>,
    mut deaths: MessageWriter<PlayerDied>,
) {
    for (wolf_pos, wolf_prev, wolf_body, mut wolf_vel) in &mut wolves {
        let wolf = Aabb::new(wolf_pos.0, wolf_body.half);
        for (entity, goal, pos, body, mut sprite) in &mut sheep {
            let me = Aabb::new(pos.0, body.half);
            let caught = match goal.kind {
                SheepKind::Runner { .. } => wolf.overlaps(&me).then(|| {
                    if lure.pull(me.center.x).is_some() {
                        CatchMethod::Lured
                    } else {
                        CatchMethod::Cornered
                    }
                }),
                SheepKind::WolfDisguise { reveal_px } => {
                    let gap = (wolf.center - me.center).abs() - wolf.half - me.half;
                    let revealed = gap.x <= reveal_px && gap.y <= reveal_px;
                    sprite.color = if revealed {
                        palette::WOLF_GREY
                    } else {
                        palette::SHEEP_WHITE
                    };
                    match contact(wolf, wolf_prev.0, wolf_vel.0.y, me) {
                        Contact::Stomp => {
                            wolf_vel.0.y = tuning.jump_velocity * STOMP_BOUNCE;
                            Some(CatchMethod::Stomped)
                        }
                        Contact::Bite => {
                            deaths.write(PlayerDied {
                                cause: DeathCause::Bitten,
                            });
                            None
                        }
                        Contact::None => None,
                    }
                }
            };
            if let Some(how) = caught {
                commands.entity(entity).despawn();
                cleared.write(clear(&stage, how));
            }
        }
    }
}

/// `ActiveStage` is the level this sheep belongs to: levels load in `Update`, so during
/// `FixedUpdate` both are from the same load.
fn clear(stage: &ActiveStage, how: CatchMethod) -> StageCleared {
    StageCleared {
        stage: stage.id,
        counted: stage.counted,
        how,
    }
}

/// A cage or a crate that lands on the sheep catches it (ROADMAP 6.2).
fn catch_under_objects(
    mut commands: Commands,
    mut landed: MessageReader<ObjectLanded>,
    sheep: Query<(Entity, &Position, &Body), With<Sheep>>,
    stage: Res<ActiveStage>,
    mut cleared: MessageWriter<StageCleared>,
) {
    for drop in landed.read() {
        for (entity, pos, body) in &sheep {
            if drop.area.overlaps(&Aabb::new(pos.0, body.half)) {
                commands.entity(entity).despawn();
                cleared.write(clear(&stage, drop.method));
                return;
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

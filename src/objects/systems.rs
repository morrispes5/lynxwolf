//! The objects' behavior, one system each, on the fixed tick (`ObjectsPlugin`).

use bevy::prelude::*;

use super::logic::{BELL_LURE_S, DropState, fall, flip};
use super::{
    BURROW_HALF, Bell, BellLure, Burrow, CAGE_SIZE, CRATE_SIZE, Crate, DROP_SPEED, Door, Dropper,
    Lever, Object, ObjectKind, ObjectLanded, Rope, SENSOR_HALF, SPRING_BOOST,
};
use crate::audio::{Cue, Sfx};
use crate::config::TILE_SIZE;
use crate::death::PlayerDied;
use crate::physics::aabb::{Aabb, Contacts};
use crate::physics::{Body, LastGround, Position, PreviousPosition, Solid, Velocity};
use crate::player::Player;
use crate::player::tuning::{JumpState, MovementTuning};
use crate::sheep::catch::CatchMethod;

type WolfBox<'a> = (&'a Position, &'a Body);

fn wolf_box(wolves: &Query<WolfBox<'_>, With<Player>>) -> Option<Aabb> {
    wolves.iter().next().map(|(p, b)| Aabb::new(p.0, b.half))
}

/// The wolf as a spring sees it.
type Launched<'a> = (
    &'a Contacts,
    &'a LastGround,
    &'a mut Velocity,
    &'a mut JumpState,
);

/// Launches a wolf that lands on a spring, like a bale but honest: always the same height.
pub(super) fn launch_on_springs(
    tuning: Res<MovementTuning>,
    mut wolves: Query<Launched<'_>, With<Player>>,
    objects: Query<&Object>,
    mut sfx: MessageWriter<Sfx>,
) {
    for (contacts, ground, mut vel, mut jump) in &mut wolves {
        if !contacts.floor || vel.0.y > 0.0 {
            continue;
        }
        if let Some(Ok(object)) = ground.0.map(|e| objects.get(e))
            && object.kind == ObjectKind::Spring
        {
            vel.0.y = tuning.jump_velocity * SPRING_BOOST;
            jump.launched = true;
            sfx.write(Sfx(Cue::Bounce));
        }
    }
}

pub(super) fn flip_levers(
    wolves: Query<WolfBox<'_>, With<Player>>,
    mut levers: Query<(&Object, &Position, &mut Lever)>,
    mut sfx: MessageWriter<Sfx>,
) {
    let Some(wolf) = wolf_box(&wolves) else {
        return;
    };
    for (object, pos, mut lever) in &mut levers {
        let ObjectKind::Lever { once, .. } = object.kind else {
            continue;
        };
        let touching = wolf.overlaps(&Aabb::new(pos.0, SENSOR_HALF));
        let on = flip(lever.on, once, touching, lever.touching);
        if on != lever.on {
            sfx.write(Sfx(Cue::Click));
        }
        lever.set_if_neq(Lever { on, touching });
    }
}

/// The ids of the levers that are on.
fn levers_on(levers: &Query<(&Object, &Lever)>) -> Vec<u8> {
    levers
        .iter()
        .filter(|(_, lever)| lever.on)
        .filter_map(|(object, _)| object.kind.link().map(|(id, _)| id))
        .collect()
}

/// Opens a door while its lever is on (it stops colliding) and shuts it when it is off.
pub(super) fn open_doors(
    mut commands: Commands,
    levers: Query<(&Object, &Lever)>,
    mut doors: Query<(Entity, &Object, &mut Door)>,
    mut cages: Query<(&Object, &mut Dropper), Without<Crate>>,
    mut sfx: MessageWriter<Sfx>,
) {
    let on = levers_on(&levers);
    for (entity, object, mut door) in &mut doors {
        let ObjectKind::Door { id, .. } = object.kind else {
            continue;
        };
        let open = on.contains(&id);
        if open == door.open {
            continue;
        }
        door.open = open;
        if open {
            commands.entity(entity).remove::<Solid>();
        } else {
            commands.entity(entity).insert(Solid { half: door.half });
        }
        sfx.write(Sfx(Cue::Slam));
    }
    // A pulled lever lets its cage go; the cage stays down until the wolf dies.
    for (object, mut dropper) in &mut cages {
        if let ObjectKind::Cage { id } = object.kind
            && dropper.state == DropState::Up
            && on.contains(&id)
        {
            dropper.state = DropState::Falling(dropper.home.y);
            sfx.write(Sfx(Cue::Creak));
        }
    }
}

/// Moves falling cages and crates. A crate that lands becomes a box to stand on.
pub(super) fn drop_things(
    mut commands: Commands,
    time: Res<Time>,
    mut droppers: Query<(Entity, &mut Dropper, &mut Position, Has<Crate>)>,
    mut sfx: MessageWriter<Sfx>,
    mut landed: MessageWriter<ObjectLanded>,
) {
    for (entity, mut dropper, mut pos, is_crate) in &mut droppers {
        let was = dropper.state;
        let (state, y) = fall(
            was,
            dropper.home.y,
            dropper.landed_y,
            DROP_SPEED,
            time.delta_secs(),
        );
        dropper.state = state;
        pos.0.y = y;
        if state == DropState::Down && was != DropState::Down {
            sfx.write(Sfx(Cue::Slam));
            let (size, method) = if is_crate {
                commands.entity(entity).insert(Solid {
                    half: CRATE_SIZE / 2.0,
                });
                (CRATE_SIZE, CatchMethod::Crushed)
            } else {
                (CAGE_SIZE, CatchMethod::Caged)
            };
            landed.write(ObjectLanded {
                area: Aabb::new(pos.0, size / 2.0),
                method,
            });
        }
    }
}

/// A touched bell rings and pulls nearby Runner sheep to it for a while.
pub(super) fn ring_bells(
    wolves: Query<WolfBox<'_>, With<Player>>,
    mut bells: Query<(&Position, &mut Bell)>,
    mut lure: ResMut<BellLure>,
    mut sfx: MessageWriter<Sfx>,
) {
    let Some(wolf) = wolf_box(&wolves) else {
        return;
    };
    for (pos, mut bell) in &mut bells {
        let touching = wolf.overlaps(&Aabb::new(pos.0, SENSOR_HALF));
        if touching && !bell.touching {
            *lure = BellLure {
                at: Some(pos.0),
                left_s: BELL_LURE_S,
            };
            sfx.write(Sfx(Cue::Ring));
        }
        bell.touching = touching;
    }
}

pub(super) fn fade_lure(time: Res<Time>, mut lure: ResMut<BellLure>) {
    if lure.at.is_some() {
        lure.left_s -= time.delta_secs();
        if lure.left_s <= 0.0 {
            *lure = BellLure::default();
        }
    }
}

/// The wolf runs into a rope (or its crate) and bites it: the crate falls.
pub(super) fn bite_ropes(
    wolves: Query<WolfBox<'_>, With<Player>>,
    ropes: Query<(&Position, &Rope)>,
    mut crates: Query<&mut Dropper, With<Crate>>,
    mut sfx: MessageWriter<Sfx>,
) {
    let Some(wolf) = wolf_box(&wolves) else {
        return;
    };
    for (pos, rope) in &ropes {
        if !wolf.overlaps(&Aabb::new(pos.0, rope.half)) {
            continue;
        }
        if let Ok(mut dropper) = crates.get_mut(rope.crate_entity)
            && dropper.state == DropState::Up
        {
            dropper.state = DropState::Falling(dropper.home.y);
            sfx.write(Sfx(Cue::Creak));
        }
    }
}

/// The wolf that digs into a burrow, and what the way out changes about it.
type Digger<'a> = (
    &'a Body,
    &'a mut Position,
    &'a mut PreviousPosition,
    &'a mut Velocity,
);

/// A wolf that walks into a burrow comes out of the other one with its id, standing still.
pub(super) fn enter_burrows(
    mut wolves: Query<Digger<'_>, With<Player>>,
    mut burrows: Query<(Entity, &Object, &Position, &mut Burrow), Without<Player>>,
    mut sfx: MessageWriter<Sfx>,
) {
    let Some((body, mut pos, mut prev, mut vel)) = wolves.iter_mut().next() else {
        return;
    };
    let mut dug = None;
    for (entity, object, mouth, mut burrow) in &mut burrows {
        let inside = Aabb::new(pos.0, body.half).overlaps(&Aabb::new(mouth.0, BURROW_HALF));
        if inside && !burrow.inside {
            dug = Some((entity, object.kind));
        }
        if burrow.inside != inside {
            burrow.inside = inside;
        }
    }
    let Some((from, kind)) = dug else {
        return;
    };
    let way_out = burrows
        .iter_mut()
        .find(|(entity, object, ..)| *entity != from && object.kind == kind);
    if let Some((_, _, mouth, mut burrow)) = way_out {
        burrow.inside = true;
        let feet = mouth.0.y - TILE_SIZE / 2.0;
        pos.0 = Vec2::new(mouth.0.x, feet + body.half.y);
        prev.0 = pos.0;
        vel.0 = Vec2::ZERO;
        sfx.write(Sfx(Cue::Dig));
    }
}

/// A death puts every object back as the stage started: levers off, doors shut, cages and
/// crates up, no bell ringing.
pub(super) fn reset_on_death(
    mut commands: Commands,
    mut deaths: MessageReader<PlayerDied>,
    mut levers: Query<&mut Lever>,
    mut doors: Query<(Entity, &mut Door)>,
    mut droppers: Query<(Entity, &mut Dropper, &mut Position, Has<Crate>)>,
    mut lure: ResMut<BellLure>,
) {
    if deaths.read().count() == 0 {
        return;
    }
    for mut lever in &mut levers {
        *lever = Lever::default();
    }
    for (entity, mut door) in &mut doors {
        if door.open {
            door.open = false;
            commands.entity(entity).insert(Solid { half: door.half });
        }
    }
    for (entity, mut dropper, mut pos, is_crate) in &mut droppers {
        dropper.state = DropState::Up;
        pos.0 = dropper.home;
        if is_crate {
            commands.entity(entity).remove::<Solid>();
        }
    }
    *lure = BellLure::default();
}

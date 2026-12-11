//! Headless tests for the M15 traps on the dev level `swing_lab.ron`: the swinging log and
//! the rising bog. The wolf is teleported next to each one.

mod common;

use bevy::prelude::*;

use common::{app_with, standing_in, teleport_wolf, tick, wolf};
use lynxwolf::config::TILE_SIZE;
use lynxwolf::death::DeathCounter;
use lynxwolf::physics::Position;
use lynxwolf::traps::Trap;
use lynxwolf::traps::mech::{Hazard, Mech};
use lynxwolf::traps::swings::{swing_angle, swing_point};

const LAB: &str = "swing_lab.ron";

fn deaths(app: &App) -> u32 {
    app.world()
        .resource::<DeathCounter>()
        .per_stage
        .get(&0)
        .copied()
        .unwrap_or(0)
}

/// The trap with this id, its clock, where it is now, and whether it can kill right now.
fn trap(app: &mut App, id: &str) -> (Trap, Mech, Vec2, bool) {
    let world = app.world_mut();
    world
        .query::<(&Trap, &Mech, &Position, &Hazard)>()
        .iter(world)
        .find(|(t, ..)| t.kind.id() == id)
        .map(|(t, m, p, h)| (*t, *m, p.0, h.on && h.half.y > 0.0))
        .unwrap_or_else(|| panic!("no {id} in the lab"))
}

fn put(app: &mut App, at: (usize, usize)) {
    let spot = standing_in(app, at);
    teleport_wolf(app, spot);
}

#[test]
fn the_log_swings_from_its_anchor_on_a_rope() {
    let mut app = app_with(LAB);
    for _ in 0..12 {
        tick(&mut app, 7);
        let (log, mech, at, _) = trap(&mut app, "pendulum");
        // Hung from the roof over col 10 on five tiles of rope, swinging 55 degrees.
        let angle = swing_angle(mech.clock, 2.6, 55.0, 0.0);
        let want = log.home + swing_point(angle, 5.0 * TILE_SIZE);
        assert!((at - want).length() < 1.0, "log at {at:?}, want {want:?}");
        assert!((at.distance(log.home) - 5.0 * TILE_SIZE).abs() < 1.0);
    }
    // It goes right first.
    let mut app = app_with(LAB);
    tick(&mut app, 20);
    let (log, _, at, _) = trap(&mut app, "pendulum");
    assert!(at.x > log.home.x + 8.0);
}

#[test]
fn the_log_hits_a_wolf_standing_under_it() {
    let mut app = app_with(LAB);
    put(&mut app, (10, 6));
    tick(&mut app, 200);
    assert!(deaths(&app) > 0, "a wolf waiting under the log is hit");
}

#[test]
fn the_log_misses_a_wolf_out_of_its_reach() {
    let mut app = app_with(LAB);
    // Five tiles of rope at 55 degrees reach about four tiles to each side.
    put(&mut app, (16, 6));
    tick(&mut app, 300);
    assert_eq!(deaths(&app), 0);
    let (_, _, _, live) = trap(&mut app, "pendulum");
    assert!(live, "the log is always deadly");
}

#[test]
fn the_bog_is_safe_to_wade_while_it_is_down() {
    let mut app = app_with(LAB);
    put(&mut app, (21, 6));
    // The cycle starts low: 4 s, rising after about 1.8 s.
    tick(&mut app, 60);
    let (_, _, _, live) = trap(&mut app, "mud_tide");
    assert!(!live);
    assert_eq!(deaths(&app), 0);
}

#[test]
fn the_bog_drowns_a_wolf_that_waits_in_it() {
    let mut app = app_with(LAB);
    put(&mut app, (21, 6));
    tick(&mut app, 180);
    assert!(deaths(&app) > 0, "the risen bog kills");
}

#[test]
fn the_plank_over_the_bog_stays_dry() {
    let mut app = app_with(LAB);
    put(&mut app, (21, 3));
    tick(&mut app, 300);
    assert_eq!(deaths(&app), 0);
    let (_, mech, ..) = trap(&mut app, "mud_tide");
    assert!(mech.clock > 4.0, "a whole tide went by under the wolf");
    let at = wolf(&mut app).0;
    assert!((at.y - standing_in(&app, (21, 3)).y).abs() < 1.0);
}

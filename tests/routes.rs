//! Routes through the spots where a trap is the way forward, played with real key presses:
//! the stage 6 gust, the bales, the gates, and the ghost-block pits. Several of these were
//! broken in the first playtest; each test names the bug it guards against.

mod common;

use bevy::prelude::*;

use common::{app_with, standing_in, teleport_wolf, tick, wolf};
use lynxwolf::config::TILE_SIZE;
use lynxwolf::death::DeathCounter;
use lynxwolf::physics::aabb::Contacts;
use lynxwolf::player::Player;
use lynxwolf::traps::Trap;
use lynxwolf::traps::kinds::TrapKind;
use lynxwolf::traps::mech::Mech;
use lynxwolf::traps::timeline::{Cycle, cycle, ghost};

fn gust(app: &mut App) -> (TrapKind, Mech) {
    let world = app.world_mut();
    world
        .query::<(&Trap, &Mech)>()
        .iter(world)
        .find(|(t, _)| matches!(t.kind, TrapKind::WindGust { force, .. } if force > 0.0))
        .map(|(t, m)| (t.kind, *m))
        .expect("stage 6 has a gust blowing right")
}

/// Waits for the gust over the wide pit to start, then runs and jumps across it.
fn jump_the_wide_pit(with_gust: bool) -> (Vec2, u32) {
    let mut app = app_with("stage_06.ron");
    loop {
        let (kind, mech) = gust(&mut app);
        let TrapKind::WindGust {
            period_s,
            on_s,
            telegraph_s,
            offset_s,
            ..
        } = kind
        else {
            unreachable!()
        };
        let phase = cycle(mech.clock, period_s, on_s, telegraph_s, offset_s);
        // With the gust: go as it starts. Without: go right after it stops.
        if (with_gust && phase == Cycle::On) || (!with_gust && phase == Cycle::Off) {
            break;
        }
        tick(&mut app, 1);
    }
    // Running start from the edge of the pit (col 40; the pit is cols 41-46).
    let edge = standing_in(&app, (40, 14));
    teleport_wolf(&mut app, edge);
    key(&mut app, KeyCode::ArrowRight, true);
    tick(&mut app, 1);
    key(&mut app, KeyCode::Space, true);
    tick(&mut app, 50);
    key(&mut app, KeyCode::Space, false);
    tick(&mut app, 20);
    key(&mut app, KeyCode::ArrowRight, false);
    tick(&mut app, 5);
    let deaths = app
        .world()
        .resource::<DeathCounter>()
        .per_stage
        .get(&6)
        .copied()
        .unwrap_or(0);
    (wolf(&mut app).0, deaths)
}

#[test]
fn stage_06_gust_carries_the_wolf_over_the_wide_pit() {
    let (pos, deaths) = jump_the_wide_pit(true);
    assert_eq!(deaths, 0, "made it across, at {pos}");
    assert!(pos.x > 47.0 * TILE_SIZE, "landed past the pit, at {pos}");
}

#[test]
fn stage_06_wide_pit_cannot_be_jumped_without_the_gust() {
    let (_, deaths) = jump_the_wide_pit(false);
    assert_eq!(deaths, 1, "fell in");
}

/// Runs at the bale at column `bale` from 3 tiles back, hops onto it, and holds right
/// through the bounce. Returns the deaths and where the wolf ends up.
fn bounce_route(file: &str, id: u32, bale: usize) -> (u32, Vec2) {
    let mut app = app_with(file);
    let start = standing_in(&app, (bale - 3, 14));
    teleport_wolf(&mut app, start);
    tick(&mut app, 2);
    key(&mut app, KeyCode::ArrowRight, true);
    tick(&mut app, 4);
    key(&mut app, KeyCode::Space, true);
    tick(&mut app, 15);
    key(&mut app, KeyCode::Space, false);
    // Long enough to land on the plateau, short enough not to run off its far end.
    tick(&mut app, 60);
    key(&mut app, KeyCode::ArrowRight, false);
    tick(&mut app, 60);
    let deaths = app
        .world()
        .resource::<DeathCounter>()
        .per_stage
        .get(&id)
        .copied()
        .unwrap_or(0);
    (deaths, wolf(&mut app).0)
}

/// Playtest bug: on stage 4 every bounce landed on the plateau's spike. The plateaus are
/// now shaped so that holding right through a bounce from the middle of the bale clears it.
#[test]
fn bale_bounces_clear_the_lip_spike_when_holding_right() {
    for (file, id, bale, plateau_col) in [
        ("stage_04.ron", 4, 7, 10),
        ("stage_04.ron", 4, 32, 35),
        ("stage_10.ron", 10, 26, 29),
    ] {
        let (deaths, pos) = bounce_route(file, id, bale);
        assert_eq!(deaths, 0, "{file} bale at col {bale}: died, ended at {pos}");
        let app = app_with(file);
        let on_plateau = standing_in(&app, (plateau_col + 1, 10)).y;
        assert!(
            (pos.y - on_plateau).abs() < 1.0,
            "{file} bale at col {bale}: not on the plateau, at {pos}"
        );
        assert!(
            pos.x > (plateau_col as f32 + 1.0) * TILE_SIZE,
            "{file} bale at col {bale}: landed on the lip, at {pos}"
        );
    }
}

/// True if the ghost-block set whose left tile is column `col` is solid right now.
fn ghost_solid(app: &mut App, col: usize) -> bool {
    let world = app.world_mut();
    let x = col as f32 * TILE_SIZE;
    let (kind, clock) = world
        .query::<(&Trap, &Mech)>()
        .iter(world)
        .find(|(t, _)| {
            matches!(t.kind, TrapKind::GhostBlocks { .. })
                && (t.home.x - t.size.x / 2.0 - x).abs() < 1.0
        })
        .map(|(t, m)| (t.kind, m.clock))
        .unwrap_or_else(|| panic!("no ghost blocks at col {col}"));
    let TrapKind::GhostBlocks {
        period_s,
        solid_s,
        flicker_s,
        offset_s,
    } = kind
    else {
        unreachable!()
    };
    ghost(clock, period_s, solid_s, flicker_s, offset_s).0
}

fn on_ground(app: &mut App) -> bool {
    let world = app.world_mut();
    world
        .query_filtered::<&Contacts, With<Player>>()
        .single(world)
        .expect("one wolf")
        .floor
}

/// Hops from `x` toward the right: holds right, taps jump, waits until landed past `past`.
fn hop_right(app: &mut App, past: f32) {
    key(app, KeyCode::ArrowRight, true);
    key(app, KeyCode::Space, true);
    tick(app, 12);
    key(app, KeyCode::Space, false);
    for _ in 0..90 {
        tick(app, 1);
        if on_ground(app) && wolf(app).0.x > past {
            break;
        }
    }
    key(app, KeyCode::ArrowRight, false);
    tick(app, 2);
}

/// Walks right to the far edge of the 3-wide set starting at column `set`, for a run-up.
fn walk_to_edge(app: &mut App, set: usize) {
    key(app, KeyCode::ArrowRight, true);
    for _ in 0..120 {
        if wolf(app).0.x >= (set + 3) as f32 * TILE_SIZE - 7.0 {
            break;
        }
        tick(app, 1);
    }
    key(app, KeyCode::ArrowRight, false);
}

/// The intended route over a ghost-block pit: wait at the edge for the first set, wait on it
/// for the second, then hop to the far side. `first` and `second` are the sets' left
/// columns (3 wide each); the pit's far floor starts at `far`.
fn cross_ghost_pit(file: &str, id: u32, edge: usize, first: usize, second: usize, far: usize) {
    let mut app = app_with(file);
    let start = standing_in(&app, (edge, 14));
    teleport_wolf(&mut app, start);
    let mut frames = 0;
    // Wait for the first set to appear (not just keep standing while it is up).
    while ghost_solid(&mut app, first) && frames < 400 {
        tick(&mut app, 1);
        frames += 1;
    }
    while !ghost_solid(&mut app, first) && frames < 400 {
        tick(&mut app, 1);
        frames += 1;
    }
    assert!(frames < 400, "first set never came back");
    hop_right(&mut app, first as f32 * TILE_SIZE + 4.0);
    walk_to_edge(&mut app, first);
    // Wait on it for the second set.
    let mut waited = 0;
    while !ghost_solid(&mut app, second) && waited < 200 {
        tick(&mut app, 1);
        waited += 1;
    }
    hop_right(&mut app, second as f32 * TILE_SIZE + 4.0);
    // Run to the end of the second set and jump to the far floor.
    walk_to_edge(&mut app, second);
    hop_right(&mut app, far as f32 * TILE_SIZE + 4.0);
    tick(&mut app, 30);
    let deaths = app
        .world()
        .resource::<DeathCounter>()
        .per_stage
        .get(&id)
        .copied()
        .unwrap_or(0);
    let (pos, _) = wolf(&mut app);
    assert_eq!(
        deaths, 0,
        "{file}: fell crossing the pit at cols {first}-{far}"
    );
    assert!(
        pos.x > far as f32 * TILE_SIZE,
        "{file}: did not reach the far side of cols {first}-{far}, at {pos}"
    );
}

/// Playtest bug: the second ghost set ran *ahead* of the first, so the only overlap was too
/// short to cross. Each pit is now crossed by the route the stage teaches.
#[test]
fn ghost_block_pits_can_be_crossed() {
    cross_ghost_pit("stage_07.ron", 7, 7, 9, 13, 19);
    cross_ghost_pit("stage_07.ron", 7, 34, 36, 42, 48);
    cross_ghost_pit("stage_10.ron", 10, 80, 82, 86, 90);
}

/// Presses (`down`) or releases a key, as the window would. Takes effect on the next update.
pub fn key(app: &mut App, code: KeyCode, down: bool) {
    use bevy::input::ButtonState;
    use bevy::input::keyboard::{Key, KeyboardInput, NativeKey};
    app.world_mut().write_message(KeyboardInput {
        key_code: code,
        logical_key: Key::Unidentified(NativeKey::Unidentified),
        state: if down {
            ButtonState::Pressed
        } else {
            ButtonState::Released
        },
        text: None,
        repeat: false,
        window: Entity::PLACEHOLDER,
    });
}

/// Playtest bug: on stage 9 the first gate crushed a wolf that simply ran at it. Running
/// in now gets the gate shut in your face; then it lifts and the way is open.
#[test]
fn running_at_a_gate_is_stopped_not_crushed() {
    let mut app = app_with("stage_09.ron");
    key(&mut app, KeyCode::ArrowRight, true);
    tick(&mut app, 90);
    let (blocked, _) = wolf(&mut app);
    let deaths = |app: &App| {
        app.world()
            .resource::<DeathCounter>()
            .per_stage
            .get(&9)
            .copied()
            .unwrap_or(0)
    };
    assert_eq!(deaths(&app), 0, "not crushed");
    // The gate is at col 7; the wolf waits in front of it.
    assert!(
        blocked.x < 7.0 * TILE_SIZE,
        "held back by the shut gate, at {blocked}"
    );
    // It lifts after 2 s, and the wolf walks on.
    tick(&mut app, 240);
    let (later, _) = wolf(&mut app);
    assert_eq!(deaths(&app), 0);
    assert!(later.x > 9.0 * TILE_SIZE, "through the gate, at {later}");
}

//! Checks on the real stages: the whole run reaches the win screen, and the one jump that
//! needs a trap's help (the stage 6 gust) can be made with real key presses.

mod common;

use bevy::prelude::*;

use common::{app_with, standing_in, teleport_wolf, tick, wolf};
use lynxwolf::config::TILE_SIZE;
use lynxwolf::death::DeathCounter;
use lynxwolf::flow::GameState;
use lynxwolf::level::{ActiveStage, LevelLibrary};
use lynxwolf::sheep::StageCleared;
use lynxwolf::traps::Trap;
use lynxwolf::traps::kinds::TrapKind;
use lynxwolf::traps::mech::Mech;
use lynxwolf::traps::timeline::{Cycle, cycle};

#[test]
fn there_are_ten_stages() {
    let app = app_with("stage_01.ron");
    let library = app.world().resource::<LevelLibrary>();
    let ids: Vec<u32> = library.stages().iter().map(|s| s.id).collect();
    assert_eq!(ids, (1..=10).collect::<Vec<_>>());
}

#[test]
fn clearing_every_stage_in_order_wins_the_game() {
    let mut app = app_with("stage_01.ron");
    for expected in 1..=10 {
        let stage = app.world().resource::<ActiveStage>().id;
        assert_eq!(stage, expected, "stages play in order");
        app.world_mut().write_message(StageCleared {
            stage,
            counted: true,
        });
        // Long enough for the clear panel and the next load.
        tick(&mut app, 150);
    }
    let state = app.world().resource::<State<GameState>>();
    assert_eq!(*state.get(), GameState::Won);
}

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

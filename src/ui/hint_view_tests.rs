//! Tests for the hint line.

use super::*;
use crate::traps::kinds::{ResetRule, Telegraph, TrapKind};

fn app(hints: bool) -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .add_message::<PlayerDied>()
        .insert_resource(Settings {
            hints,
            ..Settings::default()
        })
        .add_plugins(HintViewPlugin);
    app.world_mut()
        .spawn((MainCamera, Transform::default(), Visibility::default()));
    app
}

fn gate(deaths: u32) -> Trap {
    Trap {
        kind: ron::from_str::<TrapKind>("IronGate()").unwrap(),
        telegraph: Telegraph::Clear,
        reset: ResetRule::OnDeath,
        deaths_caused: deaths,
        home: Vec2::ZERO,
        size: Vec2::splat(16.0),
        clear_sight: false,
    }
}

/// Kills the wolf on `trap` (whose count the trap systems already raised) and returns the
/// hint on screen, if any.
fn die(app: &mut App, trap: Entity) -> Option<&'static str> {
    app.world_mut().write_message(PlayerDied {
        cause: DeathCause::Trap(trap),
    });
    app.update();
    let world = app.world_mut();
    world
        .query::<&HintLine>()
        .iter(world)
        .next()
        .map(|l| l.text)
}

#[test]
fn the_third_death_on_one_trap_shows_its_hint() {
    let mut app = app(true);
    let trap = app.world_mut().spawn(gate(2)).id();
    assert_eq!(die(&mut app, trap), None);
    app.world_mut().get_mut::<Trap>(trap).unwrap().deaths_caused = 3;
    assert_eq!(die(&mut app, trap), Some("WAIT FOR THE SHAKE, THEN RUN"));
}

#[test]
fn a_death_the_trap_did_not_count_does_not_repeat_the_hint() {
    let mut app = app(true);
    let trap = app.world_mut().spawn(gate(3)).id();
    assert!(die(&mut app, trap).is_some());
    // Clear the line, then die again with the count unchanged.
    let world = app.world_mut();
    let lines: Vec<Entity> = world
        .query_filtered::<Entity, With<HintLine>>()
        .iter(world)
        .collect();
    for line in lines {
        world.despawn(line);
    }
    assert_eq!(die(&mut app, trap), None);
}

#[test]
fn the_setting_turns_hints_off() {
    let mut app = app(false);
    let trap = app.world_mut().spawn(gate(3)).id();
    assert_eq!(die(&mut app, trap), None);
}

#[test]
fn the_first_bite_says_to_stomp_and_then_every_third() {
    let mut app = app(true);
    let mut hinted = Vec::new();
    for _ in 0..5 {
        app.world_mut().write_message(PlayerDied {
            cause: DeathCause::Bitten,
        });
        app.update();
        let world = app.world_mut();
        let lines: Vec<Entity> = world
            .query_filtered::<Entity, With<HintLine>>()
            .iter(world)
            .collect();
        hinted.push(!lines.is_empty());
        for line in lines {
            world.despawn(line);
        }
    }
    assert_eq!(hinted, [true, false, false, true, false]);
}

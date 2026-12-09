//! Tests for the sheep's taunts and the joke lines.

use bevy::transform::TransformPlugin;

use super::*;
use crate::death::DeathCause;
use crate::sheep::ai::SheepKind;

fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, TransformPlugin))
        .add_message::<PlayerDied>()
        .add_message::<StageCleared>()
        .insert_resource(LevelBounds {
            min: Vec2::ZERO,
            max: Vec2::new(2000.0, 270.0),
        })
        .add_plugins(JokeViewPlugin);
    app.world_mut()
        .spawn((MainCamera, Transform::from_xyz(240.0, 135.0, 0.0)));
    app
}

fn spawn_sheep(app: &mut App, x: f32) -> Entity {
    let kind: SheepKind = ron::from_str("Runner()").unwrap();
    app.world_mut()
        .spawn((
            Sheep {
                kind,
                home: Vec2::new(x, 40.0),
            },
            Taunts(vec!["BAA. THAT MEANS NO.".into(), "CATCH ME?".into()]),
            Transform::from_xyz(x, 40.0, 5.0),
        ))
        .id()
}

fn lines(app: &mut App, kind: JokeKind) -> Vec<String> {
    let world = app.world_mut();
    world
        .query::<&JokeLine>()
        .iter(world)
        .filter(|l| l.kind == kind)
        .map(|l| l.text.clone())
        .collect()
}

#[test]
fn the_sheep_taunts_once_when_it_comes_into_view() {
    let mut app = app();
    let sheep = spawn_sheep(&mut app, 1500.0);
    app.update();
    app.update();
    assert!(
        lines(&mut app, JokeKind::Taunt).is_empty(),
        "off screen: no taunt"
    );

    app.world_mut()
        .get_mut::<Transform>(sheep)
        .unwrap()
        .translation
        .x = 300.0;
    app.update();
    app.update();
    let taunts = lines(&mut app, JokeKind::Taunt);
    assert_eq!(taunts.len(), 1);
    assert!(["BAA. THAT MEANS NO.", "CATCH ME?"].contains(&taunts[0].as_str()));

    // Out of view and back: no second taunt in the same load.
    for x in [1500.0, 300.0] {
        app.world_mut()
            .get_mut::<Transform>(sheep)
            .unwrap()
            .translation
            .x = x;
        app.update();
        app.update();
    }
    assert_eq!(lines(&mut app, JokeKind::Taunt).len(), 1);
}

#[test]
fn deaths_show_one_joke_and_a_catch_replaces_it() {
    let mut app = app();
    for _ in 0..3 {
        app.world_mut().write_message(PlayerDied {
            cause: DeathCause::Bitten,
        });
        app.update();
    }
    let deaths = lines(&mut app, JokeKind::Death);
    assert_eq!(deaths.len(), 1, "a new death joke replaces the last");
    assert!(DEATH_JOKES.contains(&deaths[0].as_str()));

    app.world_mut().write_message(StageCleared {
        stage: 1,
        counted: true,
    });
    app.update();
    assert!(lines(&mut app, JokeKind::Death).is_empty());
    let clear = lines(&mut app, JokeKind::Clear);
    assert_eq!(clear.len(), 1);
    assert!(CLEAR_JOKES.contains(&clear[0].as_str()));
}

#[test]
fn in_view_keeps_a_margin_from_the_edges() {
    assert!(in_view(Vec2::ZERO));
    assert!(in_view(Vec2::new(VIEW_WIDTH / 2.0 - 60.0, 0.0)));
    assert!(!in_view(Vec2::new(VIEW_WIDTH / 2.0 - 10.0, 0.0)));
    assert!(!in_view(Vec2::new(0.0, VIEW_HEIGHT)));
}

//! Tests for the sheep's taunts and the joke lines.

use bevy::transform::TransformPlugin;

use super::*;
use crate::camera::CameraFollow;
use crate::death::DeathCause;
use crate::physics::Position;
use crate::sheep::CatchMethod;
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
            Position(Vec2::new(x, 40.0)),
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

    app.world_mut().get_mut::<Position>(sheep).unwrap().0.x = 300.0;
    app.update();
    app.update();
    let taunts = lines(&mut app, JokeKind::Taunt);
    assert_eq!(taunts.len(), 1);
    assert!(["BAA. THAT MEANS NO.", "CATCH ME?"].contains(&taunts[0].as_str()));

    // Out of view and back: no second taunt in the same load.
    for x in [1500.0, 300.0] {
        app.world_mut().get_mut::<Position>(sheep).unwrap().0.x = x;
        app.update();
        app.update();
    }
    assert_eq!(lines(&mut app, JokeKind::Taunt).len(), 1);
}

#[test]
fn a_taunt_at_the_edge_of_the_screen_can_be_read() {
    let mut app = app();
    let sheep = spawn_sheep(&mut app, 430.0);
    app.world_mut().get_mut::<Taunts>(sheep).unwrap().0 =
        vec!["IT'S ME. THE REAL ONE. PROMISE.".into()];
    app.update();
    app.update();
    let shift = |app: &mut App| {
        let world = app.world_mut();
        let mut taunts = world.query_filtered::<(&JokeLine, &Transform), With<JokeLine>>();
        let (joke, at) = taunts.single(world).expect("one taunt");
        (at.translation.x, panel_size(&joke.text).x / 2.0)
    };
    let (x, half) = shift(&mut app);
    assert!(
        430.0 + x + half <= VIEW_WIDTH,
        "cut off at {x}, half {half}"
    );
    // Under the top of the screen the bubble comes down instead of being cut off.
    app.world_mut().get_mut::<Position>(sheep).unwrap().0.y = VIEW_HEIGHT - 40.0;
    app.update();
    let world = app.world_mut();
    let mut taunts = world.query_filtered::<&Transform, With<Rise>>();
    let y = taunts.single(world).expect("one taunt").translation.y;
    assert_eq!(y, TAUNT_LOWEST);
    // Off the screen the words go with the sheep instead of sticking to the edge.
    app.world_mut().get_mut::<Position>(sheep).unwrap().0.x = 900.0;
    app.update();
    let (x, half) = shift(&mut app);
    assert!(900.0 + x - half > VIEW_WIDTH, "left behind at {x}");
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
        how: CatchMethod::Cornered,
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

/// Codex review on PR #38: on a stage's first frame the camera is still at the origin
/// until it follows the wolf, so a sheep near the origin looked "in view" and used up its
/// taunt. The check now runs after the camera has moved.
#[test]
fn a_sheep_spawned_with_the_stage_waits_for_the_camera() {
    let mut app = app();
    app.update();
    // The wolf (and so the camera) is far from the sheep once the camera follows it.
    app.add_systems(
        PostUpdate,
        (|mut cams: Query<&mut Transform, With<MainCamera>>| {
            for mut cam in &mut cams {
                cam.translation.x = 1800.0;
            }
        })
        .in_set(CameraFollow),
    );
    // The sheep appears next to where the camera was before following.
    spawn_sheep(&mut app, 260.0);
    app.update();
    app.update();
    assert!(lines(&mut app, JokeKind::Taunt).is_empty());
}

/// Codex review on PR #38: a taunt between two deaths must not let the death joke repeat.
#[test]
fn each_pool_remembers_its_own_last_line() {
    let time = Time::<()>::default();
    for seed in 0..50u64 {
        let mut deck = Deck::default();
        deck.0.insert(JokeKind::Death, JokeDeck::new(seed));
        deck.0.insert(JokeKind::Taunt, JokeDeck::new(seed));
        let mut last = None;
        for _ in 0..20 {
            let death = deck.pick(JokeKind::Death, DEATH_JOKES.len(), &time);
            assert_ne!(Some(death), last, "seed {seed}");
            last = Some(death);
            deck.pick(JokeKind::Taunt, 2, &time);
        }
    }
}

#[test]
fn a_taunt_near_a_sign_goes_over_the_signs_bubble() {
    let taunt_y = |sign_x: f32| {
        let mut app = app();
        app.world_mut().spawn((
            Sign {
                text: "IT RUNS. IT STOPS AT THE WALL.".into(),
                touch: None,
            },
            Transform::from_xyz(sign_x, 34.0, 1.0),
        ));
        spawn_sheep(&mut app, 300.0);
        app.update();
        app.update();
        let world = app.world_mut();
        let mut taunts = world.query::<(&JokeLine, &Transform)>();
        taunts.single(world).unwrap().1.translation.y
    };
    // The bubble's center is 30 px over the post's feet, both panels are 16 px tall.
    let (near, far) = (taunt_y(260.0), taunt_y(900.0));
    assert!(
        40.0 + near - 8.0 >= 34.0 + 30.0 + 8.0,
        "over the bubble: {near}"
    );
    assert!(far < near, "right over the sheep without a sign: {far}");
}

/// A death can finish a quest and a coat can be found in the same moment.
#[test]
fn the_joke_and_the_two_toasts_do_not_share_lines() {
    let joke_bottom = DEATH_JOKE_Y - (panel_size("X").y + 2.0) / 2.0;
    // Two lines, 9 px apart, each 8 px tall around its center.
    assert!(crate::ui::quest_view::TOAST_Y + 4.0 < joke_bottom);
    // The streak note is under the quest toast's second line.
    const { assert!(crate::ui::streak_view::NOTE_Y + 4.0 < crate::ui::quest_view::TOAST_Y - 9.0 - 4.0) };
}

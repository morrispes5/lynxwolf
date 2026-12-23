//! Headless: the art plugin dresses every level without leaving placeholders behind.

#[path = "common/setup.rs"]
mod setup;

use bevy::asset::AssetPlugin;
use bevy::prelude::*;

use lynxwolf::art::{Art, ArtPlugin};
use lynxwolf::camera::CameraPlugin;
use lynxwolf::level::decor::Decor;
use lynxwolf::level::{Ground, LEVEL_FILES};
use lynxwolf::player::Player;
use lynxwolf::traps::Trap;
use lynxwolf::traps::cycles::Beat;
use lynxwolf::traps::kinds::TrapKind;
use lynxwolf::traps::mech::Hazard;
use lynxwolf::traps::timeline::Cycle;

fn dressed_app(file: &str) -> App {
    let mut app = setup::base_app(None);
    app.add_plugins(AssetPlugin::default())
        .init_asset::<Image>()
        .add_plugins(ArtPlugin);
    setup::load(&mut app, file);
    app
}

/// Ground whose placeholder rectangle is still drawn. The rectangle must shrink to
/// nothing rather than lose its `Sprite`: Bevy keeps drawing a sprite's mesh after the
/// component is removed (seen in the browser as flat grey tiles).
fn undressed_ground(app: &mut App) -> Vec<Vec3> {
    let world = app.world_mut();
    let mut ground =
        world.query_filtered::<(&Transform, Option<&Sprite>, Option<&Children>), With<Ground>>();
    ground
        .iter(world)
        .filter(|(_, sprite, tiles)| {
            sprite.is_none_or(|s| s.custom_size != Some(Vec2::ZERO)) || tiles.is_none()
        })
        .map(|(t, _, _)| t.translation)
        .collect()
}

#[test]
fn every_ground_tile_is_drawn_with_art() {
    for (file, _) in LEVEL_FILES {
        let mut app = dressed_app(file);
        let left = undressed_ground(&mut app);
        assert!(left.is_empty(), "{file}: undressed ground at {left:?}");

        let world = app.world_mut();
        let mut traps = world.query::<(&Trap, &Sprite, Option<&Children>)>();
        for (trap, placeholder, tiles) in traps.iter(world) {
            if matches!(trap.kind, TrapKind::FakeGround { .. }) {
                assert_eq!(
                    placeholder.custom_size,
                    Some(Vec2::ZERO),
                    "{file}: fake ground rectangle still drawn"
                );
                let tiles = tiles.map_or(0, |c| c.len());
                assert_eq!(
                    tiles as f32,
                    trap.size.x / 16.0,
                    "{file}: fake ground tiles"
                );
            }
        }
    }
}

#[test]
fn the_wolf_wears_its_frames() {
    let mut app = dressed_app("stage_01.ron");
    let world = app.world_mut();
    let mut wolves = world.query_filtered::<&Sprite, With<Player>>();
    let sprite = wolves.single(world).expect("one wolf");
    assert!(
        sprite.custom_size.is_none(),
        "drawn at the frame's own size"
    );
    assert_ne!(sprite.image, Handle::default(), "has an image");
}

#[path = "common/keys.rs"]
mod keys;

#[test]
fn ground_is_dressed_after_switching_levels() {
    let mut app = dressed_app("stage_01.ron");
    for _ in 0..2 {
        keys::key(&mut app, KeyCode::Tab, true);
        setup::tick(&mut app, 2);
        keys::key(&mut app, KeyCode::Tab, false);
        setup::tick(&mut app, 30);
        let left = undressed_ground(&mut app);
        assert!(left.is_empty(), "undressed ground at {left:?}");
    }
}

#[test]
fn traps_wear_their_art() {
    let mut app = dressed_app("trap_lab.ron");
    let world = app.world_mut();
    let mut traps = world.query::<(&Trap, &Sprite)>();
    let mut drawn = 0;
    for (trap, sprite) in traps.iter(world) {
        let has_art = !matches!(
            trap.kind,
            TrapKind::FakeGround { .. } | TrapKind::FakeCheckpoint {}
        );
        if has_art && sprite.image != Handle::default() {
            drawn += 1;
        }
    }
    // The lab's crate, fangs, gate, ghosts, log, bale, decoy, skin and fog. Fake flags and
    // fake ground are drawn by other parts, flames and wind by their children (below).
    assert_eq!(drawn, 9);
}

/// The names of the sprites that show on this trap now.
fn showing(app: &App, trap: Entity) -> Vec<&'static str> {
    let world = app.world();
    let art = world.resource::<Art>();
    let kids = world.get::<Children>(trap).expect("parts");
    let names = [
        "nozzle",
        "shimmer",
        "shimmer_tip",
        "flame",
        "flame_tip",
        "gust",
        "blown",
    ];
    let mut out = Vec::new();
    for kid in kids.iter() {
        if world.get::<Visibility>(kid) == Some(&Visibility::Hidden) {
            continue;
        }
        let image = world.get::<Sprite>(kid).map(|s| s.image.clone());
        for name in names {
            let mut frames = (0..4).map(|i| art.get(&format!("elements/{name}_{i}")));
            let one = art.get(&format!("elements/{name}"));
            if image.is_some() && (one == image || frames.any(|f| f == image)) {
                out.push(name);
            }
        }
    }
    out.sort();
    out.dedup();
    out
}

#[test]
fn a_jet_shimmers_then_burns_and_leaves_fly_before_the_wind() {
    let mut app = dressed_app("trap_lab.ron");
    let world = app.world_mut();
    let mut timed = world.query::<(Entity, &Trap, &Beat)>();
    let timed: Vec<(Entity, bool)> = timed
        .iter(world)
        .map(|(e, t, _)| (e, matches!(t.kind, TrapKind::FlameJet { .. })))
        .collect();
    assert_eq!(timed.len(), 2, "a jet and a gust in the lab");
    let mut seen = Vec::new();
    for _ in 0..600 {
        setup::tick(&mut app, 1);
        for (trap, jet) in &timed {
            let beat = app.world().get::<Beat>(*trap).unwrap().0;
            let burns = app.world().get::<Hazard>(*trap).is_some_and(|h| h.on);
            let want: &[&str] = match (jet, beat) {
                (true, Cycle::Off) => &["nozzle"],
                (true, Cycle::Warn) => &["nozzle", "shimmer", "shimmer_tip"],
                (true, Cycle::On) => &["flame", "flame_tip", "nozzle"],
                (false, Cycle::Off) => &[],
                (false, _) => &["blown", "gust"],
            };
            assert_eq!(showing(&app, *trap), want, "{beat:?}");
            assert_eq!(burns, *jet && beat == Cycle::On, "drawn as it is");
            if !seen.contains(&(*jet, beat)) {
                seen.push((*jet, beat));
            }
        }
    }
    assert_eq!(seen.len(), 6, "every part of both cycles: {seen:?}");
}

#[test]
fn every_prop_is_drawn_standing_on_its_tile() {
    for (file, _) in LEVEL_FILES {
        let mut app = dressed_app(file);
        let world = app.world_mut();
        let mut props = world.query::<(&Decor, &Transform, Option<&Sprite>)>();
        for (decor, transform, sprite) in props.iter(world) {
            let sprite = sprite.unwrap_or_else(|| panic!("{file}: {decor:?} has no sprite"));
            assert_ne!(sprite.image, Handle::default(), "{file}: {decor:?}");
            // Feet on the top edge of a ground tile.
            assert_eq!(transform.translation.y % 16.0, 0.0, "{file}: {decor:?}");
        }
    }
}

/// How often a sprite was marked shown or hidden.
#[derive(Resource, Default)]
struct Toggled(usize);

fn count_toggles(changed: Query<(), Changed<Visibility>>, mut toggled: ResMut<Toggled>) {
    toggled.0 += changed.iter().count();
}

/// The ambient motes are placed every frame. Saying each time whether they are shown marks
/// every one of them changed, which the renderer pays for.
#[test]
fn motes_are_only_shown_or_hidden_when_that_changes() {
    let mut app = setup::base_app(None);
    app.add_message::<bevy::window::WindowResized>()
        .add_plugins(AssetPlugin::default())
        .init_asset::<Image>()
        .add_plugins((CameraPlugin, ArtPlugin))
        .init_resource::<Toggled>()
        .add_systems(Last, count_toggles);
    setup::load(&mut app, "stage_01.ron");
    setup::tick(&mut app, 60);
    app.world_mut().resource_mut::<Toggled>().0 = 0;
    setup::tick(&mut app, 30);
    // A leaf or two may cross the edge of the view; no more.
    let toggled = app.world().resource::<Toggled>().0;
    assert!(toggled < 10, "{toggled} in half a second");
}

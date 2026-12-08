//! Headless: the art plugin dresses every level without leaving placeholders behind.

#[path = "common/setup.rs"]
mod setup;

use bevy::asset::AssetPlugin;
use bevy::prelude::*;

use lynxwolf::art::ArtPlugin;
use lynxwolf::level::decor::Decor;
use lynxwolf::level::{Ground, LEVEL_FILES};
use lynxwolf::player::Player;
use lynxwolf::traps::Trap;
use lynxwolf::traps::kinds::TrapKind;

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
    // The lab's crate, fangs, gate, ghosts, log, bale, decoy and skin. Flame, wind and
    // fog stay shapes; fake flags and fake ground are drawn by other parts.
    assert_eq!(drawn, 8);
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

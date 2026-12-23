//! Every hint a trap draws as a small mark (rope, floor shadow, bubbles) can be seen: a
//! mark that is switched on is never transparent, in every stage, with the real art.

#[path = "common/setup.rs"]
mod setup;

use std::collections::BTreeSet;

use bevy::asset::AssetPlugin;
use bevy::prelude::*;

use lynxwolf::art::ArtPlugin;
use lynxwolf::level::LEVEL_FILES;
use lynxwolf::traps::Trap;
use lynxwolf::traps::behaviors::TelegraphMark;
use lynxwolf::traps::kinds::{Telegraph, TrapKind};

/// Marks of the traps that switch them with `Visibility`. The others (jets, wind, spikes,
/// lures) say "off" with a transparent color, so they are left out here.
fn shown_marks(app: &mut App) -> Vec<(&'static str, Telegraph, Color)> {
    let world = app.world_mut();
    let mut traps = world.query::<(&Trap, &Children)>();
    let mut marks = world.query_filtered::<(&Visibility, &Sprite), With<TelegraphMark>>();
    let mut shown = Vec::new();
    for (trap, kids) in traps.iter(world) {
        if !matches!(
            trap.kind,
            TrapKind::Pendulum { .. }
                | TrapKind::MudTide { .. }
                | TrapKind::FallingCrate { .. }
                | TrapKind::IronGate { .. }
                | TrapKind::CeilingFangs { .. }
                | TrapKind::TrollPlatform { .. }
                | TrapKind::BounceBale { .. }
        ) {
            continue;
        }
        for kid in kids {
            if let Ok((vis, sprite)) = marks.get(world, *kid)
                && *vis != Visibility::Hidden
            {
                shown.push((trap.kind.id(), trap.shown_telegraph(), sprite.color));
            }
        }
    }
    shown
}

#[test]
fn a_mark_that_is_switched_on_is_never_transparent() {
    let mut seen = BTreeSet::new();
    for (file, _) in LEVEL_FILES {
        let mut app = setup::base_app(None);
        app.add_plugins(AssetPlugin::default())
            .init_asset::<Image>()
            .add_plugins(ArtPlugin);
        setup::load(&mut app, file);
        // Eight looks over eight seconds: a bog has risen and its bubbles have been up.
        for _ in 0..8 {
            setup::tick(&mut app, 60);
            for (id, level, color) in shown_marks(&mut app) {
                assert!(
                    color.alpha() > 0.3,
                    "{file}: a {level:?} {id} draws its mark in {color:?}"
                );
                seen.insert(id);
            }
        }
    }
    // The wolf stands still here, so fangs never warn. The others show without it.
    for id in ["pendulum", "mud_tide", "falling_crate", "iron_gate"] {
        assert!(seen.contains(id), "no {id} showed a mark in any stage");
    }
}

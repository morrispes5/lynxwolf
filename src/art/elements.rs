//! Fire, fog and wind, drawn (M22): the traps that are a zone and not a thing.
//!
//! The trap plugin says where a timed trap is in its cycle ([`Beat`]) and keeps its shapes
//! for the headless game. Here a jet gets a nozzle, a shimmer and flames, a gust gets
//! leaves that fly ahead of it, and fog gets a drifting texture under the trap's own tint.

use std::f32::consts::FRAC_PI_2;

use bevy::prelude::*;
use bevy::sprite::{Anchor, SpriteImageMode};

use super::Art;
use crate::traps::Trap;
use crate::traps::behaviors::TelegraphMark;
use crate::traps::cycles::Beat;
use crate::traps::kinds::{Telegraph, TrapKind};
use crate::traps::timeline::Cycle;

/// Four frames that play in a loop.
type Strip = [&'static str; 4];

/// `strip!("fog")` is `["elements/fog_0", ..., "elements/fog_3"]`.
macro_rules! strip {
    ($name:literal) => {
        [
            concat!("elements/", $name, "_0"),
            concat!("elements/", $name, "_1"),
            concat!("elements/", $name, "_2"),
            concat!("elements/", $name, "_3"),
        ]
    };
}

const FLAME: Strip = strip!("flame");
const FLAME_TIP: Strip = strip!("flame_tip");
const SHIMMER: Strip = strip!("shimmer");
const SHIMMER_TIP: Strip = strip!("shimmer_tip");
const FOG: Strip = strip!("fog");
const FOG_EDGE: Strip = strip!("fog_edge");
const BLOWN: [&str; 3] = ["elements/blown_0", "elements/blown_1", "elements/blown_2"];
const NOZZLE: &str = "elements/nozzle";
const GUST: &str = "elements/gust";

/// Height of the flame's tongue and thickness of the fog's ragged edge, in px.
const TIP_PX: f32 = 16.0;
const FOG_EDGE_PX: f32 = 8.0;
/// How strongly the shimmer shows, on Clear and on Subtle.
const WARN_CLEAR: f32 = 0.9;
const WARN_SUBTLE: f32 = 0.42;
/// One leaf for this many px of wind, and at most this many leaves.
const LEAF_EVERY_PX: f32 = 28.0;
const MOST_LEAVES: usize = 10;

/// Every sprite this module draws, for the startup check and the tests.
pub fn keys() -> impl Iterator<Item = &'static str> {
    [FLAME, FLAME_TIP, SHIMMER, SHIMMER_TIP, FOG, FOG_EDGE]
        .into_iter()
        .flatten()
        .chain(BLOWN)
        .chain([NOZZLE, GUST])
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, (dress, (burn, blow, drift)).chain());
}

/// A strip of frames shown while its trap is in this part of the cycle.
#[derive(Component)]
struct Frames {
    keys: &'static Strip,
    per_s: f32,
    during: Cycle,
}

/// A leaf in the wind: its share of the way across at time 0, and its speed.
#[derive(Component)]
struct Blown {
    start: f32,
    per_s: f32,
    y: f32,
}

/// The puffs along a fog patch's top and sides. They take the patch's tint.
#[derive(Component)]
struct FogEdge;

fn tiled(art: &Art, key: &str, size: Vec2, tall: bool) -> Option<Sprite> {
    Some(Sprite {
        image: art.get(key)?,
        custom_size: Some(size),
        image_mode: SpriteImageMode::Tiled {
            tile_x: true,
            tile_y: tall,
            stretch_value: 1.0,
        },
        ..default()
    })
}

type New<'a> = (
    Entity,
    &'a Trap,
    Option<&'a mut Sprite>,
    Option<&'a Children>,
);

fn dress(
    mut commands: Commands,
    art: Res<Art>,
    mut traps: Query<New<'_>, Added<Trap>>,
    mut marks: Query<&mut Sprite, (With<TelegraphMark>, Without<Trap>)>,
) {
    for (entity, trap, sprite, kids) in &mut traps {
        match trap.kind {
            TrapKind::FlameJet { .. } => dress_jet(&mut commands, &art, entity, trap.size),
            TrapKind::WindGust { .. } => {
                for kid in kids.into_iter().flatten() {
                    if let (Ok(mut streak), Some(image)) = (marks.get_mut(*kid), art.get(GUST)) {
                        streak.image = image;
                        streak.custom_size = None;
                    }
                }
                dress_wind(&mut commands, &art, entity, trap.size);
            }
            TrapKind::FogInverter { .. } => {
                let body = tiled(&art, FOG[0], trap.size, true);
                if let (Some(mut sprite), Some(body)) = (sprite, body) {
                    // The color stays the trap's own.
                    sprite.image = body.image;
                    sprite.image_mode = body.image_mode;
                    dress_fog_edges(&mut commands, &art, entity, trap.size);
                }
            }
            _ => {}
        }
    }
}

/// Puffs outside the patch on three sides, so it does not look like a block. Outside on
/// purpose: what turns the controls around is never bigger than the thick of the fog.
fn dress_fog_edges(commands: &mut Commands, art: &Art, patch: Entity, size: Vec2) {
    let out = (size + FOG_EDGE_PX) / 2.0;
    for (long, at, turn) in [
        (size.x, Vec2::new(0.0, out.y), 0.0),
        (size.y, Vec2::new(-out.x, 0.0), FRAC_PI_2),
        (size.y, Vec2::new(out.x, 0.0), -FRAC_PI_2),
    ] {
        if let Some(puffs) = tiled(art, FOG_EDGE[0], Vec2::new(long, FOG_EDGE_PX), false) {
            let at = Transform::from_translation(at.extend(0.0))
                .with_rotation(Quat::from_rotation_z(turn));
            commands.entity(patch).with_child((FogEdge, puffs, at));
        }
    }
}

/// Nozzle, shimmer, flames and tongue, all standing on the jet's foot.
fn dress_jet(commands: &mut Commands, art: &Art, jet: Entity, size: Vec2) {
    let foot = |up: f32, z: f32| {
        (
            Anchor::BOTTOM_CENTER,
            Transform::from_xyz(0.0, up - size.y / 2.0, z),
        )
    };
    let body = Vec2::new(size.x, (size.y - TIP_PX).max(TIP_PX));
    let tip = Vec2::new(size.x, TIP_PX);
    for (keys, size, up, per_s, during) in [
        (&SHIMMER, body, 0.0, 8.0, Cycle::Warn),
        (&SHIMMER_TIP, tip, body.y, 8.0, Cycle::Warn),
        (&FLAME, body, 0.0, 14.0, Cycle::On),
        (&FLAME_TIP, tip, body.y, 14.0, Cycle::On),
    ] {
        if let Some(sprite) = tiled(art, keys[0], size, true) {
            let frames = Frames {
                keys,
                per_s,
                during,
            };
            let part = (frames, sprite, foot(up, 0.6), Visibility::Hidden);
            commands.entity(jet).with_child(part);
        }
    }
    if let Some(sprite) = tiled(art, NOZZLE, Vec2::new(size.x, 4.0), false) {
        commands.entity(jet).with_child((sprite, foot(0.0, 0.7)));
    }
}

fn dress_wind(commands: &mut Commands, art: &Art, wind: Entity, size: Vec2) {
    let count = ((size.x / LEAF_EVERY_PX) as usize).clamp(3, MOST_LEAVES);
    for i in 0..count {
        let Some(image) = art.get(BLOWN[i % BLOWN.len()]) else {
            continue;
        };
        // Steps that never line up, so the leaves do not fly in rows.
        let part = |step: f32| (i as f32 * step).fract();
        let leaf = Blown {
            start: part(0.618),
            per_s: 0.7 + 0.5 * part(0.37),
            y: (part(0.414) - 0.5) * size.y * 0.85,
        };
        let at = Transform::from_xyz(0.0, leaf.y.round(), 0.5);
        let leaf = (leaf, Sprite::from_image(image), at, Visibility::Hidden);
        commands.entity(wind).with_child(leaf);
    }
}

/// Shows this frame of the strip.
fn play(sprite: &mut Mut<Sprite>, art: &Art, keys: &Strip, per_s: f32, time: &Time) {
    let now = (time.elapsed_secs() * per_s) as usize % keys.len();
    if let Some(image) = art.get(keys[now]).filter(|i| *i != sprite.image) {
        sprite.image = image;
    }
}

fn show(vis: &mut Mut<Visibility>, on: bool) {
    vis.set_if_neq(if on {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
}

/// Plays each jet's frames. The warning is the ghost of the flame to come. The trap
/// plugin's own column is for the headless game; here it stays hidden.
fn burn(
    time: Res<Time>,
    art: Res<Art>,
    jets: Query<(&Trap, &Beat, &Children)>,
    mut frames: Query<(&Frames, &mut Sprite, &mut Visibility), Without<TelegraphMark>>,
    mut columns: Query<&mut Visibility, With<TelegraphMark>>,
) {
    for (trap, beat, kids) in &jets {
        if !matches!(trap.kind, TrapKind::FlameJet { .. }) {
            continue;
        }
        let strength = match (beat.0, trap.shown_telegraph()) {
            (Cycle::Warn, Telegraph::Clear) => WARN_CLEAR,
            (Cycle::Warn, _) => WARN_SUBTLE,
            _ => 1.0,
        };
        for kid in kids {
            if let Ok(mut vis) = columns.get_mut(*kid) {
                show(&mut vis, false);
            } else if let Ok((strip, mut sprite, mut vis)) = frames.get_mut(*kid) {
                let on = strip.during == beat.0;
                show(&mut vis, on);
                if on {
                    play(&mut sprite, &art, strip.keys, strip.per_s, &time);
                    sprite
                        .map_unchanged(|s| &mut s.color)
                        .set_if_neq(Color::WHITE.with_alpha(strength));
                }
            }
        }
    }
}

/// Leaves cross the zone while the wind warns and blows.
fn blow(
    time: Res<Time>,
    winds: Query<(&Trap, &Beat, &Children)>,
    mut leaves: Query<(&Blown, &mut Transform, &mut Sprite, &mut Visibility)>,
) {
    let t = time.elapsed_secs();
    for (trap, beat, kids) in &winds {
        let TrapKind::WindGust { force, .. } = trap.kind else {
            continue;
        };
        let alpha = match (beat.0, trap.shown_telegraph()) {
            (Cycle::On, _) => 1.0,
            (Cycle::Warn, Telegraph::Clear) => 0.9,
            (Cycle::Warn, _) => 0.55,
            (Cycle::Off, _) => 0.0,
        };
        for kid in kids {
            let Ok((leaf, at, sprite, mut vis)) = leaves.get_mut(*kid) else {
                continue;
            };
            show(&mut vis, alpha > 0.0);
            if alpha > 0.0 {
                let way = (leaf.start + t * leaf.per_s).fract();
                let x = ((way - 0.5) * trap.size.x * force.signum()).round();
                let y = (leaf.y + (t * 5.0 + leaf.start * 9.0).sin() * 3.0).round();
                let z = at.translation.z;
                at.map_unchanged(|a| &mut a.translation)
                    .set_if_neq(Vec3::new(x, y, z));
                sprite
                    .map_unchanged(|s| &mut s.color)
                    .set_if_neq(Color::WHITE.with_alpha(alpha));
            }
        }
    }
}

type Patch<'a> = (&'a Trap, &'a mut Sprite, &'a Children);

/// Fog drifts slowly; its ragged edge follows the patch's tint.
fn drift(
    time: Res<Time>,
    art: Res<Art>,
    mut patches: Query<Patch<'_>, Without<FogEdge>>,
    mut edges: Query<&mut Sprite, With<FogEdge>>,
) {
    for (trap, mut sprite, kids) in &mut patches {
        if !matches!(trap.kind, TrapKind::FogInverter { .. }) {
            continue;
        }
        play(&mut sprite, &art, &FOG, 2.5, &time);
        for kid in kids {
            if let Ok(mut edge) = edges.get_mut(*kid) {
                play(&mut edge, &art, &FOG_EDGE, 2.5, &time);
                if edge.color != sprite.color {
                    edge.color = sprite.color;
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "elements_tests.rs"]
mod tests;

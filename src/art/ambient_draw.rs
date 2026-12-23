//! Spawns a stage's ambient motes ([`super::ambient`]) when the stage loads, then moves,
//! fades and culls them each frame.

use bevy::prelude::*;
use bevy::sprite::Anchor;

use super::Art;
use super::ambient::{
    Mote, bat_at, bird_flight, firefly_at, firefly_glow, leaf_at, mist_alpha, mist_at, plan,
    scares, snow_at, within_budget,
};
use crate::camera::{CameraFollow, MainCamera};
use crate::level::decor::Decor;
use crate::level::{ActiveStage, Sky, StageEntity};
use crate::player::Player;

/// Every sprite this module asks for.
pub const KEYS: [&str; 10] = [
    SNOW,
    BAT[0],
    BAT[1],
    FIREFLY,
    LEAF[0],
    LEAF[1],
    MIST,
    BIRD_PERCH,
    BIRD_FLY[0],
    BIRD_FLY[1],
];

const FIREFLY: &str = "ambient/firefly";
const LEAF: [&str; 2] = ["ambient/leaf_0", "ambient/leaf_1"];
const MIST: &str = "ambient/mist";
const BIRD_PERCH: &str = "ambient/bird_perch";
const BIRD_FLY: [&str; 2] = ["ambient/bird_fly_0", "ambient/bird_fly_1"];
const SNOW: &str = "ambient/snow";
const BAT: [&str; 2] = ["ambient/bat_0", "ambient/bat_1"];

/// In front of the backdrop (-7 and back), behind tiles and traps (0 and up), so it
/// never covers a telegraph.
const AMBIENT_Z: f32 = -2.0;
/// A perched bird sits on its prop (decor is 0.25). Props stay a column from any trap.
const PERCH_Z: f32 = 0.3;

/// One mote, plus a bird's take-off: when (seconds) and which way.
#[derive(Component, Debug)]
struct Ambient {
    mote: Mote,
    took_off: Option<(f32, f32)>,
}

pub fn plugin(app: &mut App) {
    app.add_systems(Update, spawn_motes).add_systems(
        PostUpdate,
        move_motes
            .after(CameraFollow)
            .before(TransformSystems::Propagate),
    );
}

/// Runs once per stage load: the sky is spawned with the rest of the stage.
fn spawn_motes(
    mut commands: Commands,
    art: Res<Art>,
    stage: Option<Res<ActiveStage>>,
    skies: Query<(), Added<Sky>>,
    props: Query<(&Decor, &Transform)>,
) {
    if skies.is_empty() {
        return;
    }
    let Some(stage) = stage else {
        return;
    };
    let mut feet: Vec<_> = props
        .iter()
        .map(|(decor, transform)| (decor.0, transform.translation.truncate()))
        .collect();
    // Query order is not stable; sort so the seed always meets the props in one order.
    feet.sort_by(|a, b| a.1.x.total_cmp(&b.1.x).then(a.1.y.total_cmp(&b.1.y)));
    for mote in plan(stage.id, stage.mood, &feet) {
        let (key, anchor) = match mote {
            Mote::Firefly { .. } => (FIREFLY, Anchor::CENTER),
            Mote::Leaf { .. } => (LEAF[0], Anchor::CENTER),
            Mote::Mist { .. } => (MIST, Anchor::CENTER),
            Mote::Bird { .. } => (BIRD_PERCH, Anchor::BOTTOM_CENTER),
            Mote::Snow { .. } => (SNOW, Anchor::CENTER),
            Mote::Bat { .. } => (BAT[0], Anchor::CENTER),
        };
        let Some(image) = art.get(key) else {
            continue;
        };
        commands.spawn((
            Name::new("Ambient"),
            StageEntity,
            Ambient {
                mote,
                took_off: None,
            },
            Sprite::from_image(image),
            anchor,
            Transform::from_xyz(0.0, 0.0, AMBIENT_Z),
            Visibility::Hidden,
        ));
    }
}

fn move_motes(
    time: Res<Time>,
    art: Res<Art>,
    cameras: Query<&Transform, With<MainCamera>>,
    wolves: Query<&Transform, (With<Player>, Without<Ambient>)>,
    mut motes: Query<
        (&mut Ambient, &mut Transform, &mut Sprite, &mut Visibility),
        Without<MainCamera>,
    >,
) {
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    let center = camera.translation.truncate();
    let wolf = wolves.iter().next().map(|w| w.translation.truncate());
    let t = time.elapsed_secs();

    // Where each mote is (world px) and how it looks this frame; `None` once it is gone.
    let mut placed = Vec::with_capacity(motes.iter().len());
    for (mut ambient, _, _, _) in &mut motes {
        let (at, alpha, key) = match ambient.mote {
            Mote::Firefly { home, phase } => (
                Some(firefly_at(home, phase, t)),
                firefly_glow(phase, t),
                FIREFLY,
            ),
            Mote::Leaf {
                start,
                speed,
                phase,
            } => {
                let at = center + leaf_at(start, speed, phase, center.x, t);
                // A slow two-frame flutter.
                let flip = ((t * 3.0 + phase) as u32 % 2) as usize;
                (Some(at), 0.9, LEAF[flip])
            }
            Mote::Mist {
                start,
                speed,
                phase,
            } => (
                Some(center + mist_at(start, speed, center.x, t)),
                mist_alpha(phase, t),
                MIST,
            ),
            Mote::Snow {
                start,
                speed,
                phase,
            } => (
                Some(center + snow_at(start, speed, phase, center.x, t)),
                0.85,
                SNOW,
            ),
            Mote::Bat {
                start,
                speed,
                phase,
            } => {
                let flap = ((t * 9.0 + phase) as u32 % 2) as usize;
                (
                    Some(center + bat_at(start, speed, phase, center.x, t)),
                    1.0,
                    BAT[flap],
                )
            }
            Mote::Bird { perch } => {
                if ambient.took_off.is_none()
                    && let Some(wolf) = wolf.filter(|w| scares(perch, *w))
                {
                    let away = if wolf.x > perch.x { -1.0 } else { 1.0 };
                    ambient.took_off = Some((t, away));
                }
                match ambient.took_off {
                    None => (Some(perch), 1.0, BIRD_PERCH),
                    Some((since, away)) => {
                        let flap = ((t - since) * 10.0) as u32 % 2;
                        (
                            bird_flight(perch, away, t - since),
                            1.0,
                            BIRD_FLY[flap as usize],
                        )
                    }
                }
            }
        };
        placed.push((at, alpha, key));
    }

    let offsets: Vec<_> = placed
        .iter()
        .map(|(at, ..)| at.map(|a| a - center))
        .collect();
    let drawn = within_budget(&offsets);
    for (((ambient, transform, mut sprite, mut visibility), (at, alpha, key)), draw) in
        motes.iter_mut().zip(placed).zip(drawn)
    {
        visibility.set_if_neq(if draw {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        let Some(at) = at.filter(|_| draw) else {
            continue;
        };
        // Whole pixels only, like everything else on screen.
        let z = match (ambient.mote, ambient.took_off) {
            (Mote::Bird { .. }, None) => PERCH_Z,
            _ => AMBIENT_Z,
        };
        // Written only when it differs: most motes keep their color, and a perched bird
        // keeps its place too.
        let place = Vec3::new(at.x.round(), at.y.round(), z);
        transform
            .map_unchanged(|t| &mut t.translation)
            .set_if_neq(place);
        sprite
            .reborrow()
            .map_unchanged(|s| &mut s.color)
            .set_if_neq(Color::srgba(1.0, 1.0, 1.0, alpha));
        if let Some(image) = art.get(key).filter(|i| *i != sprite.image) {
            sprite.image = image;
        }
        let flip = match (ambient.mote, ambient.took_off) {
            (Mote::Bird { .. }, Some((_, away))) => Some(away < 0.0),
            (Mote::Bat { speed, .. }, _) => Some(speed < 0.0),
            _ => None,
        };
        if let Some(flip) = flip.filter(|f| *f != sprite.flip_x) {
            sprite.flip_x = flip;
        }
    }
}

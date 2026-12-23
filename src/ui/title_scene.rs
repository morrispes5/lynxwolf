//! Behind the title: the chosen coat's own landscape (Wild Trails), three layers at 3x with
//! the ridge and grove drifting at different speeds, and its motes floating up. The grey
//! wolf keeps the plain title.

use bevy::prelude::*;

use crate::art::Art;
use crate::art::skins::{MOTE_FRAMES, SCENE_LAYERS, mote_key, scene_edges, scene_key};
use crate::camera::MainCamera;
use crate::config::{VIEW_HEIGHT, VIEW_WIDTH, palette};
use crate::flow::GameState;
use crate::settings::{Settings, WolfSkin};

/// Under the title's text and leads (200).
const SCENE_Z: f32 = 190.0;
/// The scene's pixels at 3x: 160x80 art fills 480x240 of the 480x270 view.
const SCALE: f32 = 3.0;
const SCENE_H: f32 = 80.0 * SCALE;
/// Drift of each layer, px per second (the sky stays still).
const DRIFT: [f32; 3] = [0.0, 4.0, 10.0];
/// Seconds per mote frame (the pack's README: 90 ms).
const MOTE_FRAME_S: f32 = 0.09;
const MOTES: usize = 9;
const MOTE_SIZE: f32 = 36.0;
/// How far a mote sways to each side.
const SWAY: f32 = 12.0;
/// Half the width of the column the title's text and menu fill.
const TEXT_HALF_WIDTH: f32 = 110.0;
/// Height of the bottom line of the title (quests, streak, coins).
const BOTTOM_LINE: f32 = 22.0;
/// How much the scene is darkened, so the amber tagline and the menu stay readable.
const DIM: f32 = 0.35;
/// The band behind the game's name and tagline (title text at y 26 and 6).
const BAND: f32 = 0.45;
const BAND_SIZE: Vec2 = Vec2::new(220.0, 40.0);
const BAND_Y: f32 = 16.0;

#[derive(Component, Debug)]
struct SceneRoot(WolfSkin);

/// A layer drifting left; two copies side by side make it endless.
#[derive(Component, Debug)]
struct Drift {
    speed: f32,
    start: f32,
}

#[derive(Component, Debug)]
struct Mote {
    seed: f32,
    skin: WolfSkin,
}

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (build_scene, drift_layers, float_motes)
            .chain()
            .run_if(in_state(GameState::Title)),
    )
    .add_systems(OnExit(GameState::Title), clear);
}

fn clear(mut commands: Commands, roots: Query<Entity, With<SceneRoot>>) {
    for root in &roots {
        commands.entity(root).despawn();
    }
}

/// Builds the scene on entering the title, and again when the coat changes.
fn build_scene(
    mut commands: Commands,
    settings: Res<Settings>,
    art: Option<Res<Art>>,
    cameras: Query<Entity, With<MainCamera>>,
    roots: Query<(Entity, &SceneRoot)>,
) {
    let skin = settings.skin;
    if roots.iter().any(|(_, r)| r.0 == skin) {
        return;
    }
    let Some(art) = art else {
        return;
    };
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    for (entity, _) in &roots {
        commands.entity(entity).despawn();
    }
    // The grey wolf gets an empty root, so the plain title is not rebuilt every frame.
    let root = spawn_root(&mut commands, camera, SceneRoot(skin));
    let Some((top, bottom)) = scene_edges(skin) else {
        return;
    };
    commands.entity(root).with_children(|root| {
        // The scene sits on the bottom of the view; the strip above it takes the sky's
        // top colour, and a line below in case of rounding takes the grove's.
        let gap = VIEW_HEIGHT - SCENE_H;
        root.spawn((
            Sprite::from_color(top, Vec2::new(VIEW_WIDTH, gap)),
            Transform::from_xyz(0.0, VIEW_HEIGHT / 2.0 - gap / 2.0, 0.0),
        ));
        root.spawn((
            Sprite::from_color(bottom, Vec2::new(VIEW_WIDTH, 2.0)),
            Transform::from_xyz(0.0, -VIEW_HEIGHT / 2.0, 0.0),
        ));
        let y = -VIEW_HEIGHT / 2.0 + SCENE_H / 2.0;
        for (i, layer) in SCENE_LAYERS.iter().enumerate() {
            let Some(image) = scene_key(skin, layer).and_then(|k| art.get(&k)) else {
                continue;
            };
            let z = 0.1 + i as f32 * 0.1;
            for copy in 0..2 {
                let start = copy as f32 * VIEW_WIDTH;
                root.spawn((
                    Sprite {
                        image: image.clone(),
                        custom_size: Some(Vec2::new(VIEW_WIDTH, SCENE_H)),
                        ..default()
                    },
                    Transform::from_xyz(start, y, z),
                    Drift {
                        speed: DRIFT[i],
                        start,
                    },
                ));
            }
        }
        for i in 0..MOTES {
            let Some(image) = mote_key(skin, i).and_then(|k| art.get(&k)) else {
                continue;
            };
            root.spawn((
                Sprite {
                    image,
                    custom_size: Some(Vec2::splat(MOTE_SIZE)),
                    ..default()
                },
                Transform::from_xyz(0.0, 0.0, 0.5),
                Mote {
                    seed: i as f32,
                    skin,
                },
            ));
        }
        root.spawn((
            Sprite::from_color(
                palette::CHARCOAL.with_alpha(DIM),
                Vec2::new(VIEW_WIDTH, VIEW_HEIGHT),
            ),
            Transform::from_xyz(0.0, 0.0, 0.8),
        ));
        // A darker band behind the name and the amber tagline: warm skies (cinder, dune)
        // would otherwise wash the tagline out.
        root.spawn((
            Sprite::from_color(
                palette::CHARCOAL.with_alpha(BAND),
                Vec2::new(BAND_SIZE.x, BAND_SIZE.y),
            ),
            Transform::from_xyz(0.0, BAND_Y, 0.9),
        ));
    });
}

fn spawn_root(commands: &mut Commands, camera: Entity, root: SceneRoot) -> Entity {
    let id = commands
        .spawn((
            Name::new("Title scene"),
            root,
            Transform::from_xyz(0.0, 0.0, SCENE_Z),
            Visibility::default(),
        ))
        .id();
    commands.entity(camera).add_child(id);
    id
}

/// Where a drifting layer copy is after `t` seconds: it scrolls left and wraps after a
/// full view width, so the two copies always cover the view.
pub fn drift_x(start: f32, speed: f32, t: f32) -> f32 {
    let x = start - speed * t;
    (x + VIEW_WIDTH).rem_euclid(2.0 * VIEW_WIDTH) - VIEW_WIDTH
}

fn drift_layers(time: Res<Time>, mut layers: Query<(&Drift, &mut Transform)>) {
    let t = time.elapsed_secs();
    for (drift, mut transform) in &mut layers {
        // Whole pixels of the 3x art, so the layer never shimmers between two places.
        let x = (drift_x(drift.start, drift.speed, t) / SCALE).round() * SCALE;
        if transform.translation.x != x {
            transform.translation.x = x;
        }
    }
}

/// Where mote `seed` is after `t` seconds: rising slowly with a sideways sway, wrapping
/// from the top back to the bottom of the view. The motes keep to the two sides: bright
/// ones over the menu made its rows hard to read on a phone.
pub fn mote_at(seed: f32, t: f32) -> Vec2 {
    let lane = (seed * 0.618_034).fract() * 2.0 - 1.0;
    let near = TEXT_HALF_WIDTH + MOTE_SIZE / 2.0 + SWAY;
    let far = VIEW_WIDTH / 2.0 - SWAY;
    let x = lane.signum() * (near + lane.abs() * (far - near)) + (t * 0.7 + seed).sin() * SWAY;
    let rise = 9.0 + (seed * 1.7).fract() * 8.0;
    let span = VIEW_HEIGHT + 40.0;
    let y = (seed * 53.0 + t * rise).rem_euclid(span) - span / 2.0;
    Vec2::new(x.round(), y.round())
}

/// How strong a mote at this height is: nothing behind the bottom line (quests, coins),
/// then fading in above it.
pub fn mote_strength(y: f32) -> f32 {
    let clear = -VIEW_HEIGHT / 2.0 + BOTTOM_LINE + MOTE_SIZE / 2.0;
    ((y - clear) / 20.0).clamp(0.0, 1.0)
}

fn float_motes(
    time: Res<Time>,
    art: Option<Res<Art>>,
    mut motes: Query<(&Mote, &mut Transform, &mut Sprite)>,
) {
    let Some(art) = art else {
        return;
    };
    let t = time.elapsed_secs();
    for (mote, mut transform, mut sprite) in &mut motes {
        let at = mote_at(mote.seed, t);
        transform.translation.x = at.x;
        transform.translation.y = at.y;
        let color = Color::WHITE.with_alpha(mote_strength(at.y));
        if sprite.color != color {
            sprite.color = color;
        }
        let frame = ((t / MOTE_FRAME_S) as usize + mote.seed as usize) % MOTE_FRAMES;
        if let Some(image) = mote_key(mote.skin, frame).and_then(|k| art.get(&k))
            && sprite.image != image
        {
            sprite.image = image;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_drifting_copies_always_cover_the_view() {
        for t in [0.0, 3.3, 47.0, 120.5, 999.0] {
            let a = drift_x(0.0, 10.0, t);
            let b = drift_x(VIEW_WIDTH, 10.0, t);
            assert!(
                (a - b).abs() == VIEW_WIDTH,
                "copies stay a view apart at {t}"
            );
            let left = a.min(b);
            assert!((-VIEW_WIDTH..=0.0).contains(&left), "left copy at {left}");
        }
    }

    #[test]
    fn motes_leave_the_text_alone() {
        let half = MOTE_SIZE / 2.0;
        for seed in 0..MOTES {
            for tick in 0..2000 {
                let at = mote_at(seed as f32, tick as f32 * 0.05);
                assert!(
                    at.x.abs() - half >= TEXT_HALF_WIDTH - 1.0,
                    "{at} on the menu"
                );
                let low = at.y - half < -VIEW_HEIGHT / 2.0 + BOTTOM_LINE - 1.0;
                assert!(
                    !low || mote_strength(at.y) < 0.05,
                    "{at} on the bottom line"
                );
            }
        }
        assert_eq!(mote_strength(0.0), 1.0);
    }

    #[test]
    fn motes_stay_near_the_view_and_rise() {
        for seed in 0..MOTES {
            let s = seed as f32;
            let a = mote_at(s, 1.0);
            let b = mote_at(s, 1.5);
            assert!(a.x.abs() <= VIEW_WIDTH / 2.0, "{a}");
            assert!(a.y.abs() <= VIEW_HEIGHT / 2.0 + 20.0, "{a}");
            assert!(
                b.y > a.y || b.y < -VIEW_HEIGHT / 2.0 + 20.0,
                "rises or wraps"
            );
        }
    }
}

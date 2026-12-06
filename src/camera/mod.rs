//! Pixel-perfect 2D camera: integer upscaling of the 480x270 play area, letterboxed,
//! following the wolf and clamped to the level.

pub mod shake;

use bevy::camera::{ScalingMode, Viewport};
use bevy::prelude::*;
use bevy::window::{PrimaryWindow, WindowResized};

use crate::config::{VIEW_HEIGHT, VIEW_WIDTH};
use crate::death::PlayerDied;
use crate::level::LevelBounds;
use crate::physics::{Position, sync_transforms};
use crate::player::Player;
use shake::{Shake, shake_offset, start_shake, tick_shake};

/// Marks the gameplay camera.
#[derive(Component, Debug)]
pub struct MainCamera;

/// Camera position in world px before pixel snapping. Kept separate from `Transform` so
/// smoothing does not accumulate rounding errors.
#[derive(Component, Clone, Copy, Debug, Default)]
struct CameraFocus(Vec2);

/// Fraction of the remaining distance the camera closes each frame at 60 FPS
/// (`docs/GAME_DESIGN.md` section 5).
const FOLLOW_LERP: f32 = 0.12;

/// The system that moves the camera each frame. Things placed relative to the camera
/// (parallax) run after it.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CameraFollow;

/// Spawns the camera and keeps its scale and viewport in sync with the window.
pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<PlayerDied>()
            .init_resource::<Shake>()
            .add_systems(Startup, spawn_camera)
            .add_systems(Update, (fit_to_window, (start_shake, tick_shake).chain()))
            .add_systems(
                PostUpdate,
                follow_player
                    .in_set(CameraFollow)
                    .after(sync_transforms)
                    .before(TransformSystems::Propagate),
            );
    }
}

/// Largest whole-number scale at which the play area fits in the window (at least 1).
///
/// Integer scaling keeps every game pixel the same size on screen, so pixel art never
/// gets uneven rows. The leftover space becomes a letterbox.
pub fn integer_scale(window: UVec2) -> u32 {
    let sx = window.x as f32 / VIEW_WIDTH;
    let sy = window.y as f32 / VIEW_HEIGHT;
    (sx.min(sy).floor() as u32).max(1)
}

/// Clamps a camera center so the view never shows space outside the level.
/// If the level is smaller than the view on an axis, the level is centered on that axis.
pub fn clamp_to_bounds(center: Vec2, bounds: &LevelBounds) -> Vec2 {
    let half_view = Vec2::new(VIEW_WIDTH, VIEW_HEIGHT) / 2.0;
    let lo = bounds.min + half_view;
    let hi = bounds.max - half_view;
    let axis = |c: f32, lo: f32, hi: f32| {
        if lo > hi {
            (lo + hi) / 2.0
        } else {
            c.clamp(lo, hi)
        }
    };
    Vec2::new(axis(center.x, lo.x, hi.x), axis(center.y, lo.y, hi.y))
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Name::new("Main camera"),
        MainCamera,
        Camera2d,
        CameraFocus::default(),
        Msaa::Off,
    ));
}

fn fit_to_window(
    mut resized: MessageReader<WindowResized>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut cameras: Query<(&mut Camera, &mut Projection), With<MainCamera>>,
    mut initialized: Local<bool>,
) {
    // Run once at startup and then only when the window changes size.
    let changed = resized.read().count() > 0;
    if *initialized && !changed {
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let physical = window.physical_size();
    if physical.x == 0 || physical.y == 0 {
        return;
    }
    *initialized = true;

    let scale = integer_scale(physical);
    let size = UVec2::new(VIEW_WIDTH as u32, VIEW_HEIGHT as u32) * scale;
    let size = size.min(physical);
    let position = (physical - size) / 2;

    for (mut camera, mut projection) in &mut cameras {
        camera.viewport = Some(Viewport {
            physical_position: position,
            physical_size: size,
            ..default()
        });
        if let Projection::Orthographic(ortho) = projection.as_mut() {
            // Always show exactly the 480x270 play area in the viewport. Bevy sizes the
            // projection from the *logical* viewport, so deriving zoom from physical pixels
            // would zoom in on HiDPI screens (device pixel ratio > 1). The viewport itself is
            // an integer multiple of the play area in physical pixels, which keeps every game
            // pixel the same size on screen.
            ortho.scaling_mode = ScalingMode::Fixed {
                width: VIEW_WIDTH,
                height: VIEW_HEIGHT,
            };
            ortho.scale = 1.0;
        }
    }
}

fn follow_player(
    time: Res<Time>,
    bounds: Res<LevelBounds>,
    players: Query<(&Position, Ref<Player>)>,
    shake: Res<Shake>,
    mut cameras: Query<(&mut CameraFocus, &mut Transform), With<MainCamera>>,
) {
    let Some((target, player)) = players.iter().next() else {
        return;
    };
    let target = clamp_to_bounds(target.0, &bounds);
    // Frame-rate independent version of "lerp by 0.12 per 60 Hz tick".
    let t = 1.0 - (1.0 - FOLLOW_LERP).powf(time.delta_secs() * 60.0);

    for (mut focus, mut transform) in &mut cameras {
        // Jump straight to a freshly loaded wolf, or one that respawned far away.
        let snap = player.is_added() || focus.0.distance(target) > VIEW_WIDTH;
        focus.0 = if snap {
            target
        } else {
            focus.0.lerp(target, t)
        };
        let offset = shake_offset(shake.0);
        transform.translation.x = focus.0.x.round() + offset.x;
        transform.translation.y = focus.0.y.round() + offset.y;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn integer_scale_fits_window() {
        assert_eq!(integer_scale(UVec2::new(480, 270)), 1);
        assert_eq!(integer_scale(UVec2::new(1920, 1080)), 4);
        assert_eq!(integer_scale(UVec2::new(1366, 768)), 2);
        assert_eq!(integer_scale(UVec2::new(100, 100)), 1);
    }

    #[test]
    fn camera_stays_inside_level() {
        let bounds = LevelBounds {
            min: Vec2::ZERO,
            max: Vec2::new(960.0, 240.0),
        };
        // Near the left edge: clamped right.
        assert_eq!(
            clamp_to_bounds(Vec2::new(10.0, 50.0), &bounds).x,
            VIEW_WIDTH / 2.0
        );
        // Level shorter than the view: centered vertically.
        assert_eq!(clamp_to_bounds(Vec2::new(10.0, 50.0), &bounds).y, 120.0);
        // Middle of the level: untouched on x.
        assert_eq!(clamp_to_bounds(Vec2::new(500.0, 0.0), &bounds).x, 500.0);
    }
}

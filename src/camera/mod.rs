//! Pixel-perfect 2D camera: the 480x270 play area is drawn into a texture and shown at a
//! whole-number scale, letterboxed (`screen.rs`). The game camera follows the wolf and is
//! clamped to the level.

pub mod screen;
pub mod shake;

use bevy::prelude::*;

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
pub struct CameraFocus(pub Vec2);

/// Fraction of the remaining distance the camera closes each frame at 60 FPS
/// (`docs/GAME_DESIGN.md` section 5).
const FOLLOW_LERP: f32 = 0.12;

/// The system that moves the camera each frame. Things placed relative to the camera
/// (parallax) run after it.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CameraFollow;

/// Where the camera looks instead of following the wolf, while a cutscene pans
/// (`crate::cutscene`). The scene moves it over the pan's time; the camera goes straight to it.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct CameraTarget(pub Option<Vec2>);

/// Spawns the camera and keeps its scale and viewport in sync with the window.
pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<PlayerDied>()
            .init_resource::<Shake>()
            .init_resource::<CameraTarget>()
            .add_systems(Startup, screen::spawn_cameras)
            .add_systems(
                Update,
                (screen::fit_to_window, (start_shake, tick_shake).chain()),
            )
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

/// Physical px per game px on screen: [`integer_scale`], or less than 1 in a window too
/// small for the play area, so the whole play area still shows (a little blurred).
pub fn screen_scale(window: UVec2) -> f32 {
    let fit = (window.as_vec2() / Vec2::new(VIEW_WIDTH, VIEW_HEIGHT)).min_element();
    if fit < 1.0 && fit > 0.0 {
        fit
    } else {
        integer_scale(window) as f32
    }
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

// Real time, not game time: a cutscene stops game time but still pans the camera.
fn follow_player(
    time: Res<Time<Real>>,
    bounds: Res<LevelBounds>,
    players: Query<(&Position, Ref<Player>)>,
    (shake, pan): (Res<Shake>, Res<CameraTarget>),
    mut cameras: Query<(&mut CameraFocus, &mut Transform), With<MainCamera>>,
) {
    let Some((wolf, player)) = players.iter().next() else {
        return;
    };
    let target = clamp_to_bounds(pan.0.unwrap_or(wolf.0), &bounds);
    let scripted = pan.0.is_some();
    // Frame-rate independent version of "lerp by 0.12 per 60 Hz tick".
    let t = 1.0 - (1.0 - FOLLOW_LERP).powf(time.delta_secs() * 60.0);

    for (mut focus, mut transform) in &mut cameras {
        // Jump straight to a freshly loaded wolf, or one that respawned far away.
        // A scripted pan already moves smoothly, at the speed the scene asks for.
        let snap = scripted || player.is_added() || focus.0.distance(target) > VIEW_WIDTH;
        focus.0 = if snap {
            target
        } else {
            focus.0.lerp(target, t)
        };
        let offset = shake_offset(shake.0);
        // A still camera is left alone, so the HUD and menus on it are not placed again.
        let at = focus.0.round() + offset;
        let z = transform.translation.z;
        transform
            .reborrow()
            .map_unchanged(|t| &mut t.translation)
            .set_if_neq(at.extend(z));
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
    fn a_small_window_shrinks_the_play_area_to_fit() {
        assert_eq!(screen_scale(UVec2::new(1920, 1080)), 4.0);
        assert_eq!(screen_scale(UVec2::new(960, 240)), 240.0 / 270.0);
        assert_eq!(screen_scale(UVec2::new(240, 540)), 0.5);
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

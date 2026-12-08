//! The play area is drawn into a 480x270 texture (the canvas), and the screen camera shows
//! that texture on the window at a whole-number scale, with the touch controls on top.
//!
//! Drawing at the game's own resolution keeps the GPU's work the same on every screen. Drawn
//! straight to a phone's 2400x1080 screen, every layer (sky, pine rows, fog) cost about 16
//! times more pixels, and the game ran at a few frames a second (owner's report, 8 Dec 2026).
//! It is also what "pixel-perfect" asks for: nothing can sit between two game pixels.
//!
//! The screen camera is the only camera that draws at the window's size, and it skips
//! tonemapping and dithering (nothing to correct in flat pixel art): each extra full-window
//! pass costs a phone as much as a whole layer of the old drawing.

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::RenderLayers;
use bevy::camera::{RenderTarget, ScalingMode, Viewport};
use bevy::core_pipeline::tonemapping::{DebandDither, Tonemapping};
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::window::{PrimaryWindow, WindowResized};

use super::{CameraFocus, MainCamera, screen_scale};
use crate::config::{VIEW_HEIGHT, VIEW_WIDTH};

/// Render layer of things drawn over the whole window in game px, centered (the touch
/// controls, `ui::touch_view`). Layer 0 is the game, drawn into the canvas.
pub const WINDOW_LAYER: usize = 1;
/// Render layer of the canvas sprite.
const CANVAS_LAYER: usize = 2;

/// Marks the camera that shows the canvas on the screen.
#[derive(Component, Debug)]
pub struct ScreenCamera;

/// Marks the game camera when it draws straight to the window (`?direct`), the way it did
/// before the canvas. Kept to compare the two on a phone that shows a black screen.
#[derive(Component, Debug)]
pub struct DirectView;

/// Marks the sprite that shows the canvas.
#[derive(Component, Debug)]
pub struct Canvas;

/// A projection that shows exactly the 480x270 play area, whatever the target's size.
fn play_area_projection() -> Projection {
    Projection::Orthographic(OrthographicProjection {
        scaling_mode: ScalingMode::Fixed {
            width: VIEW_WIDTH,
            height: VIEW_HEIGHT,
        },
        ..OrthographicProjection::default_2d()
    })
}

/// Spawns the canvas, the game camera that draws into it, and the screen camera.
pub(super) fn spawn_cameras(mut commands: Commands, images: Option<ResMut<Assets<Image>>>) {
    let size = UVec2::new(VIEW_WIDTH as u32, VIEW_HEIGHT as u32);
    let Some(mut images) = images else {
        // No renderer (headless tests): a plain camera is enough to parent the menus.
        commands.spawn((
            Name::new("Main camera"),
            MainCamera,
            Camera2d,
            CameraFocus::default(),
        ));
        return;
    };
    if crate::dev::page_has_flag("direct") {
        spawn_direct(&mut commands);
        return;
    }
    let mut canvas = Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None);
    // Only the GPU reads and writes it; no copy is kept on the CPU.
    canvas.asset_usage = RenderAssetUsages::RENDER_WORLD;
    let canvas = images.add(canvas);

    commands.spawn((
        Name::new("Main camera"),
        MainCamera,
        Camera2d,
        // Before the screen camera, which shows its result.
        Camera {
            order: -1,
            ..default()
        },
        RenderTarget::from(canvas.clone()),
        play_area_projection(),
        CameraFocus::default(),
        Msaa::Off,
        Tonemapping::None,
        DebandDither::Disabled,
    ));
    commands.spawn((
        Name::new("Screen camera"),
        ScreenCamera,
        Camera2d,
        play_area_projection(),
        Msaa::Off,
        Tonemapping::None,
        DebandDither::Disabled,
        RenderLayers::from_layers(&[WINDOW_LAYER, CANVAS_LAYER]),
    ));
    commands.spawn((
        Name::new("Canvas"),
        Canvas,
        Sprite {
            image: canvas,
            custom_size: Some(size.as_vec2()),
            ..default()
        },
        // Under everything else on the window.
        Transform::from_xyz(0.0, 0.0, -100.0),
        RenderLayers::layer(CANVAS_LAYER),
    ));
}

/// The game camera draws into a viewport of the window; the screen camera draws only the
/// touch controls over it, without clearing.
fn spawn_direct(commands: &mut Commands) {
    commands.spawn((
        Name::new("Main camera"),
        MainCamera,
        DirectView,
        Camera2d,
        play_area_projection(),
        CameraFocus::default(),
        Msaa::Off,
    ));
    commands.spawn((
        Name::new("Screen camera"),
        ScreenCamera,
        Camera2d,
        Camera {
            order: 1,
            clear_color: ClearColorConfig::None,
            ..default()
        },
        play_area_projection(),
        Msaa::Off,
        RenderLayers::layer(WINDOW_LAYER),
    ));
}

/// Fits the screen camera to the window: one game px is `scale` physical px, over the whole
/// window, so the touch controls can sit in the side bars. The canvas is placed so its edges
/// land on whole physical pixels, which keeps every game pixel the same size.
pub(super) fn fit_to_window(
    mut resized: MessageReader<WindowResized>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut cameras: Query<&mut Projection, With<ScreenCamera>>,
    mut canvases: Query<&mut Transform, With<Canvas>>,
    mut direct: Query<&mut Camera, With<DirectView>>,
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
    let fit = ScreenFit::new(physical);
    for mut projection in &mut cameras {
        if let Projection::Orthographic(ortho) = projection.as_mut() {
            ortho.scaling_mode = ScalingMode::Fixed {
                width: fit.window.x,
                height: fit.window.y,
            };
            ortho.scale = 1.0;
        }
    }
    for mut transform in &mut canvases {
        transform.translation = fit.canvas_offset.extend(transform.translation.z);
    }
    for mut camera in &mut direct {
        camera.viewport = Some(Viewport {
            physical_position: fit.play_at,
            physical_size: fit.play_size,
            ..default()
        });
    }
}

/// Where the canvas goes on a window of a given physical size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScreenFit {
    /// The window's size in game px (the screen camera shows this much).
    pub window: Vec2,
    /// Canvas center relative to the window center, in game px: zero, or a fraction that
    /// moves an odd leftover half pixel to one side.
    pub canvas_offset: Vec2,
    /// The play area's top left corner on the window, in physical px.
    pub play_at: UVec2,
    /// The play area's size on the window, in physical px.
    pub play_size: UVec2,
}

impl ScreenFit {
    pub fn new(physical: UVec2) -> Self {
        let scale = screen_scale(physical);
        let play = (Vec2::new(VIEW_WIDTH, VIEW_HEIGHT) * scale)
            .round()
            .as_uvec2();
        let left_over = physical.saturating_sub(play);
        // Centered exactly, the canvas would start at left_over / 2, which is half a pixel
        // when left_over is odd. Start it at the whole pixel just before.
        let exact = left_over.as_vec2() / 2.0;
        let whole = (left_over / 2).as_vec2();
        let shift = (whole - exact) / scale;
        Self {
            window: physical.as_vec2() / scale,
            // Screen y grows downward, world y upward.
            canvas_offset: Vec2::new(shift.x, -shift.y),
            play_at: left_over / 2,
            play_size: play,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_canvas_starts_on_a_whole_physical_pixel() {
        // 2402 - 1920 = 482 left over: 241 on each side, no shift.
        let even = ScreenFit::new(UVec2::new(2402, 1082));
        assert_eq!(even.window, Vec2::new(600.5, 270.5));
        assert_eq!(even.canvas_offset, Vec2::ZERO);
        assert_eq!(even.play_at, UVec2::new(241, 1));
        assert_eq!(even.play_size, UVec2::new(1920, 1080));
        // 1441 - 1440 = 1 left over at 3x: the canvas starts at pixel 0, not 0.5.
        let odd = ScreenFit::new(UVec2::new(1441, 811));
        let left_edge_px = (odd.window.x / 2.0 + odd.canvas_offset.x - 240.0) * 3.0;
        assert!(left_edge_px.abs() < 1e-3, "left edge at {left_edge_px}");
        let bottom_edge_px = (odd.window.y / 2.0 + odd.canvas_offset.y - 135.0) * 3.0;
        assert!(
            (bottom_edge_px - 1.0).abs() < 1e-3,
            "the odd pixel goes to the bottom"
        );
    }

    #[test]
    fn a_window_smaller_than_the_play_area_still_shows_all_of_it() {
        // 960x240: the play area shrinks to 270 -> 240 rows instead of losing its top and
        // bottom (the HUD sits near the top).
        let fit = ScreenFit::new(UVec2::new(960, 240));
        assert!(fit.window.y >= 270.0 - 1e-3, "shows {}", fit.window);
        assert!(fit.window.x >= 480.0);
    }
}

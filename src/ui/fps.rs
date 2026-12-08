//! The frame rate readout, on with `?fps` in the page address (`crate::dev::ShowFps`).
//! For measuring on a phone (ROADMAP 3.7), so it shows on every screen.

use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::camera::MainCamera;
use crate::config::{VIEW_HEIGHT, VIEW_WIDTH, palette};
use crate::dev::ShowFps;
use crate::ui::text::PixelText;

/// Frames are averaged over this long, so the number is readable.
const WINDOW_S: f32 = 0.5;

#[derive(Component, Debug, Default)]
struct FpsLabel {
    frames: u32,
    seconds: f32,
}

pub struct FpsPlugin;

impl Plugin for FpsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ShowFps>().add_systems(
            Update,
            (
                spawn_label.run_if(|show: Res<ShowFps>, labels: Query<(), With<FpsLabel>>| {
                    show.0 && labels.is_empty()
                }),
                count_frames,
            ),
        );
    }
}

fn spawn_label(mut commands: Commands, cameras: Query<Entity, With<MainCamera>>) {
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    let at = Vec2::new(-VIEW_WIDTH / 2.0 + 6.0, -VIEW_HEIGHT / 2.0 + 24.0);
    let label = commands
        .spawn((
            Name::new("FPS"),
            FpsLabel::default(),
            PixelText::new("FPS", 1, palette::SHEEP_WHITE),
            Anchor::BOTTOM_LEFT,
            // In front of every menu.
            Transform::from_translation(at.extend(400.0)),
        ))
        .id();
    commands.entity(camera).add_child(label);
}

/// Real time, not game time: a paused game still draws frames.
fn count_frames(time: Res<Time<Real>>, mut labels: Query<(&mut FpsLabel, &mut PixelText)>) {
    for (mut label, mut text) in &mut labels {
        label.frames += 1;
        label.seconds += time.delta_secs();
        if label.seconds >= WINDOW_S {
            text.text = fps_text(label.frames, label.seconds);
            label.frames = 0;
            label.seconds = 0.0;
        }
    }
}

fn fps_text(frames: u32, seconds: f32) -> String {
    format!("{} FPS", (frames as f32 / seconds.max(0.001)).round())
}

#[cfg(test)]
mod tests {
    use super::fps_text;

    #[test]
    fn fps_is_frames_over_time() {
        assert_eq!(fps_text(30, 0.5), "60 FPS");
        assert_eq!(fps_text(0, 0.0), "0 FPS");
    }
}

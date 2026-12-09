//! Draws the scene on screen (`crate::cutscene`): letterbox bars, a speech box with the
//! speaker's portrait and name, the line typed out, and pictures in the middle.

use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::art::Art;
use crate::camera::MainCamera;
use crate::config::{VIEW_HEIGHT, VIEW_WIDTH, palette};
use crate::cutscene::{ActiveScene, SKIP_BAR_PX, Step};
use crate::flow::PlayPhase;
use crate::player::input::InputDevice;
use crate::ui::text::PixelText;

/// Letters typed per second.
pub const TYPE_PER_S: f32 = 40.0;
/// In front of the HUD (z 100), relative to the camera.
const SCENE_Z: f32 = 120.0;
const BAR_H: f32 = SKIP_BAR_PX;
const BOX_H: f32 = 72.0;
const PORTRAIT: f32 = 64.0;
/// Pictures are small pixel art; a whole-number scale keeps their pixels square.
const PICTURE_SCALE: f32 = 3.0;

#[derive(Component)]
struct SceneRoot;
#[derive(Component)]
struct SceneName;
#[derive(Component)]
struct SceneLine;
#[derive(Component)]
struct ScenePortrait;
#[derive(Component)]
struct ScenePicture;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(PlayPhase::Cutscene), open_scene)
        .add_systems(OnExit(PlayPhase::Cutscene), close_scene)
        .add_systems(Update, show_step.run_if(in_state(PlayPhase::Cutscene)));
}

/// How much of a line shows `elapsed` seconds into it.
pub fn typed(text: &str, elapsed: f32) -> &str {
    let count = (elapsed.max(0.0) * TYPE_PER_S) as usize;
    match text.char_indices().nth(count) {
        Some((end, _)) => &text[..end],
        None => text,
    }
}

/// The controls line in the top bar.
fn controls(device: InputDevice) -> &'static str {
    match device {
        InputDevice::Keyboard => "HOLD JUMP: FASTER   ESC: SKIP",
        InputDevice::Touch => "TAP: NEXT   TAP HERE: SKIP",
    }
}

fn open_scene(
    mut commands: Commands,
    device: Res<InputDevice>,
    cameras: Query<Entity, With<MainCamera>>,
) {
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    let top = VIEW_HEIGHT / 2.0;
    let left = -VIEW_WIDTH / 2.0;
    let box_y = -top + BOX_H / 2.0;
    let text_x = left + 8.0 + PORTRAIT + 10.0;
    commands.entity(camera).with_child((
        Name::new("Cutscene"),
        SceneRoot,
        Transform::from_xyz(0.0, 0.0, SCENE_Z),
        Visibility::default(),
        children![
            (
                Sprite::from_color(palette::SHADOW, Vec2::new(VIEW_WIDTH, BAR_H)),
                Transform::from_xyz(0.0, top - BAR_H / 2.0, 0.0),
            ),
            (
                PixelText::new(controls(*device), 1, palette::WOLF_GREY),
                Anchor::CENTER_RIGHT,
                Transform::from_xyz(-left - 8.0, top - BAR_H / 2.0, 0.1),
            ),
            (
                Sprite::from_color(palette::AMBER_DIM, Vec2::new(VIEW_WIDTH, BOX_H)),
                Transform::from_xyz(0.0, box_y, 0.0),
            ),
            (
                Sprite::from_color(palette::SHADOW, Vec2::new(VIEW_WIDTH, BOX_H - 2.0)),
                Transform::from_xyz(0.0, box_y - 1.0, 0.05),
            ),
            (
                ScenePortrait,
                Sprite::default(),
                Transform::from_xyz(left + 8.0 + PORTRAIT / 2.0, box_y - 1.0, 0.1),
                Visibility::Hidden,
            ),
            (
                SceneName,
                PixelText::new("", 1, palette::AMBER),
                Anchor::TOP_LEFT,
                Transform::from_xyz(text_x, box_y + BOX_H / 2.0 - 12.0, 0.1),
            ),
            (
                SceneLine,
                PixelText::new("", 1, palette::SHEEP_WHITE),
                Anchor::TOP_LEFT,
                Transform::from_xyz(text_x, box_y + BOX_H / 2.0 - 28.0, 0.1),
            ),
            (
                ScenePicture,
                Sprite::default(),
                Transform::from_xyz(0.0, (BOX_H - BAR_H) / 2.0, 0.1)
                    .with_scale(Vec3::splat(PICTURE_SCALE)),
                Visibility::Hidden,
            ),
        ],
    ));
}

fn close_scene(mut commands: Commands, roots: Query<Entity, With<SceneRoot>>) {
    for root in &roots {
        commands.entity(root).despawn();
    }
}

type Words = Or<(With<SceneName>, With<SceneLine>)>;
type Pictures = Or<(With<ScenePortrait>, With<ScenePicture>)>;

fn show_step(
    active: Res<ActiveScene>,
    art: Res<Art>,
    mut words: Query<(&mut PixelText, Has<SceneName>), Words>,
    mut pictures: Query<(&mut Sprite, &mut Visibility, Has<ScenePortrait>), Pictures>,
) {
    let (name, line, portrait, picture) = match active.current() {
        Some(Step::Say {
            who, text, face, ..
        }) => (
            who.name(),
            typed(text, active.elapsed),
            face.as_deref().or(who.portrait()),
            None,
        ),
        Some(Step::Show { art, .. }) => ("", "", None, Some(art.as_str())),
        _ => ("", "", None, None),
    };
    for (mut text, is_name) in &mut words {
        let want = if is_name { name } else { line };
        if text.text != want {
            text.text = want.to_owned();
        }
    }
    for (mut sprite, mut visibility, is_portrait) in &mut pictures {
        let key = if is_portrait { portrait } else { picture };
        let image = key.and_then(|k| art.get(k));
        let shown = if image.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        visibility.set_if_neq(shown);
        if let Some(image) = image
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
    fn lines_type_out_and_stop_at_the_end() {
        assert_eq!(typed("HELLO", 0.0), "");
        assert_eq!(typed("HELLO", 2.0 / TYPE_PER_S), "HE");
        assert_eq!(typed("HELLO", 10.0), "HELLO");
    }

    #[test]
    fn the_controls_line_fits_the_top_bar() {
        for device in [InputDevice::Keyboard, InputDevice::Touch] {
            assert!(crate::level::signs::check_words(controls(device)).is_ok());
        }
    }
}

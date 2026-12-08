//! Draws the touch controls (stick, jump, pause) and the "turn your phone" notice. The
//! logic is in `crate::touch`.
//!
//! The controls may sit in the side bars, outside the play area's viewport, so they get a
//! second camera that covers the whole window (render layer 1) and draws after the game.
//! It uses the game's pixel size, so the controls are pixel art like everything else.

use bevy::asset::RenderAssetUsages;
use bevy::camera::visibility::{RenderLayers, VisibilitySystems};
use bevy::camera::{ClearColorConfig, ScalingMode};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::sprite::Anchor;

use crate::config::palette;
use crate::flow::{Overlay, PlayPhase};
use crate::touch::{InputDevice, Portrait, ScreenSpace, TouchPad, controls_live};
use crate::ui::text::PixelText;

/// Render layer of everything drawn over the whole window.
const LAYER: usize = 1;

#[derive(Component, Debug)]
struct OverlayCamera;

/// Which control a sprite draws.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum Control {
    StickBase,
    StickKnob,
    Jump,
    Pause,
}

#[derive(Component, Debug)]
struct PortraitNotice;

#[derive(Component, Debug)]
struct NoticeBackdrop;

/// Something shown only to keyboard players (a key hint that has a touch control instead).
#[derive(Component, Debug)]
pub struct KeyboardOnly;

/// Something shown only to touch players (a button, a tap hint).
#[derive(Component, Debug)]
pub struct TouchOnly;

/// Radii the control images were last drawn at, to redraw only on a change.
#[derive(Resource, Debug, Default, PartialEq)]
struct DrawnRadii(Option<[u32; 3]>);

pub struct TouchViewPlugin;

impl Plugin for TouchViewPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<DrawnRadii>()
            .add_systems(Startup, spawn_overlay)
            .add_systems(
                Update,
                (fit_overlay, redraw_controls, place_controls, show_notice),
            )
            // After the menus are drawn and before visibility spreads to children, so a
            // freshly drawn hint never shows for the wrong device for a frame.
            .add_systems(
                PostUpdate,
                device_hints.before(VisibilitySystems::VisibilityPropagate),
            );
    }
}

fn layer() -> RenderLayers {
    RenderLayers::layer(LAYER)
}

fn spawn_overlay(mut commands: Commands) {
    commands.spawn((
        Name::new("Overlay camera"),
        OverlayCamera,
        Camera2d,
        Camera {
            // After the game camera, and without clearing what it drew.
            order: 1,
            clear_color: ClearColorConfig::None,
            ..default()
        },
        Msaa::Off,
        layer(),
    ));
    for control in [
        Control::StickBase,
        Control::StickKnob,
        Control::Jump,
        Control::Pause,
    ] {
        commands.spawn((
            control,
            Sprite::default(),
            Transform::default(),
            Visibility::Hidden,
            layer(),
        ));
    }
    commands
        .spawn((
            Name::new("Turn your phone"),
            PortraitNotice,
            Transform::from_xyz(0.0, 0.0, 50.0),
            Visibility::Hidden,
            layer(),
        ))
        .with_children(|notice| {
            notice.spawn((
                NoticeBackdrop,
                Sprite::from_color(palette::CHARCOAL, Vec2::ONE),
                Transform::default(),
                layer(),
            ));
            for (line, scale, color, y) in [
                ("TURN YOUR PHONE", 2, palette::SHEEP_WHITE, 8.0),
                ("THE WOLF NEEDS ROOM TO RUN.", 1, palette::AMBER, -10.0),
            ] {
                notice.spawn((
                    PixelText::new(line, scale, color),
                    Anchor::CENTER,
                    Transform::from_xyz(0.0, y, 1.0),
                    layer(),
                ));
            }
        });
}

/// One game px of the overlay is one game px of the play area, over the whole window.
fn fit_overlay(
    space: Res<ScreenSpace>,
    mut cameras: Query<&mut Projection, With<OverlayCamera>>,
    mut backdrops: Query<&mut Sprite, With<NoticeBackdrop>>,
) {
    if !space.is_changed() {
        return;
    }
    let size = space.half * 2.0;
    for mut projection in &mut cameras {
        if let Projection::Orthographic(ortho) = projection.as_mut() {
            ortho.scaling_mode = ScalingMode::Fixed {
                width: size.x,
                height: size.y,
            };
            ortho.scale = 1.0;
        }
    }
    for mut sprite in &mut backdrops {
        sprite.custom_size = Some(size + Vec2::splat(2.0));
    }
}

/// Redraws the control images when their sizes change (window, settings).
fn redraw_controls(
    pad: Res<TouchPad>,
    mut drawn: ResMut<DrawnRadii>,
    mut images: ResMut<Assets<Image>>,
    mut sprites: Query<(&Control, &mut Sprite)>,
) {
    let layout = pad.layout;
    let radii = [
        layout.stick_radius as u32,
        layout.jump.radius as u32,
        layout.pause.radius as u32,
    ];
    if drawn.0 == Some(radii) {
        return;
    }
    drawn.0 = Some(radii);
    let [stick, jump, pause] = radii;
    for (control, mut sprite) in &mut sprites {
        let pixels = match control {
            Control::StickBase => draw(stick, Shape::Ring),
            Control::StickKnob => draw((stick * 2 / 5).max(4), Shape::Knob),
            Control::Jump => draw(jump, Shape::Jump),
            Control::Pause => draw(pause, Shape::Pause),
        };
        sprite.image = images.add(pixels);
    }
}

/// Shows the controls while a touch player is in a running stage, and moves them.
fn place_controls(
    pad: Res<TouchPad>,
    device: Res<InputDevice>,
    portrait: Res<Portrait>,
    phase: Option<Res<State<PlayPhase>>>,
    overlay: Option<Res<State<Overlay>>>,
    mut sprites: Query<(&Control, &mut Transform, &mut Visibility, &mut Sprite)>,
) {
    let live = *device == InputDevice::Touch
        && !portrait.0
        && controls_live(phase.as_deref(), overlay.as_deref());
    let layout = pad.layout;
    let alpha = layout.alpha;
    for (control, mut transform, mut visibility, mut sprite) in &mut sprites {
        visibility.set_if_neq(if live {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if !live {
            continue;
        }
        let (at, shade) = match control {
            Control::StickBase => match pad.stick {
                Some(stick) => (stick.center, alpha),
                // A dimmer ring where the stick is when no thumb is on it: a hint.
                None => (layout.stick_rest, alpha * 0.6),
            },
            Control::StickKnob => match pad.stick {
                Some(stick) => (stick.knob(layout.stick_radius), alpha),
                None => (layout.stick_rest, alpha * 0.6),
            },
            Control::Jump if pad.jump.is_some() => (layout.jump.center, (alpha + 0.3).min(1.0)),
            Control::Jump => (layout.jump.center, alpha),
            Control::Pause => (layout.pause.center, alpha),
        };
        let z = if *control == Control::StickKnob {
            11.0
        } else {
            10.0
        };
        let target = at.round().extend(z);
        if transform.translation != target {
            transform.translation = target;
        }
        let color = Color::srgba(1.0, 1.0, 1.0, shade);
        if sprite.color != color {
            sprite.color = color;
        }
    }
}

fn show_notice(portrait: Res<Portrait>, mut notices: Query<&mut Visibility, With<PortraitNotice>>) {
    for mut visibility in &mut notices {
        visibility.set_if_neq(if portrait.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// Anything shown to one device only.
type DeviceHint = Or<(With<KeyboardOnly>, With<TouchOnly>)>;

/// Shows keyboard hints to keyboard players and buttons and tap hints to touch players.
fn device_hints(
    device: Res<InputDevice>,
    mut hints: Query<(&mut Visibility, Has<KeyboardOnly>), DeviceHint>,
) {
    let keyboard = *device == InputDevice::Keyboard;
    for (mut visibility, for_keyboard) in &mut hints {
        visibility.set_if_neq(if for_keyboard == keyboard {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    /// The stick's base: a ring.
    Ring,
    /// The stick's knob: a filled disc with a rim.
    Knob,
    /// A disc with an arrow pointing up.
    Jump,
    /// A disc with two bars.
    Pause,
}

const RIM: [u8; 4] = [210, 212, 218, 255];
const FILL: [u8; 4] = [80, 82, 92, 200];
const MARK: [u8; 4] = [242, 242, 242, 255];

/// Draws a control `radius` px big, as an image twice that wide.
fn draw(radius: u32, shape: Shape) -> Image {
    let rgba = control_pixels(radius, shape);
    let size = radius * 2;
    Image::new(
        Extent3d {
            width: size,
            height: size,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rgba,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

/// RGBA pixels of a control, row by row from the top. Kept apart from `draw` for tests.
fn control_pixels(radius: u32, shape: Shape) -> Vec<u8> {
    let size = radius * 2;
    let r = radius as f32;
    let rim = (r / 10.0).round().max(1.0);
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            // Pixel center relative to the circle's center; y up.
            let dx = x as f32 + 0.5 - r;
            let dy = r - (y as f32 + 0.5);
            let d = (dx * dx + dy * dy).sqrt();
            if d > r {
                continue;
            }
            let on_rim = d > r - rim;
            let color = match shape {
                Shape::Ring if on_rim => RIM,
                Shape::Ring => continue,
                _ if on_rim => RIM,
                Shape::Knob => FILL,
                Shape::Jump if in_arrow(dx / r, dy / r) => MARK,
                Shape::Pause if in_bars(dx / r, dy / r) => MARK,
                _ => FILL,
            };
            let i = ((y * size + x) * 4) as usize;
            rgba[i..i + 4].copy_from_slice(&color);
        }
    }
    rgba
}

/// An up arrow in a unit circle: a triangle head over a short stem.
fn in_arrow(x: f32, y: f32) -> bool {
    let head = (0.0..=0.45).contains(&y) && x.abs() <= (0.45 - y) * 1.1;
    let stem = (-0.45..0.0).contains(&y) && x.abs() <= 0.14;
    head || stem
}

/// Two pause bars in a unit circle.
fn in_bars(x: f32, y: f32) -> bool {
    y.abs() <= 0.42 && (0.12..=0.38).contains(&x.abs())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pixel(rgba: &[u8], size: u32, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * size + x) * 4) as usize;
        [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]]
    }

    #[test]
    fn a_ring_is_hollow_and_round() {
        let rgba = control_pixels(10, Shape::Ring);
        assert_eq!(rgba.len(), 20 * 20 * 4);
        assert_eq!(pixel(&rgba, 20, 10, 10)[3], 0, "hollow middle");
        assert_eq!(pixel(&rgba, 20, 0, 0)[3], 0, "round: no corners");
        assert_eq!(pixel(&rgba, 20, 10, 0), RIM, "rim at the top");
    }

    #[test]
    fn the_jump_button_shows_an_arrow() {
        let rgba = control_pixels(20, Shape::Jump);
        assert_eq!(
            pixel(&rgba, 40, 20, 17),
            MARK,
            "arrow head above the middle"
        );
        assert_eq!(pixel(&rgba, 40, 8, 20), FILL, "beside it, the button");
    }

    #[test]
    fn the_pause_button_shows_two_bars() {
        let rgba = control_pixels(16, Shape::Pause);
        assert_eq!(pixel(&rgba, 32, 12, 16), MARK);
        assert_eq!(pixel(&rgba, 32, 20, 16), MARK);
        assert_eq!(pixel(&rgba, 32, 16, 16), FILL, "gap between the bars");
    }
}

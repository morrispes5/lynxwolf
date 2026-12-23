//! `TouchPlugin` (M7): playing on a phone. Reads touches into [`InputState`] through an
//! on-screen floating stick, a jump button and a pause button, keeps track of the last
//! device used ([`InputDevice`]), and pauses a running stage when the page is hidden or the
//! phone is held upright. Design: `docs/ROADMAP.md` section 3.
//!
//! Drawing is in `ui::touch_view`; this module has no rendering, so headless tests inject
//! `TouchInput` messages and check the result.

pub mod back;
pub mod haptics;
pub mod layout;
mod page;
pub mod stick;
#[cfg(target_os = "android")]
mod vibrator;

use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::camera::screen_scale;
use crate::flow::{Overlay, PlayPhase};
pub use crate::player::input::InputDevice;
use crate::player::input::{InputState, read_keyboard};
use crate::settings::Settings;
pub use layout::{Circle, ScreenSpace, TouchLayout, TouchOptions};
pub use page::{LandscapeRequest, Portrait, can_go_fullscreen};
pub use stick::Stick;

/// The controls' state: which finger does what, and where the controls are.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct TouchPad {
    /// The thumb on the stick, if any.
    pub stick: Option<Stick>,
    /// Touch id of the finger holding jump.
    pub jump: Option<u64>,
    /// A second finger on the jump side, which holds the jump on if the first lifts.
    pub spare: Option<u64>,
    /// Layout for the current window and options.
    pub layout: TouchLayout,
}

/// The systems that turn touches into input. Gameplay reads input after them.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TouchRead;

/// Registers touch input and the page rules for phones.
pub struct TouchPlugin;

impl Plugin for TouchPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ScreenSpace>()
            .init_resource::<TouchOptions>()
            .init_resource::<TouchPad>()
            .init_resource::<Portrait>()
            .insert_resource(page::first_device())
            .add_message::<TouchInput>()
            .add_systems(
                PreUpdate,
                (measure_window, note_keyboard, read_touches)
                    .chain()
                    .in_set(TouchRead)
                    .after(read_keyboard),
            )
            .add_systems(PreUpdate, follow_settings.before(TouchRead))
            .add_plugins((page::plugin, haptics::plugin, back::plugin));
    }
}

/// Keeps [`ScreenSpace`] in step with the window. Without a window (headless tests) the
/// resource keeps whatever the test put there.
fn measure_window(windows: Query<&Window, With<PrimaryWindow>>, mut space: ResMut<ScreenSpace>) {
    let Ok(window) = windows.single() else {
        return;
    };
    let physical = window.physical_size();
    if physical.x == 0 || physical.y == 0 {
        return;
    }
    let measured = ScreenSpace::new(physical, screen_scale(physical), window.scale_factor());
    space.set_if_neq(measured);
}

/// Copies the player's touch settings (saved with the progress) into [`TouchOptions`].
fn follow_settings(settings: Option<Res<Settings>>, mut options: ResMut<TouchOptions>) {
    let Some(settings) = settings.filter(|s| s.is_changed()) else {
        return;
    };
    let touch = settings.touch;
    options.set_if_neq(TouchOptions {
        size: touch.size_factor(),
        opacity: touch.alpha(),
        swap: touch.swap,
    });
}

/// Any key switches the prompts back to the keyboard, but not the phone's own Back, which
/// arrives as Escape (`back.rs`).
fn note_keyboard(
    keys: Res<ButtonInput<KeyCode>>,
    phone_back: Res<back::PhoneBack>,
    mut device: ResMut<InputDevice>,
) {
    let typed = |key: &KeyCode| !(phone_back.0 && *key == KeyCode::Escape);
    if keys.get_just_pressed().any(typed) {
        device.set_if_neq(InputDevice::Keyboard);
    }
}

/// True while a stage runs with nothing on top of it: the controls are live.
pub fn controls_live(phase: Option<&State<PlayPhase>>, overlay: Option<&State<Overlay>>) -> bool {
    phase.is_some_and(|p| *p.get() == PlayPhase::Running)
        && overlay.is_none_or(|o| *o.get() == Overlay::None)
}

/// Inputs of [`read_touches`] that only get read.
#[derive(bevy::ecs::system::SystemParam)]
struct TouchContext<'w> {
    space: Res<'w, ScreenSpace>,
    options: Res<'w, TouchOptions>,
    portrait: Res<'w, Portrait>,
    phase: Option<Res<'w, State<PlayPhase>>>,
    overlay: Option<Res<'w, State<Overlay>>>,
}

/// Turns this frame's touches, in order, into stick, jump and pause input. Touches that
/// start outside a running stage go to the menus as taps (`InputState::tap`).
fn read_touches(
    mut touches: MessageReader<TouchInput>,
    ctx: TouchContext,
    mut pad: ResMut<TouchPad>,
    mut input: ResMut<InputState>,
    mut device: ResMut<InputDevice>,
    mut landscape: MessageWriter<page::LandscapeRequest>,
) {
    let layout = TouchLayout::new(&ctx.space, &ctx.options);
    let live = controls_live(ctx.phase.as_deref(), ctx.overlay.as_deref()) && !ctx.portrait.0;
    // Copy out, change, and write back only on a real change: the drawing redraws on change.
    let mut next = TouchPad { layout, ..*pad };
    if !live {
        next.stick = None;
        next.jump = None;
        next.spare = None;
    }
    for touch in touches.read() {
        let at = ctx.space.to_screen(touch.position);
        match touch.phase {
            TouchPhase::Started => {
                device.set_if_neq(InputDevice::Touch);
                if ctx.portrait.0 {
                    // The notice says a tap turns the game sideways (fullscreen and a
                    // landscape lock), for phones whose auto-rotate is off.
                    landscape.write(page::LandscapeRequest);
                } else if !live {
                    // Menus read taps; nothing else to do here.
                    input.tap = Some(at);
                } else if layout.pause.contains(at) {
                    input.back_pressed = true;
                } else if layout.in_stick_zone(at) {
                    if next.stick.is_none() {
                        next.stick = Some(Stick::new(touch.id, at));
                    }
                } else {
                    // The whole other side jumps, not just the drawn button: a thumb that
                    // lands a little off the circle still jumps. A second finger is a new
                    // press, like a second jump key.
                    if next.jump.is_none() {
                        next.jump = Some(touch.id);
                    } else {
                        next.spare = Some(touch.id);
                    }
                    input.jump_pressed = true;
                }
            }
            TouchPhase::Moved => {
                if let Some(stick) = next.stick.as_mut().filter(|s| s.id == touch.id) {
                    stick.drag(at, layout.stick_radius);
                }
            }
            TouchPhase::Ended | TouchPhase::Canceled => {
                if next.stick.is_some_and(|s| s.id == touch.id) {
                    next.stick = None;
                }
                if next.spare == Some(touch.id) {
                    next.spare = None;
                }
                if next.jump == Some(touch.id) {
                    next.jump = next.spare.take();
                }
            }
        }
    }
    let stick_axis = next.stick.map_or(0.0, |s| s.axis(layout.stick_radius));
    input.stick_axis = stick_axis;
    if input.axis == 0.0 && !input.run_held_off {
        input.axis = stick_axis;
    }
    input.jump_held |= next.jump.is_some();
    pad.set_if_neq(next);
}

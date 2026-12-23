//! The page around the game on a phone: the first device guess, the "turn your phone"
//! rule, and pausing when the player leaves the tab (ROADMAP 3.4).

use bevy::prelude::*;
use bevy::window::{AppLifecycle, PrimaryWindow, WindowFocused, WindowOccluded};

use super::{InputDevice, ScreenSpace, TouchRead, controls_live};
use crate::audio::away::OutputLost;
use crate::flow::{FullscreenRequest, Overlay, PlayPhase};
use crate::player::input::InputState;

/// True while a touch player holds the phone upright. A running stage pauses and the
/// screen asks to turn the phone; touches do nothing until it is turned.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Portrait(pub bool);

pub(super) fn plugin(app: &mut App) {
    // All three are registered by the window plugin; added here too so headless tests (no
    // window) can run these systems. Adding a message twice is safe.
    app.add_message::<WindowFocused>()
        .add_message::<WindowOccluded>()
        .add_message::<AppLifecycle>()
        .add_message::<OutputLost>()
        .add_systems(
            PreUpdate,
            watch_portrait
                .in_set(TouchRead)
                .after(super::note_keyboard)
                .before(super::read_touches),
        )
        .add_systems(
            PreUpdate,
            read_mouse.in_set(TouchRead).after(super::read_touches),
        )
        .add_message::<FullscreenRequest>()
        .add_message::<LandscapeRequest>()
        .add_systems(
            Update,
            (pause_when_away, ask_for_fullscreen, ask_for_landscape),
        );
}

/// A tap on the "turn your phone" notice: go fullscreen (if not yet) and lock landscape.
#[derive(Message, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LandscapeRequest;

/// Like [`ask_for_fullscreen`], but never leaves fullscreen: `index.html` reads
/// `window.lynxwolfWantsLandscape` on the end of the same tap.
fn ask_for_landscape(mut requests: MessageReader<LandscapeRequest>) {
    if requests.read().count() > 0 {
        raise_flag("lynxwolfWantsLandscape");
    }
}

/// Browsers only allow fullscreen from inside a tap or key handler, and the game reads input
/// a frame later. So the game raises a flag on the page, and `index.html` goes fullscreen
/// (and locks landscape) on the next tap, which is the end of the same tap on the menu.
fn ask_for_fullscreen(mut requests: MessageReader<FullscreenRequest>) {
    if requests.read().count() > 0 {
        raise_flag("lynxwolfWantsFullscreen");
    }
}

/// False where a page cannot ask for fullscreen (Safari on iPhone), and so cannot lock
/// landscape either: what offers them is left out. The same test `index.html` makes.
#[cfg(target_arch = "wasm32")]
pub fn can_go_fullscreen() -> bool {
    use web_sys::js_sys::Reflect;
    use web_sys::wasm_bindgen::JsValue;
    web_sys::window()
        .and_then(|w| w.document())
        .and_then(|d| d.document_element())
        .and_then(|root| Reflect::get(&root, &JsValue::from_str("requestFullscreen")).ok())
        .is_some_and(|f| f.is_function())
}

/// Native builds have no page to be refused by.
#[cfg(not(target_arch = "wasm32"))]
pub fn can_go_fullscreen() -> bool {
    true
}

/// Sets `window[name] = true` for `index.html` to act on inside the next gesture.
#[cfg(target_arch = "wasm32")]
fn raise_flag(name: &str) {
    use web_sys::js_sys::Reflect;
    use web_sys::wasm_bindgen::JsValue;
    let Some(window) = web_sys::window() else {
        return;
    };
    let key = JsValue::from_str(name);
    if let Err(err) = Reflect::set(&window, &key, &JsValue::TRUE) {
        warn!("{name} not set: {err:?}");
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn raise_flag(_name: &str) {}

/// The device to assume before the first input: touch on a phone or tablet, so the title
/// already shows touch prompts. Asks the browser whether the main pointer is coarse (a
/// finger), which is a capability query, not user-agent sniffing.
pub(super) fn first_device() -> InputDevice {
    if coarse_pointer() {
        InputDevice::Touch
    } else {
        InputDevice::Keyboard
    }
}

#[cfg(target_arch = "wasm32")]
fn coarse_pointer() -> bool {
    web_sys::window()
        .and_then(|w| w.match_media("(pointer: coarse)").ok().flatten())
        .is_some_and(|q| q.matches())
}

/// The Android app only runs on phones and tablets; other native builds are for a desk.
#[cfg(not(target_arch = "wasm32"))]
fn coarse_pointer() -> bool {
    cfg!(target_os = "android")
}

fn watch_portrait(
    space: Res<ScreenSpace>,
    device: Res<InputDevice>,
    mut portrait: ResMut<Portrait>,
) {
    let upright = *device == InputDevice::Touch && space.is_portrait();
    portrait.set_if_neq(Portrait(upright));
}

/// A left click outside a running stage is a tap, so the menus work with a mouse too.
/// It does not switch [`InputDevice`]: a mouse comes with a keyboard.
fn read_mouse(
    buttons: Option<Res<ButtonInput<MouseButton>>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    space: Res<ScreenSpace>,
    phase: Option<Res<State<PlayPhase>>>,
    overlay: Option<Res<State<Overlay>>>,
    mut input: ResMut<InputState>,
) {
    if !buttons.is_some_and(|b| b.just_pressed(MouseButton::Left)) {
        return;
    }
    if controls_live(phase.as_deref(), overlay.as_deref()) {
        return;
    }
    if let Some(at) = windows.single().ok().and_then(Window::cursor_position) {
        input.tap = Some(space.to_screen(at));
    }
}

/// Pauses a running stage when the game goes into the background (a call, another app,
/// another tab, Android suspending the app), the phone is turned upright or the app loses
/// its sound output (headphones pulled out), so none of them costs a death.
fn pause_when_away(
    mut focus: MessageReader<WindowFocused>,
    mut occluded: MessageReader<WindowOccluded>,
    mut lifecycle: MessageReader<AppLifecycle>,
    mut lost: MessageReader<OutputLost>,
    portrait: Res<Portrait>,
    phase: Option<Res<State<PlayPhase>>>,
    next: Option<ResMut<NextState<PlayPhase>>>,
) {
    let left = focus.read().any(|f| !f.focused)
        | occluded.read().any(|o| o.occluded)
        | lifecycle
            .read()
            .any(|l| matches!(l, AppLifecycle::WillSuspend | AppLifecycle::Suspended))
        | (lost.read().count() > 0);
    let running = phase.is_some_and(|p| *p.get() == PlayPhase::Running);
    if running
        && (left || portrait.0)
        && let Some(mut next) = next
    {
        next.set(PlayPhase::Paused);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pauses(phase: PlayPhase) -> bool {
        let mut app = App::new();
        app.add_message::<WindowFocused>()
            .add_message::<WindowOccluded>()
            .add_message::<AppLifecycle>()
            .add_message::<OutputLost>()
            .init_resource::<Portrait>()
            .insert_resource(State::new(phase))
            .init_resource::<NextState<PlayPhase>>()
            .add_systems(Update, pause_when_away);
        app.world_mut().write_message(OutputLost);
        app.update();
        matches!(
            app.world().resource::<NextState<PlayPhase>>(),
            NextState::Pending(PlayPhase::Paused)
        )
    }

    #[test]
    fn a_lost_sound_output_pauses_a_running_stage_only() {
        assert!(pauses(PlayPhase::Running));
        assert!(!pauses(PlayPhase::Paused), "a menu stays as it is");
        assert!(!pauses(PlayPhase::Cutscene));
    }
}

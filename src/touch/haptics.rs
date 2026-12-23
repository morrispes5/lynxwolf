//! A short buzz on a death and on a catch for touch players (ROADMAP 3.4). It is felt in
//! the Android app (`vibrator.rs`) and in Android browsers; other browsers ignore the call,
//! and desktop builds drop it. The player can turn it off in the settings.

#[cfg(target_os = "android")]
use std::sync::mpsc::Sender;

use bevy::prelude::*;

use super::InputDevice;
use crate::death::PlayerDied;
use crate::settings::Settings;
use crate::sheep::StageCleared;

/// Buzz length on a death, in ms: short, the player dies a lot.
pub const DEATH_BUZZ_MS: u32 = 40;
/// Buzz length on a catch, in ms: a little longer, it is a win.
pub const CLEAR_BUZZ_MS: u32 = 90;

/// One buzz of the phone, in ms. Written by the game, played by the browser or the app.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Buzz(pub u32);

pub(super) fn plugin(app: &mut App) {
    app.add_message::<PlayerDied>()
        .add_message::<StageCleared>()
        .add_message::<Buzz>()
        .add_systems(PostUpdate, (buzz_on_events, play_buzz).chain());
}

/// Turns deaths and catches into buzzes, while a touch player has vibration on.
fn buzz_on_events(
    mut died: MessageReader<PlayerDied>,
    mut cleared: MessageReader<StageCleared>,
    device: Res<InputDevice>,
    settings: Option<Res<Settings>>,
    mut buzz: MessageWriter<Buzz>,
) {
    // Read both every frame, so old events do not buzz once vibration is turned back on.
    let died = died.read().count() > 0;
    let cleared = cleared.read().count() > 0;
    let wanted = *device == InputDevice::Touch && settings.is_some_and(|s| s.touch.vibrate);
    if !wanted {
        return;
    }
    // A catch wins over a death in the same frame: the clear is what the player remembers.
    if cleared {
        buzz.write(Buzz(CLEAR_BUZZ_MS));
    } else if died {
        buzz.write(Buzz(DEATH_BUZZ_MS));
    }
}

#[cfg(target_arch = "wasm32")]
fn play_buzz(mut buzz: MessageReader<Buzz>) {
    let Some(Buzz(ms)) = buzz.read().last().copied() else {
        return;
    };
    let Some(navigator) = web_sys::window().map(|w| w.navigator()) else {
        return;
    };
    // Some browsers (Safari, Firefox on Android) have no `vibrate` at all. Calling the
    // binding there throws a TypeError out of the frame, so look for the method first.
    let key = web_sys::wasm_bindgen::JsValue::from_str("vibrate");
    let has_vibrate =
        web_sys::js_sys::Reflect::get(&navigator, &key).is_ok_and(|method| method.is_function());
    if has_vibrate {
        // Returns false when the browser refuses (no user tap yet, or no motor): nothing to do.
        let _ = navigator.vibrate_with_duration(ms);
    }
}

#[cfg(target_os = "android")]
fn play_buzz(mut buzz: MessageReader<Buzz>, mut motor: Local<Option<Sender<u32>>>) {
    let Some(Buzz(ms)) = buzz.read().last().copied() else {
        return;
    };
    // Refused only once the vibrator thread has given up, which it has already logged.
    let _ = motor.get_or_insert_with(super::vibrator::start).send(ms);
}

#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
fn play_buzz(mut buzz: MessageReader<Buzz>) {
    buzz.clear();
}

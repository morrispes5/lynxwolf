//! The Back button and gesture of an Android phone. winit reports it as a key the game does
//! not know, so it is turned into Escape before anything reads the keyboard: it closes a
//! screen, pauses a stage and resumes from pause exactly as Escape does. On the title with
//! nothing open it sends the app to the background, as Android does for other apps.

use bevy::input::InputSystems;
use bevy::input::keyboard::{Key, KeyboardInput, NativeKeyCode};
use bevy::prelude::*;

use crate::flow::{GameState, Overlay};

/// The key winit sends for Back: no name of its own, only Android's `AKEYCODE_BACK`.
pub const PHONE_BACK_KEY: KeyCode = KeyCode::Unidentified(NativeKeyCode::Android(4));

/// True in the frame the phone's Back was pressed.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PhoneBack(pub bool);

/// Back was pressed where the game has nothing to go back to.
#[derive(Message, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LeaveApp;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<PhoneBack>()
        .add_message::<KeyboardInput>()
        .add_message::<LeaveApp>()
        .add_systems(PreUpdate, back_is_escape.before(InputSystems))
        .add_systems(Update, leave_from_title);
    #[cfg(target_os = "android")]
    app.add_systems(PostUpdate, leave_app);
}

/// Rewrites Back into Escape in the key messages themselves, so every reader sees Escape:
/// the key state, the nickname keyboard and the key remapping.
fn back_is_escape(mut keys: MessageMutator<KeyboardInput>, mut back: ResMut<PhoneBack>) {
    let mut pressed = false;
    for key in keys.read() {
        if key.key_code == PHONE_BACK_KEY {
            key.key_code = KeyCode::Escape;
            key.logical_key = Key::Escape;
            pressed |= key.state.is_pressed();
        }
    }
    back.set_if_neq(PhoneBack(pressed));
}

/// The states are still those the frame began with here, so a Back that closes a screen
/// over the title does not also leave.
fn leave_from_title(
    back: Res<PhoneBack>,
    state: Option<Res<State<GameState>>>,
    overlay: Option<Res<State<Overlay>>>,
    mut leave: MessageWriter<LeaveApp>,
) {
    let on_title = state.is_some_and(|s| *s.get() == GameState::Title);
    if back.0 && on_title && overlay.is_none_or(|o| *o.get() == Overlay::None) {
        leave.write(LeaveApp);
    }
}

/// `Activity.moveTaskToBack(true)`: the game stays as it is, ready to come back to.
/// Finishing the activity instead would end it while this process and its event loop live on.
#[cfg(target_os = "android")]
fn leave_app(mut leave: MessageReader<LeaveApp>) {
    if leave.read().count() == 0 {
        return;
    }
    if let Err(err) = move_to_back() {
        warn!("Back could not leave the app: {err}");
    }
}

#[cfg(target_os = "android")]
fn move_to_back() -> Result<(), String> {
    use jni::JavaVM;
    use jni::objects::{JObject, JValue};

    let app = bevy::android::ANDROID_APP
        .get()
        .ok_or_else(|| "no Android app".to_owned())?;
    // SAFETY: android-activity hands out the live VM, which outlives the app's threads.
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) }.map_err(|e| e.to_string())?;
    let mut env = vm.attach_current_thread().map_err(|e| e.to_string())?;
    let moved = env.with_local_frame(4, |env| -> jni::errors::Result<()> {
        // SAFETY: a global reference to the activity, valid while the game runs.
        let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
        env.call_method(&activity, "moveTaskToBack", "(Z)Z", &[JValue::Bool(1)])?;
        Ok(())
    });
    if moved.is_err() {
        // A pending Java exception would break the next JNI call on this thread.
        let _ = env.exception_clear();
    }
    moved.map_err(|e| e.to_string())
}

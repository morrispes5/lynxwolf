//! Android's audio focus, through JNI. With it the player's own music pauses while the game
//! plays its own; without it theirs may go on. One thread of its own talks to Java, so a
//! frame never waits for it. No listener can be made without Java code, so the game does
//! not hear of focus taken from it; Android lowers its volume itself where it should.

use std::sync::mpsc::{self, Receiver, Sender};

use bevy::log::warn;
use jni::objects::{JObject, JValue};
use jni::{JNIEnv, JavaVM};

/// `AudioManager.STREAM_MUSIC`.
const STREAM_MUSIC: i32 = 3;
/// `AudioManager.AUDIOFOCUS_GAIN_TRANSIENT`: the player's own music pauses and goes on by
/// itself when they leave the game. With the lasting `AUDIOFOCUS_GAIN` it would stop for good.
const GAIN_FOR_NOW: i32 = 2;
/// `AudioManager.AUDIOFOCUS_REQUEST_GRANTED`.
const GRANTED: i32 = 1;

/// Starts the focus thread. Send it true to ask for focus, false to give it back.
pub(super) fn start() -> Sender<bool> {
    let (send, receive) = mpsc::channel();
    let spawned = std::thread::Builder::new()
        .name("focus".to_owned())
        .spawn(move || {
            if let Err(err) = run(&receive) {
                warn!("no audio focus: {err}");
            }
        });
    // A failed spawn drops the receiving end, so sends are simply refused from now on.
    if let Err(err) = spawned {
        warn!("no audio focus: {err}");
    }
    send
}

fn run(wishes: &Receiver<bool>) -> Result<(), String> {
    let context = ndk_context::android_context();
    // SAFETY: android-activity sets the context from the live VM before the game starts,
    // and the VM outlives every thread of the app.
    let vm = unsafe { JavaVM::from_raw(context.vm().cast()) }.map_err(|e| e.to_string())?;
    let mut env = vm.attach_current_thread().map_err(|e| e.to_string())?;
    // One `AudioManager` for both calls: Android tells a request without a listener apart
    // by the manager that made it.
    let found = env.with_local_frame(8, |env| {
        // SAFETY: the context is a global reference that lives as long as the app.
        let context = unsafe { JObject::from_raw(context.context().cast()) };
        let name = env.new_string("audio")?;
        let manager = env
            .call_method(
                &context,
                "getSystemService",
                "(Ljava/lang/String;)Ljava/lang/Object;",
                &[JValue::Object(&name)],
            )?
            .l()?;
        env.new_global_ref(&manager)
    });
    let manager = match found {
        Ok(manager) if !manager.is_null() => manager,
        other => {
            // A pending Java exception would break the next JNI call on this thread.
            let _ = env.exception_clear();
            return Err(format!("no audio service: {:?}", other.err()));
        }
    };
    let mut complained = false;
    for wanted in wishes {
        let done = env.with_local_frame(8, |env| {
            if wanted {
                request(env, manager.as_obj())
            } else {
                abandon(env, manager.as_obj())
            }
        });
        if done.is_err() {
            let _ = env.exception_clear();
        }
        // Refused during a phone call, for one. The next change asks again.
        if !matches!(done, Ok(GRANTED)) && !complained {
            warn!("audio focus: {done:?}");
            complained = true;
        }
    }
    Ok(())
}

/// The deprecated form is used: it needs no request object and still works.
fn request(env: &mut JNIEnv, manager: &JObject) -> jni::errors::Result<i32> {
    env.call_method(
        manager,
        "requestAudioFocus",
        "(Landroid/media/AudioManager$OnAudioFocusChangeListener;II)I",
        &[
            JValue::Object(&JObject::null()),
            JValue::Int(STREAM_MUSIC),
            JValue::Int(GAIN_FOR_NOW),
        ],
    )?
    .i()
}

fn abandon(env: &mut JNIEnv, manager: &JObject) -> jni::errors::Result<i32> {
    env.call_method(
        manager,
        "abandonAudioFocus",
        "(Landroid/media/AudioManager$OnAudioFocusChangeListener;)I",
        &[JValue::Object(&JObject::null())],
    )?
    .i()
}

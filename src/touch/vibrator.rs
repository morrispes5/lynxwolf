//! The phone's vibrator in the Android app, through JNI. One thread of its own talks to
//! Java, so a frame never waits for it. A phone with no vibrator, or a JNI error, is logged
//! once; the thread then ends and later buzzes are dropped.

use std::sync::mpsc::{self, Receiver, Sender};

use bevy::log::warn;
use jni::JavaVM;
use jni::objects::{JObject, JValue};

/// `VibrationEffect.DEFAULT_AMPLITUDE`: the phone's own strength.
const DEFAULT_AMPLITUDE: i32 = -1;

/// Starts the vibrator thread and returns where to send buzz lengths, in ms.
pub(super) fn start() -> Sender<u32> {
    let (send, receive) = mpsc::channel();
    let spawned = std::thread::Builder::new()
        .name("buzz".to_owned())
        .spawn(move || {
            if let Err(err) = run(&receive) {
                warn!("vibration is off: {err}");
            }
        });
    // A failed spawn drops the receiving end, so sends are simply refused from now on.
    if let Err(err) = spawned {
        warn!("vibration is off: {err}");
    }
    send
}

fn run(buzzes: &Receiver<u32>) -> Result<(), String> {
    let context = ndk_context::android_context();
    // SAFETY: android-activity sets the context from the live VM before the game starts,
    // and the VM outlives every thread of the app.
    let vm = unsafe { JavaVM::from_raw(context.vm().cast()) }.map_err(|e| e.to_string())?;
    let mut env = vm.attach_current_thread().map_err(|e| e.to_string())?;
    // `vibrator` is deprecated from API 31 in favor of `vibrator_manager`, but it still
    // answers with the default vibrator and is the one name that works from API 26 up.
    let found = env.with_local_frame(8, |env| {
        // SAFETY: the context is a global reference that lives as long as the app.
        let context = unsafe { JObject::from_raw(context.context().cast()) };
        let name = env.new_string("vibrator")?;
        let vibrator = env
            .call_method(
                &context,
                "getSystemService",
                "(Ljava/lang/String;)Ljava/lang/Object;",
                &[JValue::Object(&name)],
            )?
            .l()?;
        if vibrator.is_null() || !env.call_method(&vibrator, "hasVibrator", "()Z", &[])?.z()? {
            return Ok(None);
        }
        env.new_global_ref(&vibrator).map(Some)
    });
    let vibrator = match found {
        Ok(Some(vibrator)) => vibrator,
        Ok(None) => return Err("this phone has no vibrator".to_owned()),
        Err(err) => {
            // A pending Java exception would break the next JNI call on this thread.
            let _ = env.exception_clear();
            return Err(format!("no vibrator service: {err}"));
        }
    };
    for ms in buzzes {
        let buzzed = env.with_local_frame(8, |env| -> jni::errors::Result<()> {
            let effect = env
                .call_static_method(
                    "android/os/VibrationEffect",
                    "createOneShot",
                    "(JI)Landroid/os/VibrationEffect;",
                    &[JValue::Long(ms.into()), JValue::Int(DEFAULT_AMPLITUDE)],
                )?
                .l()?;
            env.call_method(
                &vibrator,
                "vibrate",
                "(Landroid/os/VibrationEffect;)V",
                &[JValue::Object(&effect)],
            )?;
            Ok(())
        });
        if let Err(err) = buzzed {
            let _ = env.exception_clear();
            return Err(format!("the buzz failed: {err}"));
        }
    }
    Ok(())
}

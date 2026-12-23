//! The phone's time zone, from `java.util.TimeZone`. Android updates the default zone of a
//! running app when the player travels or changes it, so it is asked every time; the game
//! asks only now and then (`quests/mod.rs`).

use bevy::log::warn;
use jni::JavaVM;
use jni::objects::JValue;

/// How far local time is ahead of UTC at `utc_ms`, or zero (UTC) if Java cannot say.
pub fn offset_ms(utc_ms: f64) -> f64 {
    match ask(utc_ms as i64) {
        Ok(offset) => f64::from(offset),
        Err(err) => {
            warn!("no time zone, using UTC: {err}");
            0.0
        }
    }
}

fn ask(utc_ms: i64) -> Result<i32, String> {
    let context = ndk_context::android_context();
    // SAFETY: android-activity sets the context from the live VM before the game starts,
    // and the VM outlives every thread of the app.
    let vm = unsafe { JavaVM::from_raw(context.vm().cast()) }.map_err(|e| e.to_string())?;
    let mut env = vm.attach_current_thread().map_err(|e| e.to_string())?;
    let offset = env.with_local_frame(4, |env| -> jni::errors::Result<i32> {
        let zone = env
            .call_static_method(
                "java/util/TimeZone",
                "getDefault",
                "()Ljava/util/TimeZone;",
                &[],
            )?
            .l()?;
        env.call_method(&zone, "getOffset", "(J)I", &[JValue::Long(utc_ms)])?
            .i()
    });
    if offset.is_err() {
        // A pending Java exception would break the next JNI call on this thread.
        let _ = env.exception_clear();
    }
    offset.map_err(|e| e.to_string())
}

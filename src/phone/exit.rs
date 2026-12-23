//! Ends the process when Android destroys the activity. winit ignores the destroy, so the
//! game's thread never stops, while android-activity holds Java's main thread until it has:
//! the process hangs, and opening the app again shows "not responding" or a dead screen.
//!
//! A thread of its own asks Java twice a second. It does not wait for a suspend message
//! from the game, which a hung or half-started game would never send, and reading one flag
//! costs next to nothing beside the game itself.

/// What `Activity.isDestroyed()` said, or why it could not be asked.
pub type Answer = Result<bool, String>;

/// True only for a clear "destroyed". An activity in the background is not, and a failed
/// question says nothing, so neither may end the game.
pub fn ends_process(answer: &Answer) -> bool {
    matches!(answer, Ok(true))
}

/// Starts the thread. If it cannot, the game runs on as before.
#[cfg(target_os = "android")]
pub(super) fn watch() {
    let spawned = std::thread::Builder::new()
        .name("gone".to_owned())
        .spawn(|| {
            if let Err(err) = run() {
                bevy::log::warn!("the app cannot tell when it is closed: {err}");
            }
        });
    if let Err(err) = spawned {
        bevy::log::warn!("the app cannot tell when it is closed: {err}");
    }
}

#[cfg(target_os = "android")]
fn run() -> Result<(), String> {
    use jni::JavaVM;
    use jni::objects::JObject;

    const EVERY: std::time::Duration = std::time::Duration::from_millis(500);

    let app = bevy::android::ANDROID_APP
        .get()
        .ok_or_else(|| "no Android app".to_owned())?;
    // SAFETY: android-activity hands out the live VM, which outlives the app's threads.
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) }.map_err(|e| e.to_string())?;
    let mut env = vm.attach_current_thread().map_err(|e| e.to_string())?;
    // SAFETY: a global reference held by `ANDROID_APP`, a static that is never dropped, so
    // it stays valid after the activity is destroyed.
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
    let mut warned = false;
    loop {
        std::thread::sleep(EVERY);
        let answer = env
            .call_method(&activity, "isDestroyed", "()Z", &[])
            .and_then(|v| v.z())
            .map_err(|e| e.to_string());
        let ended = if ends_process(&answer) {
            end_process(&mut env).map_err(|e| e.to_string())
        } else {
            answer.map(|_| ())
        };
        if let Err(err) = ended {
            // A pending Java exception would break the next JNI call on this thread.
            let _ = env.exception_clear();
            if !warned {
                bevy::log::warn!("could not check or end the closed app: {err}");
                warned = true;
            }
        }
    }
}

/// `Process.killProcess`, Android's own way out: no exit handlers run under the feet of
/// threads that are still drawing or playing, and no crash is reported. The save is already
/// on disk, written in the frame of each change (`save/flush.rs`).
#[cfg(target_os = "android")]
fn end_process(env: &mut jni::JNIEnv) -> jni::errors::Result<()> {
    let process = "android/os/Process";
    let pid = env.call_static_method(process, "myPid", "()I", &[])?.i()?;
    env.call_static_method(process, "killProcess", "(I)V", &[pid.into()])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_destroyed_activity_ends_the_process() {
        assert!(ends_process(&Ok(true)));
        assert!(!ends_process(&Ok(false)), "in the background");
        assert!(!ends_process(&Err("no VM".to_owned())));
    }
}

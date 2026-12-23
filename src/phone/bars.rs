//! Full screen: hides the status and navigation bars (immersive sticky, so a swipe from the
//! edge shows them for a moment). In landscape the navigation bar would otherwise take the
//! side where the jump button is.
//!
//! `View.setSystemUiVisibility` is deprecated from API 30 but still honoured at the target of
//! 34. `WindowInsetsController` starts at API 30 and the app at 26, so it would mean two
//! paths and a version check; one call that works everywhere has less to go wrong.

use bevy::android::ANDROID_APP;
use bevy::android::android_activity::AndroidApp;
use bevy::prelude::*;
use bevy::window::WindowFocused;
use jni::JavaVM;
use jni::objects::{JObject, JValue};

/// `View.SYSTEM_UI_FLAG_*`: hide the navigation and status bars; bring them back only for a
/// moment (immersive sticky); and lay the window out as if they were never there
/// (layout stable, hide navigation, fullscreen), so its size does not change when a swipe
/// shows them.
const FLAGS: i32 = 0x0002 | 0x0004 | 0x1000 | 0x0100 | 0x0200 | 0x0400;

/// Android forgets the flags when another window takes the focus, so set them again.
pub(super) fn hide_on_focus(mut focus: MessageReader<WindowFocused>) {
    if focus.read().any(|f| f.focused) {
        hide();
    }
}

/// Asks Java's main thread, the only one that may touch views, to hide the bars.
pub(super) fn hide() {
    let Some(app) = ANDROID_APP.get() else {
        return;
    };
    let on_main = app.clone();
    app.run_on_java_main_thread(Box::new(move || {
        if let Err(err) = set_flags(&on_main) {
            warn!("the system bars stay: {err}");
        }
    }));
}

fn set_flags(app: &AndroidApp) -> Result<(), String> {
    // SAFETY: android-activity hands out the live VM, which outlives the app's threads.
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) }.map_err(|e| e.to_string())?;
    let mut env = vm.attach_current_thread().map_err(|e| e.to_string())?;
    let set = env.with_local_frame(8, |env| -> jni::errors::Result<()> {
        // SAFETY: a global reference held by the `AndroidApp` borrowed here.
        let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
        let window = env
            .call_method(&activity, "getWindow", "()Landroid/view/Window;", &[])?
            .l()?;
        let view = env
            .call_method(&window, "getDecorView", "()Landroid/view/View;", &[])?
            .l()?;
        env.call_method(
            &view,
            "setSystemUiVisibility",
            "(I)V",
            &[JValue::Int(FLAGS)],
        )?;
        Ok(())
    });
    if set.is_err() {
        // A pending Java exception would break the next JNI call on this thread.
        let _ = env.exception_clear();
    }
    set.map_err(|e| e.to_string())
}

//! Android clipboard access on explicit export or import only, without storage permissions.

use jni::JavaVM;
use jni::objects::{JObject, JString, JValue};

pub(crate) fn export(code: &str) -> Result<&'static str, &'static str> {
    clipboard(Some(code))?;
    Ok("COPIED. PASTE INTO A PRIVATE NOTE NOW")
}

pub(crate) fn import() -> Result<String, &'static str> {
    clipboard(None)?.ok_or("COPY A BACKUP CODE FIRST")
}

fn clipboard(write: Option<&str>) -> Result<Option<String>, &'static str> {
    const FAILED: &str = "CLIPBOARD UNAVAILABLE";
    let app = bevy::android::ANDROID_APP.get().ok_or(FAILED)?;
    // SAFETY: the activity owns the VM and global activity reference for the app lifetime.
    let vm = unsafe { JavaVM::from_raw(app.vm_as_ptr().cast()) }.map_err(|_| FAILED)?;
    let mut env = vm.attach_current_thread().map_err(|_| FAILED)?;
    let result =
        env.with_local_frame(16, |env| -> jni::errors::Result<_> {
            // SAFETY: this borrowed global reference is used only inside this frame.
            let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
            let name = env.new_string("clipboard")?;
            let service = env
                .call_method(
                    &activity,
                    "getSystemService",
                    "(Ljava/lang/String;)Ljava/lang/Object;",
                    &[JValue::Object(&name)],
                )?
                .l()?;
            if let Some(code) = write {
                let label = env.new_string("Lynxwolf backup")?;
                let text = env.new_string(code)?;
                let clip = env.call_static_method("android/content/ClipData","newPlainText",
                "(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Landroid/content/ClipData;",
                &[JValue::Object(&label),JValue::Object(&text)])?.l()?;
                env.call_method(
                    service,
                    "setPrimaryClip",
                    "(Landroid/content/ClipData;)V",
                    &[JValue::Object(&clip)],
                )?;
                return Ok(None);
            }
            let clip = env
                .call_method(
                    service,
                    "getPrimaryClip",
                    "()Landroid/content/ClipData;",
                    &[],
                )?
                .l()?;
            if clip.is_null() || env.call_method(&clip, "getItemCount", "()I", &[])?.i()? != 1 {
                return Ok(None);
            }
            let item = env
                .call_method(
                    clip,
                    "getItemAt",
                    "(I)Landroid/content/ClipData$Item;",
                    &[JValue::Int(0)],
                )?
                .l()?;
            let text = env
                .call_method(item, "getText", "()Ljava/lang/CharSequence;", &[])?
                .l()?;
            if text.is_null()
                || env.call_method(&text, "length", "()I", &[])?.i()?
                    > crate::save::backup::MAX_CODE as i32
            {
                return Ok(None);
            }
            let value = JString::from(
                env.call_method(text, "toString", "()Ljava/lang/String;", &[])?
                    .l()?,
            );
            Ok(Some(env.get_string(&value)?.into()))
        });
    if result.is_err() {
        let _ = env.exception_clear();
    }
    result.map_err(|_| FAILED)
}

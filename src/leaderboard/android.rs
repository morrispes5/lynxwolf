//! HTTP for the Android app (M7): Android's own `java.net.HttpURLConnection` through JNI.
//! No TLS stack of our own goes into the APK, and nothing here needs the NDK's C compiler.
//! Each call runs on its own thread, attached to the Java VM for as long as it runs.

use jni::JNIEnv;
use jni::JavaVM;
use jni::objects::{JObject, JValue};

use super::net::UNREACHABLE;

/// Connect and read timeouts, in ms. A phone on a weak signal should give up and say so
/// rather than leave the board on "loading" for minutes.
const TIMEOUT_MS: i32 = 10_000;
/// Answers are a few KB; anything bigger is not the board.
const MAX_ANSWER: usize = 64 * 1024;

/// One HTTP call. `Err` only when no answer came back; an HTTP error is an `Ok` status,
/// as for the browser's `fetch`.
pub fn call(
    method: &str,
    url: &str,
    body: Option<&str>,
    fresh: bool,
) -> Result<(u16, String), String> {
    let context = ndk_context::android_context();
    // SAFETY: android-activity sets the context from the live VM before the game starts,
    // and the VM outlives every thread of the app.
    let vm =
        unsafe { JavaVM::from_raw(context.vm().cast()) }.map_err(|_| UNREACHABLE.to_owned())?;
    let mut env = vm
        .attach_current_thread()
        .map_err(|_| UNREACHABLE.to_owned())?;
    let answer = request(&mut env, method, url, body, fresh);
    if answer.is_err() {
        // A Java exception left pending would break the next JNI call on this thread.
        let _ = env.exception_clear();
    }
    answer.map_err(|_| UNREACHABLE.to_owned())
}

fn request(
    env: &mut JNIEnv,
    method: &str,
    url: &str,
    body: Option<&str>,
    fresh: bool,
) -> jni::errors::Result<(u16, String)> {
    let url = env.new_string(url)?;
    let url = env.new_object(
        "java/net/URL",
        "(Ljava/lang/String;)V",
        &[JValue::Object(&url)],
    )?;
    let conn = env
        .call_method(&url, "openConnection", "()Ljava/net/URLConnection;", &[])?
        .l()?;
    let method = env.new_string(method)?;
    env.call_method(
        &conn,
        "setRequestMethod",
        "(Ljava/lang/String;)V",
        &[JValue::Object(&method)],
    )?;
    for setter in ["setConnectTimeout", "setReadTimeout"] {
        env.call_method(&conn, setter, "(I)V", &[JValue::Int(TIMEOUT_MS)])?;
    }
    if fresh {
        env.call_method(&conn, "setUseCaches", "(Z)V", &[JValue::Bool(0)])?;
    }
    if let Some(body) = body {
        let (key, value) = (
            env.new_string("Content-Type")?,
            env.new_string("application/json")?,
        );
        env.call_method(
            &conn,
            "setRequestProperty",
            "(Ljava/lang/String;Ljava/lang/String;)V",
            &[JValue::Object(&key), JValue::Object(&value)],
        )?;
        env.call_method(&conn, "setDoOutput", "(Z)V", &[JValue::Bool(1)])?;
        let out = env
            .call_method(&conn, "getOutputStream", "()Ljava/io/OutputStream;", &[])?
            .l()?;
        let bytes = env.byte_array_from_slice(body.as_bytes())?;
        env.call_method(&out, "write", "([B)V", &[JValue::Object(&bytes)])?;
        env.call_method(&out, "close", "()V", &[])?;
    }
    let status = env.call_method(&conn, "getResponseCode", "()I", &[])?.i()?;
    // Error answers come on the error stream, which is null when the body is empty.
    let stream_getter = if status >= 400 {
        "getErrorStream"
    } else {
        "getInputStream"
    };
    let stream = env
        .call_method(&conn, stream_getter, "()Ljava/io/InputStream;", &[])?
        .l()?;
    let text = if stream.is_null() {
        String::new()
    } else {
        read_all(env, &stream)?
    };
    env.call_method(&conn, "disconnect", "()V", &[])?;
    Ok((u16::try_from(status).unwrap_or(0), text))
}

/// Reads `stream` to its end (or to [`MAX_ANSWER`]) and closes it.
fn read_all(env: &mut JNIEnv, stream: &JObject) -> jni::errors::Result<String> {
    const CHUNK: usize = 4096;
    let buffer = env.new_byte_array(CHUNK as i32)?;
    let mut chunk = [0i8; CHUNK];
    let mut bytes = Vec::new();
    loop {
        let read = env
            .call_method(stream, "read", "([B)I", &[JValue::Object(&buffer)])?
            .i()?;
        let Ok(read) = usize::try_from(read) else {
            break; // -1: the end of the stream.
        };
        env.get_byte_array_region(&buffer, 0, &mut chunk[..read])?;
        bytes.extend(chunk[..read].iter().map(|&b| b as u8));
        if bytes.len() > MAX_ANSWER {
            break;
        }
    }
    env.call_method(stream, "close", "()V", &[])?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

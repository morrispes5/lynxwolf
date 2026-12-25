//! Explicit player-initiated export and import via the phone clipboard, browser or desktop.

#[cfg(target_os = "android")]
mod android;

#[cfg(target_os = "android")]
pub(crate) use android::{export, import};

#[cfg(target_arch = "wasm32")]
pub(crate) fn export(code: &str) -> Result<&'static str, &'static str> {
    web_sys::window()
        .and_then(|w| {
            w.prompt_with_message_and_default(
                "Copy this private backup code and save it in a note. Then choose OK.",
                code,
            )
            .ok()
            .flatten()
        })
        .ok_or("EXPORT CANCELLED")?;
    Ok("KEEP THE CODE IN A PRIVATE NOTE")
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn import() -> Result<String, &'static str> {
    web_sys::window()
        .and_then(|w| {
            w.prompt_with_message("Paste your Lynxwolf backup code to review it.")
                .ok()
                .flatten()
        })
        .ok_or("IMPORT CANCELLED")
}

#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
const FILE: &str = "lynxwolf-backup.txt";

#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
pub(crate) fn export(code: &str) -> Result<&'static str, &'static str> {
    const TMP: &str = "lynxwolf-backup.txt.tmp";
    std::fs::write(TMP, code)
        .and_then(|()| std::fs::rename(TMP, FILE))
        .map_err(|_| "CANNOT WRITE BACKUP FILE")?;
    Ok("SAVED LYNXWOLF-BACKUP.TXT")
}

#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
pub(crate) fn import() -> Result<String, &'static str> {
    use std::io::Read;
    let mut text = String::new();
    std::fs::File::open(FILE)
        .and_then(|f| {
            f.take((super::backup::MAX_CODE + 1) as u64)
                .read_to_string(&mut text)
        })
        .map_err(|_| "CANNOT READ LYNXWOLF-BACKUP.TXT")?;
    Ok(text)
}

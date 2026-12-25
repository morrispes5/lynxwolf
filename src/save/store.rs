//! Where the save JSON lives: browser localStorage, a native file, or memory (tests).

use std::fmt;

use bevy::prelude::Resource;

#[cfg(target_arch = "wasm32")]
use super::SAVE_KEY;

/// Native save file name: in the working directory on a desktop (ignored by git), in the
/// app's data folder on Android.
#[cfg(not(target_arch = "wasm32"))]
pub const SAVE_FILE: &str = "lynxwolf.save.json";

/// Why a save could not be read, written, or understood.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveError {
    /// The storage itself failed or is blocked (private browsing, permissions).
    Storage(String),
    /// The JSON is broken or does not match the save format.
    Format(String),
    /// A save version this build does not know (for example, from a newer build).
    Version(u32),
}

impl fmt::Display for SaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Storage(msg) => write!(f, "storage unavailable: {msg}"),
            Self::Format(msg) => write!(f, "save format: {msg}"),
            Self::Version(v) => write!(f, "unknown save version {v}"),
        }
    }
}

impl std::error::Error for SaveError {}

/// Where the browser keeps a save this build could not read (`aside.rs`).
#[cfg(target_arch = "wasm32")]
const ASIDE_KEY: &str = "lynxwolf.save.unread";

/// The save slot. One JSON string per game.
#[derive(Resource, Clone, Debug, PartialEq, Eq)]
pub enum SaveStore {
    /// Lives only as long as the app. Holds the last written JSON.
    Memory(Option<String>),
    /// `window.localStorage`, key `SAVE_KEY`.
    #[cfg(target_arch = "wasm32")]
    Browser,
    #[cfg(target_arch = "wasm32")]
    BrowserPrevious,
    /// A JSON file on disk.
    #[cfg(not(target_arch = "wasm32"))]
    File(std::path::PathBuf),
}

impl SaveStore {
    /// localStorage in the browser, `SAVE_FILE` natively (the app's folder on Android).
    pub fn platform_default() -> Self {
        #[cfg(target_arch = "wasm32")]
        {
            Self::Browser
        }
        #[cfg(target_os = "android")]
        {
            // An app may only write in its own data folder; the working directory is `/`.
            let dir = bevy::android::ANDROID_APP
                .get()
                .and_then(|app| app.internal_data_path());
            match dir {
                Some(dir) => Self::File(dir.join(SAVE_FILE)),
                None => {
                    bevy::log::warn!("no app data folder: progress is kept until the app closes");
                    Self::Memory(None)
                }
            }
        }
        #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
        {
            Self::File(SAVE_FILE.into())
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn browser_key(&self) -> &'static str {
        if matches!(self, Self::BrowserPrevious) {
            "lynxwolf.save.previous"
        } else {
            SAVE_KEY
        }
    }

    /// The undo slot is distinct from the unreadable-save rescue copy.
    pub(super) fn previous(&self) -> Self {
        match self {
            Self::Memory(_) => Self::Memory(None),
            #[cfg(target_arch = "wasm32")]
            Self::Browser | Self::BrowserPrevious => Self::BrowserPrevious,
            #[cfg(not(target_arch = "wasm32"))]
            Self::File(path) => Self::File(path.with_extension("previous.json")),
        }
    }

    /// The stored JSON, or `None` when nothing was saved yet.
    pub fn read(&self) -> Result<Option<String>, SaveError> {
        match self {
            Self::Memory(text) => Ok(text.clone()),
            #[cfg(target_arch = "wasm32")]
            Self::Browser | Self::BrowserPrevious => local_storage()?
                .get_item(self.browser_key())
                .map_err(|e| SaveError::Storage(format!("{e:?}"))),
            #[cfg(not(target_arch = "wasm32"))]
            Self::File(path) => match std::fs::read_to_string(path) {
                Ok(text) => Ok(Some(text)),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
                Err(e) => Err(SaveError::Storage(e.to_string())),
            },
        }
    }

    /// Replaces the stored JSON.
    pub fn write(&mut self, json: &str) -> Result<(), SaveError> {
        match self {
            Self::Memory(text) => {
                *text = Some(json.to_owned());
                Ok(())
            }
            #[cfg(target_arch = "wasm32")]
            Self::Browser | Self::BrowserPrevious => local_storage()?
                .set_item(self.browser_key(), json)
                .map_err(|e| SaveError::Storage(format!("{e:?}"))),
            #[cfg(not(target_arch = "wasm32"))]
            Self::File(path) => {
                // Write a temp file and rename it, so a crash mid-write cannot leave half
                // a save behind (that would reset the player's progress).
                let tmp = path.with_extension("json.tmp");
                std::fs::write(&tmp, json)
                    .and_then(|()| std::fs::rename(&tmp, path))
                    .map_err(|e| SaveError::Storage(e.to_string()))
            }
        }
    }

    /// Copies the stored save, whatever is in it, next to its slot. In memory there is
    /// nothing to protect.
    pub(super) fn set_aside(&self) -> Result<(), SaveError> {
        match self {
            Self::Memory(_) => Ok(()),
            #[cfg(target_arch = "wasm32")]
            Self::Browser | Self::BrowserPrevious => match self.read()? {
                Some(text) => local_storage()?
                    .set_item(ASIDE_KEY, &text)
                    .map_err(|e| SaveError::Storage(format!("{e:?}"))),
                None => Ok(()),
            },
            #[cfg(not(target_arch = "wasm32"))]
            Self::File(path) => std::fs::copy(path, path.with_extension("json.unread"))
                .map(|_| ())
                .map_err(|e| SaveError::Storage(e.to_string())),
        }
    }

    /// The copy made by [`Self::set_aside`], if there is one.
    pub(super) fn read_aside(&self) -> Option<String> {
        match self {
            Self::Memory(_) => None,
            #[cfg(target_arch = "wasm32")]
            Self::Browser | Self::BrowserPrevious => {
                local_storage().ok()?.get_item(ASIDE_KEY).ok()?
            }
            #[cfg(not(target_arch = "wasm32"))]
            Self::File(path) => std::fs::read_to_string(path.with_extension("json.unread")).ok(),
        }
    }
}

/// `window.localStorage`. Each step can fail: no window (worker), storage disabled, or
/// the browser throwing a security error in private mode.
#[cfg(target_arch = "wasm32")]
fn local_storage() -> Result<web_sys::Storage, SaveError> {
    let window = web_sys::window().ok_or_else(|| SaveError::Storage("no window".into()))?;
    window
        .local_storage()
        .map_err(|e| SaveError::Storage(format!("{e:?}")))?
        .ok_or_else(|| SaveError::Storage("localStorage disabled".into()))
}

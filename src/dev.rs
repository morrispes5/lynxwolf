//! Developer shortcuts (`Tab` skips to the next level file, ignoring locks) and the frame
//! rate readout.
//!
//! Players can not skip stages, so the shortcuts are off in release builds. They are on in
//! debug builds (`cargo run`, `trunk serve`, tests), and on the web when the page address
//! has `?playtest`, so a playtester on the preview deploy can move past a stuck stage.
//!
//! `?fps` in the page address shows the frame rate in a corner (M7: measuring on a phone).
//! `?debug` shows a page panel (`index.html`) and `?direct` draws the game straight to the
//! window, the way it was drawn before the canvas (`camera::screen`), to compare on a phone.

use bevy::prelude::*;

/// Whether developer shortcuts work in this run.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct DevShortcuts(pub bool);

impl Default for DevShortcuts {
    fn default() -> Self {
        Self(cfg!(debug_assertions) || page_asks_for_playtest())
    }
}

/// Whether the frame rate readout is on (`?fps`).
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShowFps(pub bool);

impl Default for ShowFps {
    fn default() -> Self {
        Self(page_has_flag("fps"))
    }
}

/// True when a query string (`?a&b=1`) has a bare `playtest` flag or `playtest=1`.
pub fn query_has_playtest(query: &str) -> bool {
    query_has_flag(query, "playtest")
}

/// True when a query string has a bare `flag` or `flag=1`.
pub fn query_has_flag(query: &str, flag: &str) -> bool {
    query
        .trim_start_matches('?')
        .split('&')
        .any(|part| part == flag || part.strip_prefix(flag) == Some("=1"))
}

fn page_asks_for_playtest() -> bool {
    page_has_flag("playtest")
}

/// True when the page address has a bare `flag` or `flag=1` (always false off the web).
#[cfg(target_arch = "wasm32")]
pub fn page_has_flag(flag: &str) -> bool {
    web_sys::window()
        .and_then(|w| w.location().search().ok())
        .is_some_and(|q| query_has_flag(&q, flag))
}

/// True when the page address has a bare `flag` or `flag=1` (always false off the web).
#[cfg(not(target_arch = "wasm32"))]
pub fn page_has_flag(_flag: &str) -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn playtest_flag_is_read_from_the_query() {
        assert!(query_has_playtest("?playtest"));
        assert!(query_has_playtest("?x=2&playtest=1"));
        assert!(!query_has_playtest("?playtesting"));
        assert!(!query_has_playtest(""));
        assert!(query_has_flag("?playtest&fps", "fps"));
        assert!(!query_has_flag("?fpsx", "fps"));
    }

    #[test]
    fn debug_builds_have_shortcuts() {
        assert_eq!(DevShortcuts::default().0, cfg!(debug_assertions));
    }
}

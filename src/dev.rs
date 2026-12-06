//! Developer shortcuts (`Tab` skips to the next level file, ignoring locks).
//!
//! Players can not skip stages, so the shortcuts are off in release builds. They are on in
//! debug builds (`cargo run`, `trunk serve`, tests), and on the web when the page address
//! has `?playtest`, so a playtester on the preview deploy can move past a stuck stage.

use bevy::prelude::*;

/// Whether developer shortcuts work in this run.
#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub struct DevShortcuts(pub bool);

impl Default for DevShortcuts {
    fn default() -> Self {
        Self(cfg!(debug_assertions) || page_asks_for_playtest())
    }
}

/// True when a query string (`?a&b=1`) has a bare `playtest` flag or `playtest=1`.
pub fn query_has_playtest(query: &str) -> bool {
    query
        .trim_start_matches('?')
        .split('&')
        .any(|part| part == "playtest" || part == "playtest=1")
}

#[cfg(target_arch = "wasm32")]
fn page_asks_for_playtest() -> bool {
    web_sys::window()
        .and_then(|w| w.location().search().ok())
        .is_some_and(|q| query_has_playtest(&q))
}

#[cfg(not(target_arch = "wasm32"))]
fn page_asks_for_playtest() -> bool {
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
    }

    #[test]
    fn debug_builds_have_shortcuts() {
        assert_eq!(DevShortcuts::default().0, cfg!(debug_assertions));
    }
}

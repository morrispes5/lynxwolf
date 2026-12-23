//! What `index.html` must do for the browser build, read as text: no test has a browser.

const PAGE: &str = include_str!("../index.html");

/// Browsers start sound only from inside a real interaction, and for a finger that is the
/// release, not the press (the HTML standard's activation events).
#[test]
fn sound_is_resumed_from_key_mouse_and_finger_release() {
    let (before, _) = PAGE.split_once("audio.resume();").expect("the resume");
    let (_, list) = before.rsplit_once("for (const type of [").expect("events");
    let (list, _) = list.split_once(']').expect("the list ends");
    for event in ["keydown", "pointerdown", "pointerup", "touchend"] {
        assert!(list.contains(&format!("\"{event}\"")), "{event}: {list}");
    }
}

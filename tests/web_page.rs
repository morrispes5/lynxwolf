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

/// A tab that another tab has overtaken loads again: it listens for the key the game saves
/// under.
#[test]
fn a_second_tab_is_noticed_by_the_save_key() {
    let (_, after) = PAGE
        .split_once("addEventListener(\"storage\"")
        .expect("the storage event");
    let key = format!("e.key === \"{}\"", lynxwolf::save::SAVE_KEY);
    assert!(after.contains(&key), "{key}");
}

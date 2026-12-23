//! What a key means while a nickname is typed on the board screen (`board.rs`), from the
//! keyboard or the screen keyboard.

use bevy::input::keyboard::Key;
use bevy::prelude::*;

use super::hits::KeyCap;

/// The character the key in this place types on a US layout, if any.
fn key_char(key: KeyCode) -> Option<char> {
    const LETTERS: [KeyCode; 26] = [
        KeyCode::KeyA,
        KeyCode::KeyB,
        KeyCode::KeyC,
        KeyCode::KeyD,
        KeyCode::KeyE,
        KeyCode::KeyF,
        KeyCode::KeyG,
        KeyCode::KeyH,
        KeyCode::KeyI,
        KeyCode::KeyJ,
        KeyCode::KeyK,
        KeyCode::KeyL,
        KeyCode::KeyM,
        KeyCode::KeyN,
        KeyCode::KeyO,
        KeyCode::KeyP,
        KeyCode::KeyQ,
        KeyCode::KeyR,
        KeyCode::KeyS,
        KeyCode::KeyT,
        KeyCode::KeyU,
        KeyCode::KeyV,
        KeyCode::KeyW,
        KeyCode::KeyX,
        KeyCode::KeyY,
        KeyCode::KeyZ,
    ];
    const DIGITS: [(KeyCode, KeyCode); 10] = [
        (KeyCode::Digit0, KeyCode::Numpad0),
        (KeyCode::Digit1, KeyCode::Numpad1),
        (KeyCode::Digit2, KeyCode::Numpad2),
        (KeyCode::Digit3, KeyCode::Numpad3),
        (KeyCode::Digit4, KeyCode::Numpad4),
        (KeyCode::Digit5, KeyCode::Numpad5),
        (KeyCode::Digit6, KeyCode::Numpad6),
        (KeyCode::Digit7, KeyCode::Numpad7),
        (KeyCode::Digit8, KeyCode::Numpad8),
        (KeyCode::Digit9, KeyCode::Numpad9),
    ];
    if let Some(i) = LETTERS.iter().position(|&k| k == key) {
        return char::from_u32('A' as u32 + i as u32);
    }
    if let Some(i) = DIGITS.iter().position(|&(a, b)| a == key || b == key) {
        return char::from_digit(i as u32, 10);
    }
    matches!(key, KeyCode::Minus | KeyCode::NumpadSubtract).then_some('-')
}

/// The character a key types into a nickname, if any. The letter printed on the key
/// (`logical`) wins over its place, so `A` types `A` on a French keyboard too. The place
/// still serves the digit row, which is shifted on some layouts, and layouts without
/// Latin letters.
fn typed_char(key: KeyCode, logical: &Key) -> Option<char> {
    let printed = match logical {
        Key::Character(text) => {
            let mut chars = text.chars();
            chars.next().filter(|_| chars.next().is_none())
        }
        _ => None,
    };
    match printed {
        Some(c) if c.is_ascii_alphanumeric() || c == '-' => Some(c.to_ascii_uppercase()),
        // A Latin layout that has punctuation where a US keyboard has a letter types no letter.
        Some(c) if c.is_ascii() => key_char(key).filter(|c| !c.is_ascii_alphabetic()),
        _ => key_char(key),
    }
}

/// One key typed into the nickname.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Typed {
    Char(char),
    Delete,
    Send,
    Cancel,
}

impl Typed {
    pub(super) fn from_key(key: KeyCode, logical: &Key) -> Option<Self> {
        match key {
            KeyCode::Escape => Some(Typed::Cancel),
            KeyCode::Backspace => Some(Typed::Delete),
            KeyCode::Enter | KeyCode::NumpadEnter => Some(Typed::Send),
            other => typed_char(other, logical).map(Typed::Char),
        }
    }

    pub(super) fn from_cap(cap: KeyCap) -> Self {
        match cap {
            KeyCap::Char(c) => Typed::Char(c),
            KeyCap::Delete => Typed::Delete,
            KeyCap::Done => Typed::Send,
            KeyCap::Cancel => Typed::Cancel,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_type_capitals_digits_and_a_dash() {
        assert_eq!(key_char(KeyCode::KeyA), Some('A'));
        assert_eq!(key_char(KeyCode::KeyZ), Some('Z'));
        assert_eq!(key_char(KeyCode::Digit7), Some('7'));
        assert_eq!(key_char(KeyCode::Numpad0), Some('0'));
        assert_eq!(key_char(KeyCode::Minus), Some('-'));
        assert_eq!(key_char(KeyCode::Space), None);
        assert_eq!(key_char(KeyCode::Enter), None);
    }

    /// The key in US place `code` that prints `text` on the player's layout.
    fn printed(code: KeyCode, text: &str) -> Option<char> {
        typed_char(code, &Key::Character(text.into()))
    }

    #[test]
    fn the_printed_letter_counts_not_the_place() {
        // French: A and Q change places, M sits right of L, a comma where US has M.
        assert_eq!(printed(KeyCode::KeyQ, "a"), Some('A'));
        assert_eq!(printed(KeyCode::Semicolon, "m"), Some('M'));
        assert_eq!(printed(KeyCode::KeyM, ","), None);
        // German: Z and Y change places.
        assert_eq!(printed(KeyCode::KeyY, "z"), Some('Z'));
        // Digit row unshifted on French, or shifted on US: the place still says the digit.
        assert_eq!(printed(KeyCode::Digit1, "&"), Some('1'));
        assert_eq!(printed(KeyCode::Digit2, "\u{e9}"), Some('2'));
        assert_eq!(printed(KeyCode::Digit1, "!"), Some('1'));
        // A Cyrillic layout still types Latin letters by place.
        assert_eq!(printed(KeyCode::KeyF, "\u{430}"), Some('F'));
    }
}

//! Tests for the bitmap font.

use super::*;

const WHITE: [u8; 4] = [255; 4];
const BLACK: [u8; 4] = [0, 0, 0, 255];
const CLEAR: [u8; 4] = [0; 4];

fn plain(scale: u32) -> TextStyle {
    TextStyle {
        scale,
        color: WHITE,
        shadow: None,
    }
}

#[test]
fn width_counts_glyphs_and_gaps() {
    assert_eq!(text_width(""), 0);
    assert_eq!(text_width("A"), 3);
    assert_eq!(text_width("AB"), 7);
    assert_eq!(text_width("M1"), 5 + 1 + 3);
    assert_eq!(text_width(&SKULL.to_string()), 5);
}

#[test]
fn lowercase_and_unknown_characters_fall_back() {
    assert_eq!(glyph('a'), glyph('A'));
    assert_eq!(glyph('~'), glyph('?'));
}

#[test]
fn glyph_rows_fit_their_width() {
    let all = "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789 .,!:'-/?";
    for c in all.chars().chain(ICONS) {
        let g = glyph(c);
        for row in g.rows {
            assert!(u32::from(row) < 1 << g.width, "{c:?} row too wide");
        }
    }
}

const ICONS: [char; 7] = [
    SKULL,
    LOCK,
    ARROW_LEFT,
    ARROW_RIGHT,
    ARROW_UP,
    STICK,
    BUTTON,
];

#[test]
fn the_font_knows_which_glyphs_it_has() {
    for c in "ABCDEFGHIJKLMNOPQRSTUVWXYZabc0123456789 .,!:'-/?"
        .chars()
        .chain(ICONS)
    {
        assert!(has_glyph(c), "{c:?}");
    }
    for c in ['~', '(', '"', '\u{e9}', '\u{2193}'] {
        assert!(!has_glyph(c), "{c:?}");
    }
    assert_eq!(text_width(&ARROW_LEFT.to_string()), 5);
}

#[test]
fn draws_the_letter_i() {
    let bmp = rasterize("I", plain(1));
    // 3x5 padded to even: 4x6.
    assert_eq!((bmp.width, bmp.height), (4, 6));
    // Top bar is full, the stem is only in the middle column.
    for x in 0..3 {
        assert_eq!(bmp.pixel(x, 0), Some(WHITE));
    }
    assert_eq!(bmp.pixel(0, 2), Some(CLEAR));
    assert_eq!(bmp.pixel(1, 2), Some(WHITE));
    // Padding stays transparent.
    assert_eq!(bmp.pixel(3, 0), Some(CLEAR));
    assert_eq!(bmp.pixel(4, 0), None);
}

#[test]
fn scale_makes_blocks() {
    let bmp = rasterize(".", plain(2));
    // The dot is the bottom-left font pixel: a 2x2 block at (0, 8).
    assert_eq!(bmp.pixel(0, 8), Some(WHITE));
    assert_eq!(bmp.pixel(1, 9), Some(WHITE));
    assert_eq!(bmp.pixel(0, 7), Some(CLEAR));
}

#[test]
fn shadow_sits_under_and_behind_the_letters() {
    let style = TextStyle {
        scale: 1,
        color: WHITE,
        shadow: Some(BLACK),
    };
    let bmp = rasterize(".", style);
    assert_eq!(bmp.pixel(0, 4), Some(WHITE));
    assert_eq!(bmp.pixel(1, 5), Some(BLACK));
    // Where shadow and letter overlap, the letter wins.
    let bmp = rasterize("I", style);
    assert_eq!(bmp.pixel(1, 1), Some(WHITE));
    assert_eq!(bmp.pixel(3, 1), Some(BLACK));
}

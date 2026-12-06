//! Tiny original 3x5 bitmap font, rasterized on the CPU into RGBA pixels.
//!
//! We draw text ourselves instead of pulling in `bevy_ui` + `bevy_text`: the font is a few
//! hundred bytes, it is pixel-perfect at the 480x270 play area by construction, and there is
//! no third-party font license to track.

/// Height of every glyph in font pixels.
pub const GLYPH_HEIGHT: u32 = 5;
/// Empty columns between two glyphs.
const LETTER_SPACING: u32 = 1;

/// The skull icon for the death counter. Any text can use it; it is drawn 5 px wide.
pub const SKULL: char = '\u{2620}';

/// A padlock, for locked stages. Drawn 5 px wide.
pub const LOCK: char = '\u{1F512}';

/// One glyph: its width in font pixels and five rows, top first. In each row the
/// leftmost pixel is the highest of the `width` low bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Glyph {
    pub width: u32,
    pub rows: [u8; 5],
}

const fn g3(rows: [u8; 5]) -> Glyph {
    Glyph { width: 3, rows }
}

/// Looks up a glyph. Lowercase letters use the uppercase shape; unknown characters
/// become `?` so a typo in a stage name shows up instead of vanishing.
pub fn glyph(c: char) -> Glyph {
    match c.to_ascii_uppercase() {
        'A' => g3([0b010, 0b101, 0b111, 0b101, 0b101]),
        'B' => g3([0b110, 0b101, 0b110, 0b101, 0b110]),
        'C' => g3([0b011, 0b100, 0b100, 0b100, 0b011]),
        'D' => g3([0b110, 0b101, 0b101, 0b101, 0b110]),
        'E' => g3([0b111, 0b100, 0b110, 0b100, 0b111]),
        'F' => g3([0b111, 0b100, 0b110, 0b100, 0b100]),
        'G' => g3([0b011, 0b100, 0b101, 0b101, 0b011]),
        'H' => g3([0b101, 0b101, 0b111, 0b101, 0b101]),
        'I' => g3([0b111, 0b010, 0b010, 0b010, 0b111]),
        'J' => g3([0b001, 0b001, 0b001, 0b101, 0b010]),
        'K' => g3([0b101, 0b101, 0b110, 0b101, 0b101]),
        'L' => g3([0b100, 0b100, 0b100, 0b100, 0b111]),
        'M' => Glyph {
            width: 5,
            rows: [0b10001, 0b11011, 0b10101, 0b10001, 0b10001],
        },
        'N' => Glyph {
            width: 4,
            rows: [0b1001, 0b1101, 0b1011, 0b1001, 0b1001],
        },
        'O' => g3([0b010, 0b101, 0b101, 0b101, 0b010]),
        'P' => g3([0b110, 0b101, 0b110, 0b100, 0b100]),
        'Q' => g3([0b010, 0b101, 0b101, 0b110, 0b011]),
        'R' => g3([0b110, 0b101, 0b110, 0b101, 0b101]),
        'S' => g3([0b011, 0b100, 0b010, 0b001, 0b110]),
        'T' => g3([0b111, 0b010, 0b010, 0b010, 0b010]),
        'U' => g3([0b101, 0b101, 0b101, 0b101, 0b111]),
        'V' => g3([0b101, 0b101, 0b101, 0b101, 0b010]),
        'W' => Glyph {
            width: 5,
            rows: [0b10001, 0b10001, 0b10101, 0b11011, 0b10001],
        },
        'X' => g3([0b101, 0b101, 0b010, 0b101, 0b101]),
        'Y' => g3([0b101, 0b101, 0b010, 0b010, 0b010]),
        'Z' => g3([0b111, 0b001, 0b010, 0b100, 0b111]),
        '0' => g3([0b111, 0b101, 0b101, 0b101, 0b111]),
        '1' => g3([0b010, 0b110, 0b010, 0b010, 0b111]),
        '2' => g3([0b110, 0b001, 0b010, 0b100, 0b111]),
        '3' => g3([0b110, 0b001, 0b010, 0b001, 0b110]),
        '4' => g3([0b101, 0b101, 0b111, 0b001, 0b001]),
        '5' => g3([0b111, 0b100, 0b110, 0b001, 0b110]),
        '6' => g3([0b011, 0b100, 0b110, 0b101, 0b010]),
        '7' => g3([0b111, 0b001, 0b010, 0b010, 0b010]),
        '8' => g3([0b010, 0b101, 0b010, 0b101, 0b010]),
        '9' => g3([0b010, 0b101, 0b011, 0b001, 0b110]),
        ' ' => g3([0; 5]),
        '.' => Glyph {
            width: 1,
            rows: [0, 0, 0, 0, 1],
        },
        ',' => Glyph {
            width: 2,
            rows: [0, 0, 0, 0b01, 0b10],
        },
        '!' => Glyph {
            width: 1,
            rows: [1, 1, 1, 0, 1],
        },
        ':' => Glyph {
            width: 1,
            rows: [0, 1, 0, 1, 0],
        },
        '\'' => Glyph {
            width: 1,
            rows: [1, 1, 0, 0, 0],
        },
        '-' => g3([0, 0, 0b111, 0, 0]),
        '/' => g3([0b001, 0b001, 0b010, 0b100, 0b100]),
        SKULL => Glyph {
            width: 5,
            rows: [0b01110, 0b10101, 0b11111, 0b01110, 0b01010],
        },
        LOCK => Glyph {
            width: 5,
            rows: [0b01110, 0b10001, 0b11111, 0b11011, 0b11111],
        },
        _ => g3([0b110, 0b001, 0b010, 0b000, 0b010]),
    }
}

/// Width of `text` in font pixels, without scaling or shadow.
pub fn text_width(text: &str) -> u32 {
    let glyphs: u32 = text.chars().map(|c| glyph(c).width).sum();
    let gaps = text.chars().count().saturating_sub(1) as u32 * LETTER_SPACING;
    glyphs + gaps
}

/// How to draw a line of text.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextStyle {
    /// Screen pixels per font pixel (1 or more).
    pub scale: u32,
    /// sRGB color of the letters.
    pub color: [u8; 4],
    /// Drop shadow one font pixel down and right, so text reads on any background.
    pub shadow: Option<[u8; 4]>,
}

/// A rasterized line of text: tightly packed RGBA8 rows, top row first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bitmap {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl Bitmap {
    /// RGBA of pixel (`x`, `y`), with `y` counted from the top.
    pub fn pixel(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let i = ((y * self.width + x) * 4) as usize;
        let px = self.rgba.get(i..i + 4)?;
        Some([px[0], px[1], px[2], px[3]])
    }
}

/// Draws `text` into a new bitmap.
///
/// Width and height are padded to even numbers. A sprite anchored at its center (or a
/// centered edge) then still starts on a whole pixel, which keeps the text sharp.
pub fn rasterize(text: &str, style: TextStyle) -> Bitmap {
    let scale = style.scale.max(1);
    let shadow = if style.shadow.is_some() { scale } else { 0 };
    let even = |n: u32| n + n % 2;
    let width = even((text_width(text) * scale + shadow).max(1));
    let height = even(GLYPH_HEIGHT * scale + shadow);
    let mut bitmap = Bitmap {
        width,
        height,
        rgba: vec![0; (width * height * 4) as usize],
    };
    if let Some(color) = style.shadow {
        draw(&mut bitmap, text, scale, scale, color);
    }
    draw(&mut bitmap, text, scale, 0, style.color);
    bitmap
}

fn draw(bitmap: &mut Bitmap, text: &str, scale: u32, offset: u32, color: [u8; 4]) {
    let mut pen = 0;
    for c in text.chars() {
        let g = glyph(c);
        for (row, bits) in g.rows.iter().enumerate() {
            for col in 0..g.width {
                if bits >> (g.width - 1 - col) & 1 == 1 {
                    let x = (pen + col) * scale + offset;
                    let y = row as u32 * scale + offset;
                    fill(bitmap, x, y, scale, color);
                }
            }
        }
        pen += g.width + LETTER_SPACING;
    }
}

fn fill(bitmap: &mut Bitmap, x: u32, y: u32, size: u32, color: [u8; 4]) {
    for dy in 0..size {
        for dx in 0..size {
            let (px, py) = (x + dx, y + dy);
            if px < bitmap.width && py < bitmap.height {
                let i = ((py * bitmap.width + px) * 4) as usize;
                if let Some(dst) = bitmap.rgba.get_mut(i..i + 4) {
                    dst.copy_from_slice(&color);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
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
        for c in all.chars().chain([SKULL, LOCK]) {
            let g = glyph(c);
            for row in g.rows {
                assert!(u32::from(row) < 1 << g.width, "{c:?} row too wide");
            }
        }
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
}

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

/// A coin, for the purse (M18). Drawn 5 px wide.
pub const COIN: char = '\u{25C9}';

/// Arrow keys and the touch controls, for the tutorial signs. Each is drawn 5 px wide.
pub const ARROW_LEFT: char = '\u{2190}';
pub const ARROW_RIGHT: char = '\u{2192}';
pub const ARROW_UP: char = '\u{2191}';
/// The touch stick: a ring with its knob.
pub const STICK: char = '\u{25CE}';
/// The touch jump button: a filled disc.
pub const BUTTON: char = '\u{25CF}';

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
    lookup(c).unwrap_or(QUESTION)
}

/// Whether the font draws `c` itself, rather than the `?` stand-in. Level files use this
/// to reject sign text the font cannot show.
pub fn has_glyph(c: char) -> bool {
    lookup(c).is_some()
}

const QUESTION: Glyph = g3([0b110, 0b001, 0b010, 0b000, 0b010]);

const fn g5(rows: [u8; 5]) -> Glyph {
    Glyph { width: 5, rows }
}

fn lookup(c: char) -> Option<Glyph> {
    let g = match c.to_ascii_uppercase() {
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
        '<' => g3([0b001, 0b010, 0b100, 0b010, 0b001]),
        '>' => g3([0b100, 0b010, 0b001, 0b010, 0b100]),
        SKULL => Glyph {
            width: 5,
            rows: [0b01110, 0b10101, 0b11111, 0b01110, 0b01010],
        },
        LOCK => Glyph {
            width: 5,
            rows: [0b01110, 0b10001, 0b11111, 0b11011, 0b11111],
        },
        COIN => g5([0b01110, 0b11011, 0b11011, 0b11011, 0b01110]),
        ARROW_LEFT => g5([0b00100, 0b01000, 0b11111, 0b01000, 0b00100]),
        ARROW_RIGHT => g5([0b00100, 0b00010, 0b11111, 0b00010, 0b00100]),
        ARROW_UP => g5([0b00100, 0b01110, 0b10101, 0b00100, 0b00100]),
        STICK => g5([0b01110, 0b10001, 0b10101, 0b10001, 0b01110]),
        BUTTON => g5([0b01110, 0b11111, 0b11111, 0b11111, 0b01110]),
        '?' => QUESTION,
        _ => return None,
    };
    Some(g)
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
#[path = "font_tests.rs"]
mod tests;

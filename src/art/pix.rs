//! The `.pix` text format for hand-drawn pixel art (`assets/art/*.pix`).
//!
//! Art is kept as text so it diffs well in review, needs no image decoder (no `png`
//! feature, smaller WASM bundle) and can be checked by unit tests. Format:
//!
//! ```text
//! // comment
//! k #23252c        palette: one character, a space, a hex color (before the first sprite)
//! = idle_0         starts a sprite
//! ..kk..           rows, top to bottom; '.' is transparent
//! ```

use std::fmt;

/// One sprite decoded to RGBA8 pixels, row-major from the top-left.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PixSprite {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

impl PixSprite {
    /// RGBA of the pixel at (`x`, `y`), or `None` outside the sprite.
    pub fn pixel(&self, x: u32, y: u32) -> Option<[u8; 4]> {
        if x >= self.width || y >= self.height {
            return None;
        }
        let i = ((y * self.width + x) * 4) as usize;
        self.rgba.get(i..i + 4)?.try_into().ok()
    }
}

/// The sprite as an SVG image: one rectangle per horizontal run of one color. Used for
/// `favicon.svg`, which stays crisp at any size a browser picks.
pub fn svg(sprite: &PixSprite) -> String {
    let mut out = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {} {}\" shape-rendering=\"crispEdges\">\n",
        sprite.width, sprite.height
    );
    for y in 0..sprite.height {
        let mut x = 0;
        while x < sprite.width {
            let color = sprite.pixel(x, y).unwrap_or_default();
            let mut end = x + 1;
            while end < sprite.width && sprite.pixel(end, y) == Some(color) {
                end += 1;
            }
            if color[3] > 0 {
                let [r, g, b, _] = color;
                out.push_str(&format!(
                    "<rect x=\"{x}\" y=\"{y}\" width=\"{}\" height=\"1\" fill=\"#{r:02x}{g:02x}{b:02x}\"/>\n",
                    end - x
                ));
            }
            x = end;
        }
    }
    out.push_str("</svg>\n");
    out
}

/// Why a `.pix` file could not be read. Lines are counted from 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PixError {
    BadPalette { line: usize },
    UnknownColor { line: usize, ch: char },
    RowOutsideSprite { line: usize },
    Ragged { sprite: String },
    Empty { sprite: String },
}

impl fmt::Display for PixError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadPalette { line } => write!(f, "line {line}: expected `<char> #rrggbb`"),
            Self::UnknownColor { line, ch } => {
                write!(f, "line {line}: '{ch}' is not in the palette")
            }
            Self::RowOutsideSprite { line } => write!(f, "line {line}: pixel row before `= name`"),
            Self::Ragged { sprite } => write!(f, "sprite {sprite}: rows have different widths"),
            Self::Empty { sprite } => write!(f, "sprite {sprite}: no rows"),
        }
    }
}

/// Parses a whole `.pix` file into its sprites, in file order.
pub fn parse(src: &str) -> Result<Vec<PixSprite>, PixError> {
    let mut palette: Vec<(char, [u8; 4])> = vec![('.', [0; 4])];
    let mut sprites: Vec<(String, Vec<(usize, &str)>)> = Vec::new();
    for (i, raw) in src.lines().enumerate() {
        let line_no = i + 1;
        let line = raw.trim_end();
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        if let Some(name) = line.strip_prefix("= ") {
            sprites.push((name.trim().to_owned(), Vec::new()));
        } else if let Some((_, rows)) = sprites.last_mut() {
            rows.push((line_no, line));
        } else if line.contains(' ') {
            palette.push(palette_entry(line).ok_or(PixError::BadPalette { line: line_no })?);
        } else {
            return Err(PixError::RowOutsideSprite { line: line_no });
        }
    }
    sprites
        .into_iter()
        .map(|(name, rows)| decode(name, &rows, &palette))
        .collect()
}

fn palette_entry(line: &str) -> Option<(char, [u8; 4])> {
    let (key, hex) = line.split_once(' ')?;
    let mut chars = key.chars();
    let ch = chars.next().filter(|&c| c != '.')?;
    let hex = hex.trim().strip_prefix('#').filter(|h| h.len() == 6)?;
    if chars.next().is_some() {
        return None;
    }
    let byte = |i: usize| u8::from_str_radix(hex.get(i..i + 2)?, 16).ok();
    Some((ch, [byte(0)?, byte(2)?, byte(4)?, 255]))
}

fn decode(
    name: String,
    rows: &[(usize, &str)],
    palette: &[(char, [u8; 4])],
) -> Result<PixSprite, PixError> {
    let width = rows.first().map(|(_, r)| r.chars().count());
    let Some(width) = width else {
        return Err(PixError::Empty { sprite: name });
    };
    let mut rgba = Vec::with_capacity(width * rows.len() * 4);
    for &(line, row) in rows {
        if row.chars().count() != width {
            return Err(PixError::Ragged { sprite: name });
        }
        for ch in row.chars() {
            let color = palette.iter().find(|(c, _)| *c == ch);
            let Some((_, color)) = color else {
                return Err(PixError::UnknownColor { line, ch });
            };
            rgba.extend_from_slice(color);
        }
    }
    Ok(PixSprite {
        name,
        width: width as u32,
        height: rows.len() as u32,
        rgba,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "// test\nr #ff0000\n= dot\n.r\nr.\n= bar\nrr\n";

    #[test]
    fn reads_palette_and_sprites() {
        let sprites = parse(SAMPLE).unwrap();
        assert_eq!(sprites.len(), 2);
        let dot = &sprites[0];
        assert_eq!((dot.name.as_str(), dot.width, dot.height), ("dot", 2, 2));
        assert_eq!(dot.pixel(0, 0), Some([0, 0, 0, 0]), "'.' is transparent");
        assert_eq!(dot.pixel(1, 0), Some([255, 0, 0, 255]));
        assert_eq!(dot.pixel(2, 0), None);
        assert_eq!(sprites[1].height, 1);
    }

    #[test]
    fn svg_merges_runs_and_skips_transparency() {
        let dot = parse("r #ff0000\n= a\n.rr\n").unwrap().remove(0);
        let svg = svg(&dot);
        assert!(svg.contains("viewBox=\"0 0 3 1\""));
        assert!(svg.contains("<rect x=\"1\" y=\"0\" width=\"2\" height=\"1\" fill=\"#ff0000\"/>"));
        assert_eq!(svg.matches("<rect").count(), 1);
    }

    #[test]
    fn reports_mistakes_with_their_line() {
        assert_eq!(
            parse("r #ff0000\n= a\nrx\n"),
            Err(PixError::UnknownColor { line: 3, ch: 'x' })
        );
        assert_eq!(
            parse("= a\n..\n.\n").map_err(|e| e.to_string()),
            Err("sprite a: rows have different widths".into())
        );
        assert_eq!(parse("r #ff00\n"), Err(PixError::BadPalette { line: 1 }));
        assert_eq!(parse(". #ffffff\n"), Err(PixError::BadPalette { line: 1 }));
        assert_eq!(parse("rr\n"), Err(PixError::RowOutsideSprite { line: 1 }));
        assert_eq!(parse("= a\n"), Err(PixError::Empty { sprite: "a".into() }));
    }
}

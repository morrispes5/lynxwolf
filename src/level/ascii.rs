//! Parser for the ASCII tile layouts used in `docs/LEVELS.md`.
//!
//! M1 only needs solid ground and a spawn point. M2 replaces this with the RON `LevelData`
//! format; the ASCII grid will likely live on inside it as the `tiles` field.

use std::fmt;

/// A horizontal run of solid tiles on one row, in tile coordinates.
///
/// `row` counts from the bottom (row 0 is the lowest), so it maps directly onto the
/// y-up world. Merging runs keeps the number of colliders and sprites small.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SolidRun {
    pub col: usize,
    pub row: usize,
    pub len: usize,
}

/// A parsed layout.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AsciiLevel {
    /// Width in tiles (longest row).
    pub width: usize,
    /// Height in tiles.
    pub height: usize,
    /// Wolf spawn tile, counted from the bottom-left.
    pub spawn: (usize, usize),
    pub solids: Vec<SolidRun>,
}

/// Why a layout could not be parsed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseError {
    Empty,
    MissingSpawn,
    MultipleSpawns,
    UnknownTile { ch: char, line: usize, col: usize },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Empty => write!(f, "layout has no rows"),
            ParseError::MissingSpawn => write!(f, "layout has no wolf spawn 'W'"),
            ParseError::MultipleSpawns => write!(f, "layout has more than one 'W'"),
            ParseError::UnknownTile { ch, line, col } => {
                write!(f, "unknown tile {ch:?} at line {line}, column {col}")
            }
        }
    }
}

impl std::error::Error for ParseError {}

/// Parses a layout. Lines are top to bottom; blank lines and lines starting with `;` are ignored.
///
/// Tiles: `#` solid, `.` or space air, `W` wolf spawn.
pub fn parse(text: &str) -> Result<AsciiLevel, ParseError> {
    let rows: Vec<&str> = text
        .lines()
        .map(str::trim_end)
        .filter(|line| !line.is_empty() && !line.starts_with(';'))
        .collect();
    if rows.is_empty() {
        return Err(ParseError::Empty);
    }

    let height = rows.len();
    let width = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0);
    let mut spawn = None;
    let mut solids = Vec::new();

    for (line_idx, line) in rows.iter().enumerate() {
        let row = height - 1 - line_idx;
        let mut run_start: Option<usize> = None;
        let mut col = 0;
        for ch in line.chars() {
            match ch {
                '#' => {
                    run_start.get_or_insert(col);
                }
                '.' | ' ' | 'W' => {
                    if let Some(start) = run_start.take() {
                        solids.push(SolidRun {
                            col: start,
                            row,
                            len: col - start,
                        });
                    }
                    if ch == 'W' {
                        if spawn.is_some() {
                            return Err(ParseError::MultipleSpawns);
                        }
                        spawn = Some((col, row));
                    }
                }
                other => {
                    return Err(ParseError::UnknownTile {
                        ch: other,
                        line: line_idx + 1,
                        col: col + 1,
                    });
                }
            }
            col += 1;
        }
        if let Some(start) = run_start {
            solids.push(SolidRun {
                col: start,
                row,
                len: col - start,
            });
        }
    }

    Ok(AsciiLevel {
        width,
        height,
        spawn: spawn.ok_or(ParseError::MissingSpawn)?,
        solids,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_runs_and_spawn_bottom_up() {
        let level = parse("W...\n.##.\n####\n").unwrap();
        assert_eq!((level.width, level.height), (4, 3));
        assert_eq!(level.spawn, (0, 2));
        assert_eq!(
            level.solids,
            vec![
                SolidRun {
                    col: 1,
                    row: 1,
                    len: 2
                },
                SolidRun {
                    col: 0,
                    row: 0,
                    len: 4
                },
            ]
        );
    }

    #[test]
    fn skips_comments_and_blank_lines() {
        let level = parse("; test\n\nW\n#\n").unwrap();
        assert_eq!(level.height, 2);
    }

    #[test]
    fn rejects_bad_layouts() {
        assert_eq!(parse(""), Err(ParseError::Empty));
        assert_eq!(parse("...\n###"), Err(ParseError::MissingSpawn));
        assert_eq!(parse("W.W\n###"), Err(ParseError::MultipleSpawns));
        assert_eq!(
            parse("W.?\n###"),
            Err(ParseError::UnknownTile {
                ch: '?',
                line: 1,
                col: 3
            })
        );
    }
}

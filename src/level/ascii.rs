//! Parser for the `tiles_ascii` grid inside a level file, using the legend from `docs/LEVELS.md`.
//!
//! The grid holds terrain and fixed markers only. Traps and the sheep are listed separately in
//! the level file because they carry parameters.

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
    /// One-way platforms (`=`): solid from above only, so the wolf can jump up through them.
    pub platforms: Vec<SolidRun>,
    /// Checkpoint tiles, counted from the bottom-left, in reading order.
    pub checkpoints: Vec<(usize, usize)>,
    /// Secret walls (`%`): drawn as ground, but the wolf walks through them.
    pub secrets: Vec<SolidRun>,
    /// Coins (`o`), counted from the bottom-left, in reading order.
    pub coins: Vec<(usize, usize)>,
}

impl AsciiLevel {
    /// True if tile (`col`, `row` counted from the bottom) is solid ground.
    pub fn is_solid(&self, col: usize, row: usize) -> bool {
        self.solids
            .iter()
            .any(|run| run.row == row && (run.col..run.col + run.len).contains(&col))
    }
}

impl AsciiLevel {
    /// True if tile (`col`, `row` counted from the bottom) is a one-way platform.
    pub fn is_platform(&self, col: usize, row: usize) -> bool {
        self.platforms
            .iter()
            .any(|run| run.row == row && (run.col..run.col + run.len).contains(&col))
    }

    /// True if something can stand on tile (`col`, `row`): ground or a platform.
    pub fn is_floor(&self, col: usize, row: usize) -> bool {
        self.is_solid(col, row) || self.is_platform(col, row)
    }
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
/// Tiles: `#` solid, `=` one-way platform, `%` secret wall, `.` or space air, `W` wolf spawn,
/// `C` checkpoint, `o` coin.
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
    let mut platforms = Vec::new();
    let mut checkpoints = Vec::new();
    let mut secrets = Vec::new();
    let mut coins = Vec::new();

    for (line_idx, line) in rows.iter().enumerate() {
        let row = height - 1 - line_idx;
        // The run being built: its tile char and first column.
        let mut run: Option<(char, usize)> = None;
        let mut flush = |run: &mut Option<(char, usize)>, end: usize| {
            if let Some((kind, start)) = run.take() {
                let out = match kind {
                    '#' => &mut solids,
                    '%' => &mut secrets,
                    _ => &mut platforms,
                };
                out.push(SolidRun {
                    col: start,
                    row,
                    len: end - start,
                });
            }
        };
        let mut col = 0;
        for ch in line.chars() {
            match ch {
                '#' | '=' | '%' => {
                    if run.is_some_and(|(kind, _)| kind != ch) {
                        flush(&mut run, col);
                    }
                    run.get_or_insert((ch, col));
                }
                '.' | ' ' | 'W' | 'C' | 'o' => {
                    flush(&mut run, col);
                    if ch == 'W' {
                        if spawn.is_some() {
                            return Err(ParseError::MultipleSpawns);
                        }
                        spawn = Some((col, row));
                    }
                    if ch == 'C' {
                        checkpoints.push((col, row));
                    }
                    if ch == 'o' {
                        coins.push((col, row));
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
        flush(&mut run, col);
    }

    Ok(AsciiLevel {
        width,
        height,
        spawn: spawn.ok_or(ParseError::MissingSpawn)?,
        solids,
        platforms,
        checkpoints,
        secrets,
        coins,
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
    fn separates_one_way_platforms_from_ground() {
        let level = parse("W.==#\n#####\n").unwrap();
        assert_eq!(
            level.platforms,
            vec![SolidRun {
                col: 2,
                row: 1,
                len: 2
            }]
        );
        assert!(level.is_solid(4, 1));
        assert!(!level.is_solid(2, 1), "platforms are not solid ground");
        assert!(level.is_platform(3, 1));
    }

    #[test]
    fn skips_comments_and_blank_lines() {
        let level = parse("; test\n\nW\n#\n").unwrap();
        assert_eq!(level.height, 2);
    }

    #[test]
    fn secret_walls_are_their_own_runs() {
        let level = parse("W.%%#\n#####\n").unwrap();
        assert_eq!(
            level.secrets,
            vec![SolidRun {
                col: 2,
                row: 1,
                len: 2
            }]
        );
        assert!(!level.is_solid(2, 1), "no collider");
        assert!(level.is_solid(4, 1));
    }

    #[test]
    fn finds_checkpoints() {
        let level = parse("W.C.C\n#####\n").unwrap();
        assert_eq!(level.checkpoints, vec![(2, 1), (4, 1)]);
        assert_eq!(level.solids.len(), 1);
    }

    #[test]
    fn coins_are_air_with_a_place() {
        let level = parse("W.oo\n####\n").unwrap();
        assert_eq!(level.coins, vec![(2, 1), (3, 1)]);
        assert!(!level.is_solid(2, 1));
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

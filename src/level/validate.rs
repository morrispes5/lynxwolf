//! Design rules a level file must follow beyond its syntax.
//!
//! Positions here are (column, row from top), as written in level files.

use super::data::{Level, LevelError, TrapDef};
use crate::traps::kinds::{Telegraph, TrapKind};

type Tile = (usize, usize);

/// Checks a parsed level against the design rules. The first broken rule is reported.
pub fn validate(level: &Level) -> Result<(), LevelError> {
    check_sheep(level)?;
    for (i, trap) in level.data.traps.iter().enumerate() {
        let name = format!("trap #{} ({})", i + 1, trap.kind.id());
        check_trap(level, trap, &name).map_err(LevelError::Invalid)?;
    }
    Ok(())
}

fn check_sheep(level: &Level) -> Result<(), LevelError> {
    let at = level.data.sheep.at;
    if !inside(level, at) {
        let (w, h) = (level.layout.width, level.layout.height);
        return Err(LevelError::Invalid(format!(
            "sheep at {at:?} is outside the {w}x{h} grid"
        )));
    }
    let (c, r) = level.from_top(at);
    if level.layout.is_solid(c, r) {
        return Err(LevelError::Invalid(format!(
            "sheep at {at:?} is inside solid ground"
        )));
    }
    // A one-way platform is a whole tile for collision, so a sheep inside it gets stuck.
    if level.layout.is_platform(c, r) {
        return Err(LevelError::Invalid(format!(
            "sheep at {at:?} is inside a one-way platform; put it on the row above"
        )));
    }
    Ok(())
}

fn check_trap(level: &Level, trap: &TrapDef, name: &str) -> Result<(), String> {
    if trap.width == 0 {
        return Err(format!("{name} has width 0"));
    }
    // Design rule (GAME_DESIGN.md 7.3): every trap warns the player somehow.
    if trap.telegraph == Telegraph::None && !trap.kind.allows_no_telegraph() {
        return Err(format!("{name} has telegraph None, which is not allowed"));
    }
    let height = trap.kind.height_tiles() as usize;
    if trap.at.1 + 1 < height {
        return Err(format!(
            "{name} is {height} tiles tall and pokes out of the top"
        ));
    }
    for dx in 0..trap.width as usize {
        let col = trap.at.0 + dx;
        // Zones may overlap walls above their bottom row; solid traps may not.
        let rows = if trap.kind.is_zone() { 1 } else { height };
        for dy in 0..rows {
            let tile = (col, trap.at.1 - dy);
            if !inside(level, tile) {
                return Err(format!("{name} covers {tile:?}, outside the grid"));
            }
            if solid(level, tile) {
                return Err(format!("{name} overlaps solid ground at {tile:?}"));
            }
        }
        if trap.kind.needs_ground_below() && !solid_below(level, (col, trap.at.1)) {
            return Err(format!(
                "{name} at {:?} has no ground to stand on",
                (col, trap.at.1)
            ));
        }
    }
    if let TrapKind::TrollPlatform {
        path_tiles,
        vertical,
        ..
    } = trap.kind
    {
        check_path(level, trap, path_tiles, vertical, name)?;
    }
    Ok(())
}

/// The whole stretch a moving platform sweeps must be open air inside the grid.
fn check_path(
    level: &Level,
    trap: &TrapDef,
    path_tiles: i32,
    vertical: bool,
    name: &str,
) -> Result<(), String> {
    let (col, row) = (trap.at.0 as i64, trap.at.1 as i64);
    let width = i64::from(trap.width);
    let (lo, hi) = (i64::from(path_tiles.min(0)), i64::from(path_tiles.max(0)));
    for step in lo..=hi {
        for dx in 0..width {
            // Positive paths go right, or up (toward row 0) when vertical.
            let (c, r) = if vertical {
                (col + dx, row - step)
            } else {
                (col + dx + step, row)
            };
            let tile = (c as usize, r as usize);
            if c < 0 || r < 0 || !inside(level, tile) {
                return Err(format!("{name} moves outside the grid"));
            }
            if solid(level, tile) {
                return Err(format!("{name} runs into solid ground at {tile:?}"));
            }
        }
    }
    Ok(())
}

fn inside(level: &Level, (col, row): Tile) -> bool {
    col < level.layout.width && row < level.layout.height
}

fn solid(level: &Level, tile: Tile) -> bool {
    let (c, r) = level.from_top(tile);
    level.layout.is_solid(c, r)
}

fn solid_below(level: &Level, tile: Tile) -> bool {
    let (c, r) = level.from_top(tile);
    r > 0 && level.layout.is_solid(c, r - 1)
}

#[cfg(test)]
mod tests {
    use super::super::data::parse_level;

    fn level_with(traps: &str) -> String {
        format!(
            r##"LevelData(
    id: 0,
    name: "Test",
    tiles_ascii: r#"
#........#
#........#
#........#
#W.......#
##########
"#,
    sheep: (kind: Runner(), at: (8, 3)),
    traps: [{traps}],
)"##
        )
    }

    fn error(traps: &str) -> String {
        match parse_level(&level_with(traps)) {
            Ok(_) => String::new(),
            Err(err) => err.to_string(),
        }
    }

    #[test]
    fn tall_traps_fit_and_stand_on_ground() {
        assert_eq!(
            error("(kind: FlameJet(height: 3), at: (3, 3), telegraph: Clear)"),
            ""
        );
        assert!(error("(kind: FlameJet(height: 5), at: (3, 3), telegraph: Clear)").contains("top"));
        assert!(error("(kind: IronGate(), at: (3, 2), telegraph: Clear)").contains("no ground"));
    }

    #[test]
    fn zones_only_check_their_bottom_row() {
        let ok = "(kind: FogInverter(height: 4), at: (2, 3), width: 3, telegraph: Clear)";
        assert_eq!(error(ok), "");
    }

    #[test]
    fn platform_path_must_be_clear() {
        let ok = "(kind: TrollPlatform(path_tiles: 4), at: (2, 2), width: 2, telegraph: None)";
        assert_eq!(error(ok), "");
        let wall = "(kind: TrollPlatform(path_tiles: -3), at: (3, 2), telegraph: None)";
        assert!(error(wall).contains("solid"), "{}", error(wall));
        let up =
            "(kind: TrollPlatform(path_tiles: 3, vertical: true), at: (4, 2), telegraph: None)";
        assert!(error(up).contains("outside"), "{}", error(up));
    }
}

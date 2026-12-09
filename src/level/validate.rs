//! Design rules a level file must follow beyond its syntax.
//!
//! Positions here are (column, row from top), as written in level files.

use super::data::{Level, LevelError, TrapDef};
use super::decor::DecorDef;
use crate::traps::kinds::{Telegraph, TrapKind};

type Tile = (usize, usize);

/// Checks a parsed level against the design rules. The first broken rule is reported.
pub fn validate(level: &Level) -> Result<(), LevelError> {
    check_sheep(level)?;
    for (i, trap) in level.data.traps.iter().enumerate() {
        let name = format!("trap #{} ({})", i + 1, trap.kind.id());
        check_trap(level, trap, &name).map_err(LevelError::Invalid)?;
    }
    for (i, prop) in level.data.decor.iter().enumerate() {
        let name = format!("decor #{} ({:?})", i + 1, prop.kind);
        check_decor(level, prop, &name).map_err(LevelError::Invalid)?;
    }
    Ok(())
}

/// A prop stands on ground (or hangs from a ceiling), in open air, and away from anything
/// the player must read: not in or next to a trap's columns (a fern beside a hidden spike
/// would hide its telegraph), and not on the spawn, a checkpoint or the sheep. A wide prop
/// (the tent) checks every column it covers.
fn check_decor(level: &Level, prop: &DecorDef, name: &str) -> Result<(), String> {
    let at = prop.at;
    let reach = prop.kind.reach();
    let Some(first) = at.0.checked_sub(reach) else {
        return Err(format!("{name} at {at:?} is outside the grid"));
    };
    for col in first..=at.0 + reach {
        let tile = (col, at.1);
        if !inside(level, tile) {
            return Err(format!("{name} at {at:?} is outside the grid"));
        }
        let (c, r) = level.from_top(tile);
        if level.layout.is_solid(c, r) || level.layout.is_platform(c, r) {
            return Err(format!("{name} at {at:?} is not in open air"));
        }
        if prop.kind.hangs() && !solid_above(level, tile) {
            return Err(format!("{name} at {at:?} has no ceiling to hang from"));
        }
        if !prop.kind.hangs() && !solid_below(level, tile) {
            return Err(format!("{name} at {at:?} has no ground to stand on"));
        }
        let grid = (c, r);
        if grid == level.layout.spawn
            || level.layout.checkpoints.contains(&grid)
            || tile == level.data.sheep.at
        {
            return Err(format!(
                "{name} at {at:?} is on the spawn, a checkpoint or the sheep"
            ));
        }
    }
    for trap in &level.data.traps {
        let trap_first = trap.at.0.saturating_sub(1 + reach);
        let trap_last = trap.at.0 + trap.width as usize + reach;
        if (trap_first..=trap_last).contains(&at.0) {
            return Err(format!(
                "{name} at {at:?} is next to the {} at {:?}; keep props a column away from traps",
                trap.kind.id(),
                trap.at
            ));
        }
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

fn solid_above(level: &Level, tile: Tile) -> bool {
    let (c, r) = level.from_top(tile);
    r + 1 < level.layout.height && level.layout.is_solid(c, r + 1)
}

#[cfg(test)]
mod tests {
    use super::super::data::parse_level;

    fn level_with(traps: &str) -> String {
        level_with_decor(traps, "")
    }

    fn level_with_decor(traps: &str, decor: &str) -> String {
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
    decor: [{decor}],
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

    fn decor_error(decor: &str) -> String {
        let spike = "(kind: HiddenSpike(), at: (5, 3), telegraph: Clear)";
        match parse_level(&level_with_decor(spike, decor)) {
            Ok(_) => String::new(),
            Err(err) => err.to_string(),
        }
    }

    #[test]
    fn decor_stands_on_ground_away_from_traps() {
        assert_eq!(decor_error("(kind: Fern, at: (2, 3))"), "");
        assert_eq!(decor_error("(kind: Owl, at: (7, 3))"), "");
        assert!(decor_error("(kind: Rock, at: (3, 2))").contains("no ground"));
        assert!(decor_error("(kind: Rock, at: (3, 4))").contains("open air"));
        assert!(decor_error("(kind: Grass, at: (1, 3))").contains("spawn"));
        assert!(decor_error("(kind: Grass, at: (8, 3))").contains("sheep"));
        for col in 4..=6 {
            let e = decor_error(&format!("(kind: Grass, at: ({col}, 3))"));
            assert!(e.contains("next to"), "{col}: {e}");
        }
        assert!(decor_error("(kind: Banner, at: (2, 3))").contains("syntax"));
    }

    #[test]
    fn hanging_decor_needs_a_ceiling_and_the_tent_its_neighbours() {
        // The test grid's top row is open air with nothing above it.
        assert!(decor_error("(kind: Moss, at: (2, 0))").contains("no ceiling"));
        assert!(decor_error("(kind: Vines, at: (2, 3))").contains("no ceiling"));
        let roofed = level_with_decor("", "(kind: Moss, at: (2, 1))").replacen(
            "#........#\n#........#\n#........#\n#W",
            "##########\n#........#\n#........#\n#W",
            1,
        );
        assert!(parse_level(&roofed).is_ok());
        // The tent covers a column each side: it needs ground and air there too, stays
        // off the spawn (column 1) and two columns from a trap (the spike is at column 5).
        assert!(decor_error("(kind: Tent, at: (2, 3))").contains("spawn"));
        assert!(decor_error("(kind: Tent, at: (1, 3))").contains("open air"));
        assert!(decor_error("(kind: Tent, at: (3, 3))").contains("next to"));
        let wide = level_with_decor("", "(kind: Tent, at: (4, 3))");
        assert!(parse_level(&wide).is_ok());
        let by_sheep = level_with_decor("", "(kind: Tent, at: (7, 3))");
        let err = parse_level(&by_sheep).err().map(|e| e.to_string());
        assert!(err.is_some_and(|e| e.contains("sheep")));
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

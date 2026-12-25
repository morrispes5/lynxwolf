//! Design rules a level file must follow beyond its syntax.
//!
//! Positions here are (column, row from top), as written in level files.

use super::data::{Level, LevelError, TrapDef};
use super::decor::{DecorDef, DecorKind};
use super::signs::{SignDef, check_words};
use crate::objects::ObjectKind;
use crate::sheep::CatchMethod;
use crate::sheep::ai::SheepKind;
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
    for (i, sign) in level.data.signs.iter().enumerate() {
        let name = format!("sign #{}", i + 1);
        check_sign(level, sign, &name).map_err(LevelError::Invalid)?;
    }
    crate::objects::validate::check_objects(level).map_err(LevelError::Invalid)?;
    check_catches(level).map_err(LevelError::Invalid)?;
    super::secret::check_secret_walls(level).map_err(LevelError::Invalid)?;
    super::secret::check_secret(level).map_err(LevelError::Invalid)?;
    super::totem::check_totem(level).map_err(LevelError::Invalid)?;
    check_coins(level).map_err(LevelError::Invalid)?;
    Ok(())
}

/// A coin has its tile to itself, so it never hides a trap or an object. Over a trap is
/// fine: that is bait.
fn check_coins(level: &Level) -> Result<(), String> {
    let data = &level.data;
    for coin in level.coins() {
        let at = (coin.0 as usize, coin.1 as usize);
        let trap = data
            .traps
            .iter()
            .any(|t| t.at.1 == at.1 && (t.at.0..t.at.0 + t.width as usize).contains(&at.0));
        let object = data.objects.iter().any(|o| o.at == at);
        let secret = data.secret.as_ref().is_some_and(|s| s.at == at);
        let totem = data.coat.as_ref().is_some_and(|c| c.at == at);
        if trap || object || secret || totem || data.sheep.at == at {
            return Err(format!("the coin at {at:?} is on top of something else"));
        }
    }
    Ok(())
}

/// Each extra catch the file lists must be possible with what the stage holds, so a medal
/// never asks for a way that cannot happen.
fn check_catches(level: &Level) -> Result<(), String> {
    let data = &level.data;
    let runner = matches!(data.sheep.kind, SheepKind::Runner { .. });
    let has = |want: fn(&ObjectKind) -> bool| data.objects.iter().any(|o| want(&o.kind));
    for (i, method) in data.catches.iter().enumerate() {
        if data.catches[..i].contains(method) {
            return Err(format!("catch {method:?} is listed twice"));
        }
        let possible = match method {
            CatchMethod::Cornered => runner,
            CatchMethod::Stomped => !runner,
            CatchMethod::Caged => has(|k| matches!(k, ObjectKind::Cage { .. })),
            CatchMethod::Lured => runner && has(|k| matches!(k, ObjectKind::Bell)),
            CatchMethod::Crushed => has(|k| matches!(k, ObjectKind::Rope { .. })),
        };
        if !possible {
            return Err(format!(
                "catch {method:?} cannot happen here: {}",
                match method {
                    CatchMethod::Cornered | CatchMethod::Lured if !runner =>
                        "the sheep is not a Runner",
                    CatchMethod::Stomped => "the sheep is not a wolf in disguise",
                    CatchMethod::Caged => "there is no cage",
                    CatchMethod::Lured => "there is no bell",
                    _ => "there is no rope",
                }
            ));
        }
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
        if (trap_first..=trap_last).contains(&at.0) && same_floor(level, at, trap.at.1) {
            return Err(format!(
                "{name} at {at:?} is next to the {} at {:?}; keep props a column away from traps",
                trap.kind.id(),
                trap.at
            ));
        }
    }
    Ok(())
}

/// A sign's post follows the prop rules (it is drawn as a signpost), and its words must
/// be drawable and fit the bubble, for both devices.
fn check_sign(level: &Level, sign: &SignDef, name: &str) -> Result<(), String> {
    let post = DecorDef {
        kind: DecorKind::Signpost,
        at: sign.at,
    };
    check_decor(level, &post, name)?;
    if let Some(cue) = &sign.swing {
        cue.check(&level.data.traps)
            .map_err(|why| format!("{name}: {why}"))?;
    }
    for words in std::iter::once(&sign.text).chain(&sign.touch) {
        check_words(words).map_err(|why| format!("{name} at {:?}: {words:?} {why}", sign.at))?;
    }
    Ok(())
}

fn check_sheep(level: &Level) -> Result<(), LevelError> {
    for taunt in &level.data.sheep.taunts {
        check_words(taunt)
            .map_err(|why| LevelError::Invalid(format!("sheep taunt {taunt:?} {why}")))?;
    }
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
        if trap.kind.needs_ceiling_above() && !solid_above(level, (col, trap.at.1)) {
            return Err(format!(
                "{name} at {:?} has no ceiling to hang from",
                (col, trap.at.1)
            ));
        }
        if trap.kind.needs_ground_below() && !solid_below(level, (col, trap.at.1)) {
            return Err(format!(
                "{name} at {:?} has no ground to stand on",
                (col, trap.at.1)
            ));
        }
    }
    if let TrapKind::Pendulum { length, .. } = trap.kind
        && trap.at.1 + length as usize >= level.layout.height
    {
        return Err(format!("{name} swings below the bottom of the grid"));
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

/// Whether nothing solid lies between the tile and row `row` in its column: what is on
/// another floor of the stage cannot hide or crowd a trap.
pub(crate) fn same_floor(level: &Level, (col, from): Tile, row: usize) -> bool {
    // Soft ground overhead belongs to the floor above, so its own row counts as between.
    let mut between = if row < from { row..from } else { from + 1..row };
    !between.any(|r| solid(level, (col, r)))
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
#[path = "validate_tests.rs"]
mod tests;

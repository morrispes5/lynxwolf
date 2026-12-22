//! Level-file rules for objects (ROADMAP 6.1): where each kind may stand, and that levers
//! and the doors and cages they work come in pairs.

use std::collections::BTreeMap;

use super::data::{ObjectDef, ObjectKind};
use crate::level::data::Level;
use crate::level::validate::same_floor;

/// Checks every object of `level`.
pub fn check_objects(level: &Level) -> Result<(), String> {
    for (i, object) in level.data.objects.iter().enumerate() {
        let name = format!("object {i} ({})", object.kind.id());
        check_place(level, object, &name)?;
    }
    check_links(&level.data.objects)?;
    check_burrows(&level.data.objects)
}

fn solid(level: &Level, (col, row): (usize, usize)) -> bool {
    if row >= level.layout.height || col >= level.layout.width {
        return false;
    }
    let (c, r) = level.from_top((col, row));
    level.layout.is_solid(c, r)
}

/// Open air inside the grid: not ground, not a plank.
fn air(level: &Level, (col, row): (usize, usize)) -> bool {
    if row >= level.layout.height || col >= level.layout.width {
        return false;
    }
    let (c, r) = level.from_top((col, row));
    !level.layout.is_solid(c, r) && !level.layout.is_platform(c, r)
}

/// A floor (ground or plank) somewhere below `(col, row)`.
fn floor_below(level: &Level, (col, row): (usize, usize)) -> bool {
    (row + 1..level.layout.height).any(|r| {
        let (c, rr) = level.from_top((col, r));
        level.layout.is_floor(c, rr)
    })
}

/// Every tile the object covers when the stage starts.
fn tiles(object: &ObjectDef) -> Vec<(usize, usize)> {
    let (col, row) = object.at;
    match object.kind {
        ObjectKind::Door { height, .. } => (0..usize::from(height))
            .filter_map(|k| row.checked_sub(k).map(|r| (col, r)))
            .collect(),
        ObjectKind::Rope { length } => (row..=row + usize::from(length))
            .map(|r| (col, r))
            .collect(),
        _ => vec![(col, row)],
    }
}

fn check_place(level: &Level, object: &ObjectDef, name: &str) -> Result<(), String> {
    let at = object.at;
    match object.kind {
        ObjectKind::Door { height, .. } if height == 0 || usize::from(height) > at.1 + 1 => {
            return Err(format!(
                "{name} at {at:?} has a height the grid cannot hold"
            ));
        }
        ObjectKind::Rope { length: 0 } => {
            return Err(format!("{name} at {at:?} needs a length of at least 1"));
        }
        _ => {}
    }
    for tile in tiles(object) {
        if !air(level, tile) {
            return Err(format!("{name} at {at:?} is not in open air at {tile:?}"));
        }
        let (c, r) = level.from_top(tile);
        if (c, r) == level.layout.spawn
            || level.layout.checkpoints.contains(&(c, r))
            || tile == level.data.sheep.at
        {
            return Err(format!(
                "{name} at {at:?} is on the spawn, a checkpoint or the sheep"
            ));
        }
    }
    let (col, row) = at;
    if object.kind.hangs() {
        if row == 0 || !solid(level, (col, row - 1)) {
            return Err(format!("{name} at {at:?} has no ceiling to hang from"));
        }
        if !floor_below(level, (col, row)) {
            return Err(format!("{name} at {at:?} has no floor to fall to"));
        }
    } else if !solid(level, (col, row + 1)) {
        return Err(format!("{name} at {at:?} has no ground to stand on"));
    }
    for trap in &level.data.traps {
        let first = trap.at.0.saturating_sub(1);
        let last = trap.at.0 + trap.width as usize;
        if (first..=last).contains(&col) && same_floor(level, at, trap.at.1) {
            return Err(format!(
                "{name} at {at:?} is next to the {} at {:?}; keep objects a column away from traps",
                trap.kind.id(),
                trap.at
            ));
        }
    }
    Ok(())
}

/// Every lever works at least one door or cage, and every door and cage has a lever.
fn check_links(objects: &[ObjectDef]) -> Result<(), String> {
    // id -> (levers, doors and cages)
    let mut links: BTreeMap<u8, (usize, usize)> = BTreeMap::new();
    for object in objects {
        if let Some((id, is_lever)) = object.kind.link() {
            let entry = links.entry(id).or_default();
            if is_lever {
                entry.0 += 1;
            } else {
                entry.1 += 1;
            }
        }
    }
    for (id, (levers, targets)) in links {
        if levers == 0 {
            return Err(format!(
                "no lever has id {id}, so its door or cage never moves"
            ));
        }
        if targets == 0 {
            return Err(format!("lever id {id} has no door or cage to work"));
        }
    }
    Ok(())
}

/// A burrow leads to exactly one other burrow.
fn check_burrows(objects: &[ObjectDef]) -> Result<(), String> {
    let mut mouths: BTreeMap<u8, usize> = BTreeMap::new();
    for object in objects {
        if let ObjectKind::Burrow { id } = object.kind {
            *mouths.entry(id).or_default() += 1;
        }
    }
    match mouths.into_iter().find(|(_, count)| *count != 2) {
        Some((id, count)) => Err(format!("burrow id {id} has {count} mouths; it needs two")),
        None => Ok(()),
    }
}

#[cfg(test)]
#[path = "validate_tests.rs"]
mod tests;

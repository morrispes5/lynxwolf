//! Places the wolf can get to but not get on from. A stage must not have any: the player
//! would have to die or restart. The search knows no deaths, so a pit with spikes in it
//! would show up here too.

use std::collections::{BTreeSet, VecDeque};

use bevy::prelude::*;
use lynxwolf::config::TILE_SIZE;
use lynxwolf::level::data::Level;
use lynxwolf::level::tile_center;
use lynxwolf::player::tuning::MovementTuning;

use super::Explorer;

type Tile = (usize, usize);

/// Whether a wolf from here passes through a tile of `good`. Stops at the first one, so
/// ground next to known ground costs one step.
fn leads(
    explorer: &Explorer,
    from: Vec2,
    tile: impl Fn(Vec2) -> Tile,
    good: &BTreeSet<Tile>,
) -> bool {
    let mut known = BTreeSet::new();
    let mut queue = VecDeque::from([(from, 0.0_f32)]);
    while let Some((at, launch)) = queue.pop_front() {
        let key = (
            (at.x / 4.0).round() as i32,
            at.y.round() as i32,
            launch.round() as i32,
        );
        if !known.insert(key) {
            continue;
        }
        for plan in explorer.plans(launch > 0.0) {
            if plan.running && !explorer.has_run_up(at, plan.axis) {
                continue;
            }
            if let Some(end) = explorer.play(at, launch, plan, &mut |_, _| {}) {
                if good.contains(&tile(end.at)) {
                    return true;
                }
                queue.push_back((end.at, end.launch));
            }
        }
    }
    false
}

/// Tiles to stand in that the reach search gets to.
pub fn stands(level: &Level, explorer: &Explorer) -> Vec<(usize, usize)> {
    let half = MovementTuning::default().hitbox / 2.0;
    let reach = explorer.run();
    let layout = &level.layout;
    let free = |c: usize, r: usize| {
        let (c, r) = level.from_top((c, r));
        !layout.is_solid(c, r)
    };
    let mut out = Vec::new();
    for row in 1..layout.height - 1 {
        for col in 1..layout.width - 1 {
            let (c, below) = level.from_top((col, row + 1));
            let holds = layout.is_solid(c, below) || layout.is_platform(c, below);
            if free(col, row) && free(col, row - 1) && holds && reach.touches((col, row), half) {
                out.push((col, row));
            }
        }
    }
    out
}

/// Where a wolf can stand but get neither to the sheep nor back to the start. With `levers`,
/// every door is shut, and a lever is a way on too.
pub fn dead_ends(level: &Level, levers: Option<&[Tile]>) -> Vec<Tile> {
    let half = MovementTuning::default().hitbox / 2.0;
    let mut explorer = Explorer::new(level, MovementTuning::default());
    if levers.is_some() {
        explorer = explorer.with_doors(level, &[]);
    }
    let height = level.layout.height;
    let tile = |at: Vec2| {
        let up = ((at.y - half.y + 2.0) / TILE_SIZE).max(0.0) as usize;
        (
            (at.x / TILE_SIZE).max(0.0) as usize,
            (height - 1).saturating_sub(up),
        )
    };
    let spots = stands(level, &explorer);
    let (sheep, (c, r)) = (level.data.sheep.at, level.layout.spawn);
    let mut good = BTreeSet::from([(c, height - 1 - r), sheep]);
    good.extend(levers.into_iter().flatten());
    let mut left: Vec<Tile> = spots
        .iter()
        .copied()
        .filter(|s| !good.contains(s))
        .collect();
    // Nearest to known ground first; again until nothing new is found.
    loop {
        let before = left.len();
        left.sort_by_key(|s| {
            good.iter()
                .map(|g| g.0.abs_diff(s.0) + 3 * g.1.abs_diff(s.1))
                .min()
        });
        let mut still = Vec::new();
        for spot in left {
            let (c, r) = level.from_top(spot);
            let from = tile_center(c, r) - Vec2::new(0.0, TILE_SIZE / 2.0 - half.y);
            if leads(&explorer, from, tile, &good) {
                good.insert(spot);
            } else {
                still.push(spot);
            }
        }
        left = still;
        if left.is_empty() || left.len() == before {
            break;
        }
    }
    left
}

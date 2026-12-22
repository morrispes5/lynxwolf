//! Finding the way on the grid: how far every spot is from the goal, and which moves lead on.

use std::collections::{BTreeMap, BinaryHeap, HashMap};

use bevy::prelude::*;

use crate::explore::{End, Explorer, Plan};
use lynxwolf::config::TILE_SIZE;
use lynxwolf::level::data::Level;
use lynxwolf::physics::aabb::Aabb;
use lynxwolf::player::tuning::MovementTuning;
use lynxwolf::traps::kinds::TrapKind;

pub type Key = (i32, i32, i32);

pub fn key_of(at: Vec2, launch: f32) -> Key {
    (
        (at.x / 4.0).round() as i32,
        at.y.round() as i32,
        launch.round() as i32,
    )
}

/// How far (in ticks, roughly) every spot is from touching the goal.
pub struct Map {
    pub cost: HashMap<Key, f32>,
    pub target: Aabb,
    /// Traps that no wait makes safe: spikes, and sheep that are not sheep.
    danger: Vec<Aabb>,
}

/// The traps the plans go around. The timed ones are left to waiting for a good moment.
pub fn danger(level: &Level) -> Vec<Aabb> {
    let height = level.layout.height;
    level
        .data
        .traps
        .iter()
        .filter_map(|trap| {
            let tall = match trap.kind {
                TrapKind::HiddenSpike { .. } => 11.0,
                TrapKind::WolfInSheepSkin { .. } | TrapKind::DecoySheep { .. } => 18.0,
                _ => return None,
            };
            let low = Vec2::new(trap.at.0 as f32, (height - 1 - trap.at.1) as f32) * TILE_SIZE;
            let half = Vec2::new(trap.width as f32 * TILE_SIZE, tall) / 2.0;
            Some(Aabb::new(low + half, half + Vec2::new(2.0, 1.0)))
        })
        .collect()
}

/// How early, in px, every planned jump may be pressed and still land.
const SLACK: f32 = 4.0;

/// What a jump costs on top of its time: fewer, longer moves read better.
const JUMP_COST: f32 = 14.0;

impl Map {
    pub fn new(explorer: &Explorer, danger: Vec<Aabb>, from: (Vec2, f32), target: Aabb) -> Self {
        let mut ids: HashMap<Key, usize> = HashMap::new();
        let mut spots = vec![from];
        ids.insert(key_of(from.0, from.1), 0);
        // For each spot, who gets there and at what price; and which touch the goal.
        let mut into: Vec<Vec<(usize, f32)>> = vec![Vec::new()];
        let mut done: Vec<f32> = vec![f32::INFINITY];
        let mut next = 0;
        while next < spots.len() {
            let (at, launch) = spots[next];
            for plan in explorer.plans(launch > 0.0) {
                let Some((end, cost, touched)) =
                    follow(explorer, at, launch, plan, target, &danger)
                else {
                    continue;
                };
                if touched {
                    done[next] = done[next].min(cost);
                    continue;
                }
                let id = *ids.entry(key_of(end.at, end.launch)).or_insert_with(|| {
                    spots.push((end.at, end.launch));
                    into.push(Vec::new());
                    done.push(f32::INFINITY);
                    spots.len() - 1
                });
                into[id].push((next, cost));
            }
            next += 1;
        }
        // Dijkstra from the goal back. The heap is a max-heap, so costs go in negative.
        let mut heap: BinaryHeap<(i64, usize)> = done
            .iter()
            .enumerate()
            .filter(|(_, c)| c.is_finite())
            .map(|(i, c)| (-(*c * 16.0) as i64, i))
            .collect();
        let mut best = done;
        while let Some((neg, spot)) = heap.pop() {
            if -neg > (best[spot] * 16.0) as i64 {
                continue;
            }
            for &(from, price) in &into[spot] {
                let through = best[spot] + price;
                if through < best[from] {
                    best[from] = through;
                    heap.push((-(through * 16.0) as i64, from));
                }
            }
        }
        let cost = ids
            .into_iter()
            .map(|(key, id)| (key, best[id]))
            .filter(|(_, c)| c.is_finite())
            .collect();
        Self {
            cost,
            target,
            danger,
        }
    }

    /// The price from here, looking a little to the sides: the game's landing is never
    /// exactly the planned one.
    pub fn from(&self, at: Vec2, launch: f32) -> Option<f32> {
        self.near(at, launch).or_else(|| {
            // Between two rows: on a lift. Count from the row below, or the one above.
            let row = ((at.y - 9.0) / TILE_SIZE).floor() * TILE_SIZE + 9.0;
            [row, row + TILE_SIZE]
                .into_iter()
                .filter_map(|y| self.near(Vec2::new(at.x, y), launch))
                .min_by(f32::total_cmp)
                .map(|cost| cost + 10.0)
        })
    }

    fn near(&self, at: Vec2, launch: f32) -> Option<f32> {
        let (x, y, l) = key_of(at, launch);
        (-2..=2)
            .flat_map(|dx| (-1..=1).map(move |dy| (dx, dy)))
            .filter_map(|(dx, dy)| {
                let cost = self.cost.get(&(x + dx, y + dy, l))?;
                // A step to the side is not free, or standing still would look like progress.
                Some(cost + 6.0 * dx.abs() as f32)
            })
            .min_by(f32::total_cmp)
    }
}

/// Plays `plan` on the grid: where it ends, its price, and whether it touches the goal.
fn follow(
    explorer: &Explorer,
    at: Vec2,
    launch: f32,
    plan: Plan,
    target: Aabb,
    danger: &[Aabb],
) -> Option<(End, f32, bool)> {
    // A platform that moves has no room for a run-up.
    let run_up = |axis| explorer.has_run_up(at, axis) && !explorer.on_lift(at);
    if plan.fallen || (plan.running && plan.jump && !run_up(plan.axis)) {
        return None;
    }
    let half = MovementTuning::default().hitbox / 2.0;
    let mut touched = None;
    let mut hurt = false;
    let mut last = at;
    let end = explorer.play(at, launch, plan, &mut |at, tick| {
        last = at;
        hurt |= touched.is_none() && danger.iter().any(|d| Aabb::new(at, half).overlaps(d));
        if touched.is_none() && Aabb::new(at, half).overlaps(&target) {
            touched = Some(tick);
        }
    });
    if hurt {
        return None;
    }
    let walk = !plan.jump && launch == 0.0;
    let price = |ticks: usize| {
        let ticks = ticks as f32;
        if walk {
            // At a run, not from a standstill each time.
            ticks * 0.6
        } else {
            ticks + JUMP_COST
        }
    };
    match (touched, end) {
        (Some(tick), end) => Some((
            end.unwrap_or(End {
                at: last,
                launch: 0.0,
                ticks: tick,
            }),
            price(tick),
            true,
        )),
        (None, Some(end)) => {
            // A jump that only just makes it is no plan: from a little further back it has
            // to land on the same floor.
            if plan.jump && plan.axis != 0.0 {
                let back = at - Vec2::new(plan.axis * SLACK, 0.0);
                let again = explorer.play(back, launch, plan, &mut |_, _| {})?;
                if (again.at.y - end.at.y).abs() > 1.0 {
                    return None;
                }
            }
            let rest = if explorer.gives_way(end.at) {
                90.0
            } else {
                0.0
            };
            Some((end, price(end.ticks) + rest, false))
        }
        (None, None) => None,
    }
}

/// The ways to go on from here, best first: at most one for each place they end in.
pub fn ways(explorer: &Explorer, map: &Map, at: Vec2, vx: f32, launch: f32) -> Vec<(Plan, f32)> {
    let mut best: BTreeMap<(i32, i32, bool), (Plan, f32, f32)> = BTreeMap::new();
    // Close to the goal, a finer choice of jumps: landing on a head takes aim.
    let plans = if at.distance(map.target.center) < 64.0 {
        explorer.plans_with(
            launch > 0.0,
            &[3, 8, 14, 60],
            &[4, 8, 12, 16, 20, 24, 28, 34, 44],
        )
    } else {
        explorer.plans(launch > 0.0)
    };
    for plan in plans {
        // A launch keeps the speed the wolf came with; there is no run-up on a spring.
        if launch > 0.0 && plan.running != (vx * plan.axis > 45.0) {
            continue;
        }
        let Some((end, price, touched)) =
            follow(explorer, at, launch, plan, map.target, &map.danger)
        else {
            continue;
        };
        let rest = if touched {
            0.0
        } else if end.at.distance(at) < 2.0 && end.launch == launch {
            continue;
        } else {
            match map.from(end.at, end.launch) {
                Some(rest) => rest,
                None => continue,
            }
        };
        let total = price + rest;
        let place = if touched {
            (0, 0, plan.jump)
        } else {
            (
                (end.at.x / 12.0).round() as i32,
                (end.at.y / 8.0).round() as i32,
                plan.jump,
            )
        };
        let entry = best.entry(place).or_insert((plan, total, rest));
        if total < entry.1 {
            *entry = (plan, total, rest);
        }
    }
    let mut out: Vec<(Plan, f32, f32)> = best.into_values().collect();
    out.sort_by(|a, b| a.1.total_cmp(&b.1));
    out.into_iter()
        .map(|(plan, _, rest)| (plan, rest))
        .collect()
}

//! Where can a wolf get to? A search over a level's grid that moves a wolf with the game's
//! own jump, run and collision functions, trying many button presses from every spot it
//! finds. It ignores what hurts: it answers "can a jump reach this", not "is it safe". The
//! route tests answer the second question.
//!
//! What moves or vanishes is simplified: turf and ghost blocks may hold or be gone, a troll
//! platform is a plank at each stop of its path, crates have landed, doors are open, wind
//! blows for a whole jump or not at all, burrows send to their pair.

#![allow(dead_code)]

pub mod dead_ends;
mod grid;
mod plans;

use std::collections::{BTreeSet, VecDeque};

use bevy::math::Vec2;

use lynxwolf::config::TILE_SIZE;
use lynxwolf::level::data::Level;
use lynxwolf::objects::BURROW_HALF;
use lynxwolf::physics::PhysicsConfig;
use lynxwolf::physics::aabb::{Aabb, move_and_collide_with};
use lynxwolf::player::tuning::{JumpInput, JumpState, MovementTuning, horizontal_speed, step_jump};

use grid::Grid;
pub use plans::{End, Plan};

const DT: f32 = 1.0 / 60.0;
/// Two spots closer than this many px are the same spot.
const GRAIN: f32 = 4.0;
/// Longest move followed, in ticks.
const LONGEST: usize = 240;

pub struct Explorer {
    grid: Grid,
    start: Vec2,
    tuning: MovementTuning,
    gravity: PhysicsConfig,
}

/// Everywhere the search went.
pub struct Reach {
    /// Every box the wolf filled, by center rounded to 2 px.
    been: BTreeSet<(i32, i32)>,
    half: Vec2,
    height: i32,
}

impl Explorer {
    pub fn new(level: &Level, tuning: MovementTuning) -> Self {
        let (col, row) = level.layout.spawn;
        let half = tuning.hitbox / 2.0;
        let start = Vec2::new(
            (col as f32 + 0.5) * TILE_SIZE,
            row as f32 * TILE_SIZE + half.y,
        );
        Self {
            grid: Grid::new(level, half),
            start,
            tuning,
            gravity: PhysicsConfig::default(),
        }
    }

    /// Doors whose lever id is not in `open` stand in the way.
    pub fn with_doors(mut self, level: &Level, open: &[u8]) -> Self {
        self.grid.shut_doors(level, open);
        self
    }

    pub fn start(&self) -> Vec2 {
        self.start
    }

    /// Searches from the spawn.
    pub fn run(&self) -> Reach {
        self.run_from(self.start)
    }

    pub fn run_from(&self, start: Vec2) -> Reach {
        let mut reach = Reach {
            been: BTreeSet::new(),
            half: self.tuning.hitbox / 2.0,
            height: self.grid.height,
        };
        let mut known = BTreeSet::new();
        let mut queue = VecDeque::from([(start, 0.0f32)]);
        while let Some((at, launch)) = queue.pop_front() {
            let key = (
                (at.x / GRAIN).round() as i32,
                at.y.round() as i32,
                launch.round() as i32,
            );
            if !known.insert(key) {
                continue;
            }
            for plan in self.plans(launch > 0.0) {
                if plan.running && !self.has_run_up(at, plan.axis) {
                    continue;
                }
                let mut see = |at: Vec2, _| {
                    let spot = (at / 2.0).round();
                    reach.been.insert((spot.x as i32, spot.y as i32));
                };
                if let Some(end) = self.play(at, launch, plan, &mut see) {
                    queue.push_back((end.at, end.launch));
                }
            }
        }
        reach
    }

    pub fn plans(&self, launched: bool) -> Vec<Plan> {
        self.plans_with(launched, &[3, 60], &[8, 16, 24, 32, 44])
    }

    /// Every plan with these jump holds and moments to turn, in ticks.
    pub fn plans_with(&self, launched: bool, holds: &[usize], turns_at: &[usize]) -> Vec<Plan> {
        let windy = !self.grid.gusts.is_empty();
        plans::plans(launched, holds, turns_at, self.tuning.air_jumps > 0, windy)
    }

    /// A tile's width of ground behind the wolf to get up to speed on.
    pub fn has_run_up(&self, at: Vec2, axis: f32) -> bool {
        let behind = Aabb::new(
            at - Vec2::new(axis * TILE_SIZE / 2.0, 0.0),
            self.tuning.hitbox / 2.0,
        );
        let (full, planks) = self.grid.near(behind, false);
        let free = full.iter().all(|b| !b.overlaps(&behind));
        free && full.iter().chain(&planks).any(|b| behind.is_standing_on(b))
    }

    /// Follows one plan until the wolf stands still again (it brakes after a landing, as a
    /// player would), or is thrown up by what it landed on. `see` hears of every tick.
    pub fn play(
        &self,
        from: Vec2,
        launch: f32,
        plan: Plan,
        see: &mut impl FnMut(Vec2, usize),
    ) -> Option<End> {
        let half = self.tuning.hitbox / 2.0;
        let mut at = from;
        let run = self.tuning.max_run_speed;
        let mut v = Vec2::new(if plan.running { plan.axis * run } else { 0.0 }, launch);
        let mut state = JumpState::default();
        let mut grounded = launch == 0.0;
        let mut axis = plan.axis;
        let mut landed = false;
        for tick in 0..LONGEST {
            let end = |at, launch| {
                Some(End {
                    at,
                    launch,
                    ticks: tick + 1,
                })
            };
            if let Some((when, to)) = plan.turn
                && tick == when
                && !landed
            {
                axis = to;
            }
            if landed && grounded {
                axis = if v.x.abs() < 12.0 { 0.0 } else { -v.x.signum() };
            }
            let input = JumpInput {
                pressed: (plan.jump && tick == 0) || plan.again == Some(tick),
                held: tick < plan.hold || plan.again.is_some_and(|a| tick >= a),
            };
            v.x = horizontal_speed(v.x, axis, grounded, DT, &self.tuning);
            v.y = step_jump(&mut state, v.y, grounded, input, DT, &self.tuning);
            v.y = (v.y - self.gravity.gravity * DT).max(-self.gravity.max_fall_speed);
            let body = Aabb::new(at, half);
            let (full, planks) = self.grid.near(body, plan.fallen);
            let mut push = Vec2::ZERO;
            if plan.windy {
                push.x = self
                    .grid
                    .gusts
                    .iter()
                    .filter(|(zone, _)| zone.overlaps(&body))
                    .map(|(_, force)| force)
                    .sum();
            }
            let (next, hit) = move_and_collide_with(body, (v + push) * DT, &full, &planks);
            at = next;
            if hit.left || hit.right {
                v.x = 0.0;
            }
            if hit.floor || hit.ceiling {
                v.y = 0.0;
            }
            grounded = hit.floor;
            see(at, tick);
            if at.y < -TILE_SIZE * 4.0 {
                return None;
            }
            if let Some((_, out)) = self.grid.burrows.iter().find(|(mouth, _)| {
                Aabb::new(*mouth, BURROW_HALF).overlaps(&Aabb::new(at, half))
                    && (from - *mouth).length() > TILE_SIZE
            }) {
                return end(*out, 0.0);
            }
            if grounded {
                let feet = Aabb::new(at, half);
                if let Some(boost) = self.grid.launcher_under(feet) {
                    return end(at, self.tuning.jump_velocity * boost);
                }
                let moved = (at - from).abs();
                if plan.jump || launch > 0.0 || moved.y > 1.0 {
                    landed = true;
                }
                if landed && v.x.abs() < 12.0 {
                    return end(at, 0.0);
                }
                let walked = moved.x >= GRAIN * 2.0 || hit.left || hit.right;
                if !landed && (walked || (axis == 0.0 && !plan.fallen)) {
                    return end(at, 0.0);
                }
            }
        }
        None
    }

    /// Standing here does not last: the ground falls or fades.
    pub fn gives_way(&self, at: Vec2) -> bool {
        self.grid.stands_only_on(self.feet(at), &self.grid.brittle)
    }

    /// Standing on a moving platform (or where one passes).
    pub fn on_lift(&self, at: Vec2) -> bool {
        self.grid.stands_only_on(self.feet(at), &self.grid.lifts)
    }

    fn feet(&self, at: Vec2) -> Aabb {
        Aabb::new(at, self.tuning.hitbox / 2.0)
    }
}

impl Reach {
    /// Whether the wolf ever overlapped a box of `half` size centered on `tile`.
    pub fn touches(&self, tile: (usize, usize), half: Vec2) -> bool {
        let center =
            (Vec2::new(tile.0 as f32, (self.height - 1 - tile.1 as i32) as f32) + 0.5) * TILE_SIZE;
        let target = Aabb::new(center, half);
        self.been.iter().any(|(x, y)| {
            Aabb::new(Vec2::new(*x as f32, *y as f32) * 2.0, self.half).overlaps(&target)
        })
    }
}

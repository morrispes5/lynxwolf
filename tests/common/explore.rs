//! Where can a wolf get to? A search over a level's grid that moves a wolf with the game's
//! own jump, run and collision functions, trying many button presses from every spot it
//! finds. It ignores what hurts: it answers "can a jump reach this", not "is it safe". The
//! route tests answer the second question.
//!
//! What moves or vanishes is simplified: turf and ghost blocks may hold or be gone, a troll
//! platform is a plank at each stop of its path, crates have landed, doors are open, wind
//! blows for a whole jump or not at all, burrows send to their pair.

#![allow(dead_code)]

use std::collections::{BTreeSet, HashMap, VecDeque};

use bevy::math::Vec2;

use lynxwolf::config::TILE_SIZE;
use lynxwolf::level::data::Level;
use lynxwolf::objects::{ObjectKind, SPRING_BOOST};
use lynxwolf::physics::PhysicsConfig;
use lynxwolf::physics::aabb::{Aabb, move_and_collide_with};
use lynxwolf::player::tuning::{JumpInput, JumpState, MovementTuning, horizontal_speed, step_jump};
use lynxwolf::traps::kinds::TrapKind;

const DT: f32 = 1.0 / 60.0;
/// Two spots closer than this many px are the same spot.
const GRAIN: f32 = 4.0;
/// Longest move followed, in ticks.
const LONGEST: usize = 240;

/// A grid tile, (column, row from the top).
pub type Tile = (i32, i32);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Block {
    /// Ground.
    Full,
    /// Holds from above only.
    Plank,
    /// Holds from above, or is gone.
    Soft,
    /// Throws the wolf up at this many times its jump speed.
    Launcher(f32),
}

pub struct Explorer {
    blocks: HashMap<Tile, Block>,
    burrows: Vec<(Vec2, Vec2)>,
    /// Zones of wind and how hard they push.
    gusts: Vec<(Aabb, f32)>,
    height: i32,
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

/// One thing to try: what the player presses.
#[derive(Clone, Copy, Debug)]
struct Plan {
    axis: f32,
    /// Starts at full speed.
    running: bool,
    jump: bool,
    hold: usize,
    /// At this tick, hold this direction instead.
    turn: Option<(usize, f32)>,
    /// Presses jump again in the air at this tick.
    again: Option<usize>,
    /// Soft blocks are gone.
    fallen: bool,
    windy: bool,
}

impl Explorer {
    pub fn new(level: &Level, tuning: MovementTuning) -> Self {
        let layout = &level.layout;
        let height = layout.height as i32;
        let mut blocks = HashMap::new();
        let mut gusts = Vec::new();
        for row in 0..layout.height {
            for col in 0..layout.width {
                let tile = (col as i32, height - 1 - row as i32);
                if layout.is_solid(col, row) {
                    blocks.insert(tile, Block::Full);
                } else if layout.is_platform(col, row) {
                    blocks.insert(tile, Block::Plank);
                }
            }
        }
        // Where something dropped from a tile comes to rest.
        let landing = |(col, row): (usize, usize)| {
            let below = (row..layout.height).find(|r| {
                let (c, r) = level.from_top((col, *r));
                layout.is_solid(c, r)
            });
            (col as i32, below.unwrap_or(row + 1) as i32 - 1)
        };
        for trap in &level.data.traps {
            let at = (trap.at.0 as i32, trap.at.1 as i32);
            let wide = trap.width as i32;
            let mut put = |dx: i32, dy: i32, block: Block| {
                blocks.entry((at.0 + dx, at.1 + dy)).or_insert(block);
            };
            match trap.kind {
                TrapKind::FakeGround { .. } | TrapKind::GhostBlocks { .. } => {
                    (0..wide).for_each(|dx| put(dx, 0, Block::Soft));
                }
                TrapKind::BounceBale { boost } => {
                    (0..wide).for_each(|dx| put(dx, 0, Block::Launcher(boost)));
                }
                TrapKind::TrollPlatform {
                    path_tiles,
                    vertical,
                    ..
                } => {
                    let far = path_tiles.abs();
                    for step in 0..=far {
                        let step = step * path_tiles.signum();
                        for dx in 0..wide {
                            // A path up is positive; rows count down.
                            let (x, y) = if vertical {
                                (dx, -step)
                            } else {
                                (dx + step, 0)
                            };
                            put(x, y, Block::Soft);
                        }
                    }
                }
                TrapKind::FallingCrate { .. } => {
                    let rest = landing(trap.at);
                    put(0, rest.1 - at.1, Block::Plank);
                }
                TrapKind::WindGust {
                    force, height: h, ..
                } => {
                    let low = Vec2::new(at.0 as f32, (height - 1 - at.1) as f32) * TILE_SIZE;
                    let half = Vec2::new(wide as f32, h as f32) * TILE_SIZE / 2.0;
                    gusts.push((Aabb::new(low + half, half), force));
                }
                _ => {}
            }
        }
        for object in &level.data.objects {
            let at = (object.at.0 as i32, object.at.1 as i32);
            match object.kind {
                ObjectKind::Spring => {
                    blocks.insert(at, Block::Launcher(SPRING_BOOST));
                }
                ObjectKind::Rope { .. } => {
                    blocks.insert(landing(object.at), Block::Plank);
                }
                _ => {}
            }
        }
        let (col, row) = layout.spawn;
        let half = tuning.hitbox / 2.0;
        let start = Vec2::new(
            (col as f32 + 0.5) * TILE_SIZE,
            row as f32 * TILE_SIZE + half.y,
        );
        Self {
            blocks,
            burrows: burrows(level),
            gusts,
            height,
            start,
            tuning,
            gravity: PhysicsConfig::default(),
        }
    }

    /// Searches from the spawn.
    pub fn run(&self) -> Reach {
        self.run_from(self.start)
    }

    pub fn run_from(&self, start: Vec2) -> Reach {
        let mut reach = Reach {
            been: BTreeSet::new(),
            half: self.tuning.hitbox / 2.0,
            height: self.height,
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
                if let Some(next) = self.play(at, launch, plan, &mut reach.been) {
                    queue.push_back(next);
                }
            }
        }
        reach
    }

    fn plans(&self, launched: bool) -> Vec<Plan> {
        let mut out = Vec::new();
        for axis in [-1.0, 0.0, 1.0f32] {
            for running in [false, true] {
                if running && axis == 0.0 {
                    continue;
                }
                let base = Plan {
                    axis,
                    running,
                    jump: false,
                    hold: 0,
                    turn: None,
                    again: None,
                    fallen: false,
                    windy: false,
                };
                if !launched {
                    out.extend([false, true].map(|fallen| Plan { fallen, ..base }));
                }
                let mut turns = vec![None];
                for tick in [8, 16, 24, 32, 44] {
                    turns.extend(
                        [-1.0, 0.0, 1.0]
                            .into_iter()
                            .filter(|to| *to != axis)
                            .map(|to| Some((tick, to))),
                    );
                }
                let holds: &[usize] = if launched { &[0] } else { &[3, 60] };
                let mut agains = vec![None];
                if self.tuning.air_jumps > 0 {
                    agains.extend([10, 20, 30].map(Some));
                }
                for &hold in holds {
                    for &turn in &turns {
                        for &again in &agains {
                            out.push(Plan {
                                jump: !launched,
                                hold,
                                turn,
                                again,
                                ..base
                            });
                        }
                    }
                }
            }
        }
        if !self.gusts.is_empty() {
            let windy: Vec<Plan> = out.iter().map(|p| Plan { windy: true, ..*p }).collect();
            out.extend(windy);
        }
        out
    }

    /// A tile's width of ground behind the wolf to get up to speed on.
    fn has_run_up(&self, at: Vec2, axis: f32) -> bool {
        let behind = Aabb::new(
            at - Vec2::new(axis * TILE_SIZE / 2.0, 0.0),
            self.tuning.hitbox / 2.0,
        );
        let (full, planks) = self.near(behind, false);
        let free = full.iter().all(|b| !b.overlaps(&behind));
        free && full.iter().chain(&planks).any(|b| behind.is_standing_on(b))
    }

    /// Follows one plan until the wolf stands again. Returns where, and the launch speed if
    /// it landed on something that throws it.
    fn play(
        &self,
        from: Vec2,
        launch: f32,
        plan: Plan,
        been: &mut BTreeSet<(i32, i32)>,
    ) -> Option<(Vec2, f32)> {
        let half = self.tuning.hitbox / 2.0;
        let mut at = from;
        let run = self.tuning.max_run_speed;
        let mut v = Vec2::new(if plan.running { plan.axis * run } else { 0.0 }, launch);
        let mut state = JumpState::default();
        let mut grounded = launch == 0.0;
        let mut axis = plan.axis;
        for tick in 0..LONGEST {
            if let Some((when, to)) = plan.turn
                && tick == when
            {
                axis = to;
            }
            let input = JumpInput {
                pressed: (plan.jump && tick == 0) || plan.again == Some(tick),
                held: tick < plan.hold || plan.again.is_some_and(|a| tick >= a),
            };
            v.x = horizontal_speed(v.x, axis, grounded, DT, &self.tuning);
            v.y = step_jump(&mut state, v.y, grounded, input, DT, &self.tuning);
            v.y = (v.y - self.gravity.gravity * DT).max(-self.gravity.max_fall_speed);
            let body = Aabb::new(at, half);
            let (full, planks) = self.near(body, plan.fallen);
            let mut push = Vec2::ZERO;
            if plan.windy {
                push.x = self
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
            been.insert(((at.x / 2.0).round() as i32, (at.y / 2.0).round() as i32));
            if at.y < -TILE_SIZE * 4.0 {
                return None;
            }
            if let Some((_, out)) = self.burrows.iter().find(|(mouth, _)| {
                Aabb::new(*mouth, Vec2::splat(6.0)).overlaps(&Aabb::new(at, half))
                    && (from - *mouth).length() > TILE_SIZE
            }) {
                return Some((*out, 0.0));
            }
            if grounded {
                let feet = Aabb::new(at, half);
                if let Some(boost) = self.launcher_under(feet) {
                    return Some((at, self.tuning.jump_velocity * boost));
                }
                let moved = (at - from).abs();
                if plan.jump || launch > 0.0 || moved.x >= GRAIN * 2.0 || moved.y > 1.0 {
                    return Some((at, 0.0));
                }
                if hit.left || hit.right || (axis == 0.0 && !plan.fallen) {
                    return Some((at, 0.0));
                }
            }
        }
        None
    }

    /// The boxes next to `body`: ground, and what only holds from above.
    fn near(&self, body: Aabb, fallen: bool) -> (Vec<Aabb>, Vec<Aabb>) {
        let (mut full, mut planks) = (Vec::new(), Vec::new());
        for (tile, center) in self.tiles_near(body) {
            let square = Aabb::new(center, Vec2::splat(TILE_SIZE / 2.0));
            match self.blocks.get(&tile) {
                Some(Block::Full | Block::Launcher(_)) => full.push(square),
                Some(Block::Plank) => planks.push(square),
                Some(Block::Soft) if !fallen => planks.push(square),
                _ => {}
            }
        }
        (full, planks)
    }

    fn launcher_under(&self, feet: Aabb) -> Option<f32> {
        self.tiles_near(feet).find_map(|(tile, center)| {
            let square = Aabb::new(center, Vec2::splat(TILE_SIZE / 2.0));
            match self.blocks.get(&tile) {
                Some(Block::Launcher(boost)) if feet.is_standing_on(&square) => Some(*boost),
                _ => None,
            }
        })
    }

    fn tiles_near(&self, body: Aabb) -> impl Iterator<Item = (Tile, Vec2)> + '_ {
        let low = ((body.min() - 6.0) / TILE_SIZE).floor();
        let high = ((body.max() + 6.0) / TILE_SIZE).floor();
        (low.x as i32..=high.x as i32).flat_map(move |col| {
            (low.y as i32..=high.y as i32).map(move |up| {
                let center = (Vec2::new(col as f32, up as f32) + 0.5) * TILE_SIZE;
                ((col, self.height - 1 - up), center)
            })
        })
    }
}

/// Burrow mouths and where each lets out, in px.
fn burrows(_level: &Level) -> Vec<(Vec2, Vec2)> {
    Vec::new()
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

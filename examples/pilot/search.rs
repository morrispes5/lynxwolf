//! Plays a stage in the real game with key presses, to prove it can be done without a death.
//! It plans on the grid (`plan.rs`) and presses the keys in the game (`moves.rs`). When that
//! kills the wolf it starts over, plays the same keys again up to that point, and waits a
//! little longer or takes another way.

use bevy::prelude::*;

use crate::explore::Explorer;
use crate::keylog::{Held, Run};
use crate::moves::{act, go, speed, walk_end};
use crate::plan::{Key, Map, danger, key_of, ways};
use lynxwolf::config::TILE_SIZE;
use lynxwolf::level::data::Level;
use lynxwolf::physics::aabb::Aabb;
use lynxwolf::player::tuning::MovementTuning;
use lynxwolf::sheep::SHEEP_SIZE;
use lynxwolf::traps::kinds::TrapKind;

/// Where the run has to go, in order.
#[derive(Clone, Copy, Debug)]
pub enum Goal {
    /// Touch the lever at this tile (column, row from the top); its doors are open from then on.
    Lever(u8, usize, usize),
    /// Run at the sheep until it is caught; the tile is where it gets stuck.
    Catch(usize, usize),
    /// Land on the head of the wolf in disguise there.
    Stomp(usize, usize),
}

impl Goal {
    fn tile(self) -> (usize, usize) {
        match self {
            Goal::Lever(_, c, r) | Goal::Catch(c, r) | Goal::Stomp(c, r) => (c, r),
        }
    }

    fn ends(self) -> bool {
        matches!(self, Goal::Catch(..) | Goal::Stomp(..))
    }
}

/// How long to wait before a move, in ticks, tried in this order.
const WAIT_STEP: usize = 6;
const WAIT_MOST: usize = 300;
/// A move must also work this many waits later in a row, so no step needs a perfect press.
const SAFE: usize = 3;

pub struct Pilot<'a> {
    level: &'a Level,
    file: &'a str,
    stage: u32,
    /// Runs started, for the report.
    pub tries: usize,
    pub notes: Vec<String>,
    /// Prints every step.
    pub talk: bool,
    /// Called with the goals done and the keys so far whenever it gets closer.
    pub save: Option<fn(u32, usize, &[Held])>,
    /// Starts from these goals done and keys, not from the spawn.
    pub resume: Option<(usize, Vec<Held>)>,
    done: usize,
    best: f32,
}

impl<'a> Pilot<'a> {
    pub fn new(level: &'a Level, file: &'a str) -> Self {
        Self {
            level,
            file,
            stage: level.data.id,
            tries: 0,
            notes: Vec::new(),
            talk: false,
            save: None,
            resume: None,
            done: 0,
            best: f32::INFINITY,
        }
    }

    /// Stands still. In a gust that takes a hand on the keys.
    fn wait(&self, run: &mut Run, ticks: usize) {
        let home = run.at();
        let height = self.level.layout.height as f32;
        let gusty = self.level.data.traps.iter().any(|t| {
            let (col, row) = (t.at.0 as f32, height - 1.0 - t.at.1 as f32);
            matches!(t.kind, TrapKind::WindGust { .. })
                && (col..=col + t.width as f32).contains(&(home.x / TILE_SIZE))
                && (home.y / TILE_SIZE - row).abs() < 3.0
        });
        for _ in 0..ticks {
            let off = home.x - run.at().x;
            let push = gusty && off.abs() > 1.5;
            go(run, if push { off.signum() } else { 0.0 }, false);
        }
    }

    fn replay(&mut self, keys: &[Held]) -> Run {
        self.tries += 1;
        let mut run = Run::new(self.file, self.stage);
        for held in keys {
            run.press(*held);
        }
        run
    }

    /// Plays all goals. Returns the finished run, or why it is stuck.
    pub fn fly(&mut self, goals: &[Goal]) -> Result<Run, String> {
        let (done, keys) = self.resume.take().unwrap_or_default();
        let mut run = self.replay(&keys);
        if run.deaths() > 0 {
            return Err("the way to resume from is deadly now".into());
        }
        let mut open = Vec::new();
        for (i, goal) in goals.iter().enumerate() {
            if i < done {
                if let Goal::Lever(id, ..) = goal {
                    open.push(*id);
                }
                continue;
            }
            self.done = i;
            self.best = f32::INFINITY;
            let explorer =
                Explorer::new(self.level, MovementTuning::default()).with_doors(self.level, &open);
            let (col, row) = goal.tile();
            let height = self.level.layout.height;
            let center = (Vec2::new(col as f32, (height - 1 - row) as f32) + 0.5) * TILE_SIZE;
            let mut target = Aabb::new(center, Vec2::new(5.0, 7.0));
            let mut danger = danger(self.level);
            if let Goal::Stomp(..) = goal {
                // Its head from above; anything else of it bites.
                let feet = center.y - TILE_SIZE / 2.0;
                let head = feet + SHEEP_SIZE.y;
                target = Aabb::new(Vec2::new(center.x, head + 2.0), Vec2::new(5.0, 2.0));
                let body = Vec2::new(SHEEP_SIZE.x + 4.0, SHEEP_SIZE.y - 2.0) / 2.0;
                danger.push(Aabb::new(Vec2::new(center.x, feet + body.y), body));
            }
            let at = run.at();
            let began = std::time::Instant::now();
            let map = Map::new(&explorer, danger, (at, 0.0), target);
            if self.talk {
                eprintln!(
                    "{goal:?}: {} spots in {:.1?}",
                    map.cost.len(),
                    began.elapsed()
                );
            }
            if map.from(at, 0.0).is_none() {
                return Err(format!(
                    "{goal:?}: no way there from {:?}",
                    self.tile_of(at)
                ));
            }
            let mut budget = 900;
            run = self
                .leg(
                    &explorer,
                    &map,
                    run,
                    0.0,
                    *goal,
                    &mut Vec::new(),
                    &mut budget,
                )
                .ok_or_else(|| format!("{goal:?}: {}", self.notes.join("; ")))?;
            if let Goal::Lever(id, ..) = goal {
                open.push(*id);
            }
        }
        Ok(run)
    }

    pub fn tile_of(&self, at: Vec2) -> (i32, i32) {
        let up = (at.y / TILE_SIZE).floor() as i32;
        (
            (at.x / TILE_SIZE).floor() as i32,
            self.level.layout.height as i32 - 1 - up,
        )
    }

    fn reached(&self, run: &mut Run, map: &Map, goal: Goal) -> bool {
        if goal.ends() {
            return run.caught().is_some();
        }
        let half = MovementTuning::default().hitbox / 2.0;
        let at = run.at();
        Aabb::new(at, half).overlaps(&map.target)
    }

    /// One move after another until the goal, going back a move when stuck.
    #[allow(clippy::too_many_arguments)]
    fn leg(
        &mut self,
        explorer: &Explorer,
        map: &Map,
        run: Run,
        launch: f32,
        goal: Goal,
        been: &mut Vec<Key>,
        budget: &mut usize,
    ) -> Option<Run> {
        let mut run = run;
        let depth = been.len();
        if depth > 120 {
            return None;
        }
        let keys = run.keys.clone();
        let here = run.at();
        let before = map.from(here, launch).unwrap_or(f32::INFINITY);
        if before < self.best {
            self.best = before;
            if let Some(save) = self.save {
                save(self.stage, self.done, &keys);
            }
        }
        been.push(key_of(here, launch));
        let found = self.moves(
            explorer,
            map,
            (run, keys, here, launch, before),
            goal,
            been,
            budget,
        );
        been.pop();
        found
    }

    /// Every way on from `here`, at every wait, until one leads to the goal.
    #[allow(clippy::type_complexity)]
    fn moves(
        &mut self,
        explorer: &Explorer,
        map: &Map,
        (run, keys, here, launch, before): (Run, Vec<Held>, Vec2, f32, f32),
        goal: Goal,
        been: &mut Vec<Key>,
        budget: &mut usize,
    ) -> Option<Run> {
        let depth = been.len();
        let mut run = run;
        let vx = speed(&mut run).x;
        let mut spare = Some(run);
        let waits = if launch > 0.0 {
            0
        } else {
            WAIT_MOST / WAIT_STEP
        };
        let choices = ways(explorer, map, here, vx, launch).len().clamp(1, 5);
        for most in [160.0, 128.0, 96.0, 64.0] {
            for choice in 0..choices {
                let mut good: Vec<(usize, Run, f32)> = Vec::new();
                // Tries in a row that lived but got nowhere: waiting seldom helps those, so
                // only look now and then.
                let mut idle = 0;
                let mut led_nowhere = 0;
                for wait in 0..=waits {
                    if idle > 2 && wait % 12 != 0 {
                        continue;
                    }
                    if *budget == 0 {
                        return None;
                    }
                    *budget -= 1;
                    let mut run = match spare.take() {
                        Some(run) => run,
                        None => self.replay(&keys),
                    };
                    self.wait(&mut run, wait * WAIT_STEP);
                    let began = std::time::Instant::now();
                    let tried = self.one_move(explorer, map, &mut run, launch, choice, most, goal);
                    if self.talk {
                        eprintln!(
                            "      way {choice} wait {wait}: {:?} dead {} at {:?} in {:.2?}",
                            tried,
                            run.deaths(),
                            run.at(),
                            began.elapsed()
                        );
                    }
                    let Some((ok, next, planned)) = tried else {
                        // Dead while waiting: later waits are no better.
                        if run.deaths() > 0 && run.keys.len() <= keys.len() + wait * WAIT_STEP {
                            break;
                        }
                        good.clear();
                        continue;
                    };
                    let after = map.from(run.at(), next).unwrap_or(f32::INFINITY);
                    let back = been.contains(&key_of(run.at(), next));
                    // Closer, or a step back that was meant as one.
                    let as_meant = after < before - 2.0 || after < planned + 12.0;
                    // Ground that gives way, or under a crate: only when nothing else works.
                    let shaky = most > 64.0 && next == 0.0 && explorer.gives_way(run.at());
                    if !ok && (back || !as_meant || shaky) {
                        good.clear();
                        idle += 1;
                        continue;
                    }
                    idle = 0;
                    good.push((wait, run, next));
                    let need = if waits == 0 { 1 } else { SAFE };
                    if good.len() < need {
                        continue;
                    }
                    let (_, run, next) = good.swap_remove(need / 2);
                    good.clear();
                    let mut run = run;
                    if self.reached(&mut run, map, goal) {
                        return Some(run);
                    }
                    let at = run.at();
                    if self.talk {
                        eprintln!(
                            "{depth:3} at {:?}, way {choice}, waited {wait}, t {}, {} runs",
                            self.tile_of(at),
                            run.keys.len(),
                            self.tries
                        );
                    }
                    if let Some(done) = self.leg(explorer, map, run, next, goal, been, budget) {
                        return Some(done);
                    }
                    self.notes.push(format!("stuck at {:?}", self.tile_of(at)));
                    led_nowhere += 1;
                    if led_nowhere > 1 {
                        break;
                    }
                    if self.notes.len() > 12 {
                        self.notes.remove(0);
                    }
                }
            }
        }
        None
    }

    /// Waits are over: picks way number `choice` from where the wolf is now and does it.
    /// `None` if the wolf died; else whether the goal was reached and the launch speed.
    #[allow(clippy::too_many_arguments)]
    fn one_move(
        &mut self,
        explorer: &Explorer,
        map: &Map,
        run: &mut Run,
        launch: f32,
        choice: usize,
        most: f32,
        goal: Goal,
    ) -> Option<(bool, f32, f32)> {
        if run.over() {
            return (run.deaths() == 0).then_some((true, 0.0, 0.0));
        }
        let at = run.at();
        let vx = speed(run).x;
        let ways = ways(explorer, map, at, vx, launch);
        let (plan, rest) = *ways.get(choice)?;
        let to = if plan.jump || launch > 0.0 {
            0.0
        } else {
            walk_end(explorer, map, at, plan, most)
        };
        if self.talk {
            eprintln!("      from {at} to {to} {plan:?} of {}", ways.len());
        }
        let next = act(run, plan, launch > 0.0, to);
        if run.deaths() > 0 {
            return None;
        }
        Some((self.reached(run, map, goal), next, rest))
    }
}

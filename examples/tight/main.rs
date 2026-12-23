//! How tight is each stage? A recorded run is played again in the real headless game, with
//! one decision at a time taken early or late, to find the window in which it still works.
//!
//! ```text
//! cargo run --example tight                     # every stage with keys
//! cargo run --example tight -- 27 22            # these stages
//! cargo run --example tight -- out=table.md     # also write the Markdown there
//! cargo run --example tight -- 21 at=10.3       # one decision, tried at every tick
//! ```
//!
//! Stages 21 to 30 use the pilot's runs (`tests/act_three/keys/`). Stages 11 to 20 use the
//! keys their full-clear tests press, which have to be logged first:
//!
//! ```text
//! LYNXWOLF_KEYLOG="$PWD/target/keylog" cargo test --test act_two full_clear
//! cargo run --example tight -- keys=target/keylog
//! ```
//!
//! Stages 1 to 10 have no scripted run from the spawn to the catch, so they are left out.
//!
//! A **decision** is a jump (press and release moved together), how long a jump is held, or
//! a start, stop or turn. Each is moved up to 0.2 s early and late while every other key
//! stays; if the wolf stood still before it, everything after moves with it, so only the
//! time changes (what a trap on a clock cares about). It **works** if the wolf lives and
//! still stands where the recorded run next stood (same height, within three tiles: less
//! than that is drift, which a person corrects by looking). The **window** is the unbroken
//! range of offsets that work, to the tick. One under 0.25 s is tried again with the jump held
//! shorter or longer, with the air steering moved too, and at other moments: that is the
//! "wider way". A person is about 0.15 s early or late, so under 0.10 s is very tight.
//!
//! Read it as a guide, not a proof: it judges one recorded way through.
//! - A **stop or turn** that is moved leaves the wolf a few px off, and every later key is
//!   still pressed at the same tick. If the recorded run then jumps at the very edge of a
//!   window, one tick is "too early" although a person would just jump by eye. So these are
//!   listed apart.
//! - A start or drop that meets a trap on a clock shows what is left of the opening the run
//!   took, not the whole opening, and the next opening is not looked for when moving.

#[allow(dead_code)]
#[path = "../../tests/common/keylog.rs"]
mod keylog;
#[path = "../../tests/common/keys.rs"]
mod keys;
#[path = "../../tests/common/setup.rs"]
mod setup;

mod actions;
mod judge;
mod report;
mod sight;
mod sim;
mod window;

use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use actions::{Action, Kind};
use keylog::Held;
use lynxwolf::level::LevelBounds;
use report::StageReport;
use sim::{Sim, Tick};

/// Two games at a time, so the machine stays usable.
const WORKERS: usize = 2;

/// One measured decision.
pub struct Spot {
    pub at_s: f32,
    pub what: &'static str,
    pub tile: (i32, i32),
    pub window: isize,
    pub early: isize,
    pub late: isize,
    pub other: Option<window::Other>,
    pub kill: Option<sight::Kill>,
    /// The landing was not on screen when the jump was made.
    pub blind: bool,
}

impl Spot {
    pub fn best(&self) -> isize {
        self.other.map_or(self.window, |o| o.ticks.max(self.window))
    }
}

/// Runs `each` over `items` on [`WORKERS`] threads, keeping the order.
fn in_parallel<T: Sync, R: Send>(items: &[T], each: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let done: Vec<Mutex<Option<R>>> = items.iter().map(|_| Mutex::new(None)).collect();
    std::thread::scope(|scope| {
        for _ in 0..WORKERS {
            scope.spawn(|| {
                while let Some(item) = items.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let at = items.iter().position(|i| std::ptr::eq(i, item));
                    if let Some(Ok(mut slot)) = at.map(|i| done[i].lock()) {
                        *slot = Some(each(item));
                    }
                }
            });
        }
    });
    done.into_iter()
        .filter_map(|m| m.into_inner().ok().flatten())
        .collect()
}

/// The longest time between two flags (or the spawn, or the catch), in seconds.
fn longest_stretch(base: &[Tick], bounds: &LevelBounds) -> (f32, String) {
    let mut marks = vec![(0, sight::tile(base[0].spawn, bounds))];
    for (i, pair) in base.windows(2).enumerate() {
        if pair[0].spawn != pair[1].spawn {
            marks.push((i + 1, sight::tile(pair[1].spawn, bounds)));
        }
    }
    let end = base.len() - 1;
    marks.push((end, sight::tile(base[end].at, bounds)));
    let flags = marks.len() - 2;
    marks
        .windows(2)
        .enumerate()
        .max_by_key(|(_, p)| p[1].0 - p[0].0)
        .map(|(n, p)| {
            let name = |k: usize, tile: (i32, i32)| {
                let word = match k {
                    0 => "spawn",
                    k if k > flags => "catch",
                    _ => "flag",
                };
                format!("{word} {},{}", tile.0, tile.1)
            };
            let what = format!("{} to {}", name(n, p[0].1), name(n + 1, p[1].1));
            ((p[1].0 - p[0].0) as f32 / 60.0, what)
        })
        .unwrap_or_default()
}

/// Plays the recorded keys to the catch: the run everything is compared with.
fn baseline(stage: u32, keys: &[Held]) -> Option<(Vec<Tick>, LevelBounds)> {
    // The recorded run, as far as the catch.
    let mut sim = Sim::new(stage);
    let mut base = Vec::new();
    for &held in keys {
        base.push(sim.step(held));
        if sim.died().is_some() {
            eprintln!(
                "stage {stage}: the recorded run dies at tick {}",
                base.len()
            );
            return None;
        }
        if sim.caught() {
            break;
        }
    }
    if !sim.caught() {
        eprintln!("stage {stage}: the recorded run does not catch the sheep");
        return None;
    }
    let bounds = *sim.run.app.world().resource::<LevelBounds>();
    Some((base, bounds))
}

/// Every offset of the decisions taken at `at_s`, one line each: to check a row of the table.
fn detail(stage: u32, keys: &[Held], at_s: f32) {
    let Some((base, bounds)) = baseline(stage, keys) else {
        return;
    };
    let keys = &keys[..base.len()];
    for a in actions::actions(keys, &base) {
        if (a.from as f32 / 60.0 - at_s).abs() > 0.05 {
            continue;
        }
        let goal = judge::goal_of(&base, a);
        println!(
            "{:?} at tick {} to {}, tile {:?}, goal tick {} tile {:?}",
            a.kind,
            a.from,
            a.to,
            sight::tile(base[a.from].at, &bounds),
            goal.tick,
            sight::tile(goal.at, &bounds),
        );
        for d in -window::REACH..=window::REACH {
            let result = match actions::shifted(keys, a, d, 0) {
                None => "cannot move that far".to_string(),
                Some((changed, late)) => match judge::play(stage, &changed, goal, late) {
                    Ok(()) => "works".to_string(),
                    Err(f) => {
                        let how = if f.cause.is_some() { "dies" } else { "misses" };
                        let tile = sight::tile(f.at, &bounds);
                        format!("{how} at tick {}, last at {tile:?}", f.tick)
                    }
                },
            };
            println!("{d:+3}: {result}");
        }
    }
}

fn measure(stage: u32, keys: &[Held]) -> Option<StageReport> {
    let (base, bounds) = baseline(stage, keys)?;
    let keys = &keys[..base.len()];
    let positions: Vec<_> = base.iter().map(|t| t.at).collect();
    let camera = sight::camera(&positions, &bounds);
    let decisions: Vec<Action> = actions::actions(keys, &base);
    let spots = in_parallel(&decisions, |&a| {
        let goal = judge::goal_of(&base, a);
        let w = window::window(stage, keys, a, goal)?;
        let open = w.before.is_none() && w.after.is_none();
        let other = (!open && w.kill().is_some_and(|f| f.cause.is_some()))
            .then(|| window::alternatives(stage, keys, a, goal, w.ticks()))
            .flatten();
        let kill = w.kill().and_then(|fail| {
            let cause = fail.cause?;
            let d = [(w.after, w.late + 1), (w.before, w.early - 1)]
                .into_iter()
                .filter(|(f, _)| f.is_some_and(|f| f.tick == fail.tick && f.at == fail.at))
                .map(|(_, d)| d)
                .next()?;
            let (changed, _) = actions::shifted(keys, a, d, 0)?;
            sight::inspect(stage, &changed, fail.tick, cause)
        });
        let blind = a.kind == Kind::Jump
            && !goal.catch
            && !sight::on_screen(camera[a.from], goal.at, bevy::math::Vec2::ZERO);
        Some(Spot {
            at_s: a.from as f32 / 60.0,
            what: match (a.kind, a.rest) {
                (Kind::Jump, false) => "jump",
                (Kind::Jump, true) => "jump from rest",
                (Kind::Hold, _) => "jump length",
                (Kind::Move, false) => "stop or turn",
                (Kind::Move, true) => "go",
            },
            tile: sight::tile(base[a.from.min(base.len() - 1)].at, &bounds),
            window: if open { 99 } else { w.ticks() },
            early: w.early,
            late: w.late,
            other,
            kill,
            blind,
        })
    });
    let unjudged = spots.iter().filter(|s| s.is_none()).count();
    let (stretch_s, stretch) = longest_stretch(&base, &bounds);
    Some(StageReport {
        stage,
        seconds: base.len() as f32 / 60.0,
        jumps: decisions.iter().filter(|a| a.kind == Kind::Jump).count(),
        decisions: decisions.len(),
        unjudged,
        stretch_s,
        stretch,
        spots: spots.into_iter().flatten().collect(),
    })
}

/// The keys of one stage, if there are any.
fn keys_of(stage: u32, logged: &str) -> Option<Vec<Held>> {
    let path = if stage > 20 {
        format!("tests/act_three/keys/stage_{stage}.txt")
    } else {
        format!("{logged}/stage_{stage}_full_clear.txt")
    };
    std::fs::read_to_string(path)
        .ok()
        .map(|t| keylog::read_keys(&t))
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let value = |name: &str| args.iter().find_map(|a| a.strip_prefix(name));
    let logged = value("keys=").unwrap_or("target/keylog");
    let asked: Vec<u32> = args.iter().filter_map(|a| a.parse().ok()).collect();
    let stages = if asked.is_empty() {
        (1..=30).collect()
    } else {
        asked
    };
    let mut table = String::new();
    for stage in stages {
        let Some(keys) = keys_of(stage, logged) else {
            continue;
        };
        if let Some(at) = value("at=").and_then(|a| a.parse().ok()) {
            detail(stage, &keys, at);
            continue;
        }
        let began = std::time::Instant::now();
        let Some(report) = measure(stage, &keys) else {
            continue;
        };
        let text = report.markdown();
        print!("{text}");
        eprintln!("stage {stage} took {:.0} s", began.elapsed().as_secs_f32());
        table += &text;
        if let Some(path) = value("out=")
            && let Err(err) = std::fs::write(path, &table)
        {
            eprintln!("{path}: {err}");
        }
    }
}

//! Bug hunt: presses random keys in the real headless game and writes down what must never
//! happen. `cargo run --example monkey -- 1 30 600` plays stages 1 to 30 for 600 s of game
//! time each. A fourth number is the seed.
//!
//! Looked for: a panic, the wolf outside the level or inside the ground while alive, a
//! death within half a second of coming back, and places it could not leave in 25 s.

#[path = "../../tests/common/explore/mod.rs"]
mod explore;
mod flags;
// Shared with the pilot; the monkey needs only a part of it.
#[allow(dead_code)]
#[path = "../../tests/common/keylog.rs"]
mod keylog;
#[path = "../../tests/common/keys.rs"]
mod keys;
mod menus;
#[path = "../../tests/common/setup.rs"]
mod setup;

use std::collections::BTreeMap;

use bevy::prelude::*;
use explore::Explorer;
use explore::dead_ends::stands;
use keylog::{Held, Run};
use lynxwolf::config::TILE_SIZE;
use lynxwolf::flow::PlayPhase;
use lynxwolf::level::data::{Level, parse_level};
use lynxwolf::level::{LEVEL_FILES, tile_center};
use lynxwolf::physics::{Position, PreviousPosition, Velocity};
use lynxwolf::player::Player;
use lynxwolf::player::tuning::MovementTuning;
use lynxwolf::save::Progress;
use lynxwolf::settings::{Settings, WolfSkin};

const TICKS: usize = 60;
const STUCK_S: usize = 25;

/// xorshift: the same seed plays the same game.
struct Dice(u64);
impl Dice {
    fn roll(&mut self, below: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % below.max(1) as u64) as usize
    }
    fn between(&mut self, low: usize, high: usize) -> usize {
        low + self.roll(high - low + 1)
    }
}

/// Thumbs that hold keys for a random while, mostly one way for some seconds.
struct Thumbs {
    way: i32,
    way_for: usize,
    now: i32,
    now_for: usize,
    jump: bool,
    jump_for: usize,
}
impl Thumbs {
    fn next(&mut self, dice: &mut Dice) -> Held {
        if self.way_for == 0 {
            self.way = if dice.roll(2) == 0 { -1 } else { 1 };
            self.way_for = dice.between(2 * TICKS, 9 * TICKS);
        }
        if self.now_for == 0 {
            self.now = match dice.roll(10) {
                0 => 0,
                1 | 2 => -self.way,
                _ => self.way,
            };
            self.now_for = dice.between(4, 70);
        }
        if self.jump_for == 0 {
            self.jump = !self.jump;
            self.jump_for = if self.jump {
                dice.between(2, 30)
            } else {
                dice.between(2, 40)
            };
        }
        self.way_for -= 1;
        self.now_for -= 1;
        self.jump_for -= 1;
        Held {
            left: self.now < 0,
            right: self.now > 0,
            jump: self.jump,
        }
    }
}

fn put(run: &mut Run, to: Vec2) {
    let world = run.app.world_mut();
    let mut q = world
        .query_filtered::<(&mut Position, &mut PreviousPosition, &mut Velocity), With<Player>>();
    if let Ok((mut pos, mut prev, mut vel)) = q.single_mut(world) {
        pos.0 = to;
        prev.0 = to;
        vel.0 = Vec2::ZERO;
    }
}

fn play(id: u32, level: &Level, seconds: usize, dice: &mut Dice) {
    let coat = std::env::args().find_map(|a| {
        WolfSkin::ALL
            .into_iter()
            .find(|c| format!("{c:?}").eq_ignore_ascii_case(&a))
    });
    let file = format!("stage_{id:02}.ron");
    let spots = stands(level, &Explorer::new(level, MovementTuning::default()));
    let layout = &level.layout;
    let tile = |at: Vec2| {
        (
            (at.x / TILE_SIZE).floor() as i64,
            layout.height as i64 - 1 - (at.y / TILE_SIZE).floor() as i64,
        )
    };
    let mut found: BTreeMap<String, usize> = BTreeMap::new();
    let mut note = |what: String| *found.entry(what).or_default() += 1;
    let (mut left, mut games, mut deaths_all, mut clears) = (seconds * TICKS, 0, 0, 0);
    while left > 0 {
        games += 1;
        let mut run = Run::new(&file, id);
        if let Some(coat) = coat {
            run.app
                .world_mut()
                .resource_mut::<Progress>()
                .coats
                .insert(coat);
            run.app.world_mut().resource_mut::<Settings>().skin = coat;
        }
        let from = if games % 3 == 1 || spots.is_empty() {
            None
        } else {
            Some(spots[dice.roll(spots.len())])
        };
        if let Some(spot) = from {
            let (c, r) = level.from_top(spot);
            put(&mut run, tile_center(c, r) + Vec2::new(0.0, 1.0));
        }
        let mut thumbs = Thumbs {
            way: 1,
            way_for: 0,
            now: 0,
            now_for: 0,
            jump: false,
            jump_for: 10,
        };
        let (mut low, mut high, mut since) = (Vec2::INFINITY, Vec2::NEG_INFINITY, 0);
        let (mut deaths, mut back_at, mut buried, mut outside) = (0, usize::MAX, 0, 0);
        let game = left.min(90 * TICKS);
        for t in 0..game {
            left -= 1;
            run.press(thumbs.next(dice));
            if let Some(how) = run.caught() {
                clears += 1;
                note(format!("caught {how:?}"));
                break;
            }
            let at = run.at();
            let phase = *run.app.world().resource::<State<PlayPhase>>().get();
            if phase != PlayPhase::Running {
                since = t;
                (low, high) = (at, at);
                continue;
            }
            if run.deaths() > deaths {
                deaths = run.deaths();
                deaths_all += 1;
                if back_at != usize::MAX && t - back_at < 65 {
                    note(format!(
                        "dead again after {} ticks near {:?}",
                        (t - back_at) / 10 * 10,
                        tile(at)
                    ));
                }
                back_at = t;
                since = t;
                (low, high) = (Vec2::INFINITY, Vec2::NEG_INFINITY);
                continue;
            }
            if !at.is_finite() {
                note(format!("position {at:?}"));
                break;
            }
            let (c, r) = tile(at);
            let inside = c >= 0 && r >= 0 && c < layout.width as i64 && r < layout.height as i64;
            outside = if inside { 0 } else { outside + 1 };
            if outside == 90 {
                note(format!("outside at {:?}", (c, r)));
                break;
            }
            let (gc, gr) = (c.max(0) as usize, r.max(0) as usize);
            let solid = inside && {
                let (gc, gr) = level.from_top((gc, gr));
                layout.is_solid(gc, gr)
            };
            buried = if solid { buried + 1 } else { 0 };
            if buried == 3 {
                note(format!("in the ground at {:?}", (c, r)));
            }
            (low, high) = (low.min(at), high.max(at));
            let room = high - low;
            if room.x > 5.0 * TILE_SIZE || room.y > 5.0 * TILE_SIZE {
                (low, high, since) = (at, at, t);
            } else if t - since >= STUCK_S * TICKS {
                let (a, b) = (tile(low), tile(high));
                note(format!(
                    "stuck in cols {}-{} rows {}-{}",
                    a.0, b.0, b.1, a.1
                ));
                break;
            }
        }
    }
    println!(
        "stage {id:02}: {games} games, {deaths_all} deaths, {clears} clears, {} spots",
        spots.len()
    );
    for (what, times) in found {
        println!("    {times:4} x {what}");
    }
}

fn main() {
    let n: Vec<u64> = std::env::args()
        .skip(1)
        .filter_map(|a| a.parse().ok())
        .collect();
    let get = |i: usize, or: u64| n.get(i).copied().unwrap_or(or);
    let (first, last, seconds) = (get(0, 1) as u32, get(1, 30) as u32, get(2, 60) as usize);
    if std::env::args().any(|a| a == "menus") {
        let mut dice = Dice(get(0, 7) * 7919 + 1);
        menus::play(get(1, 20) as usize, get(2, 400) as usize, &mut dice);
        return;
    }
    for id in first..=last {
        let file = format!("stage_{id:02}.ron");
        let Some((_, text)) = LEVEL_FILES.iter().find(|(f, _)| *f == file) else {
            continue;
        };
        match parse_level(text) {
            Ok(level) if std::env::args().any(|a| a == "flags") => flags::check(id, &level),
            Ok(level) => {
                let mut dice = Dice(get(3, 7) * 7919 + u64::from(id) * 104_729 + 1);
                play(id, &level, seconds, &mut dice);
            }
            Err(why) => println!("{file}: {why}"),
        }
    }
}

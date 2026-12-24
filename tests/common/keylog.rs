//! A run as the keys held in every tick: recording it, writing it down and playing it back.
//! `examples/pilot` records the ways through Act III and `tests/act_three` plays them back.

use bevy::ecs::schedule::{Schedules, SingleThreadedExecutor};
use bevy::prelude::*;

use super::keys::key;
use super::setup::{base_app, load, tick};
use lynxwolf::death::DeathCounter;
use lynxwolf::physics::Position;
use lynxwolf::player::Player;
use lynxwolf::sheep::{CatchMethod, StageCleared};

/// Keys held in one tick.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Held {
    pub left: bool,
    pub right: bool,
    pub jump: bool,
}
#[derive(Resource, Default)]
struct Clears(Vec<StageCleared>);

fn record(mut cleared: MessageReader<StageCleared>, mut seen: ResMut<Clears>) {
    seen.0.extend(cleared.read().copied());
}

/// The game being played, and every key pressed so far.
pub struct Run {
    pub app: App,
    pub keys: Vec<Held>,
    held: Held,
    stage: u32,
}

impl Run {
    pub fn new(file: &str, stage: u32) -> Self {
        Self::with_save(file, stage, None)
    }

    /// Replay with the previous stage's progress, using the normal save loader.
    pub fn with_save(file: &str, stage: u32, save: Option<String>) -> Self {
        let mut app = base_app(save);
        load(&mut app, file);
        app.init_resource::<Clears>()
            .add_systems(FixedPostUpdate, record);
        // One thread, like the web build: the same keys always give the same run, and it is
        // about five times faster than handing each tick to a thread pool.
        let mut schedules = app.world_mut().resource_mut::<Schedules>();
        for (_, schedule) in schedules.iter_mut() {
            schedule.set_executor(SingleThreadedExecutor::new());
        }
        Self {
            app,
            keys: Vec::new(),
            held: Held::default(),
            stage,
        }
    }

    /// One tick with these keys down.
    pub fn press(&mut self, want: Held) {
        let was = self.held;
        for (now, before, code) in [
            (want.left, was.left, KeyCode::ArrowLeft),
            (want.right, was.right, KeyCode::ArrowRight),
            (want.jump, was.jump, KeyCode::Space),
        ] {
            if now != before {
                key(&mut self.app, code, now);
            }
        }
        self.held = want;
        self.keys.push(want);
        tick(&mut self.app, 1);
    }

    /// One of the wolf's components, as it is now.
    pub fn wolf<T: Component + Clone>(&mut self) -> T {
        let world = self.app.world_mut();
        world
            .query_filtered::<&T, With<Player>>()
            .single(world)
            .expect("one wolf")
            .clone()
    }

    pub fn at(&mut self) -> Vec2 {
        self.wolf::<Position>().0
    }

    pub fn deaths(&self) -> u32 {
        let counter = self.app.world().resource::<DeathCounter>();
        counter.per_stage.get(&self.stage).copied().unwrap_or(0)
    }

    pub fn caught(&self) -> Option<CatchMethod> {
        self.app
            .world()
            .resource::<Clears>()
            .0
            .first()
            .map(|c| c.how)
    }

    /// Caught, or dead.
    pub fn over(&self) -> bool {
        self.deaths() > 0 || self.caught().is_some()
    }
}

/// Keys as text: `45r 20rj 6.` is 45 ticks right, 20 right with jump, 6 with nothing.
pub fn write_keys(keys: &[Held]) -> String {
    let mut out: Vec<String> = Vec::new();
    for same in keys.chunk_by(|a, b| a == b) {
        let held = same[0];
        let mut name = String::new();
        for (on, ch) in [(held.left, 'l'), (held.right, 'r'), (held.jump, 'j')] {
            if on {
                name.push(ch);
            }
        }
        if name.is_empty() {
            name.push('.');
        }
        out.push(format!("{}{name}", same.len()));
    }
    let lines: Vec<String> = out.chunks(14).map(|l| l.join(" ")).collect();
    lines.join("\n") + "\n"
}

/// Reads what [`write_keys`] wrote. Lines starting with `#` are notes.
pub fn read_keys(text: &str) -> Vec<Held> {
    let mut keys = Vec::new();
    for word in text
        .lines()
        .filter(|l| !l.starts_with('#'))
        .flat_map(str::split_whitespace)
    {
        let split = word.find(|c: char| !c.is_ascii_digit()).expect("a key");
        let count: usize = word[..split].parse().expect("ticks");
        let held = Held {
            left: word[split..].contains('l'),
            right: word[split..].contains('r'),
            jump: word[split..].contains('j'),
        };
        keys.extend(std::iter::repeat_n(held, count));
    }
    keys
}

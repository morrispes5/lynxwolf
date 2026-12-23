//! What a frame costs, stage by stage: the real headless game with its camera, art, HUD and
//! sounds, on one thread like the web build.
//!
//! - `cargo run -q --example cost` measures the start and then every stage, standing still
//!   at the start and running right with jumps. `cargo run -q --example cost -- 21 24` only
//!   those stages.
//! - `... -- layers 21` lists the sprites that cover the most screen on a stage's start.
//!
//! What the columns say (all are averages over the measured frames):
//! - `avg`, `max`: CPU time of one `update` in ms. There is no renderer here, so GPU work
//!   and Bevy's render world are not in it.
//! - `ents`, `shown`: entities alive; sprites that are shown and touch the screen.
//! - `over`: screens of blended pixels those sprites cover (1.0 is one full 480x270).
//! - `spr`, `trn`, `vis`: components marked changed (`Sprite`, `Transform`, `Visibility`).
//! - `mat`: sprite looks that no sprite had the frame before. Bevy draws a sprite through
//!   a material made from all of it, so each of these is a new material for the GPU.
//! - `img`: images added or changed, each one a texture upload.
//!
//! Times depend on the machine: compare runs from the same one. The web build is roughly
//! five to ten times slower than this.

#[allow(dead_code)]
#[path = "../../tests/common/mod.rs"]
mod common;
#[path = "../../tests/common/keys.rs"]
mod keys;
mod looks;
mod start;

use std::time::Instant;

use bevy::asset::AssetPlugin;
use bevy::ecs::schedule::{Schedules, SingleThreadedExecutor};
use bevy::prelude::*;

use common::{setup, tick};
use lynxwolf::art::ArtPlugin;
use lynxwolf::audio::AudioPlugin;
use lynxwolf::camera::CameraPlugin;
use lynxwolf::ui::UiPlugin;

/// Frames measured standing still, and running.
const STILL: usize = 90;
const RUN: usize = 180;

/// What was marked changed in the last frame.
#[derive(Resource, Default, Clone, Copy)]
struct Changes {
    sprites: usize,
    transforms: usize,
    visibility: usize,
    images: usize,
}

fn count(
    mut seen: ResMut<Changes>,
    sprites: Query<(), Changed<Sprite>>,
    transforms: Query<(), Changed<Transform>>,
    visibility: Query<(), Changed<Visibility>>,
    mut images: MessageReader<AssetEvent<Image>>,
) {
    let images = images
        .read()
        .filter(|e| matches!(e, AssetEvent::Added { .. } | AssetEvent::Modified { .. }))
        .count();
    *seen = Changes {
        sprites: sprites.iter().count(),
        transforms: transforms.iter().count(),
        visibility: visibility.iter().count(),
        images,
    };
}

/// The game as `examples/picture` sets it up, with the sound plugin too, on one thread.
pub fn game(stage: Option<u32>) -> App {
    let mut app = setup::base_app(None);
    app.add_message::<bevy::window::WindowResized>()
        .add_plugins(AssetPlugin::default())
        .init_asset::<Image>()
        .add_plugins((CameraPlugin, ArtPlugin, UiPlugin, AudioPlugin))
        .init_resource::<Changes>()
        .add_systems(Last, count);
    let mut schedules = app.world_mut().resource_mut::<Schedules>();
    for (_, schedule) in schedules.iter_mut() {
        schedule.set_executor(SingleThreadedExecutor::new());
    }
    if let Some(stage) = stage {
        setup::load(&mut app, &format!("stage_{stage:02}.ron"));
    }
    app
}

/// Sums over a number of frames.
#[derive(Default)]
struct Sums {
    frames: usize,
    ms: f64,
    worst: f64,
    shown: usize,
    over: f64,
    sprites: usize,
    transforms: usize,
    visibility: usize,
    images: usize,
    looks: usize,
}

impl Sums {
    fn line(&self) -> String {
        let n = self.frames.max(1) as f64;
        let per = |v: usize| v as f64 / n;
        format!(
            "{:5.2} {:5.2} {:5.0} {:4.2} {:5.1} {:5.1} {:5.1} {:5.1} {:4.2}",
            self.ms / n,
            self.worst,
            per(self.shown),
            self.over / n,
            per(self.sprites),
            per(self.transforms),
            per(self.visibility),
            per(self.looks),
            per(self.images),
        )
    }
}

/// One frame, timed, with what it left on the screen.
fn frame(app: &mut App, looks: &mut looks::Seen, sums: &mut Sums) {
    let from = Instant::now();
    app.update();
    let ms = from.elapsed().as_secs_f64() * 1000.0;
    let changes = *app.world().resource::<Changes>();
    let screen = looks::screen(app);
    sums.frames += 1;
    sums.ms += ms;
    sums.worst = sums.worst.max(ms);
    sums.shown += screen.len();
    sums.over += screen.iter().map(|s| s.screens).sum::<f64>();
    sums.sprites += changes.sprites;
    sums.transforms += changes.transforms;
    sums.visibility += changes.visibility;
    sums.images += changes.images;
    sums.looks += looks.new_looks(app);
}

fn stage_row(stage: u32) {
    let mut app = game(Some(stage));
    let mut looks = looks::Seen::default();
    // Let the camera settle and the banner and taunts appear.
    tick(&mut app, 60);
    looks.new_looks(&mut app);
    let mut still = Sums::default();
    for _ in 0..STILL {
        frame(&mut app, &mut looks, &mut still);
    }
    let mut run = Sums::default();
    keys::key(&mut app, KeyCode::ArrowRight, true);
    for i in 0..RUN {
        match i % 45 {
            0 => keys::key(&mut app, KeyCode::Space, true),
            20 => keys::key(&mut app, KeyCode::Space, false),
            _ => {}
        }
        frame(&mut app, &mut looks, &mut run);
    }
    let entities = app.world().entities().count_spawned();
    println!("{stage:2} {entities:5} | {} | {}", still.line(), run.line());
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "layers") {
        let stage = args.get(1).and_then(|a| a.parse().ok()).unwrap_or(1);
        looks::list(&mut game(Some(stage)));
        return;
    }
    let mut stages: Vec<u32> = args.iter().filter_map(|a| a.parse().ok()).collect();
    if stages.is_empty() {
        start::report();
        stages = (1..=30).collect();
    }
    let head = "  avg   max shown over   spr   trn   vis   mat  img";
    println!(
        "\n{:8} | {:53} | {}",
        "stage", "standing still", "running right"
    );
    println!("id  ents |{head} |{head}");
    let from = Instant::now();
    for stage in stages {
        stage_row(stage);
    }
    println!("measured in {:.0} s", from.elapsed().as_secs_f64());
}

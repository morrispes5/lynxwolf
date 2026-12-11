//! Act II (stages 11 to 15, M14): each stage is played from the spawn to the catch with key
//! presses and real physics, with no death and no teleport. These stages are meant to be
//! hard, so this is the proof that they are fair: every jump is within reach and every
//! timed trap leaves a window. Second routes and secrets are checked from a nearby spot.

#[path = "../common/clocks.rs"]
mod clocks;
#[path = "../common/mod.rs"]
mod common;
#[path = "../common/keys.rs"]
mod keys;
#[path = "../common/route.rs"]
mod route;

mod stage_11;
mod stage_12;
mod stage_13;
mod stage_14;
mod stage_15;
mod stage_16;
mod stage_17;
mod stage_18;
mod stage_19;
mod stage_20;

use bevy::prelude::*;

use clocks::*;
use common::{app_with, standing_in, teleport_wolf, tick};
use lynxwolf::flow::PlayPhase;
use lynxwolf::sheep::{CatchMethod, StageCleared};
use lynxwolf::traps::timeline::Cycle;
use route::*;

/// Every clear the game sent.
#[derive(Resource, Default)]
struct Clears(Vec<StageCleared>);

fn record(mut cleared: MessageReader<StageCleared>, mut seen: ResMut<Clears>) {
    seen.0.extend(cleared.read().copied());
}

pub(crate) fn stage(file: &str) -> App {
    let mut app = app_with(file);
    app.init_resource::<Clears>()
        .add_systems(FixedPostUpdate, record);
    app
}

pub(crate) fn cleared(app: &App) -> bool {
    !app.world().resource::<Clears>().0.is_empty()
}

pub(crate) fn caught_by(app: &App) -> Option<CatchMethod> {
    app.world().resource::<Clears>().0.first().map(|c| c.how)
}

pub(crate) fn put(app: &mut App, at: (usize, usize)) {
    let spot = standing_in(app, at);
    teleport_wolf(app, spot);
    tick(app, 3);
}

pub(crate) fn phase(app: &App) -> PlayPhase {
    *app.world().resource::<State<PlayPhase>>().get()
}

/// Checks the wolf is alive, standing, and past `x` tiles.
pub(crate) fn check(app: &mut App, id: u32, x: f32, what: &str) {
    let at = tx(app);
    assert_eq!(deaths_on(app, id), 0, "{what}: died (wolf at {at})");
    assert!(at >= x, "{what}: wanted past {x}, wolf at {at}");
}

/// Walks right until a scene starts (a secret page), and checks it did.
pub(crate) fn walk_into_scene(app: &mut App) {
    keys::key(app, KeyCode::ArrowRight, true);
    wait_for(app, 240, "the page's scene", |a| {
        phase(a) == PlayPhase::Cutscene
    });
    release(app);
}

/// Chases a Runner into the far wall (or rings the bell on the way).
pub(crate) fn chase(app: &mut App) {
    keys::key(app, KeyCode::ArrowRight, true);
    for _ in 0..900 {
        tick(app, 1);
        if cleared(app) {
            break;
        }
    }
    release(app);
}

/// Steps into fog and lets go as soon as the keys flip, then lets it wear off.
pub(crate) fn ride_out_fog(app: &mut App) {
    keys::key(app, KeyCode::ArrowRight, true);
    let mut last = tx(app);
    wait_for(app, 120, "the fog flipping the keys", |a| {
        let x = tx(a);
        let flipped = x < last;
        last = x;
        flipped
    });
    release(app);
    tick(app, 170);
}

//! M11 second routes and secrets for stages 1 to 5, played with real key presses: each
//! stage's optional path gets the wolf past the danger it skips, and its secret page can
//! be reached.

mod common;
#[path = "common/keys.rs"]
mod keys;
#[path = "common/moves.rs"]
mod moves;

use bevy::prelude::*;

use common::{app_with, standing_in, tick, wolf};
use keys::key;
use lynxwolf::config::TILE_SIZE;
use lynxwolf::flow::PlayPhase;
use lynxwolf::sheep::CatchMethod;
use moves::*;

/// Stage 1: from the checkpoint, three plank hops climb over the hidden spike, and the
/// last one leads through the sky rock's secret wall to the first scrapbook page.
#[test]
fn stage_01_planks_climb_over_the_spike_to_the_secret() {
    let mut app = app_with("stage_01.ron");
    put(&mut app, (30, 14));
    // (where the ledge we stand on ends, the tile to land in on the next one)
    for (edge, (col, row)) in [(30, (32, 12)), (33, (36, 10)), (38, (41, 8))] {
        walk_to_edge(&mut app, edge);
        hop_onto(&mut app, col);
        assert_standing(&mut app, (col, row), "stage 1 planks");
    }
    assert_eq!(deaths(&app, 1), 0, "the planks never touch the spike");
    walk_right(&mut app, 60);
    assert_eq!(phase(&app), PlayPhase::Cutscene, "the page plays the scene");
}

/// Stage 1: off the end of the planks, the wolf lands past the spike on the ground path.
#[test]
fn stage_01_planks_come_down_past_the_spike() {
    let mut app = app_with("stage_01.ron");
    put(&mut app, (36, 10));
    walk_right(&mut app, 50);
    let (pos, _) = wolf(&mut app);
    assert_eq!(deaths(&app, 1), 0, "landed at {pos}");
    assert!(pos.x > 38.0 * TILE_SIZE, "past the spike, at {pos}");
}

/// Stage 2: the spring under the first high plank is the way up (the planks are three
/// tiles up, out of jump reach), and plank to plank the wolf passes over both spikes and
/// comes down on the checkpoint.
#[test]
fn stage_02_spring_and_planks_pass_over_the_spikes() {
    let mut app = app_with("stage_02.ron");
    put(&mut app, (20, 14));
    // A short hop onto the spring and let it throw the wolf up through the plank.
    let ground = wolf(&mut app).0.y;
    key(&mut app, KeyCode::ArrowRight, true);
    key(&mut app, KeyCode::Space, true);
    let mut right = true;
    for frame in 0..240 {
        tick(&mut app, 1);
        if frame == 3 {
            key(&mut app, KeyCode::Space, false);
        }
        if right && wolf(&mut app).0.x >= 21.0 * TILE_SIZE - 2.0 {
            key(&mut app, KeyCode::ArrowRight, false);
            right = false;
        }
        if on_ground(&mut app) && wolf(&mut app).0.y > ground + TILE_SIZE {
            break;
        }
    }
    key(&mut app, KeyCode::ArrowRight, false);
    key(&mut app, KeyCode::Space, false);
    tick(&mut app, 3);
    let (pos, _) = wolf(&mut app);
    let plank = standing_in(&app, (21, 11)).y;
    assert!(
        (pos.y - plank).abs() < 1.0 && pos.x < 26.0 * TILE_SIZE,
        "stage 2 spring: wanted to land on the first plank, at {pos}"
    );
    for (edge, (col, row)) in [(25, (28, 11)), (30, (34, 11)), (35, (37, 11))] {
        walk_to_edge(&mut app, edge);
        hop_onto(&mut app, col);
        assert_standing(&mut app, (col, row), "stage 2 planks");
    }
    walk_right(&mut app, 30);
    let (pos, _) = wolf(&mut app);
    assert_eq!(deaths(&app, 2), 0, "over both spikes, at {pos}");
    assert!(pos.x > 38.0 * TILE_SIZE, "down past the spikes, at {pos}");
}

/// Stage 2: from the last plank, a hop up and a walk through the sky rock's wall.
#[test]
fn stage_02_last_plank_leads_to_the_owls_desk() {
    let mut app = app_with("stage_02.ron");
    put(&mut app, (38, 11));
    hop_onto(&mut app, 40);
    assert_standing(&mut app, (41, 9), "stage 2 desk ledge");
    walk_right(&mut app, 60);
    assert_eq!(phase(&app), PlayPhase::Cutscene, "the page plays the scene");
}

/// Stage 2: ring the bell and wait there; the sheep walks back into the wolf.
#[test]
fn stage_02_bell_lures_the_sheep_back() {
    let mut app = watched("stage_02.ron");
    // Scare it to the dead end first, as a player would.
    put(&mut app, (50, 14));
    tick(&mut app, 120);
    put(&mut app, (51, 14));
    tick(&mut app, 400);
    assert_eq!(seen(&app), [CatchMethod::Lured], "caught at the bell");
}

/// Stage 3: the first bridge patch drops into the cave row, alive.
#[test]
fn stage_03_first_patch_drops_into_the_cave() {
    let mut app = app_with("stage_03.ron");
    put(&mut app, (8, 10));
    tick(&mut app, 90);
    assert_eq!(deaths(&app, 3), 0, "a soft landing");
    assert_standing(&mut app, (8, 15), "stage 3 cave floor");
}

/// Stage 3: a fall through any other patch lands on the cave's red spikes.
#[test]
fn stage_03_other_patches_still_kill() {
    for col in [12, 16, 20] {
        let mut app = app_with("stage_03.ron");
        put(&mut app, (col, 10));
        tick(&mut app, 120);
        assert_eq!(deaths(&app, 3), 1, "the patch at col {col} is still a trap");
    }
}

/// Stage 3: in the cave, the spikes are hops; the stairs climb up through the plank to
/// the checkpoint.
#[test]
fn stage_03_cave_row_leads_to_the_checkpoint() {
    let mut app = app_with("stage_03.ron");
    put(&mut app, (9, 15));
    for (edge, (col, row)) in [
        (11, (14, 15)),
        (15, (18, 15)),
        (19, (23, 15)),
        (27, (28, 14)),
        (28, (29, 13)),
        (29, (30, 12)),
    ] {
        walk_to_edge(&mut app, edge);
        hop_onto(&mut app, col);
        assert_standing(&mut app, (col, row), "stage 3 cave");
    }
    // Straight up through the planks over the top step.
    key(&mut app, KeyCode::Space, true);
    tick(&mut app, 20);
    key(&mut app, KeyCode::Space, false);
    tick(&mut app, 40);
    assert_standing(&mut app, (30, 10), "stage 3 exit planks");
    walk_right(&mut app, 30);
    let (pos, _) = wolf(&mut app);
    assert_eq!(deaths(&app, 3), 0, "through the cave, at {pos}");
    assert!(pos.x > 32.0 * TILE_SIZE, "up at the checkpoint, at {pos}");
}

/// Stage 3: the cave's left end is a secret wall with the den behind it.
#[test]
fn stage_03_den_behind_the_cave_wall() {
    let mut app = app_with("stage_03.ron");
    put(&mut app, (7, 15));
    key(&mut app, KeyCode::ArrowLeft, true);
    tick(&mut app, 60);
    key(&mut app, KeyCode::ArrowLeft, false);
    tick(&mut app, 3);
    assert_eq!(phase(&app), PlayPhase::Cutscene, "the page plays the scene");
}

/// Stage 3: scare the sheep to the far wall, then pull the lever: the cage drops on it.
#[test]
fn stage_03_lever_cages_the_sheep_at_the_wall() {
    let mut app = watched("stage_03.ron");
    put(&mut app, (66, 10));
    tick(&mut app, 60);
    put(&mut app, (64, 10));
    tick(&mut app, 90);
    assert_eq!(seen(&app), [CatchMethod::Caged], "caged at the wall");
}

/// Stage 4: from the first plateau, two planks cross the bog and a full jump lands past
/// the second plateau's lip spike, without the second bale.
#[test]
fn stage_04_planks_cross_the_bog() {
    let mut app = app_with("stage_04.ron");
    put(&mut app, (19, 10));
    for (edge, (col, row)) in [(20, (23, 8)), (25, (28, 8)), (32, (36, 10))] {
        walk_to_edge(&mut app, edge);
        hop_onto(&mut app, col);
        assert_standing(&mut app, (col, row), "stage 4 planks");
    }
    assert_eq!(deaths(&app, 4), 0, "past the lip spike");
}

/// Stage 4: hop onto the first bale and steer left: the bounce lands on the ledge over
/// the spawn, and the spa is through the wall.
#[test]
fn stage_04_perfect_bounce_finds_the_spa() {
    let mut app = app_with("stage_04.ron");
    put(&mut app, (5, 14));
    key(&mut app, KeyCode::ArrowRight, true);
    key(&mut app, KeyCode::Space, true);
    tick(&mut app, 4);
    key(&mut app, KeyCode::Space, false);
    for _ in 0..30 {
        tick(&mut app, 1);
        if wolf(&mut app).0.x >= 6.6 * TILE_SIZE {
            break;
        }
    }
    key(&mut app, KeyCode::ArrowRight, false);
    // Once the bale throws the wolf up, steer left over the ledge.
    for _ in 0..60 {
        tick(&mut app, 1);
        if speed_y(&mut app) > 200.0 {
            break;
        }
    }
    key(&mut app, KeyCode::ArrowLeft, true);
    tick(&mut app, 20);
    key(&mut app, KeyCode::ArrowLeft, false);
    for frame in 0..120 {
        tick(&mut app, 1);
        if frame > 3 && on_ground(&mut app) {
            break;
        }
    }
    assert_standing(&mut app, (5, 9), "stage 4 spa ledge");
    key(&mut app, KeyCode::ArrowLeft, true);
    tick(&mut app, 60);
    key(&mut app, KeyCode::ArrowLeft, false);
    tick(&mut app, 3);
    assert_eq!(phase(&app), PlayPhase::Cutscene, "the page plays the scene");
}

/// Stage 4: ring the bell and wait there; the sheep walks back into the wolf.
#[test]
fn stage_04_bell_lures_the_sheep_back() {
    let mut app = watched("stage_04.ron");
    put(&mut app, (55, 14));
    tick(&mut app, 120);
    put(&mut app, (52, 14));
    tick(&mut app, 400);
    assert_eq!(seen(&app), [CatchMethod::Lured], "caught at the bell");
}

/// Stage 5: the long way, plank to plank over both pits, without the logs.
#[test]
fn stage_05_planks_are_the_long_way_over_both_pits() {
    for (start, hops) in [
        ((8, 14), [(9, 12), (14, 16), (18, 20)]),
        ((33, 14), [(34, 37), (39, 42), (44, 47)]),
    ] {
        let mut app = app_with("stage_05.ron");
        put(&mut app, start);
        for (edge, col) in hops {
            walk_to_edge(&mut app, edge);
            hop_onto(&mut app, col);
            let row = if col == 20 || col == 47 { 14 } else { 12 };
            assert_standing(&mut app, (col, row), "stage 5 planks");
        }
        assert_eq!(deaths(&app, 5), 0, "across without the logs");
    }
}

/// Stage 5: from the plank by the disguise, a hop up-left and a walk through the wall.
#[test]
fn stage_05_costume_room_over_the_fog() {
    let mut app = app_with("stage_05.ron");
    put(&mut app, (77, 11));
    hop(&mut app, 74, Dir::Left);
    assert_standing(&mut app, (74, 9), "stage 5 room ledge");
    key(&mut app, KeyCode::ArrowLeft, true);
    tick(&mut app, 60);
    key(&mut app, KeyCode::ArrowLeft, false);
    tick(&mut app, 3);
    assert_eq!(phase(&app), PlayPhase::Cutscene, "the page plays the scene");
}

/// Stage 5: a jump from the plank into the rope drops the crate on the disguise.
#[test]
fn stage_05_rope_crate_crushes_the_disguise() {
    let mut app = watched("stage_05.ron");
    put(&mut app, (77, 11));
    key(&mut app, KeyCode::ArrowRight, true);
    key(&mut app, KeyCode::Space, true);
    tick(&mut app, 20);
    key(&mut app, KeyCode::Space, false);
    key(&mut app, KeyCode::ArrowRight, false);
    tick(&mut app, 90);
    assert_eq!(seen(&app), [CatchMethod::Crushed], "the crate got it");
}

//! M11 second routes and secrets for stages 6 to 10, as in `second_routes.rs`.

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

/// Stage 6: the spring by the lane throws the wolf onto the roof, out of the flames and
/// the headwind; the hole near the end drops back into the lane by the dead end.
#[test]
fn stage_06_spring_to_the_roof_skips_the_lane() {
    let mut app = app_with("stage_06.ron");
    put(&mut app, (49, 10));
    key(&mut app, KeyCode::ArrowRight, true);
    key(&mut app, KeyCode::Space, true);
    tick(&mut app, 3);
    key(&mut app, KeyCode::Space, false);
    let mut launched = None;
    for frame in 0..200 {
        tick(&mut app, 1);
        if launched.is_none() && speed_y(&mut app) > 250.0 {
            launched = Some(frame);
        }
        if launched.is_some_and(|f| frame > f + 5) && on_ground(&mut app) {
            break;
        }
    }
    key(&mut app, KeyCode::ArrowRight, false);
    tick(&mut app, 3);
    let (pos, _) = wolf(&mut app);
    let roof = standing_in(&app, (60, 5)).y;
    assert!((pos.y - roof).abs() < 1.0, "landed on the roof, at {pos}");
    walk_right(&mut app, 400);
    let (pos, _) = wolf(&mut app);
    assert_eq!(deaths(&app, 6), 0, "no flames up there, at {pos}");
    assert!(
        pos.y < roof - TILE_SIZE && pos.x > 75.0 * TILE_SIZE,
        "dropped back into the lane at the end, at {pos}"
    );
}

/// Stage 6: fall into the first pit and steer left, through its secret side into the
/// cellar behind the tent.
#[test]
fn stage_06_cellar_behind_the_tent() {
    let mut app = app_with("stage_06.ron");
    put(&mut app, (14, 10));
    key(&mut app, KeyCode::ArrowRight, true);
    tick(&mut app, 12);
    key(&mut app, KeyCode::ArrowRight, false);
    key(&mut app, KeyCode::ArrowLeft, true);
    tick(&mut app, 60);
    key(&mut app, KeyCode::ArrowLeft, false);
    tick(&mut app, 3);
    assert_eq!(deaths(&app, 6), 0, "caught by the cellar");
    assert_eq!(phase(&app), PlayPhase::Cutscene, "the page plays the scene");
}

/// Stage 6: the cellar's steps lead up through the planks.
#[test]
fn stage_06_cellar_steps_lead_back_up() {
    let mut app = app_with("stage_06.ron");
    put(&mut app, (9, 14));
    hop_onto(&mut app, 10);
    assert_standing(&mut app, (10, 12), "stage 6 cellar step");
    key(&mut app, KeyCode::Space, true);
    tick(&mut app, 20);
    key(&mut app, KeyCode::Space, false);
    tick(&mut app, 40);
    assert_standing(&mut app, (10, 10), "stage 6 tent planks");
}

/// Stage 6: and from the page itself, the only way out that is not the pit. The first step
/// was two tiles high under a ceiling too low to jump it (found by `tests/dead_ends.rs`).
#[test]
fn stage_06_cellar_can_be_left_after_the_page() {
    let mut app = app_with("stage_06.ron");
    put(&mut app, (13, 14));
    // A step to the page starts its scene; Esc closes it.
    key(&mut app, KeyCode::ArrowLeft, true);
    tick(&mut app, 8);
    key(&mut app, KeyCode::ArrowLeft, false);
    tick(&mut app, 1);
    assert_eq!(phase(&app), PlayPhase::Cutscene);
    key(&mut app, KeyCode::Escape, true);
    tick(&mut app, 1);
    key(&mut app, KeyCode::Escape, false);
    tick(&mut app, 3);
    assert_eq!(phase(&app), PlayPhase::Running);
    hop(&mut app, 11, Dir::Left);
    assert_standing(&mut app, (11, 13), "stage 6 first step");
    hop(&mut app, 10, Dir::Left);
    assert_standing(&mut app, (10, 12), "stage 6 second step");
}

/// Stage 6: the lever on the roof drops the cage on the sheep while it idles.
#[test]
fn stage_06_roof_lever_cages_the_idle_sheep() {
    let mut app = watched("stage_06.ron");
    put(&mut app, (80, 5));
    tick(&mut app, 90);
    assert_eq!(seen(&app), [CatchMethod::Caged], "caged from the roof");
}

/// Stage 7: the planks over the second pit skip the ghost timing.
#[test]
fn stage_07_planks_skip_the_second_ghost_pit() {
    let mut app = app_with("stage_07.ron");
    put(&mut app, (34, 14));
    for (edge, (col, row)) in [(34, (37, 12)), (39, (42, 12)), (44, (47, 11))] {
        walk_to_edge(&mut app, edge);
        hop_onto(&mut app, col);
        assert_standing(&mut app, (col, row), "stage 7 planks");
    }
    // Off the end of the last plank, down past the pit.
    walk_right(&mut app, 30);
    let (pos, _) = wolf(&mut app);
    assert_eq!(deaths(&app, 7), 0, "over the second pit, at {pos}");
    assert!(pos.x > 48.0 * TILE_SIZE, "down past the pit, at {pos}");
}

/// Stage 7: from the second plank, up to the plank by the room and through its wall.
#[test]
fn stage_07_rehearsal_room_over_the_hall() {
    let mut app = app_with("stage_07.ron");
    put(&mut app, (43, 12));
    walk_to_edge(&mut app, 44);
    hop_onto(&mut app, 47);
    assert_standing(&mut app, (47, 11), "stage 7 room plank");
    walk_to_edge(&mut app, 48);
    hop_onto(&mut app, 52);
    walk_right(&mut app, 60);
    assert_eq!(phase(&app), PlayPhase::Cutscene, "the page plays the scene");
}

/// Stage 7: scare the sheep to the far wall, then pull the lever: the cage drops on it.
#[test]
fn stage_07_lever_cages_the_sheep_at_the_wall() {
    let mut app = watched("stage_07.ron");
    put(&mut app, (76, 14));
    tick(&mut app, 60);
    put(&mut app, (74, 14));
    tick(&mut app, 90);
    assert_eq!(seen(&app), [CatchMethod::Caged], "caged at the wall");
}

/// Stage 8: the second pit drops into the tunnel, alive; it runs under the crate and the
/// last fangs, and the step leads up through the planks.
#[test]
fn stage_08_tunnel_runs_under_the_fangs() {
    let mut app = app_with("stage_08.ron");
    put(&mut app, (30, 11));
    walk_right(&mut app, 30);
    tick(&mut app, 30);
    assert_eq!(deaths(&app, 8), 0, "a soft landing");
    let (pos, _) = wolf(&mut app);
    let floor = standing_in(&app, (32, 15)).y;
    assert!((pos.y - floor).abs() < 1.0, "in the tunnel, at {pos}");
    walk_to_edge(&mut app, 57);
    hop_onto(&mut app, 58);
    assert_standing(&mut app, (58, 13), "stage 8 step");
    key(&mut app, KeyCode::Space, true);
    tick(&mut app, 20);
    key(&mut app, KeyCode::Space, false);
    tick(&mut app, 40);
    assert_standing(&mut app, (58, 11), "stage 8 exit planks");
    assert_eq!(deaths(&app, 8), 0, "under the crate and the fangs");
}

/// Stage 8: the tunnel's right end is a secret wall with the knitting circle behind it.
#[test]
fn stage_08_knitting_circle_off_the_tunnel() {
    let mut app = app_with("stage_08.ron");
    put(&mut app, (61, 15));
    walk_right(&mut app, 60);
    assert_eq!(phase(&app), PlayPhase::Cutscene, "the page plays the scene");
}

/// Stage 8: a jump at the rope over the disguise drops the crate on it.
#[test]
fn stage_08_rope_crate_crushes_the_disguise() {
    let mut app = watched("stage_08.ron");
    put(&mut app, (69, 11));
    key(&mut app, KeyCode::ArrowRight, true);
    key(&mut app, KeyCode::Space, true);
    tick(&mut app, 20);
    key(&mut app, KeyCode::Space, false);
    key(&mut app, KeyCode::ArrowRight, false);
    tick(&mut app, 90);
    assert_eq!(seen(&app), [CatchMethod::Crushed], "the crate got it");
}

/// Stage 9: planks two rows up cross the last pit without the troll log.
#[test]
fn stage_09_planks_cross_the_last_pit() {
    let mut app = app_with("stage_09.ron");
    put(&mut app, (65, 11));
    for (edge, (col, row)) in [(66, (69, 9)), (71, (75, 9)), (76, (80, 11))] {
        walk_to_edge(&mut app, edge);
        hop_onto(&mut app, col);
        assert_standing(&mut app, (col, row), "stage 9 planks");
    }
    assert_eq!(deaths(&app, 9), 0, "over the last pit");
}

/// Stage 9: a fall into the first pit, steering left, goes through the cliff face into
/// the cave; over the step is the ninth page.
#[test]
fn stage_09_cave_behind_the_cliff() {
    let mut app = app_with("stage_09.ron");
    put(&mut app, (24, 11));
    key(&mut app, KeyCode::ArrowRight, true);
    tick(&mut app, 10);
    key(&mut app, KeyCode::ArrowRight, false);
    key(&mut app, KeyCode::ArrowLeft, true);
    tick(&mut app, 60);
    key(&mut app, KeyCode::ArrowLeft, false);
    tick(&mut app, 3);
    assert_eq!(deaths(&app, 9), 0, "a soft landing");
    assert_standing(&mut app, (23, 14), "stage 9 cave floor");
    hop(&mut app, 22, Dir::Left);
    assert_standing(&mut app, (22, 13), "stage 9 cave step");
    key(&mut app, KeyCode::ArrowLeft, true);
    tick(&mut app, 40);
    key(&mut app, KeyCode::ArrowLeft, false);
    tick(&mut app, 3);
    assert_eq!(phase(&app), PlayPhase::Cutscene, "the page plays the scene");
}

/// Stage 9: from the cave floor, the step and then the planks lead back up to the ridge.
#[test]
fn stage_09_cave_step_leads_back_up() {
    let mut app = app_with("stage_09.ron");
    put(&mut app, (23, 14));
    hop(&mut app, 22, Dir::Left);
    assert_standing(&mut app, (22, 13), "stage 9 cave step");
    key(&mut app, KeyCode::Space, true);
    tick(&mut app, 20);
    key(&mut app, KeyCode::Space, false);
    tick(&mut app, 40);
    assert_standing(&mut app, (22, 11), "stage 9 cave exit planks");
    assert_eq!(deaths(&app, 9), 0, "out of the cave");
}

/// Stage 9: ring the bell between the fake flag and the decoy, and the sheep walks back
/// from the far wall.
#[test]
fn stage_09_bell_lures_the_sheep_back() {
    let mut app = watched("stage_09.ron");
    put(&mut app, (91, 11));
    tick(&mut app, 120);
    put(&mut app, (85, 11));
    tick(&mut app, 400);
    assert_eq!(seen(&app), [CatchMethod::Lured], "caught at the bell");
}

/// Stage 10, first third: a full jump from the start lands on planks over the spike and
/// the fake ground.
#[test]
fn stage_10_planks_over_the_spike_and_the_fake_ground() {
    let mut app = app_with("stage_10.ron");
    put(&mut app, (5, 14));
    hop_onto(&mut app, 7);
    assert_standing(&mut app, (7, 12), "stage 10 first planks");
    walk_to_edge(&mut app, 9);
    hop_onto(&mut app, 13);
    assert_standing(&mut app, (13, 12), "stage 10 planks over the fake ground");
    walk_to_edge(&mut app, 16);
    walk_right(&mut app, 20);
    let (pos, _) = wolf(&mut app);
    assert_eq!(deaths(&app, 10), 0, "over both, at {pos}");
    assert!(pos.x > 17.0 * TILE_SIZE, "down past the pit, at {pos}");
}

/// Stage 10, middle: from the rock top, the plank road runs over the disguised wolf, the
/// flame, the troll log's pit and the fog.
#[test]
fn stage_10_plank_road_over_the_middle() {
    let mut app = app_with("stage_10.ron");
    put(&mut app, (37, 10));
    for (edge, col) in [(38, 42), (43, 48), (49, 54), (55, 60), (61, 66)] {
        walk_to_edge(&mut app, edge);
        hop_onto(&mut app, col);
        assert_standing(&mut app, (col, 10), "stage 10 plank road");
    }
    walk_to_edge(&mut app, 67);
    walk_right(&mut app, 8);
    tick(&mut app, 30);
    let (pos, _) = wolf(&mut app);
    assert_eq!(deaths(&app, 10), 0, "over the middle, at {pos}");
    assert!(pos.x > 67.0 * TILE_SIZE, "down past the fog, at {pos}");
}

/// Stage 10, last third: plank stairs after the real flag climb to the rock shelf, over
/// the fangs.
#[test]
fn stage_10_stairs_to_the_shelf_over_the_fangs() {
    let mut app = app_with("stage_10.ron");
    put(&mut app, (100, 14));
    for (edge, (col, row)) in [(100, (101, 12)), (102, (103, 10)), (104, (105, 8))] {
        walk_to_edge(&mut app, edge);
        hop_onto(&mut app, col);
        assert_standing(&mut app, (col, row), "stage 10 stairs");
    }
    hop_onto(&mut app, 107);
    assert_standing(&mut app, (107, 7), "stage 10 shelf");
    walk_to_edge(&mut app, 116);
    walk_right(&mut app, 20);
    tick(&mut app, 30);
    let (pos, _) = wolf(&mut app);
    assert_eq!(deaths(&app, 10), 0, "over the fangs, at {pos}");
    assert!(pos.x > 117.0 * TILE_SIZE, "down past the fangs, at {pos}");
}

/// Stage 10: the rock the bale throws you onto is hollow; its right face is a secret wall.
#[test]
fn stage_10_page_inside_the_rock() {
    let mut app = app_with("stage_10.ron");
    put(&mut app, (40, 14));
    key(&mut app, KeyCode::ArrowLeft, true);
    tick(&mut app, 60);
    key(&mut app, KeyCode::ArrowLeft, false);
    tick(&mut app, 3);
    assert_eq!(phase(&app), PlayPhase::Cutscene, "the page plays the scene");
}

/// Stage 10: a jump at the rope over the last sheep drops the crate on it.
#[test]
fn stage_10_rope_crate_crushes_the_last_sheep() {
    let mut app = watched("stage_10.ron");
    put(&mut app, (121, 14));
    key(&mut app, KeyCode::ArrowRight, true);
    key(&mut app, KeyCode::Space, true);
    tick(&mut app, 20);
    key(&mut app, KeyCode::Space, false);
    key(&mut app, KeyCode::ArrowRight, false);
    tick(&mut app, 90);
    assert_eq!(seen(&app), [CatchMethod::Crushed], "the crate got it");
}

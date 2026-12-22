//! Which frame the wolf and the sheep show for each way of moving.

use super::*;

#[test]
fn wolf_pose_follows_motion() {
    assert_eq!(wolf_frame(Vec2::new(0.0, 200.0), false, 0.0), "wolf/jump");
    assert_eq!(wolf_frame(Vec2::new(90.0, -10.0), false, 0.0), "wolf/fall");
    assert_eq!(wolf_frame(Vec2::new(90.0, 0.0), true, 0.05), "wolf/run_0");
    assert_eq!(wolf_frame(Vec2::new(-90.0, 0.0), true, 0.15), "wolf/run_1");
    assert_eq!(wolf_frame(Vec2::new(3.0, 0.0), true, 0.2), "wolf/idle_0");
    assert_eq!(wolf_frame(Vec2::ZERO, true, 0.7), "wolf/idle_1");
}

#[test]
fn an_action_plays_once_then_motion_returns() {
    let mut action = Action(Some((CHOMP, 0.0)));
    assert_eq!(
        action_frame(&mut action, 0.01),
        Some("actions/wolf_chomp_0")
    );
    assert_eq!(action_frame(&mut action, 0.2), Some("actions/wolf_chomp_3"));
    assert_eq!(action_frame(&mut action, 0.1), None);
    assert!(action.0.is_none(), "the action is over");
    assert_eq!(action_frame(&mut action, 0.01), None);
}

#[test]
fn sheep_blinks_only_briefly() {
    assert_eq!(sheep_frame(Vec2::ZERO, false, 0.05), "sheep/idle_1");
    assert_eq!(sheep_frame(Vec2::ZERO, false, 1.0), "sheep/idle_0");
    assert_eq!(
        sheep_frame(Vec2::new(60.0, 0.0), false, 0.15),
        "sheep/run_1"
    );
}

#[test]
fn a_fleeing_sheep_glances_back_now_and_then() {
    let run = Vec2::new(-90.0, 0.0);
    let looks = (0..140)
        .map(|i| sheep_frame(run, true, i as f32 * 0.01))
        .filter(|f| f.starts_with("sheep/look"))
        .count();
    // 0.3 s of every 1.4 s, sampled every 10 ms.
    assert!((25..=35).contains(&looks), "{looks}");
    assert!(!sheep_frame(run, false, 1.3).starts_with("sheep/look"));
    assert!(!sheep_frame(Vec2::ZERO, true, 1.3).starts_with("sheep/look"));
}

#[test]
fn the_laugh_plays_once_and_is_its_own_strip() {
    let mut action = Action(Some((LAUGH, 0.0)));
    assert_eq!(action_frame(&mut action, 0.01), Some("sheep/laugh_0"));
    assert_eq!(action_frame(&mut action, 0.12), Some("sheep/laugh_1"));
    assert_eq!(action_frame(&mut action, 1.0), None);
}

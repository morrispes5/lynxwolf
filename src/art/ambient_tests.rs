//! Ambient life stays in the air and out of the way.

use super::*;
use crate::art::pix;

fn props() -> Vec<(DecorKind, Vec2)> {
    (0..40)
        .map(|i| {
            let kind = DecorKind::ALL[i % DecorKind::ALL.len()];
            (kind, Vec2::new(i as f32 * 48.0, 32.0))
        })
        .collect()
}

#[test]
fn a_stage_looks_the_same_every_run() {
    let props = props();
    for mood in Mood::ALL {
        assert_eq!(plan(4, mood, &props), plan(4, mood, &props), "{mood:?}");
    }
    assert_ne!(
        plan(1, Mood::Night, &props),
        plan(2, Mood::Night, &props),
        "different stages get different seeds"
    );
}

#[test]
fn birds_perch_only_on_rocks_and_stumps_and_fireflies_skip_the_owl() {
    let props = props();
    for mood in Mood::ALL {
        let motes = plan(7, mood, &props);
        let birds: Vec<Vec2> = motes
            .iter()
            .filter_map(|m| match m {
                Mote::Bird { perch } => Some(*perch),
                _ => None,
            })
            .collect();
        assert!(birds.len() <= ambience(mood).birds, "{mood:?}");
        for perch in birds {
            let (kind, _) = props
                .iter()
                .find(|(_, at)| at.x == perch.x && perch.y > at.y && perch.y - at.y < 10.0)
                .unwrap();
            assert!(matches!(kind, DecorKind::Rock | DecorKind::Stump));
        }
        for mote in &motes {
            if let Mote::Firefly { home, .. } = mote {
                let owl = props
                    .iter()
                    .any(|(k, at)| *k == DecorKind::Owl && (*home - *at).length() < 24.0);
                let other = props
                    .iter()
                    .any(|(k, at)| *k != DecorKind::Owl && (*home - *at).length() < 24.0);
                assert!(other || !owl, "{mood:?}: a firefly only by the owl");
            }
        }
    }
}

#[test]
fn caves_and_whiteout_have_no_fireflies_or_leaves() {
    for mood in [Mood::Cavern, Mood::Whiteout] {
        let mix = ambience(mood);
        assert_eq!((mix.firefly_chance, mix.leaves), (0, 0), "{mood:?}");
    }
}

#[test]
fn the_always_on_screen_kinds_fit_the_budget_with_room_for_fireflies() {
    for mood in Mood::ALL {
        let mix = ambience(mood);
        assert!(
            mix.leaves + mix.mist + mix.birds <= MAX_ON_SCREEN / 2,
            "{mood:?}"
        );
    }
}

#[test]
fn the_budget_caps_what_is_drawn() {
    let many = vec![Some(Vec2::ZERO); 100];
    let drawn = within_budget(&many);
    assert_eq!(drawn.iter().filter(|d| **d).count(), MAX_ON_SCREEN);
    // Off screen and gone motes do not use the budget.
    let mut mixed = vec![Some(Vec2::new(1000.0, 0.0)), None];
    mixed.extend(vec![Some(Vec2::ZERO); MAX_ON_SCREEN]);
    let drawn = within_budget(&mixed);
    assert_eq!(drawn[..2], [false, false]);
    assert!(drawn[2..].iter().all(|d| *d));
}

#[test]
fn fireflies_stay_by_their_home_and_glow_between_dim_and_bright() {
    let home = Vec2::new(100.0, 50.0);
    for step in 0..600 {
        let t = step as f32 * 0.05;
        assert!((firefly_at(home, 1.0, t) - home).length() <= 6.0);
        let glow = firefly_glow(1.0, t);
        assert!((0.3..=1.0).contains(&glow), "{glow}");
    }
}

#[test]
fn leaves_and_mist_stay_in_the_wrap_box() {
    for step in 0..600 {
        let t = step as f32 * 0.1;
        let camera_x = step as f32 * 7.0;
        let leaf = leaf_at(Vec2::new(30.0, 90.0), 14.0, 0.5, camera_x, t);
        assert!(leaf.x.abs() <= WRAP.x / 2.0 && leaf.y.abs() <= WRAP.y / 2.0);
        let mist = mist_at(Vec2::new(30.0, 40.0), 5.0, camera_x, t);
        assert!(mist.x.abs() <= WRAP.x / 2.0);
        assert!(mist.y < 0.0, "mist stays in the lower half");
        assert!((0.0..0.4).contains(&mist_alpha(0.5, t)));
    }
}

#[test]
fn birds_fly_up_and_away_from_the_wolf_then_are_gone() {
    let perch = Vec2::new(200.0, 32.0);
    assert!(scares(perch, perch + Vec2::new(40.0, 10.0)));
    assert!(!scares(perch, perch + Vec2::new(80.0, 10.0)));
    let early = bird_flight(perch, -1.0, 0.5).unwrap();
    let late = bird_flight(perch, -1.0, 1.5).unwrap();
    assert!(
        late.x < early.x && early.x < perch.x,
        "flies away from the wolf"
    );
    assert!(late.y > early.y && early.y > perch.y, "and up");
    assert_eq!(bird_flight(perch, 1.0, BIRD_FLIGHT_S), None);
}

#[test]
fn ambient_art_has_no_bright_warm_color() {
    // Red means danger and amber means help (GAME_DESIGN 11): nothing drawn only for
    // looks may be both warm and bright.
    let sheet = pix::parse(include_str!("../../assets/art/ambient.pix")).unwrap();
    for sprite in sheet {
        for px in sprite.rgba.as_chunks::<4>().0.iter().filter(|p| p[3] > 0) {
            let (r, g, b) = (i32::from(px[0]), i32::from(px[1]), i32::from(px[2]));
            let warm = r > g + 24 && r > b + 24;
            assert!(!(warm && r > 150), "{}: {px:?}", sprite.name);
        }
    }
}

#[test]
fn snow_falls_in_the_cold_moods_and_bats_fly_underground() {
    assert!(ambience(Mood::Whiteout).snow > 0);
    assert!(ambience(Mood::Ridge).snow > 0);
    assert_eq!(ambience(Mood::Bog).snow, 0);
    assert!(ambience(Mood::Cavern).bats > 0);
    assert_eq!(ambience(Mood::Dusk).bats, 0);
    let motes = plan(5, Mood::Whiteout, &[]);
    let snow = motes
        .iter()
        .filter(|m| matches!(m, Mote::Snow { .. }))
        .count();
    assert_eq!(snow, ambience(Mood::Whiteout).snow);
}

#[test]
fn snow_drifts_down_and_bats_stay_high() {
    let a = snow_at(Vec2::new(0.0, 0.0), 10.0, 0.0, 0.0, 1.0);
    let b = snow_at(Vec2::new(0.0, 0.0), 10.0, 0.0, 0.0, 1.5);
    assert!(b.y < a.y, "falls");
    assert!((a.x - b.x).abs() <= 6.0, "only a small sway");
    for t in [0.0, 1.0, 7.5, 33.0] {
        let bat = bat_at(Vec2::new(10.0, 40.0), 30.0, 1.0, 120.0, t);
        assert!(
            bat.y > 0.0,
            "a bat keeps to the top half of the view: {bat}"
        );
        assert!(bat.x.abs() <= WRAP.x / 2.0);
    }
}

/// Stage 8's ceiling covers world y 144 and up, and the camera sits at about y 135 there,
/// so a cave bat must stay below 144 to be seen (Codex review on PR #40).
#[test]
fn cave_bats_fly_under_the_ceiling() {
    let camera_y = 135.0;
    for mote in plan(8, Mood::Cavern, &[]) {
        if let Mote::Bat {
            start,
            speed,
            phase,
        } = mote
        {
            for t in [0.0, 0.4, 2.0, 9.0] {
                let y = camera_y + bat_at(start, speed, phase, 0.0, t).y;
                assert!(y < 144.0 - 4.0, "bat at world y {y} is inside the ceiling");
                assert!(y > 90.0, "bat at world y {y} is down where the wolf jumps");
            }
        }
    }
}

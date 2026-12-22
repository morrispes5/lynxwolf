//! No stage has a place the wolf can get to but not get on from, with the doors open and
//! with the doors shut. Found on its first run: the cellar of stage 6, whose steps could be
//! climbed from one side only.

#[path = "common/explore/mod.rs"]
mod explore;

use explore::dead_ends::dead_ends;
use lynxwolf::level::LEVEL_FILES;
use lynxwolf::level::data::{Level, parse_level};
use lynxwolf::objects::ObjectKind;

fn stage(id: usize) -> Level {
    let name = format!("stage_{id:02}.ron");
    let (_, text) = LEVEL_FILES.iter().find(|(f, _)| *f == name).unwrap();
    parse_level(text).unwrap()
}

/// Every fourth stage from `first`, so the tests share the work over the cores.
fn check_from(first: usize) {
    let stages = LEVEL_FILES
        .iter()
        .filter(|(f, _)| f.starts_with("stage_"))
        .count();
    for id in (first..=stages).step_by(4) {
        let level = stage(id);
        assert_eq!(dead_ends(&level, None), [], "stage {id}, doors open");
        let objects = &level.data.objects;
        let levers: Vec<_> = objects
            .iter()
            .filter(|o| matches!(o.kind, ObjectKind::Lever { .. }))
            .map(|o| o.at)
            .collect();
        if objects
            .iter()
            .any(|o| matches!(o.kind, ObjectKind::Door { .. }))
        {
            let found = dead_ends(&level, Some(&levers));
            assert_eq!(found, [], "stage {id}, doors shut");
        }
    }
}

#[test]
fn stages_1_5_9_and_on() {
    check_from(1);
}

#[test]
fn stages_2_6_10_and_on() {
    check_from(2);
}

#[test]
fn stages_3_7_11_and_on() {
    check_from(3);
}

#[test]
fn stages_4_8_12_and_on() {
    check_from(4);
}

/// The search itself: stage 6 as it was, with the first cellar step two tiles high.
#[test]
fn a_step_too_high_is_found() {
    let (_, text) = LEVEL_FILES
        .iter()
        .find(|(f, _)| *f == "stage_06.ron")
        .unwrap();
    let old = text.replace("#########.#...%...", "#########.##..%...");
    assert_ne!(old, *text);
    let found = dead_ends(&parse_level(&old).unwrap(), None);
    assert!(found.contains(&(12, 14)), "{found:?}");
}

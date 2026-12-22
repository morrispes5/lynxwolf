//! Tests for the object rules in level files.

use crate::level::data::parse_level;

/// A small room: ceiling over cols 3-6 at row 1, a ledge-free floor at row 5.
fn level_with(objects: &str, traps: &str) -> String {
    format!(
        r##"LevelData(
id: 0,
name: "Test",
tiles_ascii: r#"
#..........#
#..####....#
#..........#
#..........#
#W.........#
############
"#,
sheep: (kind: Runner(), at: (10, 4)),
traps: [{traps}],
objects: [{objects}],
)"##
    )
}

fn error(objects: &str) -> String {
    error_with(objects, "")
}

fn error_with(objects: &str, traps: &str) -> String {
    match parse_level(&level_with(objects, traps)) {
        Ok(_) => String::new(),
        Err(err) => err.to_string(),
    }
}

#[test]
fn every_kind_in_its_place_is_fine() {
    let ok = "(kind: Spring, at: (2, 4)),
        (kind: Lever(id: 1), at: (8, 4)),
        (kind: Door(id: 1, height: 2), at: (9, 4)),
        (kind: Bell, at: (7, 4)),
        (kind: Rope(length: 1), at: (4, 2)),
        (kind: Lever(id: 2, once: true), at: (3, 4)),
        (kind: Cage(id: 2), at: (5, 2)),";
    assert_eq!(error(ok), "");
}

#[test]
fn standing_kinds_need_ground_and_hanging_kinds_a_ceiling() {
    assert!(error("(kind: Spring, at: (2, 3))").contains("no ground"));
    assert!(error("(kind: Bell, at: (8, 2))").contains("no ground"));
    let cage = "(kind: Cage(id: 1), at: (8, 2)), (kind: Lever(id: 1), at: (8, 4))";
    assert!(error(cage).contains("no ceiling"));
    assert!(error("(kind: Rope(length: 1), at: (8, 1))").contains("no ceiling"));
}

#[test]
fn objects_need_open_air() {
    assert!(error("(kind: Spring, at: (2, 5))").contains("open air"));
    // A rope long enough to reach the floor puts its crate inside the ground.
    assert!(error("(kind: Rope(length: 3), at: (4, 2))").contains("open air"));
    let tall = "(kind: Door(id: 1, height: 6), at: (9, 4)), (kind: Lever(id: 1), at: (8, 4))";
    assert!(error(tall).contains("height"));
}

#[test]
fn levers_and_their_doors_come_in_pairs() {
    assert!(error("(kind: Lever(id: 3), at: (8, 4))").contains("no door or cage"));
    assert!(error("(kind: Door(id: 4), at: (9, 4))").contains("no lever"));
    assert!(error("(kind: Cage(id: 5), at: (5, 2))").contains("no lever"));
}

#[test]
fn objects_keep_off_the_spawn_the_sheep_and_traps() {
    assert!(error("(kind: Bell, at: (1, 4))").contains("spawn"));
    assert!(error("(kind: Bell, at: (10, 4))").contains("sheep"));
    let near_spike = error_with(
        "(kind: Bell, at: (7, 4))",
        "(kind: HiddenSpike(), at: (6, 4), telegraph: Clear)",
    );
    assert!(near_spike.contains("away from traps"), "{near_spike}");
}

fn catch_error(sheep: &str, objects: &str, catches: &str) -> String {
    let text = level_with(objects, "")
        .replace("kind: Runner()", sheep)
        .replace("objects: [", &format!("catches: [{catches}],\nobjects: ["));
    match parse_level(&text) {
        Ok(_) => String::new(),
        Err(err) => err.to_string(),
    }
}

#[test]
fn listed_catches_need_what_they_use() {
    let runner = "kind: Runner()";
    let disguise = "kind: WolfDisguise()";
    let all = "(kind: Lever(id: 1), at: (8, 4)), (kind: Cage(id: 1), at: (4, 2)),
        (kind: Bell, at: (2, 4)), (kind: Rope(length: 1), at: (6, 2))";
    assert_eq!(catch_error(runner, all, "Caged, Lured, Crushed"), "");
    assert_eq!(catch_error(disguise, all, "Caged, Crushed"), "");
    assert!(catch_error(runner, "", "Caged").contains("no cage"));
    assert!(catch_error(runner, "", "Lured").contains("no bell"));
    assert!(catch_error(runner, "", "Crushed").contains("no rope"));
    assert!(catch_error(disguise, all, "Lured").contains("not a Runner"));
    assert!(catch_error(runner, "", "Stomped").contains("not a wolf in disguise"));
    assert!(catch_error(runner, all, "Caged, Caged").contains("twice"));
}

#[test]
fn the_plain_catch_comes_first() {
    use crate::sheep::CatchMethod;
    let text = level_with("(kind: Bell, at: (2, 4))", "")
        .replace("objects: [", "catches: [Lured, Cornered],\nobjects: [");
    let level = parse_level(&text).unwrap();
    assert_eq!(
        level.data.catch_methods(),
        [CatchMethod::Cornered, CatchMethod::Lured]
    );
}

#[test]
fn burrows_come_in_pairs() {
    let one = "(kind: Burrow(id: 1), at: (3, 4))";
    assert!(error(one).contains("1 mouths"));
    let two = "(kind: Burrow(id: 1), at: (3, 4)), (kind: Burrow(id: 1), at: (8, 4))";
    assert_eq!(error(two), "");
    let mixed = "(kind: Burrow(id: 1), at: (3, 4)), (kind: Burrow(id: 2), at: (8, 4))";
    assert!(error(mixed).contains("needs two"));
}

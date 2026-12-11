//! Tests for the level design rules.

use super::super::data::parse_level;

fn level_with(traps: &str) -> String {
    level_with_decor(traps, "")
}

fn level_with_decor(traps: &str, decor: &str) -> String {
    level_with_signs(traps, decor, "")
}

fn level_with_signs(traps: &str, decor: &str, signs: &str) -> String {
    format!(
        r##"LevelData(
id: 0,
name: "Test",
tiles_ascii: r#"
#........#
#........#
#........#
#W.......#
##########
"#,
sheep: (kind: Runner(), at: (8, 3)),
traps: [{traps}],
decor: [{decor}],
signs: [{signs}],
)"##
    )
}

fn error(traps: &str) -> String {
    match parse_level(&level_with(traps)) {
        Ok(_) => String::new(),
        Err(err) => err.to_string(),
    }
}

#[test]
fn tall_traps_fit_and_stand_on_ground() {
    assert_eq!(
        error("(kind: FlameJet(height: 3), at: (3, 3), telegraph: Clear)"),
        ""
    );
    assert!(error("(kind: FlameJet(height: 5), at: (3, 3), telegraph: Clear)").contains("top"));
    assert!(error("(kind: IronGate(), at: (3, 2), telegraph: Clear)").contains("no ground"));
}

fn decor_error(decor: &str) -> String {
    let spike = "(kind: HiddenSpike(), at: (5, 3), telegraph: Clear)";
    match parse_level(&level_with_decor(spike, decor)) {
        Ok(_) => String::new(),
        Err(err) => err.to_string(),
    }
}

#[test]
fn decor_stands_on_ground_away_from_traps() {
    assert_eq!(decor_error("(kind: Fern, at: (2, 3))"), "");
    assert_eq!(decor_error("(kind: Owl, at: (7, 3))"), "");
    assert!(decor_error("(kind: Rock, at: (3, 2))").contains("no ground"));
    assert!(decor_error("(kind: Rock, at: (3, 4))").contains("open air"));
    assert!(decor_error("(kind: Grass, at: (1, 3))").contains("spawn"));
    assert!(decor_error("(kind: Grass, at: (8, 3))").contains("sheep"));
    for col in 4..=6 {
        let e = decor_error(&format!("(kind: Grass, at: ({col}, 3))"));
        assert!(e.contains("next to"), "{col}: {e}");
    }
    assert!(decor_error("(kind: Banner, at: (2, 3))").contains("syntax"));
}

#[test]
fn hanging_decor_needs_a_ceiling_and_the_tent_its_neighbours() {
    // The test grid's top row is open air with nothing above it.
    assert!(decor_error("(kind: Moss, at: (2, 0))").contains("no ceiling"));
    assert!(decor_error("(kind: Vines, at: (2, 3))").contains("no ceiling"));
    let roofed = level_with_decor("", "(kind: Moss, at: (2, 1))").replacen(
        "#........#\n#........#\n#........#\n#W",
        "##########\n#........#\n#........#\n#W",
        1,
    );
    assert!(parse_level(&roofed).is_ok());
    // The tent covers a column each side: it needs ground and air there too, stays
    // off the spawn (column 1) and two columns from a trap (the spike is at column 5).
    assert!(decor_error("(kind: Tent, at: (2, 3))").contains("spawn"));
    assert!(decor_error("(kind: Tent, at: (1, 3))").contains("open air"));
    assert!(decor_error("(kind: Tent, at: (3, 3))").contains("next to"));
    let wide = level_with_decor("", "(kind: Tent, at: (4, 3))");
    assert!(parse_level(&wide).is_ok());
    let by_sheep = level_with_decor("", "(kind: Tent, at: (7, 3))");
    let err = parse_level(&by_sheep).err().map(|e| e.to_string());
    assert!(err.is_some_and(|e| e.contains("sheep")));
}

#[test]
fn zones_only_check_their_bottom_row() {
    let ok = "(kind: FogInverter(height: 4), at: (2, 3), width: 3, telegraph: Clear)";
    assert_eq!(error(ok), "");
}

#[test]
fn platform_path_must_be_clear() {
    let ok = "(kind: TrollPlatform(path_tiles: 4), at: (2, 2), width: 2, telegraph: None)";
    assert_eq!(error(ok), "");
    let wall = "(kind: TrollPlatform(path_tiles: -3), at: (3, 2), telegraph: None)";
    assert!(error(wall).contains("solid"), "{}", error(wall));
    let up = "(kind: TrollPlatform(path_tiles: 3, vertical: true), at: (4, 2), telegraph: None)";
    assert!(error(up).contains("outside"), "{}", error(up));
}

fn sign_error(sign: &str) -> String {
    let spike = "(kind: HiddenSpike(), at: (5, 3), telegraph: Clear)";
    match parse_level(&level_with_signs(spike, "", sign)) {
        Ok(_) => String::new(),
        Err(err) => err.to_string(),
    }
}

#[test]
fn signs_stand_like_props_and_use_only_font_glyphs() {
    assert_eq!(sign_error(r#"(at: (3, 3), text: "RED: IT HURTS")"#), "");
    assert_eq!(
        sign_error(
            "(at: (2, 3), text: \"\u{2190} \u{2192}: MOVE\", touch: Some(\"\u{25CE}: MOVE\"))"
        ),
        ""
    );
    assert!(sign_error(r#"(at: (4, 3), text: "HI")"#).contains("next to"));
    assert!(sign_error(r#"(at: (3, 2), text: "HI")"#).contains("no ground"));
    let err = sign_error(r#"(at: (3, 3), text: "HI", touch: Some("TAP ~"))"#);
    assert!(err.contains("font cannot draw"), "{err}");
}

fn layout_error(grid: &str) -> String {
    let text = format!(
        r##"LevelData(
id: 0,
name: "Test",
tiles_ascii: r#"
{grid}
"#,
sheep: (kind: Runner(), at: (8, 3)),
)"##
    );
    match parse_level(&text) {
        Ok(_) => String::new(),
        Err(err) => err.to_string(),
    }
}

#[test]
fn secret_walls_hide_in_ground_above_a_floor() {
    let ok = "#.......%#\n#.......%#\n#.......%#\n#W.......#\n##########";
    assert_eq!(layout_error(ok), "");
    let floating = "#........#\n#...%....#\n#........#\n#W.......#\n##########";
    assert!(
        layout_error(floating).contains("touches no ground"),
        "{}",
        layout_error(floating)
    );
    let hole = "#........#\n#........#\n#........#\n#W.......#\n####%#####";
    assert!(
        layout_error(hole).contains("no floor below"),
        "{}",
        layout_error(hole)
    );
}

#[test]
fn a_log_needs_a_ceiling_and_a_bog_a_floor() {
    assert!(error("(kind: Pendulum(), at: (3, 1), telegraph: Clear)").contains("no ceiling"));
    assert_eq!(
        error("(kind: MudTide(), at: (3, 3), width: 2, telegraph: Clear)"),
        ""
    );
    assert!(error("(kind: MudTide(), at: (3, 2), telegraph: Clear)").contains("no ground"));
}

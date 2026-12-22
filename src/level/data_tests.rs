//! Level files: what parses and what is refused.

use super::*;

const MINIMAL: &str = r##"LevelData(
id: 0,
name: "Test",
tiles_ascii: r#"
#.....#
#W..C.#
#######
"#,
sheep: (kind: Runner(), at: (5, 1)),
traps: [
    (kind: HiddenSpike(), at: (2, 1), telegraph: Clear),
    (kind: FakeGround(hold_s: 0.2), at: (2, 0), width: 2, telegraph: Subtle, reset: Never),
],
)"##;

#[test]
fn parses_minimal_level_with_defaults() {
    let level = parse_level(MINIMAL).unwrap();
    assert_eq!(level.layout.checkpoints, vec![(4, 1)]);
    let traps = &level.data.traps;
    assert_eq!(traps[0].width, 1);
    assert_eq!(traps[0].reset, ResetRule::OnDeath);
    assert_eq!(
        traps[1].kind,
        TrapKind::FakeGround {
            hold_s: 0.2,
            respawn_s: 3.0
        }
    );
    assert_eq!(level.from_top((5, 1)), (5, 1));
    assert_eq!(level.from_top((0, 0)), (0, 2));
}

#[test]
fn typo_in_field_name_is_an_error() {
    let text = MINIMAL.replace("hold_s", "hold_secs");
    assert!(matches!(parse_level(&text), Err(LevelError::Syntax(_))));
}

#[test]
fn missing_telegraph_is_an_error() {
    let text = MINIMAL.replace(", telegraph: Clear", "");
    assert!(matches!(parse_level(&text), Err(LevelError::Syntax(_))));
}

#[test]
fn telegraph_none_breaks_the_design_rule() {
    let text = MINIMAL.replace("telegraph: Clear", "telegraph: None");
    assert!(matches!(parse_level(&text), Err(LevelError::Invalid(_))));
}

#[test]
fn spike_needs_ground_below() {
    let text = MINIMAL.replace("HiddenSpike(), at: (2, 1)", "HiddenSpike(), at: (2, 0)");
    let err = parse_level(&text).unwrap_err();
    assert!(err.to_string().contains("no ground"), "{err}");
}

#[test]
fn sheep_inside_wall_is_an_error() {
    let text = MINIMAL.replace("at: (5, 1)", "at: (6, 1)");
    assert!(matches!(parse_level(&text), Err(LevelError::Invalid(_))));
}

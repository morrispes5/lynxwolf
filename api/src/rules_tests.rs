//! What the leaderboard takes and refuses.

use super::*;

fn sub(stage: u32, nickname: &str, deaths: u32, time_ms: u32) -> Submission {
    Submission {
        stage,
        nickname: nickname.to_string(),
        deaths,
        time_ms,
    }
}

#[test]
fn nickname_is_trimmed_and_upper_cased() {
    assert_eq!(normalize_nickname("  gr3y-wolf "), Ok("GR3Y-WOLF".into()));
}

#[test]
fn nickname_length_is_counted_after_trimming() {
    assert_eq!(normalize_nickname("  ab  "), Err(Rejection::NicknameLength));
    assert_eq!(normalize_nickname("abc"), Ok("ABC".into()));
    assert_eq!(normalize_nickname("abcdefghij"), Ok("ABCDEFGHIJ".into()));
    assert_eq!(
        normalize_nickname("abcdefghijk"),
        Err(Rejection::NicknameLength)
    );
}

#[test]
fn nickname_only_uses_glyphs_the_font_has() {
    for bad in ["wolf wolf", "w0lf!", "wölf", "<b>x</b>", "a_b", "---"] {
        assert!(normalize_nickname(bad).is_err(), "{bad} should be refused");
    }
}

#[test]
fn bad_words_are_refused_with_a_message_the_font_can_draw() {
    assert_eq!(
        normalize_nickname("anjing"),
        Err(Rejection::NicknameBlocked)
    );
    assert_eq!(normalize_nickname("d1ck"), Err(Rejection::NicknameBlocked));
    let message = Rejection::NicknameBlocked.message().to_ascii_uppercase();
    assert!(message.chars().all(|c| c.is_ascii_uppercase() || c == ' '));
}

#[test]
fn stage_must_exist() {
    assert_eq!(check_stage(0), Err(Rejection::Stage));
    assert_eq!(check_stage(1), Ok(1));
    assert_eq!(check_stage(STAGE_COUNT), Ok(STAGE_COUNT));
    assert_eq!(check_stage(STAGE_COUNT + 1), Err(Rejection::Stage));
}

#[test]
fn stage_is_read_from_the_query() {
    assert_eq!(parse_stage(Some("3")), Ok(3));
    assert_eq!(parse_stage(Some("x")), Err(Rejection::Stage));
    assert_eq!(parse_stage(Some("-1")), Err(Rejection::Stage));
    assert_eq!(parse_stage(None), Err(Rejection::Stage));
}

#[test]
fn a_good_submission_passes_with_its_nickname_normalized() {
    let ok = validate(sub(4, "lynx", 12, 45_000));
    assert_eq!(ok, Ok(sub(4, "LYNX", 12, 45_000)));
}

#[test]
fn out_of_range_numbers_are_refused() {
    assert_eq!(
        validate(sub(STAGE_COUNT + 1, "LYNX", 0, 5_000)),
        Err(Rejection::Stage)
    );
    assert_eq!(
        validate(sub(1, "LYNX", MAX_DEATHS + 1, 5_000)),
        Err(Rejection::Deaths)
    );
    assert_eq!(
        validate(sub(1, "LYNX", 0, MIN_TIME_MS - 1)),
        Err(Rejection::Time)
    );
    assert_eq!(
        validate(sub(1, "LYNX", 0, MAX_TIME_MS + 1)),
        Err(Rejection::Time)
    );
}

#[test]
fn unknown_fields_are_refused() {
    let json = r#"{"stage":1,"nickname":"LYNX","deaths":0,"time_ms":5000,"admin":true}"#;
    assert!(serde_json::from_str::<Submission>(json).is_err());
}

#[test]
fn fewer_deaths_beat_a_faster_time() {
    assert!(ranks_above((2, 90_000), (3, 10_000)));
    assert!(ranks_above((2, 10_000), (2, 20_000)));
    assert!(!ranks_above((2, 20_000), (2, 20_000)));
}

#[test]
fn only_lynxwolf_pages_may_call_from_a_browser() {
    for ok in [
        "https://lynxwolf.pages.dev",
        "https://claude-m5-api.lynxwolf.pages.dev",
        "http://127.0.0.1:8080",
        "http://localhost:8080",
    ] {
        assert!(allowed_origin(ok), "{ok} should be allowed");
    }
    for bad in [
        "http://lynxwolf.pages.dev",
        "https://evil.example",
        "https://lynxwolf.pages.dev.evil.example",
        "https://.lynxwolf.pages.dev",
        "https://a.b.lynxwolf.pages.dev",
        "https://evillynxwolf.pages.dev",
        "null",
    ] {
        assert!(!allowed_origin(bad), "{bad} should be refused");
    }
}

#[test]
fn body_needs_a_small_declared_length() {
    assert_eq!(check_content_length(Some("80")), Ok(80));
    assert_eq!(
        check_content_length(Some(&MAX_BODY_BYTES.to_string())),
        Ok(MAX_BODY_BYTES)
    );
    assert_eq!(
        check_content_length(Some(&(MAX_BODY_BYTES + 1).to_string())),
        Err(BodyRefusal::TooLarge)
    );
    assert_eq!(check_content_length(None), Err(BodyRefusal::LengthRequired));
    assert_eq!(
        check_content_length(Some("lots")),
        Err(BodyRefusal::LengthRequired)
    );
}

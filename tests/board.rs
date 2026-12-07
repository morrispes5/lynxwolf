//! Headless tests for the board screen (M5), played with real key presses against an API
//! that the test answers by hand.

#[path = "common/keys.rs"]
mod keys;
#[path = "common/play.rs"]
mod play;
#[path = "common/setup.rs"]
mod setup;

use bevy::prelude::*;

use lynxwolf::flow::{BoardMenu, GameState, Overlay};
use lynxwolf::leaderboard::{
    BoardConfig, BoardReply, BoardState, Boards, FetchTickets, Inbox, Submit, SubmitState,
};
use lynxwolf::run::{BestRun, Records};
use lynxwolf_api::rules::ScoreRow;
use play::{records, stage_one, tap};
use setup::tick;

/// The stage select with a board, its API answered by the test.
fn board_app(can_submit: bool) -> App {
    let mut app = stage_one();
    app.insert_resource(BoardConfig {
        api: Some("http://test".into()),
        can_submit,
    });
    app.world_mut()
        .resource_mut::<NextState<GameState>>()
        .set(GameState::StageSelect);
    tick(&mut app, 3);
    app
}

fn overlay(app: &App) -> Overlay {
    *app.world().resource::<State<Overlay>>().get()
}

fn menu(app: &App) -> BoardMenu {
    app.world().resource::<BoardMenu>().clone()
}

fn answer(app: &mut App, reply: BoardReply) {
    app.world().resource::<Inbox>().push(reply);
    tick(app, 1);
}

/// The ticket of the newest board fetch of `stage`.
fn ticket(app: &App, stage: u32) -> u64 {
    app.world()
        .resource::<FetchTickets>()
        .latest(stage)
        .expect("a fetch was sent")
}

fn type_text(app: &mut App, keys: &[KeyCode]) {
    for &k in keys {
        tap(app, k);
    }
}

#[test]
fn l_opens_the_board_of_the_selected_stage_and_shows_the_answer() {
    let mut app = board_app(true);
    tap(&mut app, KeyCode::KeyL);
    assert_eq!(overlay(&app), Overlay::Board);
    assert_eq!(menu(&app).stage, 1);
    let boards = app.world().resource::<Boards>().0.clone();
    assert_eq!(boards.get(&1), Some(&BoardState::Loading));

    let rows = vec![ScoreRow {
        nickname: "GREY".into(),
        deaths: 0,
        time_ms: 20_000,
    }];
    let first = ticket(&app, 1);
    answer(
        &mut app,
        BoardReply::Board {
            stage: 1,
            ticket: first,
            result: Ok(rows.clone()),
        },
    );
    let boards = app.world().resource::<Boards>().0.clone();
    assert_eq!(boards.get(&1), Some(&BoardState::Ready(rows)));

    // Right shows the next stage's board; Escape goes back to the stage select.
    tap(&mut app, KeyCode::ArrowRight);
    assert_eq!(menu(&app).stage, 2);
    tap(&mut app, KeyCode::Escape);
    assert_eq!(overlay(&app), Overlay::None);
    let state = *app.world().resource::<State<GameState>>().get();
    assert_eq!(
        state,
        GameState::StageSelect,
        "Escape closed only the board"
    );
}

#[test]
fn posting_needs_a_clear_and_a_valid_nickname() {
    let mut app = board_app(true);
    tap(&mut app, KeyCode::KeyL);
    tap(&mut app, KeyCode::Enter);
    assert_eq!(menu(&app).note.as_deref(), Some("CLEAR THIS STAGE FIRST"));
    assert_eq!(menu(&app).naming, None);

    let best = BestRun {
        deaths: 2,
        time_ms: 41_000,
    };
    app.world_mut()
        .resource_mut::<Records>()
        .best_runs
        .insert(1, best);
    tap(&mut app, KeyCode::Enter);
    assert_eq!(menu(&app).naming.as_deref(), Some(""));

    // Letters that are also game and menu keys (R, L, A, Space) only type here.
    type_text(&mut app, &[KeyCode::KeyR, KeyCode::KeyL, KeyCode::Space]);
    assert_eq!(menu(&app).naming.as_deref(), Some("RL"));
    assert_eq!(overlay(&app), Overlay::Board);
    tap(&mut app, KeyCode::Enter);
    assert_eq!(
        menu(&app).note.as_deref(),
        Some("NICKNAME MUST BE 3 TO 10 CHARACTERS")
    );

    // The API's word filter runs in the game too, so a bad name is refused before posting.
    type_text(&mut app, &[KeyCode::Backspace, KeyCode::Backspace]);
    type_text(&mut app, &[KeyCode::KeyT, KeyCode::KeyA, KeyCode::KeyI]);
    tap(&mut app, KeyCode::Enter);
    assert_eq!(menu(&app).note.as_deref(), Some("PICK ANOTHER NICKNAME"));
    assert_eq!(menu(&app).naming.as_deref(), Some("TAI"), "still typing");

    type_text(&mut app, &[KeyCode::Backspace; 3]);
    type_text(
        &mut app,
        &[KeyCode::KeyR, KeyCode::KeyY, KeyCode::KeyN, KeyCode::KeyX],
    );
    tap(&mut app, KeyCode::Enter);
    assert_eq!(menu(&app).naming, None);
    assert_eq!(records(&app).nickname, "RYNX", "the nickname is remembered");
    let submit = app.world().resource::<Submit>().clone();
    assert_eq!(submit.stage, 1);
    assert_eq!(submit.state, SubmitState::Sending);

    answer(
        &mut app,
        BoardReply::Submitted {
            stage: 1,
            result: Ok(()),
        },
    );
    let submit = app.world().resource::<Submit>().clone();
    assert_eq!(submit.state, SubmitState::Sent);
}

#[test]
fn a_refused_post_shows_why_and_the_game_goes_on() {
    let mut app = board_app(true);
    app.world_mut().resource_mut::<Records>().best_runs.insert(
        1,
        BestRun {
            deaths: 0,
            time_ms: 9_000,
        },
    );
    app.world_mut().resource_mut::<Records>().nickname = "LYNX".into();
    tap(&mut app, KeyCode::KeyL);
    tap(&mut app, KeyCode::Enter);
    assert_eq!(
        menu(&app).naming.as_deref(),
        Some("LYNX"),
        "last name filled in"
    );
    tap(&mut app, KeyCode::Enter);
    answer(
        &mut app,
        BoardReply::Submitted {
            stage: 1,
            result: Err("COULD NOT REACH THE BOARD".into()),
        },
    );
    let submit = app.world().resource::<Submit>().clone();
    assert_eq!(
        submit.state,
        SubmitState::Failed("COULD NOT REACH THE BOARD".into())
    );
    tap(&mut app, KeyCode::Escape);
    tap(&mut app, KeyCode::Enter);
    let state = *app.world().resource::<State<GameState>>().get();
    assert_eq!(
        state,
        GameState::Playing,
        "the stage select still starts stages"
    );
}

#[test]
fn preview_pages_can_look_but_not_post() {
    let mut app = board_app(false);
    app.world_mut().resource_mut::<Records>().best_runs.insert(
        1,
        BestRun {
            deaths: 0,
            time_ms: 9_000,
        },
    );
    tap(&mut app, KeyCode::KeyL);
    tap(&mut app, KeyCode::Enter);
    assert_eq!(menu(&app).naming, None);
    assert_eq!(
        menu(&app).note.as_deref(),
        Some("POSTING ONLY WORKS ON LYNXWOLF.PAGES.DEV")
    );
}

#[test]
fn without_an_api_the_l_key_does_nothing() {
    let mut app = board_app(true);
    app.insert_resource(BoardConfig::default());
    tap(&mut app, KeyCode::KeyL);
    assert_eq!(overlay(&app), Overlay::None);
}

fn row(nickname: &str, deaths: u32) -> ScoreRow {
    ScoreRow {
        nickname: nickname.into(),
        deaths,
        time_ms: 30_000,
    }
}

/// Review finding: a slow first load landing after the refresh that follows a post hid the
/// new score. Answers are applied here newest first, the bad order.
#[test]
fn a_late_answer_does_not_replace_a_newer_board() {
    let mut app = board_app(true);
    tap(&mut app, KeyCode::KeyL);
    let first = ticket(&app, 1);
    // A post went through, so the board is fetched again before the first load answered.
    answer(
        &mut app,
        BoardReply::Submitted {
            stage: 1,
            result: Ok(()),
        },
    );
    tick(&mut app, 1); // the refresh goes out the frame after the reply
    let refresh = ticket(&app, 1);
    assert_ne!(first, refresh);

    let fresh = vec![row("NEWBIE", 0), row("OLDTIMER", 2)];
    answer(
        &mut app,
        BoardReply::Board {
            stage: 1,
            ticket: refresh,
            result: Ok(fresh.clone()),
        },
    );
    answer(
        &mut app,
        BoardReply::Board {
            stage: 1,
            ticket: first,
            result: Err("COULD NOT REACH THE BOARD".into()),
        },
    );
    let boards = app.world().resource::<Boards>().0.clone();
    assert_eq!(boards.get(&1), Some(&BoardState::Ready(fresh)));
}

/// Review finding: typing kept one new key per frame, so fast typing lost letters and an
/// Enter in the same frame posted a cut name. All keys of one frame count, in order.
#[test]
fn keys_typed_in_one_frame_all_count() {
    let mut app = board_app(true);
    app.world_mut().resource_mut::<Records>().best_runs.insert(
        1,
        BestRun {
            deaths: 1,
            time_ms: 30_000,
        },
    );
    tap(&mut app, KeyCode::KeyL);
    tap(&mut app, KeyCode::Enter);
    assert_eq!(menu(&app).naming.as_deref(), Some(""));

    let burst = [KeyCode::KeyF, KeyCode::KeyO, KeyCode::KeyX, KeyCode::Enter];
    for k in burst {
        keys::key(&mut app, k, true);
    }
    tick(&mut app, 1);
    for k in burst {
        keys::key(&mut app, k, false);
    }
    tick(&mut app, 1);
    assert_eq!(menu(&app).naming, None, "Enter posted");
    assert_eq!(records(&app).nickname, "FOX", "no letter was lost");
    assert_eq!(app.world().resource::<Submit>().state, SubmitState::Sending);
}

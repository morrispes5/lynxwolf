//! Board screen cases about order and leftovers: two posts in flight, a cancelled name, and
//! keyboards whose letters are not where a US keyboard has them.

#[path = "common/keys.rs"]
mod keys;
#[path = "common/play.rs"]
mod play;
#[path = "common/setup.rs"]
mod setup;

use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;

use lynxwolf::flow::{BoardMenu, GameState};
use lynxwolf::leaderboard::{BoardConfig, BoardReply, Inbox, Submit, SubmitState};
use lynxwolf::run::{BestRun, Records};
use play::{records, stage_one, tap};
use setup::tick;

/// The board of stage 1, with a clear of stages 1 and 2 to post.
fn board() -> App {
    let mut app = stage_one();
    app.insert_resource(BoardConfig {
        api: Some("http://test".into()),
        can_submit: true,
    });
    app.world_mut()
        .resource_mut::<NextState<GameState>>()
        .set(GameState::StageSelect);
    tick(&mut app, 3);
    let best = BestRun {
        deaths: 1,
        time_ms: 30_000,
    };
    let mut records = app.world_mut().resource_mut::<Records>();
    records.best_runs.insert(1, best);
    records.best_runs.insert(2, best);
    records.nickname = "LYNX".into();
    tap(&mut app, KeyCode::KeyL);
    app
}

fn answer(app: &mut App, stage: u32, result: Result<(), String>) {
    app.world()
        .resource::<Inbox>()
        .push(BoardReply::Submitted { stage, result });
    tick(app, 1);
}

/// Posts stage 1, moves to stage 2 and posts that too, while both are in flight.
fn two_posts() -> App {
    let mut app = board();
    tap(&mut app, KeyCode::Enter);
    tap(&mut app, KeyCode::Enter);
    tap(&mut app, KeyCode::ArrowRight);
    tap(&mut app, KeyCode::Enter);
    tap(&mut app, KeyCode::Enter);
    app
}

#[test]
fn an_older_post_answering_late_keeps_the_newer_refusal() {
    let mut app = two_posts();
    let refused = SubmitState::Failed("TOO MANY TRIES. WAIT A MINUTE.".into());
    answer(&mut app, 2, Err("TOO MANY TRIES. WAIT A MINUTE.".into()));
    answer(&mut app, 1, Ok(()));
    let submit = app.world().resource::<Submit>();
    assert_eq!((submit.stage, &submit.state), (2, &refused));
}

#[test]
fn an_older_post_answering_first_leaves_the_newer_one_sending() {
    let mut app = two_posts();
    answer(&mut app, 1, Ok(()));
    let submit = app.world().resource::<Submit>();
    assert_eq!((submit.stage, &submit.state), (2, &SubmitState::Sending));
}

#[test]
fn cancelling_a_refused_name_takes_the_reason_with_it() {
    let mut app = board();
    tap(&mut app, KeyCode::Enter);
    for _ in 0..3 {
        tap(&mut app, KeyCode::Backspace);
    }
    tap(&mut app, KeyCode::Enter);
    assert!(app.world().resource::<BoardMenu>().note.is_some());
    tap(&mut app, KeyCode::Escape);
    let menu = app.world().resource::<BoardMenu>();
    assert_eq!((&menu.naming, &menu.note), (&None, &None));
    assert_eq!(records(&app).nickname, "LYNX", "the old name is kept");
}

/// French keyboard: the key marked A sits where a US keyboard has Q.
#[test]
fn a_french_keyboard_types_what_its_keys_say() {
    let mut app = board();
    app.world_mut().resource_mut::<Records>().nickname.clear();
    tap(&mut app, KeyCode::Enter);
    for (key_code, text) in [(KeyCode::KeyQ, "a"), (KeyCode::Semicolon, "m")] {
        app.world_mut().write_message(KeyboardInput {
            key_code,
            logical_key: Key::Character(text.into()),
            state: ButtonState::Pressed,
            text: Some(text.into()),
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        tick(&mut app, 1);
    }
    let menu = app.world().resource::<BoardMenu>();
    assert_eq!(menu.naming.as_deref(), Some("AM"));
}

//! The board screen (M5): opened with `L` on the stage select. Shows the top 10 of a stage,
//! left and right switch stages, Enter posts the player's best clear of that stage after
//! asking for a nickname. Drawing is in `ui::board_view`.

use bevy::input::ButtonState;
use bevy::input::keyboard::KeyboardInput;
use bevy::prelude::*;
use lynxwolf_api::rules::{NICKNAME_MAX, STAGE_COUNT, Submission, normalize_nickname};

use super::hits::{BOARD_BACK, BOARD_NEXT, BOARD_POST, BOARD_PREV, KeyCap, keycap_at};
use super::{GameState, Overlay, StageCursor, clear_presses};
use crate::audio::{Cue, Sfx};
use crate::leaderboard::{BoardConfig, BoardRequest, Submit, SubmitState};
use crate::level::LevelLibrary;
use crate::player::input::{InputDevice, InputState};
use crate::run::Records;

/// State of the board screen.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct BoardMenu {
    /// Stage id on screen.
    pub stage: u32,
    /// Typing a nickname before posting.
    pub naming: Option<String>,
    /// Why Enter did nothing (no clear yet, posting not allowed here, bad nickname).
    pub note: Option<String>,
}

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<BoardMenu>()
        .add_message::<BoardRequest>()
        .add_systems(OnEnter(Overlay::Board), (clear_presses, open))
        .add_systems(OnExit(Overlay::Board), clear_presses)
        .add_systems(
            Update,
            (
                open_from_stage_select
                    .run_if(in_state(GameState::StageSelect))
                    .run_if(in_state(Overlay::None)),
                board_menu.run_if(in_state(Overlay::Board)),
            ),
        );
}

/// The character a key types into a nickname, if any.
pub fn key_char(key: KeyCode) -> Option<char> {
    const LETTERS: [KeyCode; 26] = [
        KeyCode::KeyA,
        KeyCode::KeyB,
        KeyCode::KeyC,
        KeyCode::KeyD,
        KeyCode::KeyE,
        KeyCode::KeyF,
        KeyCode::KeyG,
        KeyCode::KeyH,
        KeyCode::KeyI,
        KeyCode::KeyJ,
        KeyCode::KeyK,
        KeyCode::KeyL,
        KeyCode::KeyM,
        KeyCode::KeyN,
        KeyCode::KeyO,
        KeyCode::KeyP,
        KeyCode::KeyQ,
        KeyCode::KeyR,
        KeyCode::KeyS,
        KeyCode::KeyT,
        KeyCode::KeyU,
        KeyCode::KeyV,
        KeyCode::KeyW,
        KeyCode::KeyX,
        KeyCode::KeyY,
        KeyCode::KeyZ,
    ];
    const DIGITS: [(KeyCode, KeyCode); 10] = [
        (KeyCode::Digit0, KeyCode::Numpad0),
        (KeyCode::Digit1, KeyCode::Numpad1),
        (KeyCode::Digit2, KeyCode::Numpad2),
        (KeyCode::Digit3, KeyCode::Numpad3),
        (KeyCode::Digit4, KeyCode::Numpad4),
        (KeyCode::Digit5, KeyCode::Numpad5),
        (KeyCode::Digit6, KeyCode::Numpad6),
        (KeyCode::Digit7, KeyCode::Numpad7),
        (KeyCode::Digit8, KeyCode::Numpad8),
        (KeyCode::Digit9, KeyCode::Numpad9),
    ];
    if let Some(i) = LETTERS.iter().position(|&k| k == key) {
        return char::from_u32('A' as u32 + i as u32);
    }
    if let Some(i) = DIGITS.iter().position(|&(a, b)| a == key || b == key) {
        return char::from_digit(i as u32, 10);
    }
    matches!(key, KeyCode::Minus | KeyCode::NumpadSubtract).then_some('-')
}

/// One key typed into the nickname, from the keyboard or the screen keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Typed {
    Char(char),
    Delete,
    Send,
    Cancel,
}

impl Typed {
    fn from_key(key: KeyCode) -> Option<Self> {
        match key {
            KeyCode::Escape => Some(Typed::Cancel),
            KeyCode::Backspace => Some(Typed::Delete),
            KeyCode::Enter | KeyCode::NumpadEnter => Some(Typed::Send),
            other => key_char(other).map(Typed::Char),
        }
    }

    fn from_cap(cap: KeyCap) -> Self {
        match cap {
            KeyCap::Char(c) => Typed::Char(c),
            KeyCap::Delete => Typed::Delete,
            KeyCap::Done => Typed::Send,
            KeyCap::Cancel => Typed::Cancel,
        }
    }
}

/// Stage id after moving `dx` boards left or right, kept within `1..=last`.
pub fn step_stage(stage: u32, dx: i32, last: u32) -> u32 {
    (i64::from(stage) + i64::from(dx.signum())).clamp(1, i64::from(last.max(1))) as u32
}

fn open_from_stage_select(
    mut input: ResMut<InputState>,
    config: Option<Res<BoardConfig>>,
    library: Res<LevelLibrary>,
    cursor: Res<StageCursor>,
    mut menu: ResMut<BoardMenu>,
    mut overlay: ResMut<NextState<Overlay>>,
) {
    if !std::mem::take(&mut input.board_pressed) || !config.is_some_and(|c| c.enabled()) {
        return;
    }
    let stage = library.stages().get(cursor.0).map_or(1, |s| s.id);
    menu.stage = stage.clamp(1, STAGE_COUNT);
    overlay.set(Overlay::Board);
}

fn open(
    mut menu: ResMut<BoardMenu>,
    mut submit: ResMut<Submit>,
    mut requests: MessageWriter<BoardRequest>,
) {
    menu.naming = None;
    menu.note = None;
    *submit = Submit::default();
    requests.write(BoardRequest::Fetch {
        stage: menu.stage,
        fresh: false,
    });
}

/// Inputs of the board screen.
#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct BoardContext<'w, 's> {
    config: Res<'w, BoardConfig>,
    library: Res<'w, LevelLibrary>,
    submit: Res<'w, Submit>,
    device: Res<'w, InputDevice>,
    /// Raw key events, in order. Typing reads these instead of [`InputState`], which keeps
    /// one new key per frame: two letters and Enter in one frame must all count.
    keys: MessageReader<'w, 's, KeyboardInput>,
}

fn board_menu(
    mut input: ResMut<InputState>,
    mut ctx: BoardContext,
    mut menu: ResMut<BoardMenu>,
    mut records: ResMut<Records>,
    mut overlay: ResMut<NextState<Overlay>>,
    mut requests: MessageWriter<BoardRequest>,
    mut sfx: MessageWriter<Sfx>,
) {
    // Read every frame, typing or not, so the Enter that starts typing is not read again
    // as its first key. A held Backspace repeats; held letters do not.
    let mut typed: Vec<Typed> = ctx
        .keys
        .read()
        .filter(|k| k.state == ButtonState::Pressed)
        .filter(|k| !k.repeat || k.key_code == KeyCode::Backspace)
        .filter_map(|k| Typed::from_key(k.key_code))
        .collect();
    // Touch players get the screen keyboard and buttons (drawn in `ui::board_view`).
    let touch = *ctx.device == InputDevice::Touch;
    let tap = input.tap.take().filter(|_| touch);
    if menu.naming.is_some() {
        typed.extend(tap.and_then(keycap_at).map(Typed::from_cap));
        // Every key is a letter here: Space, `A`, `R` or `L` must not also act as a menu key.
        input.clear_presses();
        for key in typed {
            if menu.naming.is_none() {
                break; // Enter posted or Escape cancelled; later keys are not typing.
            }
            type_key(key, &mut menu, &mut records, &mut requests, &mut sfx);
        }
        return;
    }
    input.key_pressed = None;
    if let Some(at) = tap {
        if BOARD_BACK.hit.contains(at) {
            input.back_pressed = true;
        } else if BOARD_POST.hit.contains(at) {
            input.confirm_pressed = true;
        } else if BOARD_PREV.hit.contains(at) {
            input.nav = IVec2::new(-1, 0);
        } else if BOARD_NEXT.hit.contains(at) {
            input.nav = IVec2::new(1, 0);
        }
    }

    if std::mem::take(&mut input.back_pressed) {
        overlay.set(Overlay::None);
        return;
    }
    let nav = std::mem::take(&mut input.nav);
    if nav.x != 0 {
        let stage = step_stage(menu.stage, nav.x, ctx.library.last_stage_id());
        if stage != menu.stage {
            menu.stage = stage;
            menu.note = None;
            requests.write(BoardRequest::Fetch {
                stage,
                fresh: false,
            });
            sfx.write(Sfx(Cue::MenuMove));
        }
    }
    if std::mem::take(&mut input.confirm_pressed) {
        let sending = ctx.submit.stage == menu.stage && ctx.submit.state == SubmitState::Sending;
        if !ctx.config.can_submit {
            menu.note = Some("POSTING ONLY WORKS ON LYNXWOLF.PAGES.DEV".to_owned());
        } else if !records.best_runs.contains_key(&menu.stage) {
            menu.note = Some("CLEAR THIS STAGE FIRST".to_owned());
        } else if !sending {
            menu.naming = Some(records.nickname.clone());
            menu.note = None;
            sfx.write(Sfx(Cue::MenuPick));
        }
    }
}

/// One key while typing a nickname: a letter, Backspace, Enter to post, Escape to cancel.
fn type_key(
    key: Typed,
    menu: &mut BoardMenu,
    records: &mut Records,
    requests: &mut MessageWriter<BoardRequest>,
    sfx: &mut MessageWriter<Sfx>,
) {
    let Some(name) = menu.naming.as_mut() else {
        return;
    };
    match key {
        Typed::Cancel => menu.naming = None,
        Typed::Delete => {
            name.pop();
        }
        Typed::Send => match normalize_nickname(name) {
            Ok(nickname) => {
                let Some(best) = records.best_runs.get(&menu.stage).copied() else {
                    menu.naming = None;
                    return;
                };
                if records.nickname != nickname {
                    records.nickname = nickname.clone();
                }
                requests.write(BoardRequest::Submit(Submission {
                    stage: menu.stage,
                    nickname,
                    deaths: best.deaths,
                    time_ms: best.time_ms,
                }));
                menu.naming = None;
                menu.note = None;
                sfx.write(Sfx(Cue::MenuPick));
            }
            Err(why) => menu.note = Some(why.message().to_ascii_uppercase()),
        },
        Typed::Char(c) => {
            if name.chars().count() < NICKNAME_MAX {
                name.push(c);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_type_capitals_digits_and_a_dash() {
        assert_eq!(key_char(KeyCode::KeyA), Some('A'));
        assert_eq!(key_char(KeyCode::KeyZ), Some('Z'));
        assert_eq!(key_char(KeyCode::Digit7), Some('7'));
        assert_eq!(key_char(KeyCode::Numpad0), Some('0'));
        assert_eq!(key_char(KeyCode::Minus), Some('-'));
        assert_eq!(key_char(KeyCode::Space), None);
        assert_eq!(key_char(KeyCode::Enter), None);
    }

    #[test]
    fn stage_steps_stop_at_the_ends() {
        assert_eq!(step_stage(1, -1, 10), 1);
        assert_eq!(step_stage(1, 1, 10), 2);
        assert_eq!(step_stage(10, 1, 10), 10);
        assert_eq!(step_stage(5, -3, 10), 4, "one board per press");
    }
}

//! The board screen (logic in `crate::flow::board`): the top 10 of a stage, the player's
//! best clear, and the nickname line. Also the `L: BOARD` hint on the stage select.

use bevy::prelude::*;
use bevy::sprite::Anchor;
use lynxwolf_api::rules::{NICKNAME_MAX, ScoreRow};

use super::menu::text;
use super::screens::{SETTINGS_Z, backdrop, button, hint, icon, new_root};
use super::touch_view::{KeyboardOnly, TouchOnly};
use crate::art::{Art, ICON_TROPHY};
use crate::camera::MainCamera;
use crate::config::{VIEW_HEIGHT, palette};
use crate::flow::hits::{
    BOARD_BACK, BOARD_NEXT, BOARD_POST, BOARD_PREV, KEY_SIZE, keyboard, keyboard_panel,
};
use crate::flow::{BoardMenu, GameState, Overlay};
use crate::leaderboard::{BoardConfig, BoardState, Boards, Submit, SubmitState};
use crate::level::LevelLibrary;
use crate::run::{BestRun, Records, format_time};
use crate::ui::font::{SKULL, text_width};
use crate::ui::text::PixelText;

/// Columns, from the panel center.
const RANK_X: f32 = -120.0;
const NAME_X: f32 = -110.0;
const DEATHS_X: f32 = 40.0;
const TIME_X: f32 = 120.0;
const ROW_H: f32 = 13.0;

#[derive(Component, Debug)]
struct BoardRoot;

#[derive(Component, Debug)]
struct BoardHint;

/// Draws the board screen and the stage select hint.
pub struct BoardViewPlugin;

impl Plugin for BoardViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, draw_board.run_if(in_state(Overlay::Board)))
            .add_systems(OnExit(Overlay::Board), clear::<BoardRoot>)
            .add_systems(OnEnter(GameState::StageSelect), spawn_hint)
            .add_systems(OnExit(GameState::StageSelect), clear::<BoardHint>);
    }
}

fn clear<T: Component>(mut commands: Commands, roots: Query<Entity, With<T>>) {
    for root in &roots {
        commands.entity(root).despawn();
    }
}

/// `L: BOARD` above the stage select's own hint line, only when the build has a board.
fn spawn_hint(
    mut commands: Commands,
    config: Option<Res<BoardConfig>>,
    cameras: Query<Entity, With<MainCamera>>,
) {
    let (Some(camera), true) = (cameras.iter().next(), config.is_some_and(|c| c.enabled())) else {
        return;
    };
    let at = Vec2::new(232.0, -VIEW_HEIGHT / 2.0 + 22.0);
    let line = commands
        .spawn((
            BoardHint,
            // Touch players get a LEADERBOARD button on the stage select instead.
            KeyboardOnly,
            text(
                "L: LEADERBOARD",
                1,
                palette::AMBER,
                Anchor::BOTTOM_RIGHT,
                at,
            ),
        ))
        // In front of the stage select (z 200), which is redrawn under it. Inserted after
        // the spawn: `text` already has a `Transform`, and a bundle may not hold two.
        .insert(Transform::from_translation(at.extend(201.0)))
        .id();
    commands.entity(camera).add_child(line);
}

/// `DEATHS` and `TIME` columns of a run.
fn run_columns(deaths: u32, time_ms: u32) -> (String, String) {
    (format!("{SKULL} {deaths}"), format_time(time_ms))
}

/// The line under the board: the player's best, or why there is none. Only runs in the grey
/// wolf are best runs (M17), so it says so.
fn best_line(best: Option<&BestRun>) -> String {
    match best {
        Some(run) => {
            let (deaths, time) = run_columns(run.deaths, run.time_ms);
            format!("YOUR BEST IN GREY: {deaths}  {time}")
        }
        None => "YOUR BEST IN GREY: NO CLEAR YET".to_owned(),
    }
}

/// Why the typed nickname was refused, shown under it while typing goes on.
fn naming_note(menu: &BoardMenu) -> Option<&str> {
    menu.naming.as_ref().and(menu.note.as_deref())
}

/// The status line: the nickname being typed, a note, or how the last post went.
fn status_line(menu: &BoardMenu, submit: &Submit) -> Option<(String, Color)> {
    if let Some(name) = &menu.naming {
        let blanks = ".".repeat(NICKNAME_MAX.saturating_sub(name.chars().count()));
        return Some((format!("NAME: {name}{blanks}"), palette::SHEEP_WHITE));
    }
    if let Some(note) = &menu.note {
        return Some((note.clone(), palette::AMBER));
    }
    if submit.stage != menu.stage {
        return None;
    }
    match &submit.state {
        SubmitState::Idle => None,
        SubmitState::Sending => Some(("SENDING...".to_owned(), palette::WOLF_GREY)),
        SubmitState::Sent => Some((
            "SENT! THE BOARD KEEPS EACH NAME'S BEST.".to_owned(),
            palette::AMBER,
        )),
        SubmitState::Failed(why) => Some((why.clone(), palette::AMBER)),
    }
}

/// Read-only inputs of the board drawing.
#[derive(bevy::ecs::system::SystemParam)]
struct BoardView<'w> {
    menu: Res<'w, BoardMenu>,
    boards: Res<'w, Boards>,
    submit: Res<'w, Submit>,
    records: Res<'w, Records>,
    library: Res<'w, LevelLibrary>,
    art: Option<Res<'w, Art>>,
}

impl BoardView<'_> {
    fn changed(&self) -> bool {
        self.menu.is_changed()
            || self.boards.is_changed()
            || self.submit.is_changed()
            || self.records.is_changed()
    }
}

fn draw_board(
    mut commands: Commands,
    view: BoardView,
    cameras: Query<Entity, With<MainCamera>>,
    roots: Query<Entity, With<BoardRoot>>,
) {
    if !view.changed() && !roots.is_empty() {
        return;
    }
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    let stage = view.menu.stage;
    let name = view
        .library
        .stages()
        .iter()
        .find(|s| s.id == stage)
        .map(|s| s.name.clone())
        .unwrap_or_default();
    let root = new_root(
        &mut commands,
        camera,
        &roots,
        (Name::new("Board"), BoardRoot),
        SETTINGS_Z,
    );
    commands.entity(root).with_children(|root| {
        root.spawn(backdrop(1.0));
        let title = format!("STAGE {stage} BOARD");
        // A trophy on each side of the title (scale 2: twice the font width).
        let half = text_width(&title) as f32 + 14.0;
        for x in [-half, half] {
            if let Some(trophy) = icon(view.art.as_deref(), ICON_TROPHY, Vec2::new(x, 112.0)) {
                root.spawn(trophy);
            }
        }
        root.spawn(text(
            title,
            2,
            palette::SHEEP_WHITE,
            Anchor::CENTER,
            Vec2::new(0.0, 112.0),
        ));
        root.spawn(text(
            name,
            1,
            palette::WOLF_GREY,
            Anchor::CENTER,
            Vec2::new(0.0, 96.0),
        ));

        let top = 78.0;
        match view.boards.0.get(&stage) {
            Some(BoardState::Ready(rows)) if rows.is_empty() => {
                root.spawn(text(
                    "NO SCORES YET. BE THE FIRST.",
                    1,
                    palette::WOLF_GREY,
                    Anchor::CENTER,
                    Vec2::new(0.0, top),
                ));
            }
            Some(BoardState::Ready(rows)) => {
                for (i, row) in rows.iter().enumerate() {
                    spawn_row(root, i, row, top - i as f32 * ROW_H, &view.records.nickname);
                }
            }
            Some(BoardState::Failed(why)) => {
                root.spawn(text(
                    why.clone(),
                    1,
                    palette::AMBER,
                    Anchor::CENTER,
                    Vec2::new(0.0, top),
                ));
            }
            Some(BoardState::Loading) | None => {
                root.spawn(text(
                    "LOADING...",
                    1,
                    palette::WOLF_GREY,
                    Anchor::CENTER,
                    Vec2::new(0.0, top),
                ));
            }
        }

        root.spawn(text(
            best_line(view.records.best_runs.get(&stage)),
            1,
            palette::SHEEP_WHITE,
            Anchor::CENTER,
            Vec2::new(0.0, -70.0),
        ));
        if let Some((line, color)) = status_line(&view.menu, &view.submit) {
            root.spawn(text(line, 1, color, Anchor::CENTER, Vec2::new(0.0, -88.0)));
        }
        if let Some(note) = naming_note(&view.menu) {
            root.spawn(text(
                note.to_owned(),
                1,
                palette::AMBER,
                Anchor::CENTER,
                Vec2::new(0.0, -102.0),
            ));
        }
        if view.menu.naming.is_some() {
            spawn_keyboard(root, TouchOnly);
            hint(
                root,
                "TYPE A NAME: A-Z 0-9 -   ENTER: SEND   ESC: CANCEL",
                "TAP THE KEYS. OK SENDS, BACK CANCELS.",
            );
        } else {
            for b in [&BOARD_PREV, &BOARD_NEXT, &BOARD_BACK, &BOARD_POST] {
                button(root, b);
            }
            hint(
                root,
                "LEFT/RIGHT: STAGE   ENTER: POST YOUR BEST   ESC: BACK",
                "",
            );
        }
    });
}

/// The keyboard is touch-only over the board and always visible in the name editor.
pub(super) fn spawn_keyboard(root: &mut ChildSpawnerCommands, visibility_marker: impl Bundle) {
    let panel = keyboard_panel();
    root.spawn((
        visibility_marker,
        Sprite::from_color(palette::CHARCOAL, panel.half * 2.0),
        Transform::from_translation(panel.center.extend(3.0)),
        Visibility::default(),
    ))
    .with_children(|keys| {
        for (cap, at) in keyboard() {
            // Relative to the panel, in front of it.
            let at = (at - panel.center).extend(1.0);
            keys.spawn((
                Sprite::from_color(palette::STONE, KEY_SIZE),
                Transform::from_translation(at),
                children![(
                    PixelText::new(cap.label(), 1, palette::SHEEP_WHITE),
                    Anchor::CENTER,
                    Transform::from_xyz(0.0, 0.0, 1.0),
                )],
            ));
        }
    });
}

/// One board line. The player's own nickname is amber.
fn spawn_row(root: &mut ChildSpawnerCommands, i: usize, row: &ScoreRow, y: f32, me: &str) {
    let color = if !me.is_empty() && row.nickname == me {
        palette::AMBER
    } else {
        palette::SHEEP_WHITE
    };
    let (deaths, time) = run_columns(row.deaths, row.time_ms);
    let cells = [
        (format!("{}.", i + 1), Anchor::CENTER_RIGHT, RANK_X),
        (row.nickname.clone(), Anchor::CENTER_LEFT, NAME_X),
        (deaths, Anchor::CENTER_RIGHT, DEATHS_X),
        (time, Anchor::CENTER_RIGHT, TIME_X),
    ];
    for (content, anchor, x) in cells {
        root.spawn(text(content, 1, color, anchor, Vec2::new(x, y)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn best_line_reads_deaths_and_time() {
        let run = BestRun {
            deaths: 3,
            time_ms: 35_200,
        };
        assert_eq!(
            best_line(Some(&run)),
            format!("YOUR BEST IN GREY: {SKULL} 3  0:35.20")
        );
        assert_eq!(best_line(None), "YOUR BEST IN GREY: NO CLEAR YET");
    }

    #[test]
    fn typing_shows_the_free_places() {
        let menu = BoardMenu {
            stage: 1,
            naming: Some("LYNX".into()),
            note: None,
        };
        let (line, _) = status_line(&menu, &Submit::default()).unwrap();
        assert_eq!(line, "NAME: LYNX......");
    }

    #[test]
    fn a_refused_nickname_stays_visible_while_typing() {
        let menu = BoardMenu {
            stage: 1,
            naming: Some("AB".into()),
            note: Some("NICKNAME MUST BE 3 TO 10 CHARACTERS".into()),
        };
        let (line, _) = status_line(&menu, &Submit::default()).unwrap();
        assert_eq!(line, "NAME: AB........", "the name line is still there");
        assert_eq!(
            naming_note(&menu),
            Some("NICKNAME MUST BE 3 TO 10 CHARACTERS")
        );
        let not_typing = BoardMenu {
            naming: None,
            ..menu
        };
        assert_eq!(
            naming_note(&not_typing),
            None,
            "shown by the status line then"
        );
    }

    #[test]
    fn a_post_for_another_stage_is_not_shown() {
        let menu = BoardMenu {
            stage: 2,
            ..default()
        };
        let submit = Submit {
            stage: 1,
            state: SubmitState::Sent,
        };
        assert_eq!(status_line(&menu, &submit), None);
    }
}

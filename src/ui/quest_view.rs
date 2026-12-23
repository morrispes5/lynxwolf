//! The daily quests screen (M13, logic in `crate::flow::quests` and `crate::quests`) and the
//! "QUEST DONE" toast shown in play when a quest finishes.

use bevy::prelude::*;
use bevy::sprite::Anchor;

use super::menu::text;
use super::screens::{SETTINGS_Z, backdrop, hint, new_root};
use super::streak_view::{self, spawn_marks};
use crate::camera::MainCamera;
use crate::config::palette;
use crate::flow::{Overlay, PlayPhase};
use crate::quests::quips::{Speaker, quip};
use crate::quests::{Quest, QuestBook, QuestDone, QuestKind, Today};
use crate::shop::PAY_QUEST;
use crate::ui::text::PixelText;

/// Space between two quest rows.
const ROW_STEP: f32 = 26.0;
/// How long the toast stays up.
const TOAST_S: f32 = 5.0;
/// Under the death joke: a death can finish a quest, and then both are up.
pub(super) const TOAST_Y: f32 = super::joke_view::DEATH_JOKE_Y - 18.0;

#[derive(Component, Debug)]
struct QuestRoot;

/// The toast on screen, removed when its timer ends.
#[derive(Component, Debug)]
struct QuestToast(Timer);

pub(super) fn plugin(app: &mut App) {
    app.add_message::<QuestDone>()
        .add_plugins(streak_view::plugin)
        .add_systems(Update, draw_quests.run_if(in_state(Overlay::Quests)))
        .add_systems(OnExit(Overlay::Quests), clear_root)
        .add_systems(Update, (fade_toast, show_toast).chain());
}

fn clear_root(mut commands: Commands, roots: Query<Entity, With<QuestRoot>>) {
    for root in &roots {
        commands.entity(root).despawn();
    }
}

/// `[X]` or `[ ]` and the progress, as one short line.
pub fn progress_line(quest: &Quest) -> String {
    let goal = quest.kind.goal();
    if quest.done() {
        "DONE!".to_owned()
    } else if goal > 1 {
        format!("{}/{goal}", quest.progress)
    } else {
        "TO DO".to_owned()
    }
}

/// The streak line, with a word that fits its length.
pub fn streak_line(streak: u32) -> String {
    match streak {
        0 => "NO STREAK YET. FINISH A QUEST TODAY!".to_owned(),
        1 => "STREAK: 1 DAY. COME BACK TOMORROW!".to_owned(),
        n => format!("STREAK: {n} DAYS IN A ROW!"),
    }
}

fn draw_quests(
    mut commands: Commands,
    book: Res<QuestBook>,
    today: Res<Today>,
    cameras: Query<Entity, With<MainCamera>>,
    roots: Query<Entity, With<QuestRoot>>,
) {
    if !book.is_changed() && !today.is_changed() && !roots.is_empty() {
        return;
    }
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    let root = new_root(
        &mut commands,
        camera,
        &roots,
        (Name::new("Quests"), QuestRoot),
        SETTINGS_Z,
    );
    let streak = book.streak_on(today.day);
    commands.entity(root).with_children(|root| {
        root.spawn(backdrop(1.0));
        root.spawn(text(
            "DAILY QUESTS",
            2,
            palette::SHEEP_WHITE,
            Anchor::TOP_CENTER,
            Vec2::new(0.0, 118.0),
        ));
        root.spawn(text(
            "NEW ONES EVERY DAY AT MIDNIGHT",
            1,
            palette::WOLF_GREY,
            Anchor::TOP_CENTER,
            Vec2::new(0.0, 96.0),
        ));
        for (i, quest) in book.quests.iter().enumerate() {
            let y = 62.0 - i as f32 * ROW_STEP;
            let (color, mark) = if quest.done() {
                (palette::AMBER, palette::AMBER)
            } else {
                (palette::SHEEP_WHITE, palette::WOLF_GREY)
            };
            root.spawn((
                Sprite::from_color(palette::STONE.with_alpha(0.6), Vec2::new(360.0, 20.0)),
                Transform::from_xyz(0.0, y, 0.2),
            ));
            root.spawn(text(
                quest.kind.text(),
                1,
                color,
                Anchor::CENTER_LEFT,
                Vec2::new(-170.0, y),
            ));
            root.spawn(text(
                progress_line(quest),
                1,
                mark,
                Anchor::CENTER_RIGHT,
                Vec2::new(170.0, y),
            ));
        }
        if book.quests.is_empty() {
            root.spawn(text(
                "NO QUESTS YET. OPEN A STAGE FIRST.",
                1,
                palette::WOLF_GREY,
                Anchor::CENTER,
                Vec2::new(0.0, 36.0),
            ));
        }
        root.spawn(text(
            streak_line(streak),
            1,
            if streak > 0 {
                palette::AMBER
            } else {
                palette::WOLF_GREY
            },
            Anchor::CENTER,
            Vec2::new(0.0, -20.0),
        ));
        spawn_marks(root, streak, -37.0);
        root.spawn(text(
            format!(
                "BEST STREAK {}   PERFECT DAYS {}   QUESTS DONE {}",
                book.best_streak, book.perfect_days, book.done_total
            ),
            1,
            palette::WOLF_GREY,
            Anchor::CENTER,
            Vec2::new(0.0, -72.0),
        ));
        hint(root, "ENTER OR ESC: BACK", "TAP TO GO BACK");
    });
}

/// The toast's first line. It names the pay: nothing else tells the player a quest earns.
pub fn toast_line(kind: QuestKind) -> String {
    format!("QUEST DONE, {PAY_QUEST} COINS: {}", kind.text())
}

fn show_toast(
    mut commands: Commands,
    mut done: MessageReader<QuestDone>,
    cameras: Query<Entity, With<MainCamera>>,
    toasts: Query<Entity, With<QuestToast>>,
    today: Option<Res<Today>>,
) {
    // Several at once (a clear can finish two): the last one shows, the rest still count.
    let Some(last) = done.read().last() else {
        return;
    };
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    for old in &toasts {
        commands.entity(old).despawn();
    }
    let line = toast_line(last.0);
    let toast = commands
        .spawn((
            Name::new("Quest toast"),
            QuestToast(Timer::from_seconds(TOAST_S, TimerMode::Once)),
            PixelText::new(line, 1, palette::AMBER),
            Anchor::CENTER,
            Transform::from_xyz(0.0, TOAST_Y, 150.0),
        ))
        .with_children(|toast| {
            let (speaker, quip) = quip(last.0, today.map_or(0, |t| t.day));
            let color = match speaker {
                Speaker::Wolf => palette::WOLF_GREY,
                Speaker::Sheep => palette::SHEEP_WHITE,
            };
            toast.spawn((
                PixelText::new(quip, 1, color),
                Anchor::CENTER,
                Transform::from_xyz(0.0, -9.0, 0.0),
            ));
        })
        .id();
    commands.entity(camera).add_child(toast);
}

fn fade_toast(
    mut commands: Commands,
    time: Res<Time<Real>>,
    phase: Option<Res<State<PlayPhase>>>,
    mut toasts: Query<(Entity, &mut QuestToast)>,
) {
    // The pause menu covers the note: it waits, so it is still there afterwards.
    if phase.is_some_and(|p| *p.get() == PlayPhase::Paused) {
        return;
    }
    for (entity, mut toast) in &mut toasts {
        if toast.0.tick(time.delta()).is_finished() {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_fit_the_font() {
        let mut quest = Quest::new(QuestKind::Trolled { count: 10 });
        quest.progress = 3;
        for line in [
            progress_line(&quest),
            progress_line(&Quest::new(QuestKind::Secret)),
            streak_line(0),
            streak_line(1),
            streak_line(12),
            toast_line(QuestKind::Flawless),
        ] {
            assert!(
                line.chars().all(crate::ui::font::has_glyph),
                "{line} has a letter the font lacks"
            );
        }
    }

    #[test]
    fn the_toast_waits_while_the_stage_is_paused() {
        let mut app = App::new();
        app.init_resource::<Time<Real>>()
            .insert_resource(State::new(PlayPhase::Paused))
            .add_systems(Update, fade_toast);
        let toast = app
            .world_mut()
            .spawn(QuestToast(Timer::from_seconds(TOAST_S, TimerMode::Once)))
            .id();
        let long = std::time::Duration::from_secs(60);
        app.world_mut()
            .resource_mut::<Time<Real>>()
            .advance_by(long);
        app.update();
        assert!(app.world().get_entity(toast).is_ok());
        app.insert_resource(State::new(PlayPhase::Running));
        app.update();
        assert!(app.world().get_entity(toast).is_err());
    }
}

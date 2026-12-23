//! The streak's reward: the row of days still to go on the quests screen, and the note in
//! play when a reward is paid.

use bevy::prelude::*;
use bevy::sprite::Anchor;

use super::font::COIN;
use super::menu::text;
use super::quest_view::TOAST_Y;
use crate::camera::MainCamera;
use crate::config::palette;
use crate::flow::PlayPhase;
use crate::quests::StreakPaid;
use crate::quests::reward::next_reward;
use crate::ui::text::PixelText;

/// One day of the row, and the space to the next. Thirty of them fit the panel.
const MARK: f32 = 5.0;
const MARK_STEP: f32 = 7.0;
/// Room between the row and the coins it leads to.
const COINS_GAP: f32 = 8.0;
/// A glyph with its gap, to center the row and the coins together.
const GLYPH: f32 = 6.0;
/// Longer than the quest toast: it comes a few times a month at most.
const NOTE_S: f32 = 4.0;
/// Under the quest toast's two lines, so neither covers the other.
pub(super) const NOTE_Y: f32 = TOAST_Y - 18.0;

#[derive(Component, Debug)]
struct StreakNote(Timer);

pub(super) fn plugin(app: &mut App) {
    app.add_message::<StreakPaid>()
        .add_systems(Update, (fade_note, show_note).chain());
}

/// The days left to the next reward, in words.
pub fn days_line(streak: u32) -> String {
    match next_reward(streak).days.saturating_sub(streak) {
        1 => "NEXT STREAK REWARD IN 1 DAY".to_owned(),
        n => format!("NEXT STREAK REWARD IN {n} DAYS"),
    }
}

/// What the note says when a reward is paid.
pub fn paid_line(paid: StreakPaid) -> String {
    format!("{} DAY STREAK! {COIN} {} COINS", paid.days, paid.coins)
}

/// Draws the row of days, filled up to `streak`, the reward's coins at its end, centered on
/// `y`, and the days left under it.
pub(super) fn spawn_marks(root: &mut ChildSpawnerCommands, streak: u32, y: f32) {
    let next = next_reward(streak);
    let count = next.days.saturating_sub(next.from);
    let filled = streak.saturating_sub(next.from);
    let coins = format!("{COIN} {}", next.coins);
    let row = count as f32 * MARK_STEP - (MARK_STEP - MARK);
    let left = -((row + COINS_GAP + coins.chars().count() as f32 * GLYPH) / 2.0).round();
    for i in 0..count {
        let color = if i < filled {
            palette::AMBER
        } else {
            palette::STONE
        };
        root.spawn((
            Sprite::from_color(color, Vec2::splat(MARK)),
            Anchor::CENTER_LEFT,
            Transform::from_xyz(left + i as f32 * MARK_STEP, y, 0.2),
        ));
    }
    root.spawn(text(
        coins,
        1,
        palette::AMBER,
        Anchor::CENTER_LEFT,
        Vec2::new(left + row + COINS_GAP, y),
    ));
    root.spawn(text(
        days_line(streak),
        1,
        palette::WOLF_GREY,
        Anchor::CENTER,
        Vec2::new(0.0, y - 14.0),
    ));
}

fn show_note(
    mut commands: Commands,
    mut paid: MessageReader<StreakPaid>,
    cameras: Query<Entity, With<MainCamera>>,
    notes: Query<Entity, With<StreakNote>>,
) {
    let Some(last) = paid.read().last() else {
        return;
    };
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    for old in &notes {
        commands.entity(old).despawn();
    }
    let note = commands
        .spawn((
            Name::new("Streak note"),
            StreakNote(Timer::from_seconds(NOTE_S, TimerMode::Once)),
            PixelText::new(paid_line(*last), 1, palette::SHEEP_WHITE),
            Anchor::CENTER,
            Transform::from_xyz(0.0, NOTE_Y, 150.0),
        ))
        .id();
    commands.entity(camera).add_child(note);
}

fn fade_note(
    mut commands: Commands,
    time: Res<Time<Real>>,
    phase: Option<Res<State<PlayPhase>>>,
    mut notes: Query<(Entity, &mut StreakNote)>,
) {
    // As the quest toast: the pause menu covers the note, so it waits.
    if phase.is_some_and(|p| *p.get() == PlayPhase::Paused) {
        return;
    }
    for (entity, mut note) in &mut notes {
        if note.0.tick(time.delta()).is_finished() {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::font::has_glyph;

    #[test]
    fn lines_fit_the_font_and_the_screen() {
        let paid = StreakPaid {
            days: 120,
            coins: 100,
        };
        for line in [days_line(0), days_line(2), days_line(30), paid_line(paid)] {
            assert!(line.chars().all(has_glyph), "{line}");
            assert!(line.chars().count() <= 32, "{line} is too long");
        }
        assert_eq!(days_line(2), "NEXT STREAK REWARD IN 1 DAY");
        assert_eq!(days_line(7), "NEXT STREAK REWARD IN 7 DAYS");
    }

    #[test]
    fn the_note_waits_while_the_stage_is_paused() {
        let mut app = App::new();
        app.init_resource::<Time<Real>>()
            .insert_resource(State::new(PlayPhase::Paused))
            .add_systems(Update, fade_note);
        let note = app
            .world_mut()
            .spawn(StreakNote(Timer::from_seconds(NOTE_S, TimerMode::Once)))
            .id();
        app.world_mut()
            .resource_mut::<Time<Real>>()
            .advance_by(std::time::Duration::from_secs(60));
        app.update();
        assert!(app.world().get_entity(note).is_ok());
        app.insert_resource(State::new(PlayPhase::Running));
        app.update();
        assert!(app.world().get_entity(note).is_err());
    }
}

//! Daily quests: the roll, progress and streaks.

use std::collections::{BTreeMap, BTreeSet};

use super::data::QUESTS_PER_DAY;
use super::roll::speed_target;
use super::*;

fn ctx() -> QuestContext {
    QuestContext {
        open_stages: vec![1, 2, 3, 4, 5],
        unfound_secrets: vec![4, 5],
        catches: BTreeSet::from([CatchMethod::Lured, CatchMethod::Caged]),
        best_ms: BTreeMap::from([(1, 21_000), (2, 33_400)]),
        ..QuestContext::default()
    }
}

fn clear(stage: u32, how: CatchMethod, deaths: u32, ms: u32) -> QuestEvent {
    QuestEvent::Cleared(ClearInfo {
        stage,
        how,
        deaths,
        ms,
        coat: WolfSkin::Grey,
    })
}

fn book_with(day: i64, kinds: &[QuestKind]) -> QuestBook {
    let mut book = QuestBook::default();
    book.start_day(day, kinds.iter().copied().map(Quest::new).collect());
    book
}

#[test]
fn a_day_rolls_three_quests_of_different_families() {
    for day in 20_000..20_200 {
        let quests = roll(day, &ctx());
        assert_eq!(quests.len(), QUESTS_PER_DAY, "day {day}");
        let families: BTreeSet<Family> = quests.iter().map(|q| q.kind.family()).collect();
        assert_eq!(families.len(), QUESTS_PER_DAY, "day {day}: {quests:?}");
    }
}

#[test]
fn the_same_day_rolls_the_same_quests() {
    assert_eq!(roll(20_431, &ctx()), roll(20_431, &ctx()));
}

#[test]
fn days_differ() {
    let distinct: BTreeSet<String> = (20_000..20_030)
        .map(|d| format!("{:?}", roll(d, &ctx())))
        .collect();
    assert!(
        distinct.len() > 10,
        "only {} different days",
        distinct.len()
    );
}

#[test]
fn quests_only_name_what_the_player_can_do() {
    let mut fresh = QuestContext {
        open_stages: vec![1],
        ..QuestContext::default()
    };
    fresh.unfound_secrets.clear();
    for day in 20_000..20_100 {
        for quest in roll(day, &fresh) {
            match quest.kind {
                QuestKind::ClearStage { stage } => assert_eq!(stage, 1),
                QuestKind::Speed { .. } | QuestKind::Catch { .. } | QuestKind::Secret => {
                    panic!("day {day}: {:?} needs more than stage 1", quest.kind)
                }
                _ => {}
            }
        }
    }
}

#[test]
fn no_open_stage_rolls_nothing() {
    assert!(roll(20_000, &QuestContext::default()).is_empty());
}

#[test]
fn speed_targets_leave_room_but_not_much() {
    assert_eq!(speed_target(21_000), 30_000);
    assert_eq!(speed_target(60_000), 70_000);
    assert!(speed_target(1_000) >= 6_000);
}

#[test]
fn quest_lines_fit_the_font() {
    for day in 20_000..20_050 {
        for quest in roll(day, &ctx()) {
            let text = quest.kind.text();
            assert!(
                text.chars().all(crate::ui::font::has_glyph),
                "{text} has a letter the font lacks"
            );
            assert!(text.len() <= 32, "{text} is too long for the panel");
        }
    }
}

#[test]
fn clears_move_the_right_quests() {
    let day = 100;
    let mut book = book_with(
        day,
        &[
            QuestKind::ClearAny { count: 2 },
            QuestKind::Flawless,
            QuestKind::Catch {
                method: CatchMethod::Lured,
            },
        ],
    );
    let done = book.apply(clear(3, CatchMethod::Cornered, 2, 40_000), day);
    assert!(done.is_empty());
    assert_eq!(book.quests[0].progress, 1);
    let done = book.apply(clear(3, CatchMethod::Lured, 0, 40_000), day);
    assert_eq!(done.len(), 3, "{done:?}");
    assert!(book.all_done());
    assert_eq!(book.perfect_days, 1);
    assert_eq!(book.done_total, 3);
    // A done quest stays done and is not counted again.
    assert!(
        book.apply(clear(3, CatchMethod::Lured, 0, 1), day)
            .is_empty()
    );
    assert_eq!(book.done_total, 3);
}

#[test]
fn speed_and_named_stages_need_that_stage() {
    let day = 7;
    let mut book = book_with(
        day,
        &[
            QuestKind::Speed {
                stage: 2,
                ms: 30_000,
            },
            QuestKind::ClearStage { stage: 4 },
        ],
    );
    book.apply(clear(1, CatchMethod::Cornered, 0, 10_000), day);
    book.apply(clear(2, CatchMethod::Cornered, 0, 30_000), day);
    assert!(!book.quests[0].done(), "30.00 is not under 30.00");
    book.apply(clear(2, CatchMethod::Cornered, 5, 29_990), day);
    assert!(book.quests[0].done());
    assert!(!book.quests[1].done());
}

#[test]
fn deaths_and_pages_count() {
    let day = 3;
    let mut book = book_with(day, &[QuestKind::Trolled { count: 2 }, QuestKind::Secret]);
    book.apply(QuestEvent::Died, day);
    assert_eq!(book.quests[0].progress, 1);
    book.apply(QuestEvent::Died, day);
    book.apply(QuestEvent::SecretFound, day);
    assert!(book.all_done());
}

#[test]
fn the_streak_counts_days_in_a_row() {
    let mut book = book_with(10, &[QuestKind::Trolled { count: 1 }]);
    book.apply(QuestEvent::Died, 10);
    assert_eq!(book.streak_on(10), 1);
    assert_eq!(book.streak_on(11), 1, "still alive the next day");
    book.start_day(11, vec![Quest::new(QuestKind::Trolled { count: 1 })]);
    book.apply(QuestEvent::Died, 11);
    assert_eq!(book.streak_on(11), 2);
    // A second quest on the same day does not count the day twice.
    book.start_day(11, vec![Quest::new(QuestKind::Secret)]);
    book.apply(QuestEvent::SecretFound, 11);
    assert_eq!(book.streak_on(11), 2);
    assert_eq!(book.streak_on(13), 0, "a missed day breaks it");
    book.start_day(13, vec![Quest::new(QuestKind::Trolled { count: 1 })]);
    book.apply(QuestEvent::Died, 13);
    assert_eq!(book.streak_on(13), 1);
    assert_eq!(book.best_streak, 2);
}

#[test]
fn quests_from_another_day_do_not_move() {
    let mut book = book_with(5, &[QuestKind::Trolled { count: 1 }]);
    assert!(book.apply(QuestEvent::Died, 6).is_empty());
    assert_eq!(book.quests[0].progress, 0);
}

#[test]
fn a_clock_that_steps_back_keeps_the_quests_and_the_streak() {
    let mut book = book_with(10, &[QuestKind::Trolled { count: 1 }]);
    book.apply(QuestEvent::Died, 10);
    book.start_day(
        11,
        vec![
            Quest::new(QuestKind::Trolled { count: 1 }),
            Quest::new(QuestKind::Secret),
        ],
    );
    book.apply(QuestEvent::Died, 11);
    assert_eq!(book.streak_on(11), 2);
    // Flying west: the clock says day 10, or even 9, again.
    for today in [10, 9] {
        assert!(!book.stale(today), "not rolled again on day {today}");
        assert_eq!(book.streak_on(today), 2, "day {today}");
    }
    // What is left of the quests can still be done, and counts for their own day.
    assert_eq!(book.apply(QuestEvent::SecretFound, 10).len(), 1);
    assert_eq!((book.streak, book.last_streak_day), (2, Some(11)));
    // Day 11 again, then the next day: the same quests, then new ones and a longer streak.
    assert!(!book.stale(11));
    assert!(book.stale(12));
    book.start_day(12, vec![Quest::new(QuestKind::Trolled { count: 1 })]);
    book.apply(QuestEvent::Died, 12);
    assert_eq!(book.streak_on(12), 3);
}

#[test]
fn a_wrong_date_put_right_rolls_new_quests() {
    let mut book = book_with(400, &[QuestKind::Trolled { count: 1 }]);
    book.apply(QuestEvent::Died, 400);
    assert!(book.stale(397));
    assert_eq!(book.streak_on(397), 0);
}

#[test]
fn coming_back_to_the_game_reads_the_clock_at_once() {
    let mut app = App::new();
    app.init_resource::<Time<Real>>()
        .add_message::<WindowFocused>()
        .insert_resource(Today {
            day: 0,
            frozen: false,
        })
        .add_systems(Update, read_clock);
    app.update();
    let read = app.world().resource::<Today>().day;
    assert!(read > 0);
    app.world_mut().resource_mut::<Today>().day = 0;
    app.update();
    assert_eq!(app.world().resource::<Today>().day, 0, "not every frame");
    let window = app.world_mut().spawn_empty().id();
    app.world_mut().write_message(WindowFocused {
        window,
        focused: true,
    });
    app.update();
    assert_eq!(app.world().resource::<Today>().day, read);
}

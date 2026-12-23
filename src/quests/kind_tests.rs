//! The quest kinds of coins, coats, acts and runs of clears: what moves each, and when the
//! roll may offer it.

use std::collections::{BTreeMap, BTreeSet};

use super::*;

const DAY: i64 = 20_000;

fn book(kind: QuestKind) -> QuestBook {
    let mut book = QuestBook::default();
    book.start_day(DAY, vec![Quest::new(kind)]);
    book
}

fn clear(stage: u32, deaths: u32, ms: u32, coat: WolfSkin) -> QuestEvent {
    QuestEvent::Cleared(ClearInfo {
        stage,
        how: CatchMethod::Cornered,
        deaths,
        ms,
        coat,
    })
}

fn plain(stage: u32) -> QuestEvent {
    clear(stage, 1, 60_000, WolfSkin::Grey)
}

/// The progress after each event.
fn run(kind: QuestKind, events: &[QuestEvent]) -> Vec<u32> {
    let mut book = book(kind);
    events
        .iter()
        .map(|e| {
            book.apply(*e, DAY);
            book.quests[0].progress
        })
        .collect()
}

#[test]
fn coins_count_only_coins() {
    use QuestEvent::{Coin, Died, SecretFound};
    let events = [Coin, Died, SecretFound, plain(1), Coin, Coin, Coin];
    assert_eq!(
        run(QuestKind::Coins { count: 3 }, &events),
        [1, 1, 1, 1, 2, 3, 3]
    );
}

#[test]
fn a_coat_quest_needs_that_coat() {
    let kind = QuestKind::Coat {
        coat: WolfSkin::Dune,
    };
    let events = [
        plain(1),
        clear(1, 0, 1, WolfSkin::Glacier),
        QuestEvent::Coin,
        clear(1, 9, 90_000, WolfSkin::Dune),
    ];
    assert_eq!(run(kind, &events), [0, 0, 0, 1]);
}

#[test]
fn an_act_is_ten_stages() {
    assert_eq!([1, 10, 11, 20, 21, 30].map(act_of), [1, 1, 2, 2, 3, 3]);
    let events = [plain(10), plain(21), plain(20)];
    assert_eq!(run(QuestKind::ClearAct { act: 2 }, &events), [0, 0, 1]);
}

#[test]
fn a_death_starts_a_run_of_clears_again() {
    let clean = clear(1, 0, 1, WolfSkin::Grey);
    let events = [
        clean,
        QuestEvent::Coin,
        QuestEvent::Died,
        clean,
        plain(1),
        clean,
        clean,
        QuestEvent::Died,
    ];
    assert_eq!(
        run(QuestKind::Chain { count: 2 }, &events),
        [1, 1, 0, 1, 0, 1, 2, 2],
        "a finished quest stays finished"
    );
}

#[test]
fn the_best_time_must_be_beaten_on_its_stage() {
    let kind = QuestKind::BeatBest {
        stage: 2,
        ms: 41_000,
    };
    let events = [
        clear(1, 0, 10_000, WolfSkin::Grey),
        clear(2, 0, 41_000, WolfSkin::Grey),
        clear(2, 4, 40_990, WolfSkin::Grey),
    ];
    assert_eq!(run(kind, &events), [0, 0, 1]);
}

fn offered(ctx: &QuestContext) -> Vec<QuestKind> {
    (0..2_000)
        .flat_map(|day| roll(day, ctx))
        .map(|q| q.kind)
        .collect()
}

#[test]
fn the_new_kinds_need_something_to_do_them_with() {
    let fresh = QuestContext {
        open_stages: vec![1],
        coins_left: 2,
        ..QuestContext::default()
    };
    for kind in offered(&fresh) {
        assert!(
            matches!(
                kind,
                QuestKind::ClearStage { stage: 1 }
                    | QuestKind::ClearAny { .. }
                    | QuestKind::Flawless
                    | QuestKind::Trolled { .. }
            ),
            "{kind:?}"
        );
    }
    // Enough coins: a new player is asked for the fewest.
    let coins = QuestContext {
        coins_left: 100,
        ..fresh
    };
    let asked: BTreeSet<u32> = offered(&coins)
        .iter()
        .filter_map(|k| match k {
            QuestKind::Coins { count } => Some(*count),
            _ => None,
        })
        .collect();
    assert_eq!(asked, BTreeSet::from([3]));
}

#[test]
fn a_player_far_in_is_offered_every_kind() {
    let ctx = QuestContext {
        open_stages: (1..=12).collect(),
        unfound_secrets: vec![12],
        catches: BTreeSet::from([CatchMethod::Lured]),
        best_ms: BTreeMap::from([(1, 21_000), (2, 41_000)]),
        beatable_ms: BTreeMap::from([(2, 41_000)]),
        cleared: 11,
        coins_left: 6,
        coats: BTreeSet::from([WolfSkin::Glacier]),
    };
    let all = offered(&ctx);
    let count = |want: fn(&QuestKind) -> bool| all.iter().filter(|k| want(k)).count();
    for (name, seen) in [
        (
            "act",
            count(|k| matches!(k, QuestKind::ClearAct { act: 1 | 2 })),
        ),
        (
            "chain",
            count(|k| matches!(k, QuestKind::Chain { count: 2 })),
        ),
        (
            "beat",
            count(|k| matches!(k, QuestKind::BeatBest { stage: 2, .. })),
        ),
        ("speed", count(|k| matches!(k, QuestKind::Speed { .. }))),
        (
            "coins",
            count(|k| matches!(k, QuestKind::Coins { count: 3 | 5 })),
        ),
        (
            "coat",
            count(|k| {
                matches!(
                    k,
                    QuestKind::Coat {
                        coat: WolfSkin::Glacier
                    }
                )
            }),
        ),
    ] {
        assert!(seen > 20, "{name}: {seen}");
    }
    assert_eq!(count(|k| matches!(k, QuestKind::Coins { count: 8 })), 0);
}

#[test]
fn every_new_line_fits_the_panel() {
    let kinds = [
        QuestKind::ClearAct { act: 3 },
        QuestKind::Chain { count: 2 },
        QuestKind::BeatBest {
            stage: 30,
            ms: 599_990,
        },
        QuestKind::Coins { count: 8 },
        QuestKind::Coat {
            coat: WolfSkin::Tempest,
        },
    ];
    for kind in kinds {
        let text = kind.text();
        assert!(text.chars().all(crate::ui::font::has_glyph), "{text}");
        assert!(text.len() <= 32, "{text} is too long for the panel");
    }
}

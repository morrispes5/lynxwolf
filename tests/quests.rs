//! Headless tests for the daily quests and the streak rewards: whatever a player has, every
//! quest of the day can be finished, and a reward is paid once whatever the clock does.

#[path = "common/setup.rs"]
mod setup;

use std::collections::BTreeSet;

use bevy::prelude::*;

use lynxwolf::level::LevelLibrary;
use lynxwolf::physics::{Position, PreviousPosition, Velocity};
use lynxwolf::player::Player;
use lynxwolf::quests::{
    ClearInfo, Family, Quest, QuestBook, QuestContext, QuestEvent, QuestKind, Today, act_of,
    context, roll,
};
use lynxwolf::run::{BestRun, Records};
use lynxwolf::save::{Progress, SaveStore};
use lynxwolf::settings::{Settings, WolfSkin};
use lynxwolf::sheep::{CatchMethod, StageCleared};
use lynxwolf::shop::{Coin, PAY_QUEST, Purse};
use setup::{base_app, load, tick};

/// A player with `unlocked` stages open. `mix` varies what else they have.
fn player(library: &LevelLibrary, unlocked: u32, mix: u32) -> (Progress, Records, Purse) {
    let mut progress = Progress {
        unlocked_stage: unlocked,
        ..Progress::default()
    };
    let mut records = Records::default();
    let mut purse = Purse::default();
    for stage in library.stages() {
        let id = stage.id;
        if id > unlocked || (id == unlocked && !mix.is_multiple_of(3)) {
            continue;
        }
        progress.cleared.insert(id);
        if mix.is_multiple_of(2) {
            progress.secrets.insert(id);
        }
        records.best_runs.insert(
            id,
            BestRun {
                deaths: (id + mix) % 3,
                time_ms: 20_000 + id * 900,
            },
        );
        // All coins taken, all but a few, or none.
        let coins = library.0[stage.index].level.coins();
        match mix % 5 {
            0 => {}
            1 => coins.for_each(|c| {
                purse.take(id, c);
            }),
            _ => coins.skip((id % 3) as usize).for_each(|c| {
                purse.take(id, c);
            }),
        }
    }
    for (i, coat) in WolfSkin::ALL.into_iter().skip(1).enumerate() {
        if mix >> (i % 4) & 1 == 1 && !mix.is_multiple_of(4) {
            progress.coats.insert(coat);
        }
    }
    (progress, records, purse)
}

/// What a player would do to finish `kind`, from what they really have.
fn way_to(
    kind: QuestKind,
    library: &LevelLibrary,
    (progress, records, purse): &(Progress, Records, Purse),
) -> Option<Vec<QuestEvent>> {
    let open: Vec<u32> = library
        .stages()
        .iter()
        .map(|s| s.id)
        .filter(|id| *id <= progress.unlocked_stage)
        .collect();
    let level = |id: u32| {
        let stage = library.stages().into_iter().find(|s| s.id == id)?;
        Some(&library.0[stage.index].level)
    };
    let clear = |stage: u32| ClearInfo {
        stage,
        how: CatchMethod::Cornered,
        deaths: 0,
        ms: 1,
        coat: WolfSkin::Grey,
    };
    let first = *open.first()?;
    let steps = kind.goal() as usize;
    let cleared = |info: ClearInfo| Some(vec![QuestEvent::Cleared(info); steps]);
    match kind {
        QuestKind::ClearAny { .. } | QuestKind::Flawless | QuestKind::Chain { .. } => {
            cleared(clear(first))
        }
        QuestKind::ClearStage { stage } => open.contains(&stage).then(|| cleared(clear(stage)))?,
        QuestKind::ClearAct { act } => cleared(clear(*open.iter().find(|s| act_of(**s) == act)?)),
        QuestKind::Speed { stage, ms } => {
            let best = records.best_runs.get(&stage)?.time_ms;
            (open.contains(&stage) && ms > best).then(|| cleared(clear(stage)))?
        }
        QuestKind::BeatBest { stage, ms } => {
            let best = records.best_runs.get(&stage)?;
            (open.contains(&stage) && best.deaths > 0 && ms == best.time_ms)
                .then(|| cleared(clear(stage)))?
        }
        QuestKind::Catch { method } => {
            let stage = *open
                .iter()
                .find(|id| level(**id).is_some_and(|l| l.data.catch_methods().contains(&method)))?;
            cleared(ClearInfo {
                how: method,
                ..clear(stage)
            })
        }
        QuestKind::Secret => open
            .iter()
            .any(|id| {
                level(*id).is_some_and(|l| l.data.secret.is_some())
                    && !progress.secrets.contains(id)
            })
            .then(|| vec![QuestEvent::SecretFound]),
        QuestKind::Trolled { .. } => Some(vec![QuestEvent::Died; steps]),
        QuestKind::Coins { count } => {
            let left = open
                .iter()
                .filter_map(|id| Some((*id, level(*id)?)))
                .flat_map(|(id, l)| l.coins().filter(move |c| !purse.has_taken(id, *c)))
                .count();
            (left >= count as usize).then(|| vec![QuestEvent::Coin; steps])
        }
        QuestKind::Coat { coat } => (coat != WolfSkin::Grey && progress.owns(coat)).then(|| {
            cleared(ClearInfo {
                coat,
                ..clear(first)
            })
        })?,
    }
}

#[test]
fn every_rolled_quest_can_be_finished_and_no_two_are_alike() {
    let library = LevelLibrary::load();
    let mut days_with: Vec<QuestContext> = Vec::new();
    for unlocked in 1..=30 {
        for mix in 0..16 {
            let has = player(&library, unlocked, mix);
            let ctx = context(&library, &has.0, &has.1, &has.2);
            for day in (20_800..20_840).map(|d| d + i64::from(unlocked * 100 + mix)) {
                let quests = roll(day, &ctx);
                assert_eq!(quests, roll(day, &ctx), "the same day, the same quests");
                assert_eq!(quests.len(), 3, "stage {unlocked} mix {mix}");
                let families: BTreeSet<Family> = quests.iter().map(|q| q.kind.family()).collect();
                assert_eq!(families.len(), 3, "{quests:?}");
                for quest in &quests {
                    let way = way_to(quest.kind, &library, &has).unwrap_or_else(|| {
                        panic!("stage {unlocked} mix {mix}: cannot do {:?}", quest.kind)
                    });
                    let mut book = QuestBook::default();
                    book.start_day(day, vec![Quest::new(quest.kind)]);
                    for event in way {
                        book.apply(event, day);
                    }
                    assert!(book.all_done(), "{:?}", quest.kind);
                }
            }
            days_with.push(ctx);
        }
    }
    assert!(days_with.iter().any(|c| c.coins_left == 0));
    assert!(days_with.iter().any(|c| c.coats.len() > 1));
}

/// The game on stage 1 on `day`, from `save`.
fn game(save: Option<String>, day: i64) -> App {
    let mut app = base_app(save);
    app.insert_resource(Today::fixed(day));
    load(&mut app, "stage_01.ron");
    app
}

fn coins(app: &App) -> u32 {
    app.world().resource::<Purse>().coins
}

fn stored(app: &App) -> String {
    let store = app.world().resource::<SaveStore>();
    store.read().unwrap().expect("something was saved")
}

/// Sets the clock to `day` and finishes a quest, as a player would with a clear.
fn finish_one(app: &mut App, day: i64) -> u32 {
    let had = coins(app);
    app.insert_resource(Today::fixed(day));
    tick(app, 2);
    let mut book = app.world_mut().resource_mut::<QuestBook>();
    let own = book.day.expect("rolled");
    book.start_day(own, vec![Quest::new(QuestKind::ClearAny { count: 1 })]);
    app.world_mut().write_message(StageCleared {
        stage: 1,
        counted: true,
        how: CatchMethod::Cornered,
    });
    tick(app, 3);
    coins(app) - had
}

/// Stage 1 is cleared and paid for, so only quests and streaks pay here.
const PLAYED: &str = r#"{"version":12,"unlocked_stage":2,"cleared":[1],
    "purse":{"paid_clears":[1]}}"#;

#[test]
fn a_streak_pays_once_at_each_length_across_restarts_and_midnights() {
    let mut app = game(Some(PLAYED.to_owned()), 100);
    let mut paid = Vec::new();
    for n in 1..=31 {
        let day = 99 + i64::from(n);
        let got = finish_one(&mut app, day) - PAY_QUEST;
        if got > 0 {
            paid.push((n, got));
        }
        // A second quest that day, then the game is closed and opened again.
        assert_eq!(finish_one(&mut app, day), PAY_QUEST, "day {n} again");
        let had = coins(&app);
        app = game(Some(stored(&app)), day);
        assert_eq!(coins(&app), had, "a restart pays nothing");
        assert_eq!(finish_one(&mut app, day), PAY_QUEST, "day {n} reopened");
    }
    assert_eq!(paid, [(3, 15), (7, 30), (14, 60), (30, 100)]);
    // A missed day: the streak starts again, and its third day pays again.
    let rebuilt: Vec<u32> = (140..143)
        .map(|day| finish_one(&mut app, day) - PAY_QUEST)
        .collect();
    assert_eq!(rebuilt, [0, 0, 15]);
}

#[test]
fn days_replayed_with_the_clock_set_back_are_not_paid_again() {
    let mut app = game(Some(PLAYED.to_owned()), 200);
    for day in 200..203 {
        finish_one(&mut app, day);
    }
    let paid = coins(&app);
    // A step the size of a time zone keeps the day; a bigger one rolls it again.
    for start in [201, 198, 190] {
        for day in start..=202 {
            let got = finish_one(&mut app, day);
            assert!(got <= PAY_QUEST, "day {day} from {start}: {got}");
        }
        app = game(Some(stored(&app)), 202);
    }
    assert!(coins(&app) >= paid);
    // Days never paid for still pay.
    let after: u32 = (203..=215).map(|d| finish_one(&mut app, d)).sum();
    assert!(after > 13 * PAY_QUEST, "{after}");
}

#[test]
fn a_coin_and_the_coat_worn_reach_the_quests() {
    let save = r#"{"version":12,"coats":["glacier"],"settings":{"skin":"glacier"}}"#;
    let mut app = game(Some(save.to_owned()), 300);
    app.world_mut().resource_mut::<QuestBook>().start_day(
        300,
        vec![
            Quest::new(QuestKind::Coins { count: 3 }),
            Quest::new(QuestKind::Coat {
                coat: WolfSkin::Glacier,
            }),
        ],
    );
    let world = app.world_mut();
    // The first coin by tile: one the wolf can simply stand in.
    let coin = world
        .query::<(&Coin, &Position)>()
        .iter(world)
        .min_by_key(|(c, _)| c.tile)
        .map(|(_, p)| p.0)
        .expect("a coin");
    // The wolf's feet on the tile's floor, not inside it.
    let spot = coin + Vec2::Y;
    let mut wolf = world
        .query_filtered::<(&mut Position, &mut PreviousPosition, &mut Velocity), With<Player>>();
    let (mut at, mut was, mut speed) = wolf.single_mut(world).expect("one wolf");
    (at.0, was.0, speed.0) = (spot, spot, Vec2::ZERO);
    tick(&mut app, 3);
    let book = app.world().resource::<QuestBook>();
    assert_eq!(book.quests[0].progress, 1);
    assert_eq!(app.world().resource::<Settings>().skin, WolfSkin::Glacier);
    app.world_mut().write_message(StageCleared {
        stage: 1,
        counted: true,
        how: CatchMethod::Cornered,
    });
    tick(&mut app, 3);
    assert!(app.world().resource::<QuestBook>().quests[1].done());
}

//! `docs/FACTS.md` is written from the game's own data and checked here, so what the docs
//! say about stages, songs, coats, trophies, prices and the save cannot fall behind the code.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::{Debug, Write};

use crate::check;

use lynxwolf::audio::music::song;
use lynxwolf::level::LEVEL_FILES;
use lynxwolf::level::data::{Biome, Level, Mood, Music, parse_level};
use lynxwolf::physics::PhysicsConfig;
use lynxwolf::player::tuning::MovementTuning;
use lynxwolf::quests::QuestKind;
use lynxwolf::quests::data::QUESTS_PER_DAY;
use lynxwolf::quests::reward::{REPEAT_EVERY, STREAK_REWARDS};
use lynxwolf::save::SAVE_VERSION;
use lynxwolf::settings::WolfSkin;
use lynxwolf::sheep::CatchMethod;
use lynxwolf::shop::{Good, PAY_CLEAR, PAY_PAGE, PAY_QUEST};
use lynxwolf::trophies::TROPHIES;

/// The name of an enum's variant, without its fields.
fn variant(value: impl Debug) -> String {
    let text = format!("{value:?}");
    let end = text.find(|c: char| !c.is_alphanumeric());
    text[..end.unwrap_or(text.len())].to_owned()
}

fn stages() -> Vec<Level> {
    let mut all: Vec<Level> = LEVEL_FILES
        .iter()
        .filter(|(f, _)| f.starts_with("stage_"))
        .map(|(f, text)| parse_level(text).unwrap_or_else(|e| panic!("{f}: {e:?}")))
        .collect();
    all.sort_by_key(|l| l.data.id);
    all
}

/// `Name x3, Other`: every name once, with how often it stands there.
fn tally(names: impl Iterator<Item = String>) -> String {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for name in names {
        *counts.entry(name).or_default() += 1;
    }
    let words: Vec<String> = counts
        .into_iter()
        .map(|(name, n)| if n > 1 { format!("{name} x{n}") } else { name })
        .collect();
    if words.is_empty() {
        "-".to_owned()
    } else {
        words.join(", ")
    }
}

/// `1 to 3, 7, 9`: stage numbers with runs folded.
fn ranges(ids: &[u32]) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut at = 0;
    while at < ids.len() {
        let mut end = at;
        while end + 1 < ids.len() && ids[end + 1] == ids[end] + 1 {
            end += 1;
        }
        match end - at {
            0 => out.push(ids[at].to_string()),
            1 => out.extend([ids[at].to_string(), ids[end].to_string()]),
            _ => out.push(format!("{} to {}", ids[at], ids[end])),
        }
        at = end + 1;
    }
    if out.is_empty() {
        "-".to_owned()
    } else {
        out.join(", ")
    }
}

fn with(stages: &[Level], has: impl Fn(&Level) -> bool) -> String {
    let ids: Vec<u32> = stages
        .iter()
        .filter(|l| has(l))
        .map(|l| l.data.id)
        .collect();
    ranges(&ids)
}

fn seconds(music: Music) -> f32 {
    let song = song(music);
    let bars: usize = song
        .order
        .iter()
        .map(|i| song.sections[*i].chords.split('|').count())
        .sum();
    bars as f32 * song.beats_per_bar as f32 * 60.0 / song.bpm
}

fn numbers(out: &mut String, stages: &[Level]) {
    let coins: usize = stages.iter().map(|l| l.coins().count()).sum();
    let prices: u32 = Good::all().map(Good::price).sum();
    let tuning = MovementTuning::default();
    let gravity = PhysicsConfig::default().gravity;
    let traps: usize = stages.iter().map(|l| l.data.traps.len()).sum();
    let kinds: BTreeSet<String> = stages
        .iter()
        .flat_map(|l| l.data.traps.iter().map(|t| variant(t.kind)))
        .collect();
    let rows = [
        ("Stages", stages.len().to_string()),
        (
            "Stages the leaderboard takes",
            format!("1 to {}", lynxwolf_api::rules::STAGE_COUNT),
        ),
        ("Traps placed", format!("{traps}, of {} kinds", kinds.len())),
        ("Coins in the stages", coins.to_string()),
        ("Songs", Music::ALL.len().to_string()),
        (
            "Moods",
            format!("{} (one is for dev levels)", Mood::ALL.len()),
        ),
        (
            "Things in the shop",
            format!("{} for {prices} coins in all", Good::all().count()),
        ),
        ("Coins for a first clear", PAY_CLEAR.to_string()),
        ("Coins for a page", PAY_PAGE.to_string()),
        ("Coins for a daily quest", PAY_QUEST.to_string()),
        ("Daily quests", format!("{QUESTS_PER_DAY} a day")),
        (
            "Ways to catch a sheep",
            tally(CatchMethod::ALL.iter().map(variant)),
        ),
        ("Save version", SAVE_VERSION.to_string()),
        ("Gravity", format!("{gravity} px/s2")),
        ("Run", format!("{} px/s", tuning.max_run_speed)),
        (
            "Jump",
            format!(
                "{} px/s, {:.1} tiles up",
                tuning.jump_velocity,
                tuning.jump_velocity.powi(2) / (2.0 * gravity) / 16.0
            ),
        ),
    ];
    let _ = writeln!(out, "## Numbers\n\n| What | Value |\n|---|---|");
    for (what, value) in rows {
        let _ = writeln!(out, "| {what} | {value} |");
    }
}

fn stage_tables(out: &mut String, stages: &[Level]) {
    let _ = writeln!(
        out,
        "\n## Stages\n\n| # | Name | Size | Mood | Biome | Song | Sheep | Catches | Coins |\n|---|---|---|---|---|---|---|---|---|"
    );
    for l in stages {
        let d = &l.data;
        let _ = writeln!(
            out,
            "| {} | {} | {}x{} | {:?} | {:?} | {:?} | {} | {} | {} |",
            d.id,
            d.name,
            l.layout.width,
            l.layout.height,
            d.mood,
            d.biome,
            d.music,
            variant(d.sheep.kind),
            tally(d.catch_methods().iter().map(variant)),
            l.coins().count(),
        );
    }
    let _ = writeln!(
        out,
        "\n## What stands in each stage\n\nPositions are in the level files.\n\n| # | Traps | Objects |\n|---|---|---|"
    );
    for l in stages {
        let traps = tally(l.data.traps.iter().map(|t| variant(t.kind)));
        let objects = tally(l.data.objects.iter().map(|o| variant(o.kind)));
        let _ = writeln!(out, "| {} | {traps} | {objects} |", l.data.id);
    }
}

fn users(out: &mut String, stages: &[Level]) {
    let traps: BTreeSet<String> = stages
        .iter()
        .flat_map(|l| l.data.traps.iter().map(|t| variant(t.kind)))
        .collect();
    let _ = writeln!(
        out,
        "\n## Where each trap stands\n\n| Trap | Stages |\n|---|---|"
    );
    for kind in traps {
        let at = with(stages, |l| {
            l.data.traps.iter().any(|t| variant(t.kind) == kind)
        });
        let _ = writeln!(out, "| {kind} | {at} |");
    }
    let _ = writeln!(
        out,
        "\n## Where each mood and biome is\n\n| Look | Stages |\n|---|---|"
    );
    for mood in Mood::ALL {
        let _ = writeln!(
            out,
            "| {mood:?} | {} |",
            with(stages, |l| l.data.mood == mood)
        );
    }
    for biome in [Biome::Forest, Biome::Rocky, Biome::Logs] {
        let at = with(stages, |l| l.data.biome == biome);
        let _ = writeln!(out, "| {biome:?} (ground) | {at} |");
    }
    let _ = writeln!(
        out,
        "\n## Songs\n\nMoonrise also plays on the title and in the menus, The Den in the shop.\n\n| Song | In code | Tempo | Loop | Stages |\n|---|---|---|---|---|"
    );
    for music in Music::ALL {
        let _ = writeln!(
            out,
            "| {} | `{music:?}` | {} bpm | {:.0} s | {} |",
            song(music).title,
            song(music).bpm,
            seconds(music),
            with(stages, |l| l.data.music == music)
        );
    }
}

fn coats_and_shop(out: &mut String, stages: &[Level]) {
    let _ = writeln!(
        out,
        "\n## Coats\n\nThe grey wolf is there from the start and has no skill. Each other coat is won from a totem.\n\n| Coat | Skill | What it does | Totem in stage | Out of reach without |\n|---|---|---|---|---|"
    );
    for l in stages {
        let Some(totem) = &l.data.coat else { continue };
        let skill = totem.coat.skill().expect("a coat with a skill");
        let needs = totem.needs.map_or("-", |s| s.name());
        let _ = writeln!(
            out,
            "| {:?} | {} | {} | {} | {needs} |",
            totem.coat,
            skill.name(),
            skill.effect(),
            l.data.id
        );
    }
    let _ = writeln!(
        out,
        "\n## Shop\n\nLooks and title songs only, for coins found in the game. There is no real money.\n\n| Good | Kind | Coins |\n|---|---|---|"
    );
    for good in Good::all() {
        let _ = writeln!(
            out,
            "| {} | {} | {} |",
            good.name(),
            variant(good),
            good.price()
        );
    }
}

fn trophies(out: &mut String) {
    let _ = writeln!(
        out,
        "\n## Trophies\n\nOn their own screen, opened from the daily quests. They are read from the save and give nothing.\n\n| Trophy | What to do |\n|---|---|"
    );
    for trophy in TROPHIES {
        let _ = writeln!(out, "| {} | {} |", trophy.name, trophy.line);
    }
}

/// When the roll may offer a kind. A match, so a new kind cannot be left out of the list.
fn offered(kind: QuestKind) -> &'static str {
    match kind {
        QuestKind::ClearAny { .. } | QuestKind::ClearStage { .. } => "always",
        QuestKind::ClearAct { .. } => "stages of two acts are open",
        QuestKind::Flawless | QuestKind::Trolled { .. } => "always",
        QuestKind::Chain { .. } => "3 open stages are cleared",
        QuestKind::Speed { .. } => "an open stage has a best time",
        QuestKind::BeatBest { .. } => "a best run has a death in it",
        QuestKind::Catch { .. } => "an open stage has that way to catch",
        QuestKind::Secret => "an open stage has a page not found",
        QuestKind::Coins { .. } => "open stages hold enough coins not taken",
        QuestKind::Coat { .. } => "that coat is owned",
    }
}

fn quests(out: &mut String) {
    let kinds = [
        QuestKind::ClearAny { count: 3 },
        QuestKind::ClearStage { stage: 7 },
        QuestKind::ClearAct { act: 2 },
        QuestKind::Flawless,
        QuestKind::Chain { count: 2 },
        QuestKind::Speed {
            stage: 7,
            ms: 45_000,
        },
        QuestKind::BeatBest {
            stage: 7,
            ms: 41_250,
        },
        QuestKind::Catch {
            method: CatchMethod::Lured,
        },
        QuestKind::Secret,
        QuestKind::Trolled { count: 10 },
        QuestKind::Coins { count: 5 },
        QuestKind::Coat {
            coat: WolfSkin::Dune,
        },
    ];
    let _ = writeln!(
        out,
        "\n## Daily quests\n\nA day never has two quests of one family. The numbers and names in the lines are examples.\n\n| Quest | Family | Offered when |\n|---|---|---|"
    );
    for kind in kinds {
        let _ = writeln!(
            out,
            "| {} | {:?} | {} |",
            kind.text(),
            kind.family(),
            offered(kind)
        );
    }
    let _ = writeln!(
        out,
        "\n## Streak rewards\n\nPaid each time a streak reaches the length. After the last one, its coins again every {REPEAT_EVERY} days.\n\n| Days in a row | Coins |\n|---|---|"
    );
    for (days, coins) in STREAK_REWARDS {
        let _ = writeln!(out, "| {days} | {coins} |");
    }
}

fn facts() -> String {
    let stages = stages();
    let mut out = String::from(
        "# Lynxwolf: Facts\n\nWritten by `tests/docs/facts.rs` from the level files and the code. Do not edit it by hand:\nchange the game, then run `WRITE_DOCS=1 cargo test --test docs`. CI fails when this file\nand the game disagree, so when another document disagrees with this one, this one is right.\n\n",
    );
    numbers(&mut out, &stages);
    stage_tables(&mut out, &stages);
    users(&mut out, &stages);
    coats_and_shop(&mut out, &stages);
    quests(&mut out);
    trophies(&mut out);
    out
}

#[test]
fn the_fact_sheet_matches_the_game() {
    check("docs/FACTS.md", &facts());
}

#[test]
fn ranges_fold_runs_of_three_or_more() {
    assert_eq!(ranges(&[1, 2, 3, 5, 7, 8]), "1 to 3, 5, 7, 8");
    assert_eq!(ranges(&[]), "-");
}

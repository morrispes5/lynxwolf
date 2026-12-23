//! Every level file under `assets/levels/` must parse, pass validation, and be shipped.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use lynxwolf::level::{LEVEL_FILES, LevelLibrary, data::parse_level};

fn level_files_on_disk() -> BTreeSet<String> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/levels");
    fs::read_dir(&dir)
        .expect("assets/levels should exist")
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|ext| ext == "ron"))
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect()
}

#[test]
fn every_level_file_is_embedded() {
    let embedded: BTreeSet<String> = LEVEL_FILES.iter().map(|(n, _)| n.to_string()).collect();
    assert_eq!(embedded, level_files_on_disk());
}

#[test]
fn every_level_file_parses_and_validates() {
    for (file, text) in LEVEL_FILES {
        let level = parse_level(text).unwrap_or_else(|err| panic!("{file}: {err}"));

        // The spawn tile must have ground right below it, or the wolf falls forever.
        let (col, row) = level.layout.spawn;
        assert!(
            row > 0 && level.layout.is_solid(col, row - 1),
            "{file}: no ground under the spawn"
        );
    }
}

#[test]
fn stage_files_are_numbered_and_match_their_id() {
    let mut expected = 1;
    for (file, text) in LEVEL_FILES.iter().filter(|(f, _)| f.starts_with("stage_")) {
        assert_eq!(
            *file,
            format!("stage_{expected:02}.ron"),
            "stages must be contiguous"
        );
        let level = parse_level(text).unwrap();
        assert_eq!(
            level.data.id, expected,
            "{file}: id does not match file name"
        );
        expected += 1;
    }
    assert!(expected > 1, "there must be at least stage_01.ron");
}

#[test]
fn library_loads_every_file() {
    assert_eq!(LevelLibrary::load().0.len(), LEVEL_FILES.len());
}

#[test]
fn levels_md_example_is_valid() {
    let doc = include_str!("../docs/LEVELS.md");
    let start = doc
        .find("## Level file format")
        .expect("LEVELS.md documents the format");
    let block = &doc[start..];
    let code_start = block.find("```ron\n").expect("example block") + "```ron\n".len();
    let code_len = block[code_start..].find("\n```").expect("block end");
    let example = &block[code_start..code_start + code_len];
    parse_level(example).unwrap_or_else(|err| panic!("LEVELS.md example: {err}"));
}

/// The template in the "Add a stage" guide (docs/LEVELS.md) passes every check as it is.
#[test]
fn the_stage_template_is_valid() {
    let text = include_str!("../docs/stage_template.ron");
    parse_level(text).unwrap_or_else(|err| panic!("docs/stage_template.ron: {err}"));
}

/// The leaderboard takes scores for exactly the stages the game has. A new stage file needs
/// `STAGE_COUNT` raised in `api/src/rules.rs` (docs/LEVELS.md, "Add a stage").
#[test]
fn the_leaderboard_knows_every_stage() {
    let library = LevelLibrary::load();
    let ids: Vec<u32> = library.stages().iter().map(|s| s.id).collect();
    let count = lynxwolf_api::rules::STAGE_COUNT;
    assert_eq!(ids, (1..=count).collect::<Vec<_>>(), "raise STAGE_COUNT");
}

/// The owner asked for more varied music (22 Dec 2026): no song for more than three stages
/// in a row, at least five in every act, and the act ends on its own.
#[test]
fn the_music_changes_with_the_stages() {
    use lynxwolf::level::data::Music;
    let songs: Vec<Music> = LEVEL_FILES
        .iter()
        .filter(|(f, _)| f.starts_with("stage_"))
        .map(|(f, text)| {
            let level = parse_level(text).unwrap_or_else(|err| panic!("{f}: {err}"));
            level.data.music
        })
        .collect();
    for four in songs.windows(4) {
        assert!(four.iter().any(|m| *m != four[0]), "{four:?} in a row");
    }
    for (act, songs) in songs.chunks(10).enumerate() {
        let different: BTreeSet<Music> = songs.iter().copied().collect();
        assert!(different.len() >= 5, "act {}: {different:?}", act + 1);
        let last = songs.last().copied();
        let finale = if act == 0 {
            Music::Moonrise
        } else {
            Music::Dawnbreak
        };
        assert_eq!(last, Some(finale), "act {}", act + 1);
    }
    // Songs written for a screen are not used up by a stage.
    assert!(!songs.contains(&Music::Den));
}

#[test]
fn every_stage_has_scenery_and_at_most_one_owl() {
    use lynxwolf::level::decor::DecorKind;
    for (file, text) in LEVEL_FILES.iter().filter(|(n, _)| n.starts_with("stage_")) {
        let level = parse_level(text).unwrap_or_else(|err| panic!("{file}: {err}"));
        let decor = &level.data.decor;
        assert!(decor.len() >= 5, "{file}: only {} props", decor.len());
        let owls = decor.iter().filter(|d| d.kind == DecorKind::Owl).count();
        assert!(owls <= 1, "{file}: {owls} owls");
    }
}

#[test]
fn each_stage_has_its_own_mood_from_dusk_to_the_full_moon() {
    use lynxwolf::level::data::Mood;
    // ROADMAP 4.1: the first ten stages are one night.
    let expected = [
        Mood::Dusk,
        Mood::Nightfall,
        Mood::Moonrise,
        Mood::Bog,
        Mood::Whiteout,
        Mood::LanternCamp,
        Mood::Hollow,
        Mood::Cavern,
        Mood::Ridge,
        Mood::FullMoon,
    ];
    for (file, text) in LEVEL_FILES.iter().filter(|(n, _)| n.starts_with("stage_")) {
        let level = parse_level(text).unwrap_or_else(|err| panic!("{file}: {err}"));
        let id = level.data.id as usize;
        // Stages added after the night (docs/LEVELS.md, "Add a stage") pick any mood.
        if let Some(mood) = expected.get(id - 1) {
            assert_eq!(&level.data.mood, mood, "{file}");
        }
    }
}

#[test]
fn stages_use_the_planned_biomes() {
    use lynxwolf::level::data::Biome;
    // ROADMAP 4.2: logs on stage 3, stone on stages 7 to 9, forest floor elsewhere in Act I.
    for (file, text) in LEVEL_FILES.iter().filter(|(n, _)| n.starts_with("stage_")) {
        let level = parse_level(text).unwrap_or_else(|err| panic!("{file}: {err}"));
        let expected = match level.data.id {
            3 => Biome::Logs,
            7..=9 => Biome::Rocky,
            1..=10 => Biome::Forest,
            // Act II (stages 11 and later) picks any biome.
            _ => continue,
        };
        assert_eq!(level.data.biome, expected, "{file}");
    }
}

#[test]
fn every_stage_sheep_has_taunts() {
    // ROADMAP 5.3: the sheep taunts when the wolf first sees it, from a pool per stage.
    for (file, text) in LEVEL_FILES.iter().filter(|(n, _)| n.starts_with("stage_")) {
        let level = parse_level(text).unwrap_or_else(|err| panic!("{file}: {err}"));
        assert!(
            level.data.sheep.taunts.len() >= 2,
            "{file}: give the sheep at least two taunts"
        );
    }
}

#[test]
fn a_taunt_the_font_cannot_draw_is_rejected() {
    let text = LEVEL_FILES
        .iter()
        .find(|(n, _)| *n == "stage_01.ron")
        .map(|(_, t)| *t)
        .unwrap();
    let broken = text.replacen("BAA. THAT MEANS NO.", "BAA (NO)", 1);
    assert_ne!(broken, text);
    let err = parse_level(&broken).unwrap_err().to_string();
    assert!(err.contains("taunt"), "{err}");
}

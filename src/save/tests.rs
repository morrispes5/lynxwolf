//! Saves: reading back, old versions, broken text.

use super::*;
use crate::death::DeathCounter;
use crate::run::{BestRun, Records};
use crate::settings::{Settings, TouchSettings};

/// The example from `docs/ARCHITECTURE.md` section 9.
const DOC_EXAMPLE: &str = r#"{
  "version": 1,
  "unlocked_stage": 3,
  "deaths_total": 42,
  "deaths_per_stage": { "1": 3, "2": 7, "3": 12 },
  "cleared": [1, 2]
}"#;

#[test]
fn decodes_the_documented_example() {
    let data = decode(DOC_EXAMPLE).unwrap();
    assert_eq!(data.version, SAVE_VERSION, "a v1 save is upgraded on load");
    assert_eq!(data.settings, Settings::default(), "v1 had no settings");
    assert_eq!(data.unlocked_stage, 3);
    assert_eq!(data.deaths_total, 42);
    assert_eq!(data.deaths_per_stage.get(&2), Some(&7));
    assert_eq!(data.cleared, vec![1, 2]);
}

#[test]
fn encode_then_decode_round_trips() {
    let data = decode(DOC_EXAMPLE).unwrap();
    let json = encode(&data).unwrap();
    // Stage ids are JSON object keys, so they must be strings.
    assert!(json.contains(r#""deaths_per_stage":{"1":3"#), "{json}");
    assert_eq!(decode(&json).unwrap(), data);
}

#[test]
fn missing_fields_take_defaults() {
    let data = decode(r#"{ "version": 1, "deaths_total": 5 }"#).unwrap();
    assert_eq!(data.unlocked_stage, 1);
    assert_eq!(data.deaths_total, 5);
    assert!(data.cleared.is_empty());
}

#[test]
fn rejects_broken_json_and_unknown_versions() {
    assert!(matches!(decode("{ not json"), Err(SaveError::Format(_))));
    assert!(matches!(decode("\"hello\""), Err(SaveError::Format(_))));
    let newer = SAVE_VERSION + 1;
    assert_eq!(
        decode(&format!(r#"{{ "version": {newer} }}"#)),
        Err(SaveError::Version(newer)),
        "a save from a newer build must not be misread"
    );
    assert_eq!(decode(r#"{ "version": 0 }"#), Err(SaveError::Version(0)));
}

#[test]
fn clearing_unlocks_the_next_stage_up_to_the_last() {
    let mut progress = Progress::default();
    progress.clear(1, 10);
    assert_eq!(progress.unlocked_stage, 2);
    // Replaying an earlier stage never locks anything again.
    progress.unlocked_stage = 5;
    progress.clear(2, 10);
    assert_eq!(progress.unlocked_stage, 5);
    // The last stage does not unlock a stage that does not exist.
    progress.clear(10, 10);
    assert_eq!(progress.unlocked_stage, 10);
    assert_eq!(progress.cleared, BTreeSet::from([1, 2, 10]));
}

#[test]
fn dev_level_deaths_are_not_saved() {
    let counter = DeathCounter {
        per_stage: BTreeMap::from([(0, 9), (1, 2)]),
        total: 2,
    };
    let data = to_save(
        &Progress::default(),
        &counter,
        &Settings::default(),
        &Records::default(),
    );
    assert_eq!(data.deaths_per_stage, BTreeMap::from([(1, 2)]));
    let (progress, counter, _, _) = from_save(data);
    assert_eq!(progress, Progress::default());
    assert_eq!(counter.stage(1), 2);
    assert_eq!(counter.total, 2);
}

#[test]
fn memory_store_keeps_the_last_write() {
    let mut store = SaveStore::Memory(None);
    assert_eq!(store.read(), Ok(None));
    store.write("{}").unwrap();
    assert_eq!(store.read(), Ok(Some("{}".to_owned())));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn file_store_round_trips_and_reports_missing_as_empty() {
    let dir = std::env::temp_dir().join(format!("lynxwolf-save-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut store = SaveStore::File(dir.join("save.json"));
    assert_eq!(store.read(), Ok(None));
    store.write(DOC_EXAMPLE).unwrap();
    assert_eq!(store.read(), Ok(Some(DOC_EXAMPLE.to_owned())));
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn settings_survive_a_round_trip() {
    let mut settings = Settings {
        volume: 3,
        music: 1,
        shake: false,
        ..Settings::default()
    };
    settings
        .keys
        .bind(crate::settings::Action::Jump, bevy::prelude::KeyCode::KeyK);
    let data = to_save(
        &Progress::default(),
        &DeathCounter::default(),
        &settings,
        &Records::default(),
    );
    let back = decode(&encode(&data).unwrap()).unwrap();
    assert_eq!(back.settings, settings);
    assert!(encode(&data).unwrap().contains(r#""jump":"KeyK""#));
}

#[test]
fn a_v2_save_gains_empty_records() {
    let v2 = r#"{"version":2,"unlocked_stage":4,"deaths_total":3,"settings":{"volume":2}}"#;
    let data = decode(v2).unwrap();
    assert_eq!(data.version, SAVE_VERSION);
    assert_eq!(data.unlocked_stage, 4);
    assert_eq!(data.settings.volume, 2);
    assert_eq!(data.settings.music, 2, "music starts at the old volume");
    assert_eq!(data.records, Records::default());
}

#[test]
fn records_round_trip_and_drop_dev_levels() {
    let mut records = Records {
        nickname: "LYNX".into(),
        ..Records::default()
    };
    let run = BestRun {
        deaths: 2,
        time_ms: 31_500,
    };
    records.best_runs.insert(3, run);
    records.best_runs.insert(0, run);
    let data = to_save(
        &Progress::default(),
        &DeathCounter::default(),
        &Settings::default(),
        &records,
    );
    let json = encode(&data).unwrap();
    let (_, _, _, back) = from_save(decode(&json).unwrap());
    assert_eq!(back.nickname, "LYNX");
    assert_eq!(back.best_runs.get(&3), Some(&run));
    assert!(
        !back.best_runs.contains_key(&0),
        "dev level runs are not kept"
    );
}

/// Version 4 split the volume. Music starts where the one volume was, so a player who had
/// muted the game does not hear the new theme.
#[test]
fn a_v3_save_gets_music_at_its_old_volume() {
    for volume in [0, 5] {
        let v3 = format!(r#"{{"version":3,"unlocked_stage":2,"settings":{{"volume":{volume}}}}}"#);
        let data = decode(&v3).unwrap();
        assert_eq!(data.version, SAVE_VERSION);
        assert_eq!(data.settings.volume, volume);
        assert_eq!(data.settings.music, volume);
    }
}

/// Version 5 added the touch controls' settings; an older save gets the defaults.
#[test]
fn a_v4_save_gets_default_touch_settings() {
    let v4 = r#"{"version":4,"unlocked_stage":3,"settings":{"volume":4,"music":2}}"#;
    let data = decode(v4).unwrap();
    assert_eq!(data.version, SAVE_VERSION);
    assert_eq!(data.settings.music, 2);
    assert_eq!(data.settings.touch, TouchSettings::default());
}

#[test]
fn touch_settings_round_trip() {
    let settings = Settings {
        touch: TouchSettings {
            size: 2,
            opacity: 0,
            swap: true,
            vibrate: false,
        },
        ..Settings::default()
    };
    let data = to_save(
        &Progress::default(),
        &DeathCounter::default(),
        &settings,
        &Records::default(),
    );
    let back = decode(&encode(&data).unwrap()).unwrap();
    assert_eq!(back.settings.touch, settings.touch);
}

/// Version 6 added the hints switch; an older save gets hints on.
#[test]
fn a_v5_save_gets_hints_on() {
    let v5 = r#"{"version":5,"unlocked_stage":2,"settings":{"volume":4,"shake":false}}"#;
    let data = decode(v5).unwrap();
    assert_eq!(data.version, SAVE_VERSION);
    assert!(data.settings.hints);
    assert!(!data.settings.shake);

    let off = Settings {
        hints: false,
        ..Settings::default()
    };
    let saved = to_save(
        &Progress::default(),
        &DeathCounter::default(),
        &off,
        &Records::default(),
    );
    assert!(!decode(&encode(&saved).unwrap()).unwrap().settings.hints);
}

/// Version 7 added the wolf's coat; an older save keeps the grey wolf, and a coat name
/// the game does not know reads as grey instead of losing the save.
#[test]
fn a_v6_save_keeps_the_grey_wolf_and_unknown_coats_read_as_grey() {
    use crate::settings::WolfSkin;
    let v6 = r#"{"version":6,"unlocked_stage":3,"settings":{"hints":false}}"#;
    let data = decode(v6).unwrap();
    assert_eq!(data.version, SAVE_VERSION);
    assert_eq!(data.settings.skin, WolfSkin::Grey);
    assert!(!data.settings.hints);
    assert_eq!(data.unlocked_stage, 3);

    let odd = r#"{"version":7,"unlocked_stage":4,"settings":{"skin":"zebra"}}"#;
    let data = decode(odd).unwrap();
    assert_eq!(data.settings.skin, WolfSkin::Grey);
    assert_eq!(data.unlocked_stage, 4);

    let dune = Settings {
        skin: WolfSkin::Dune,
        ..Settings::default()
    };
    let saved = to_save(
        &Progress::default(),
        &DeathCounter::default(),
        &dune,
        &Records::default(),
    );
    assert_eq!(
        decode(&encode(&saved).unwrap()).unwrap().settings.skin,
        WolfSkin::Dune
    );
}

#[test]
fn a_v7_save_starts_with_no_medals_and_medals_round_trip() {
    use crate::sheep::CatchMethod;
    let v7 = r#"{"version":7,"unlocked_stage":5,"cleared":[1,2,3,4]}"#;
    let data = decode(v7).unwrap();
    assert_eq!(data.version, SAVE_VERSION);
    assert!(data.secrets.is_empty());
    assert!(data.catches.is_empty());
    assert_eq!(data.cleared, [1, 2, 3, 4]);

    let mut progress = Progress::default();
    progress.secrets.extend([0, 3]);
    progress
        .catches
        .entry(2)
        .or_default()
        .extend([CatchMethod::Caged, CatchMethod::Cornered]);
    progress
        .catches
        .entry(0)
        .or_default()
        .insert(CatchMethod::Lured);
    let saved = to_save(
        &progress,
        &DeathCounter::default(),
        &Settings::default(),
        &Records::default(),
    );
    let text = encode(&saved).unwrap();
    assert!(
        text.contains(r#""catches":{"0":["Lured"],"2":["Cornered","Caged"]}"#),
        "{text}"
    );
    let (back, _, _, _) = from_save(decode(&text).unwrap());
    assert_eq!(
        back.secrets.iter().copied().collect::<Vec<_>>(),
        [3],
        "dev levels dropped"
    );
    assert_eq!(back.catches.len(), 1);
    assert_eq!(back.catches[&2].len(), 2);
}

#[test]
fn a_v8_save_gets_an_empty_quest_book() {
    let data = decode(r#"{ "version": 8, "unlocked_stage": 4, "cleared": [1, 2, 3] }"#).unwrap();
    assert_eq!(data.version, SAVE_VERSION);
    assert_eq!(data.quests, crate::quests::QuestBook::default());
    assert_eq!(data.unlocked_stage, 4);
}

#[test]
fn quests_and_the_streak_survive_a_round_trip() {
    use crate::quests::{Quest, QuestBook, QuestEvent, QuestKind};
    let mut book = QuestBook::default();
    book.start_day(
        20_433,
        vec![
            Quest::new(QuestKind::Trolled { count: 10 }),
            Quest::new(QuestKind::Catch {
                method: CatchMethod::Caged,
            }),
        ],
    );
    book.apply(QuestEvent::Died, 20_433);
    let data = SaveData {
        quests: book.clone(),
        ..SaveData::default()
    };
    let back = decode(&encode(&data).unwrap()).unwrap();
    assert_eq!(back.quests, book);
    assert_eq!(back.quests.quests[0].progress, 1);
}

#[test]
fn a_v11_save_keeps_its_quests_and_streak_and_is_not_paid_after_the_fact() {
    use crate::quests::{QuestEvent, QuestKind};
    let text = r#"{"version":11,"quests":{"day":100,"quests":[
        {"kind":{"ClearAny":{"count":3}},"progress":1},
        {"kind":{"ClearStage":{"stage":4}},"progress":0},
        {"kind":"Flawless","progress":0},
        {"kind":{"Speed":{"stage":2,"ms":30000}},"progress":0},
        {"kind":{"Catch":{"method":"Lured"}},"progress":0},
        {"kind":"Secret","progress":0},
        {"kind":{"Trolled":{"count":10}},"progress":9}],
        "streak":6,"best_streak":6,"last_streak_day":99,"done_total":12},
        "purse":{"coins":5}}"#;
    let data = decode(text).unwrap();
    assert_eq!(data.version, SAVE_VERSION);
    assert_eq!(data.quests.quests.len(), 7);
    assert_eq!(data.quests.quests[6].progress, 9);
    assert_eq!((data.quests.streak, data.quests.rewarded_day), (6, None));
    assert_eq!(data.purse.coins, 5);
    // The seventh day of that streak pays like anyone's.
    let mut book = data.quests;
    assert_eq!(book.quests[6].kind, QuestKind::Trolled { count: 10 });
    let before = book.clone();
    book.apply(QuestEvent::Died, 100);
    assert_eq!(book.reward_since(&before), Some((7, 30)));
    let data = SaveData {
        quests: book.clone(),
        ..SaveData::default()
    };
    assert_eq!(decode(&encode(&data).unwrap()).unwrap().quests, book);
}

#[test]
fn a_failed_write_is_tried_again_at_once_when_the_app_is_put_away() {
    let folder = std::env::temp_dir().join(format!("lynxwolf-away-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    let path = folder.join("save.json");
    let mut app = App::new();
    app.init_resource::<Time<Real>>()
        .init_resource::<LevelLibrary>()
        .add_message::<StageCleared>()
        .add_message::<SecretFound>()
        .add_plugins(SavePlugin {
            store: SaveStore::File(path.clone()),
        });
    app.world_mut().resource_mut::<Progress>().unlocked_stage = 5;
    app.update();
    assert!(!path.exists(), "there is no folder to write in");

    std::fs::create_dir_all(&folder).unwrap();
    app.update();
    assert!(!path.exists(), "the retry wait is still running");
    app.world_mut().write_message(AppLifecycle::WillSuspend);
    app.update();
    let written = std::fs::read_to_string(&path).unwrap();
    assert_eq!(decode(&written).unwrap().unlocked_stage, 5);
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_v12_save_keeps_progress_without_displaying_the_board_nickname() {
    let old = r#"{"version":12,"unlocked_stage":8,"records":{"nickname":"LYNX"}}"#;
    let data = decode(old).unwrap();
    assert_eq!(data.version, SAVE_VERSION);
    let (progress, _, _, records) = from_save(data);
    assert_eq!(progress.unlocked_stage, 8);
    assert_eq!(records.nickname, "LYNX");
    assert!(records.player_name.is_empty());
}

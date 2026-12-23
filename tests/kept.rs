//! Headless tests for what is kept across updates of the game: a save from every version
//! loads with nothing lost and is paid once, the stages added later open for a player who
//! had finished the game as it was, and a failed write is tried again while paused.

#[path = "common/setup.rs"]
mod setup;

use bevy::prelude::*;

use lynxwolf::death::DeathCounter;
use lynxwolf::flow::{GameState, PlayPhase};
use lynxwolf::run::Records;
use lynxwolf::save::{Progress, SaveData, SaveStore, decode};
use lynxwolf::settings::{Settings, WolfSkin};
use lynxwolf::shop::{PAY_CLEAR, PAY_PAGE, Purse};
use setup::{base_app, base_app_at, load, tick};

/// A player in the middle of the game, as `version` of the game would have saved them.
fn mid_game(version: u32) -> String {
    let mut fields = vec![
        format!(r#""version":{version}"#),
        r#""unlocked_stage":4,"deaths_total":41,"deaths_per_stage":{"1":30,"3":11}"#.to_owned(),
        r#""cleared":[1,2,3]"#.to_owned(),
    ];
    let mut settings = Vec::new();
    let add = |from: u32, list: &mut Vec<String>, field: &str| {
        if version >= from {
            list.push(field.to_owned());
        }
    };
    add(2, &mut settings, r#""volume":3,"shake":false"#);
    add(4, &mut settings, r#""music":2"#);
    add(5, &mut settings, r#""touch":{"size":2,"swap":true}"#);
    add(6, &mut settings, r#""hints":false"#);
    add(7, &mut settings, r#""skin":"glacier""#);
    add(
        3,
        &mut fields,
        r#""records":{"best_runs":{"2":{"deaths":1,"time_ms":31000}},"nickname":"GREY"}"#,
    );
    add(8, &mut fields, r#""secrets":[2],"catches":{"2":["Lured"]}"#);
    add(
        9,
        &mut fields,
        r#""quests":{"day":100,"quests":[],"streak":4,"best_streak":6,"last_streak_day":100,"done_total":9}"#,
    );
    add(10, &mut fields, r#""coats":["glacier"]"#);
    // Version 11 had paid for those clears and that page already, and some was spent.
    add(
        11,
        &mut fields,
        r#""purse":{"coins":7,"taken":{"1":[[3,4]]},"paid_clears":[1,2,3],"paid_pages":[2]}"#,
    );
    if !settings.is_empty() {
        fields.push(format!(r#""settings":{{{}}}"#, settings.join(",")));
    }
    format!("{{{}}}", fields.join(","))
}

/// The game started on the title with `save`.
fn start(save: &str) -> App {
    let mut app = base_app_at(Some(save.to_owned()), GameState::Title);
    tick(&mut app, 3);
    app
}

fn written(app: &App) -> SaveData {
    let text = app.world().resource::<SaveStore>().read().unwrap().unwrap();
    decode(&text).unwrap()
}

#[test]
fn a_mid_game_save_of_every_version_loses_nothing_and_is_paid_once() {
    for version in 1..=lynxwolf::save::SAVE_VERSION {
        let app = start(&mid_game(version));
        let world = app.world();
        let progress = world.resource::<Progress>();
        assert_eq!(progress.unlocked_stage, 4, "v{version}");
        assert!(progress.cleared.iter().eq([1, 2, 3].iter()), "v{version}");
        let deaths = world.resource::<DeathCounter>();
        assert_eq!((deaths.total, deaths.stage(1)), (41, 30), "v{version}");
        let settings = world.resource::<Settings>();
        let volume = if version >= 2 { 3 } else { 7 };
        assert_eq!(settings.volume, volume, "v{version}");
        let music = match version {
            1 => 7,
            2 | 3 => 3,
            _ => 2,
        };
        assert_eq!(settings.music, music, "v{version}");
        assert_eq!(settings.shake, version < 2, "v{version}");
        assert_eq!(settings.touch.swap, version >= 5, "v{version}");
        assert_eq!(settings.hints, version < 6, "v{version}");
        // The coat was free to wear before version 10 and is won from its totem since.
        let skin = if version >= 10 {
            WolfSkin::Glacier
        } else {
            WolfSkin::Grey
        };
        assert_eq!(settings.skin, skin, "v{version}");
        let records = world.resource::<Records>();
        assert_eq!(
            records.best_runs.len(),
            usize::from(version >= 3),
            "v{version}"
        );
        let pages = u32::from(version >= 8);
        assert_eq!(progress.secrets.len() as u32, pages, "v{version}");
        let coins = if version >= 11 {
            7
        } else {
            3 * PAY_CLEAR + pages * PAY_PAGE
        };
        assert_eq!(world.resource::<Purse>().coins, coins, "v{version}");

        // The next start reads what this one wrote, and pays nothing more.
        let text = world.resource::<SaveStore>().read().unwrap().unwrap();
        let again = start(&text);
        assert_eq!(again.world().resource::<Purse>().coins, coins, "v{version}");
        let data = written(&again);
        assert_eq!(data.deaths_total, 41, "v{version}");
        if version >= 9 {
            assert_eq!(data.quests.best_streak, 6, "v{version}");
            assert_eq!(data.quests.done_total, 9, "v{version}");
        }
    }
}

/// Every stage up to `last` cleared, saved by a build that had no stage after it: such a
/// build never unlocked past its own last stage.
fn finished(last: u32) -> String {
    let cleared: Vec<String> = (1..=last).map(|i| i.to_string()).collect();
    format!(
        r#"{{"version":9,"unlocked_stage":{last},"cleared":[{}]}}"#,
        cleared.join(",")
    )
}

#[test]
fn stages_added_later_open_for_a_player_who_had_finished_the_game() {
    for last in [10, 15, 20] {
        let app = start(&finished(last));
        let progress = app.world().resource::<Progress>();
        assert_eq!(progress.unlocked_stage, last + 1, "had {last} stages");
        assert_eq!(written(&app).unlocked_stage, last + 1, "and it is kept");
    }
}

#[test]
fn nothing_opens_past_the_last_stage_or_for_a_stage_that_does_not_exist() {
    let app = start(&finished(30));
    assert_eq!(app.world().resource::<Progress>().unlocked_stage, 30);
    let app = start(r#"{"version":11,"unlocked_stage":2,"cleared":[1,99]}"#);
    assert_eq!(app.world().resource::<Progress>().unlocked_stage, 2);
}

#[test]
fn a_failed_write_is_tried_again_while_the_game_is_paused() {
    let dir = std::env::temp_dir().join(format!("lynxwolf-kept-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let file = dir.join("save.json");
    let mut app = base_app(None);
    app.insert_resource(SaveStore::File(file.clone()));
    load(&mut app, "stage_01.ron");
    app.world_mut()
        .resource_mut::<NextState<PlayPhase>>()
        .set(PlayPhase::Paused);
    tick(&mut app, 2);
    // The folder is not there, so the write fails.
    app.world_mut().resource_mut::<Settings>().volume = 2;
    tick(&mut app, 2);
    assert!(!file.exists());
    // The storage works again; the player is still in the pause menu.
    std::fs::create_dir_all(&dir).unwrap();
    tick(&mut app, 200);
    let text = std::fs::read_to_string(&file).expect("written while paused");
    assert_eq!(decode(&text).unwrap().settings.volume, 2);
    let _ = std::fs::remove_dir_all(&dir);
}

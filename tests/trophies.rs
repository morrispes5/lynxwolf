//! Headless tests for the trophies: an empty save has none, a save with everything done has
//! them all, the screen is reached and left by keys and by tap, and only a trophy won while
//! the game runs is announced, one toast after the other.

#[path = "common/keys.rs"]
mod keys;
#[path = "common/setup.rs"]
mod setup;
#[path = "common/touches.rs"]
mod touches;

use std::collections::BTreeSet;

use bevy::asset::AssetPlugin;
use bevy::prelude::*;

use keys::key;
use lynxwolf::camera::CameraPlugin;
use lynxwolf::death::DeathCounter;
use lynxwolf::flow::trophies::{NEXT, OPEN_TROPHIES, PREV, TROPHIES_BACK};
use lynxwolf::flow::{GameState, Overlay, PlayPhase, TrophyMenu};
use lynxwolf::level::LevelLibrary;
use lynxwolf::quests::{QuestBook, Today};
use lynxwolf::run::{BestRun, Records};
use lynxwolf::save::{Progress, SaveData, encode};
use lynxwolf::settings::WolfSkin;
use lynxwolf::shop::{Good, Purse};
use lynxwolf::touch::InputDevice;
use lynxwolf::trophies::{Book, TROPHIES, TrophyWon};
use lynxwolf::ui::UiPlugin;
use lynxwolf::ui::text::PixelText;
use setup::{base_app, load, tick};
use touches::tap_at;

/// A save in which everything there is to do is done.
fn everything() -> SaveData {
    let levels = LevelLibrary::load();
    let mut save = SaveData {
        unlocked_stage: levels.last_stage_id(),
        deaths_total: 1_000,
        ..SaveData::default()
    };
    save.records.feats.avoided_coins = true;
    save.records.feats.bites = 50;
    save.records
        .feats
        .trap_deaths
        .insert("1/spike/24/8".into(), 10);
    save.records.feats.perfect_through = 30;
    save.quests = QuestBook {
        best_streak: 7,
        perfect_days: 1,
        done_total: 50,
        ..QuestBook::default()
    };
    save.coats = WolfSkin::ALL
        .into_iter()
        .filter(|c| *c != WolfSkin::Grey)
        .collect();
    save.purse.owned = Good::all().collect();
    for entry in levels.0.iter().filter(|e| e.file.starts_with("stage_")) {
        let level = &entry.level;
        let id = level.data.id;
        save.cleared.push(id);
        if level.data.secret.is_some() {
            save.secrets.push(id);
        }
        save.catches.insert(id, level.data.catch_methods());
        let flawless = BestRun {
            deaths: 0,
            time_ms: 1,
        };
        save.records.best_runs.insert(id, flawless);
        save.purse.taken.insert(id, level.coins().collect());
    }
    save
}

fn app_with(save: Option<&SaveData>) -> App {
    let text = save.map(|s| encode(s).expect("a save encodes"));
    let mut app = base_app(text);
    app.init_resource::<Announced>().add_systems(Last, listen);
    load(&mut app, "stage_01.ron");
    app
}

/// The names of the trophies won in `app`.
fn won(app: &App) -> BTreeSet<&'static str> {
    let world = app.world();
    let book = Book {
        levels: world.resource::<LevelLibrary>(),
        progress: world.resource::<Progress>(),
        deaths: world.resource::<DeathCounter>(),
        records: world.resource::<Records>(),
        quests: world.resource::<QuestBook>(),
        purse: world.resource::<Purse>(),
    };
    let scores = TROPHIES.iter().zip(book.scores());
    scores
        .filter(|(_, s)| s.won())
        .map(|(t, _)| t.name)
        .collect()
}

#[derive(Resource, Default)]
struct Announced(Vec<&'static str>);

fn listen(mut won: MessageReader<TrophyWon>, mut said: ResMut<Announced>) {
    said.0.extend(won.read().map(|w| TROPHIES[w.0].name));
}

#[test]
fn an_empty_save_has_no_trophy() {
    let app = app_with(None);
    assert_eq!(won(&app), BTreeSet::new());
}

#[test]
fn a_save_with_everything_done_has_them_all_and_announces_none() {
    let app = app_with(Some(&everything()));
    let all: BTreeSet<&str> = TROPHIES.iter().map(|t| t.name).collect();
    assert_eq!(all.len(), TROPHIES.len(), "two trophies share a name");
    assert_eq!(won(&app), all);
    assert!(app.world().resource::<Announced>().0.is_empty());
}

#[test]
fn an_id_no_stage_has_wins_nothing() {
    let save = SaveData {
        cleared: vec![900],
        secrets: vec![900],
        ..SaveData::default()
    };
    assert_eq!(won(&app_with(Some(&save))), BTreeSet::new());
}

#[test]
fn a_trophy_won_in_play_is_announced_once() {
    let mut app = app_with(None);
    app.world_mut().resource_mut::<Progress>().cleared.insert(1);
    app.world_mut().resource_mut::<DeathCounter>().total = 100;
    tick(&mut app, 3);
    let said = ["FIRST BITE", "PROFESSIONAL VICTIM"];
    assert_eq!(app.world().resource::<Announced>().0, said);
    app.world_mut().resource_mut::<DeathCounter>().total = 101;
    tick(&mut app, 3);
    assert_eq!(app.world().resource::<Announced>().0, said);
}

/// The quests screen over the title.
fn quests_app(device: InputDevice) -> App {
    let mut app = app_with(None);
    app.insert_resource(Today::fixed(20_000));
    *app.world_mut().resource_mut::<InputDevice>() = device;
    app.world_mut()
        .resource_mut::<NextState<GameState>>()
        .set(GameState::Title);
    tick(&mut app, 3);
    app.world_mut()
        .resource_mut::<NextState<Overlay>>()
        .set(Overlay::Quests);
    tick(&mut app, 3);
    app
}

fn press(app: &mut App, code: KeyCode) {
    key(app, code, true);
    tick(app, 1);
    key(app, code, false);
    tick(app, 2);
}

fn tap(app: &mut App, at: Vec2) {
    tap_at(app, at);
    tick(app, 2);
}

fn overlay(app: &App) -> Overlay {
    *app.world().resource::<State<Overlay>>().get()
}

fn page(app: &App) -> usize {
    app.world().resource::<TrophyMenu>().page
}

#[test]
fn the_keys_open_turn_and_close_the_screen() {
    let mut app = quests_app(InputDevice::Keyboard);
    press(&mut app, KeyCode::ArrowRight);
    assert_eq!(overlay(&app), Overlay::Trophies);
    assert_eq!(page(&app), 0);
    press(&mut app, KeyCode::ArrowRight);
    press(&mut app, KeyCode::ArrowRight);
    assert_eq!(page(&app), 2);
    press(&mut app, KeyCode::ArrowRight);
    assert_eq!(page(&app), 2, "stops at the last page");
    press(&mut app, KeyCode::ArrowLeft);
    assert_eq!(page(&app), 1);
    press(&mut app, KeyCode::ArrowLeft);
    assert_eq!(page(&app), 0);
    press(&mut app, KeyCode::Escape);
    assert_eq!(overlay(&app), Overlay::Quests);
    press(&mut app, KeyCode::Escape);
    assert_eq!(overlay(&app), Overlay::None);
}

#[test]
fn taps_open_turn_and_close_the_screen() {
    let mut app = quests_app(InputDevice::Touch);
    tap(&mut app, OPEN_TROPHIES.center);
    assert_eq!(overlay(&app), Overlay::Trophies);
    tap(&mut app, NEXT.hit.center);
    assert_eq!(page(&app), 1);
    tap(&mut app, NEXT.hit.center);
    assert_eq!(page(&app), 2);
    tap(&mut app, PREV.hit.center);
    assert_eq!(page(&app), 1);
    tap(&mut app, PREV.hit.center);
    assert_eq!(page(&app), 0);
    tap(&mut app, Vec2::ZERO);
    assert_eq!(overlay(&app), Overlay::Trophies, "only BACK leaves");
    tap(&mut app, TROPHIES_BACK.hit.center);
    assert_eq!(overlay(&app), Overlay::Quests);
    // Anywhere else on the quests screen still goes back to the title.
    tap(&mut app, Vec2::ZERO);
    assert_eq!(overlay(&app), Overlay::None);
}

/// The names on the trophy toasts up now, and whether they can be seen.
fn toasts(app: &mut App) -> Vec<(String, bool)> {
    let world = app.world_mut();
    let mut all = world.query::<(&Name, &Visibility, &Children)>();
    let mut up = Vec::new();
    for (name, visibility, parts) in all.iter(world) {
        if name.as_str() != "Trophy toast" {
            continue;
        }
        let words = parts.iter().filter_map(|c| world.get::<PixelText>(c));
        let trophy = words.last().map(|t| t.text.clone()).unwrap_or_default();
        up.push((trophy, *visibility != Visibility::Hidden));
    }
    up
}

#[test]
fn toasts_queue_and_wait_while_the_game_is_paused() {
    let mut app = base_app(None);
    app.add_message::<bevy::window::WindowResized>()
        .add_plugins(AssetPlugin::default())
        .init_asset::<Image>()
        .add_plugins((CameraPlugin, UiPlugin));
    load(&mut app, "stage_01.ron");
    app.world_mut().resource_mut::<Progress>().cleared.insert(1);
    app.world_mut().resource_mut::<DeathCounter>().total = 100;
    tick(&mut app, 3);
    assert_eq!(toasts(&mut app), [("FIRST BITE".to_owned(), true)]);
    let pause = |app: &mut App, to| {
        app.world_mut()
            .resource_mut::<NextState<PlayPhase>>()
            .set(to);
        tick(app, 3);
    };
    pause(&mut app, PlayPhase::Paused);
    tick(&mut app, 600);
    assert_eq!(toasts(&mut app), [("FIRST BITE".to_owned(), false)]);
    pause(&mut app, PlayPhase::Running);
    assert_eq!(toasts(&mut app), [("FIRST BITE".to_owned(), true)]);
    // Three seconds each, one after the other.
    tick(&mut app, 200);
    assert_eq!(toasts(&mut app), [("PROFESSIONAL VICTIM".to_owned(), true)]);
    tick(&mut app, 200);
    assert_eq!(toasts(&mut app), []);
}

#[test]
fn legacy_progress_counts_without_inventing_a_perfect_campaign() {
    let mut legacy = everything();
    legacy.version = 13;
    legacy.records.feats = default();
    let app = app_with(Some(&legacy));
    let earned = won(&app);
    for name in [
        "PROFESSIONAL VICTIM",
        "CAPITALIST WOLF",
        "SHERLOCK WOLF",
        "HILL LEGEND",
    ] {
        assert!(earned.contains(name), "{name}");
    }
    assert!(!earned.contains("PERFECT PREDATOR"));
    assert!(app.world().resource::<Announced>().0.is_empty());
}

#[test]
fn only_counted_goal_bites_award_whos_hunting_who() {
    use lynxwolf::death::{DeathCause, PlayerDied};
    let mut save = SaveData::default();
    save.records.feats.bites = 49;
    let mut app = app_with(Some(&save));
    let bite = PlayerDied {
        cause: DeathCause::Bitten,
    };
    load(&mut app, "sandbox.ron");
    app.world_mut().write_message(bite);
    tick(&mut app, 2);
    assert_eq!(app.world().resource::<Records>().feats.bites, 49);
    load(&mut app, "stage_05.ron");
    app.world_mut().write_message(bite);
    tick(&mut app, 2);
    assert!(won(&app).contains("WHO'S HUNTING WHO?"));
    assert_eq!(
        app.world().resource::<Announced>().0,
        ["WHO'S HUNTING WHO?"]
    );
}

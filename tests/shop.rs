//! Headless tests for M18: every coin can be reached, a coin pays once and is saved at
//! once, clears, pages and quests pay, and the shop sells, wears and never lends.

mod common;
#[path = "common/explore/mod.rs"]
mod explore;
#[path = "common/keys.rs"]
mod keys;

use bevy::prelude::*;

use common::{app_with, app_with_save, standing_in, teleport_wolf, tick, wolf};
use explore::Explorer;
use keys::key;
use lynxwolf::audio::music::song;
use lynxwolf::flow::{GameState, MenuItem, Overlay, Shelf, ShopMenu, TITLE_ITEMS};
use lynxwolf::level::LEVEL_FILES;
use lynxwolf::level::data::{Level, parse_level};
use lynxwolf::player::tuning::MovementTuning;
use lynxwolf::quests::{QuestDone, QuestKind};
use lynxwolf::save::{SaveStore, decode};
use lynxwolf::sheep::{CatchMethod, StageCleared};
use lynxwolf::shop::{COIN_HALF, Coin, Gear, Good, PAY_CLEAR, PAY_PAGE, PAY_QUEST, Purse};

fn stages() -> impl Iterator<Item = (&'static str, Level)> {
    LEVEL_FILES
        .iter()
        .filter(|(f, _)| f.starts_with("stage_"))
        .map(|(f, text)| (*f, parse_level(text).unwrap()))
}

fn purse(app: &App) -> Purse {
    app.world().resource::<Purse>().clone()
}

fn saved_purse(app: &App) -> Option<Purse> {
    let text = app.world().resource::<SaveStore>().read().unwrap()?;
    Some(decode(&text).unwrap().purse)
}

fn coins_left(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query::<&Coin>().iter(world).count()
}

fn first_coin(app: &mut App) -> (usize, usize) {
    let world = app.world_mut();
    let tile = world
        .query::<&Coin>()
        .iter(world)
        .map(|c| c.tile)
        .min()
        .expect("a coin");
    (tile.0 as usize, tile.1 as usize)
}

fn tap(app: &mut App, code: KeyCode) {
    key(app, code, true);
    tick(app, 1);
    key(app, code, false);
    tick(app, 2);
}

#[test]
fn every_stage_has_coins_and_a_grey_wolf_can_reach_them_all() {
    // One thread per stage: the search is pure, so they do not get in each other's way.
    std::thread::scope(|scope| {
        for (file, level) in stages() {
            scope.spawn(move || {
                let coins: Vec<_> = level.coins().collect();
                assert!(
                    (10..=30).contains(&coins.len()),
                    "{file} has {} coins",
                    coins.len()
                );
                let reach = Explorer::new(&level, MovementTuning::default()).run();
                // The same search can check the page without walking the grid twice.
                // Like the coin checks, this covers movement range, not trap timing.
                let page = level.data.secret.as_ref().expect("a page");
                assert!(
                    reach.touches(page.at, lynxwolf::cutscene::secret::PAGE_HALF),
                    "{file}: no way to page at {:?}",
                    page.at
                );
                for (col, row) in coins {
                    let at = (col as usize, row as usize);
                    assert!(reach.touches(at, COIN_HALF), "{file}: no way to {at:?}");
                }
            });
        }
    });
}

#[test]
fn a_coin_pays_once_and_is_saved_at_once() {
    let mut app = app_with("stage_01.ron");
    assert_eq!(saved_purse(&app), None, "nothing to save yet");
    let all = coins_left(&mut app);
    let at = first_coin(&mut app);
    let spot = standing_in(&app, at);
    teleport_wolf(&mut app, spot);
    tick(&mut app, 3);
    assert_eq!(coins_left(&mut app), all - 1);
    assert_eq!(purse(&app).coins, 1);
    let save = saved_purse(&app).expect("saved right away");
    assert_eq!(save.coins, 1);
    assert!(save.has_taken(1, (at.0 as u16, at.1 as u16)));

    // The next visit: it is there, but it pays nothing.
    let text = app.world().resource::<SaveStore>().read().unwrap();
    let mut again = app_with_save("stage_01.ron", text);
    assert_eq!(coins_left(&mut again), all);
    let spot = standing_in(&again, at);
    teleport_wolf(&mut again, spot);
    tick(&mut again, 3);
    assert_eq!(purse(&again).coins, 1);
}

#[test]
fn a_death_does_not_cost_a_coin() {
    let mut app = app_with("stage_01.ron");
    let all = coins_left(&mut app);
    let at = first_coin(&mut app);
    let spot = standing_in(&app, at);
    teleport_wolf(&mut app, spot);
    tick(&mut app, 3);
    // Into the stage 1 spike.
    let spot = standing_in(&app, (36, 14));
    teleport_wolf(&mut app, spot);
    tick(&mut app, 30);
    let (at, spawn) = wolf(&mut app);
    assert!((at - spawn).length() < 2.0, "back at the spawn: {at}");
    assert_eq!(purse(&app).coins, 1);
    assert_eq!(coins_left(&mut app), all - 1);
}

#[test]
fn a_first_clear_and_a_quest_pay() {
    let mut app = app_with("stage_02.ron");
    for _ in 0..2 {
        app.world_mut().write_message(StageCleared {
            stage: 2,
            counted: true,
            how: CatchMethod::Cornered,
        });
        tick(&mut app, 3);
    }
    let quests = purse(&app).coins - PAY_CLEAR;
    assert_eq!(quests % PAY_QUEST, 0, "a clear pays once: {quests}");
    let before = purse(&app).coins;
    app.world_mut()
        .write_message(QuestDone(QuestKind::Flawless));
    tick(&mut app, 2);
    assert_eq!(purse(&app).coins, before + PAY_QUEST);
}

#[test]
fn an_old_save_is_paid_for_what_it_did() {
    let v10 = r#"{"version":10,"unlocked_stage":4,"cleared":[1,2,3],"secrets":[2]}"#;
    let app = app_with_save("stage_01.ron", Some(v10.into()));
    let owed = 3 * PAY_CLEAR + PAY_PAGE;
    assert_eq!(purse(&app).coins, owed);
    assert_eq!(saved_purse(&app).unwrap().coins, owed);
}

/// The title with `coins` in the purse, then SHOP picked from the menu.
fn shop(coins: u32) -> App {
    let save = format!(r#"{{"version":11,"purse":{{"coins":{coins}}}}}"#);
    let mut app = app_with_save("stage_01.ron", Some(save));
    app.world_mut()
        .resource_mut::<NextState<GameState>>()
        .set(GameState::Title);
    tick(&mut app, 3);
    let row = TITLE_ITEMS
        .iter()
        .position(|i| *i == MenuItem::Shop)
        .unwrap();
    for _ in 0..row {
        tap(&mut app, KeyCode::ArrowDown);
    }
    tap(&mut app, KeyCode::Enter);
    assert_eq!(
        *app.world().resource::<State<Overlay>>().get(),
        Overlay::Shop
    );
    app
}

#[test]
fn buying_takes_the_coins_puts_it_on_and_is_saved() {
    let scarf = Good::Gear(Gear::Scarf);
    let mut app = shop(scarf.price() + 1);
    assert_eq!(app.world().resource::<ShopMenu>().good(), Some(scarf));
    tap(&mut app, KeyCode::Enter);
    let save = saved_purse(&app).unwrap();
    assert_eq!(save.coins, 1);
    assert_eq!(save.gear, Some(Gear::Scarf));
    // Again takes it off, for free; it stays bought.
    tap(&mut app, KeyCode::Enter);
    let save = saved_purse(&app).unwrap();
    assert_eq!((save.coins, save.gear), (1, None));
    assert!(save.owns(scarf));
    // The next one costs more than what is left.
    tap(&mut app, KeyCode::ArrowDown);
    tap(&mut app, KeyCode::Enter);
    assert_eq!(purse(&app).coins, 1);
    assert_eq!(purse(&app).owned.len(), 1);
    tap(&mut app, KeyCode::Escape);
    assert_eq!(
        *app.world().resource::<State<Overlay>>().get(),
        Overlay::None
    );
}

#[test]
fn a_song_plays_while_it_is_looked_at() {
    let mut app = shop(0);
    tap(&mut app, KeyCode::ArrowRight);
    tap(&mut app, KeyCode::ArrowRight);
    let menu = *app.world().resource::<ShopMenu>();
    assert_eq!(menu.shelf, Shelf::Songs);
    assert_eq!(menu.good().unwrap().name(), song(menu.song()).title);
    tap(&mut app, KeyCode::ArrowDown);
    assert_ne!(app.world().resource::<ShopMenu>().song(), menu.song());
}

/// What the stages give must cover a good part of the shop, so the daily quests are a
/// bonus and not a chore.
#[test]
fn the_stages_alone_pay_for_a_good_part_of_the_shop() {
    let found: usize = stages().map(|(_, l)| l.coins().count()).sum();
    let done = stages().count() as u32 * (PAY_CLEAR + PAY_PAGE);
    let all: u32 = Good::all().map(Good::price).sum();
    let earned = found as u32 + done;
    assert!(earned * 100 >= all * 40, "{earned} of {all}");
    let dearest = Good::all().map(Good::price).max().unwrap();
    assert!(dearest <= earned / 2);
}

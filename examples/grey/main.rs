//! Play each stage in Grey from a fresh save, carrying progress through the campaign.
//! Run with `cargo run --example grey`. Only keyboard inputs drive the clears.
//! Use `-- --collect` for every pickup and the dinner epilogue using keys only.
//! Add `-- --check-pickups` for a separate collision and persistence check after winning.

#[path = "../../tests/common/collection.rs"]
mod collection;
#[allow(dead_code)]
#[path = "../../tests/common/mod.rs"]
mod common;
#[allow(dead_code)]
#[path = "../../tests/common/keylog.rs"]
mod keylog;
#[path = "../../tests/common/keys.rs"]
mod keys;
use common::setup;

use bevy::prelude::*;
use keylog::Run;
use lynxwolf::cutscene::EpiloguePlaying;
use lynxwolf::flow::GameState;
use lynxwolf::level::LevelLibrary;
use lynxwolf::save::{SaveStore, decode};

fn main() {
    let collect = std::env::args().any(|a| a == "--collect");
    let audit = std::env::args().any(|a| a == "--check-pickups");
    assert!(
        !(collect && audit),
        "use --collect or --check-pickups separately"
    );
    let library = LevelLibrary::load();
    let mut save = None;
    let mut total = 0;
    let mut taken = 0;
    for stage in library.stages() {
        let id = stage.id;
        let entry = &library.0[stage.index];
        let (mut run, visits, ticks) = collection::play(entry.file, id, save, collect);
        let how = run
            .caught()
            .unwrap_or_else(|| panic!("stage {id}: no catch"));

        // Release the final movement key during the clear panel.
        run.press(keylog::Held::default());
        common::tick(&mut run.app, 149);
        if collect && id == library.last_stage_id() {
            finish(&mut run);
        }
        let world = run.app.world();
        save = world.resource::<SaveStore>().read().expect("read save");
        let data = decode(save.as_deref().expect("saved clear")).expect("valid save");
        assert!(data.cleared.contains(&id));
        assert_eq!(data.records.best_runs[&id].deaths, 0, "stage {id}");
        assert_eq!(
            data.records.feats.perfect_through,
            id.min(lynxwolf::run::feats::CAMPAIGN)
        );
        assert_eq!(data.deaths_total, 0, "death after stage {id} catch");
        let coins = entry.level.coins().count();
        let got = data.purse.count_taken(id, entry.level.coins());
        if collect {
            assert_eq!(
                got,
                coins,
                "stage {id}, missing {:?}",
                entry
                    .level
                    .coins()
                    .filter(|c| !data.purse.has_taken(id, *c))
                    .collect::<Vec<_>>()
            );
            assert!(data.secrets.contains(&id), "stage {id}: no page");
        }
        total += coins;
        taken += got;
        println!(
            "{id:02} {} | {how:?} | visits {visits} | {ticks} ticks | {got}/{coins} coins | page {}",
            stage.name,
            data.secrets.contains(&id)
        );
        if id == library.last_stage_id() {
            assert_eq!(*world.resource::<State<GameState>>().get(), GameState::Won);
            println!(
                "Won. {} clears, {} deaths, {taken}/{total} coins, {} pages",
                data.cleared.len(),
                data.deaths_total,
                data.secrets.len()
            );
        }
    }

    if collect {
        let campaign = save.as_ref().expect("completed campaign");
        check_saved_collection(&library, campaign);
        std::fs::create_dir_all("target/grey").expect("create replay folder");
        std::fs::write("target/grey/collection.json", campaign).expect("save collection");
    }
    if audit {
        let campaign = save.expect("finished campaign");
        let collected = check_pickups(&library, campaign.clone());
        std::fs::create_dir_all("target/grey").expect("create replay folder");
        std::fs::write("target/grey/clears.json", campaign).expect("save replay result");
        std::fs::write("target/grey/assisted.json", collected).expect("save pickup result");
    }
}

/// Let the dinner run without skipping it.
fn finish(run: &mut Run) {
    assert!(
        run.app.world().resource::<EpiloguePlaying>().0,
        "missing dinner"
    );
    for _ in 0..1200 {
        if *run.app.world().resource::<State<GameState>>().get() == GameState::Won {
            break;
        }
        common::tick(&mut run.app, 1);
    }
    assert!(!run.app.world().resource::<EpiloguePlaying>().0);
    println!("Dinner epilogue finished");
}

/// The second pass tests collection and reloading only. Moving to each pickup directly
/// cannot show that a safe route exists. Never write to the player's own save.
fn check_pickups(library: &LevelLibrary, mut save: String) -> String {
    use lynxwolf::cutscene::SecretSpot;
    use lynxwolf::physics::Position;
    use lynxwolf::shop::Coin;
    println!("Assisted pickup check (direct positioning)");
    let mut count = 0;
    for stage in library.stages() {
        let entry = &library.0[stage.index];
        let mut app = common::app_with_save(entry.file, Some(save));
        let world = app.world_mut();
        let targets: Vec<_> = world
            .query_filtered::<&Position, With<Coin>>()
            .iter(world)
            .map(|p| p.0)
            .collect();
        let page = world
            .query_filtered::<&Position, With<SecretSpot>>()
            .single(world)
            .expect("one page")
            .0;
        // A page can sit beside a coin. Pick it first and skip the scene before
        // checking the coins, otherwise the paused simulation misses nearby pickups.
        common::teleport_wolf(&mut app, page + Vec2::Y);
        common::tick(&mut app, 3);
        if app
            .world()
            .resource::<State<lynxwolf::flow::PlayPhase>>()
            .get()
            == &lynxwolf::flow::PlayPhase::Cutscene
        {
            keys::key(&mut app, KeyCode::Escape, true);
            common::tick(&mut app, 1);
            keys::key(&mut app, KeyCode::Escape, false);
            common::tick(&mut app, 2);
        }
        for at in targets {
            // The wolf is 18px high. Centering it on a 16px tile beside a ceiling
            // puts its head inside solid ground, so approach from just below instead.
            let tile = (at / lynxwolf::config::TILE_SIZE).floor().as_uvec2();
            let ceiling = entry
                .level
                .layout
                .is_floor(tile.x as usize, tile.y as usize + 1);
            let lift = if ceiling { -1.0 } else { 1.0 };
            common::teleport_wolf(&mut app, at + Vec2::Y * lift);
            common::tick(&mut app, 2);
        }
        save = app
            .world()
            .resource::<SaveStore>()
            .read()
            .expect("read save")
            .expect("saved pickups");
        let data = decode(&save).expect("valid save");
        let id = stage.id;
        let got = data.purse.count_taken(id, entry.level.coins());
        assert_eq!(
            got,
            entry.level.coins().count(),
            "stage {id} missing {:?}",
            entry
                .level
                .coins()
                .filter(|c| !data.purse.has_taken(id, *c))
                .collect::<Vec<_>>()
        );
        assert!(data.secrets.contains(&id), "stage {id}: missing page");
        count += got;
        println!(
            "{id:02} | {got} coins | {count} total | {} pages",
            data.secrets.len()
        );
    }
    check_saved_collection(library, &save);
    save
}

fn check_saved_collection(library: &LevelLibrary, save: &str) {
    let data = decode(save).expect("final save");
    assert_eq!(data.cleared.len(), library.stages().len());
    assert_eq!(data.secrets.len(), library.secret_stage_ids().len());
    for stage in library.stages() {
        let level = &library.0[stage.index].level;
        assert_eq!(
            data.purse.count_taken(stage.id, level.coins()),
            level.coins().count()
        );
    }
}

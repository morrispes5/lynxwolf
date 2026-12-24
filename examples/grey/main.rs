//! Play each stage in Grey from a fresh save, carrying progress through the campaign.
//! Run with `cargo run --example grey`. Only keyboard inputs drive the clears.
//! Add `-- --check-pickups` for a separate collision and persistence check after winning.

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
use keylog::{Run, read_keys};
use lynxwolf::flow::GameState;
use lynxwolf::level::LevelLibrary;
use lynxwolf::save::{Progress, SaveStore, decode};
use lynxwolf::settings::{Settings, WolfSkin};

fn main() {
    let library = LevelLibrary::load();
    let mut save = None;
    let mut total = 0;
    let mut taken = 0;
    for stage in library.stages() {
        let id = stage.id;
        let entry = &library.0[stage.index];
        let folder = if id <= 20 {
            "examples/grey/keys"
        } else {
            "tests/act_three/keys"
        };
        let path = format!("{folder}/stage_{id:02}.txt");
        let keys = read_keys(&std::fs::read_to_string(&path).expect("recorded route"));
        let mut run = Run::with_save(entry.file, id, save);
        let world = run.app.world();
        assert_eq!(world.resource::<Settings>().skin, WolfSkin::Grey);
        assert_eq!(world.resource::<Progress>().unlocked_stage, id);
        for held in keys {
            run.press(held);
            if run.over() {
                break;
            }
        }
        assert_eq!(run.deaths(), 0, "stage {id} tick {}", run.keys.len());
        let how = run
            .caught()
            .unwrap_or_else(|| panic!("stage {id}: no catch"));
        let ticks = run.keys.len();
        // Release the final movement key during the clear panel.
        run.press(keylog::Held::default());
        common::tick(&mut run.app, 149);
        let world = run.app.world();
        save = world.resource::<SaveStore>().read().expect("read save");
        let data = decode(save.as_deref().expect("saved clear")).expect("valid save");
        assert!(data.cleared.contains(&id));
        assert_eq!(data.records.best_runs[&id].deaths, 0, "stage {id}");
        assert_eq!(data.deaths_total, 0, "death after stage {id} catch");
        let coins = entry.level.coins().count();
        let got = data.purse.count_taken(id, entry.level.coins());
        total += coins;
        taken += got;
        println!(
            "{id:02} {} | {how:?} | {} ticks | {got}/{coins} coins | page {}",
            stage.name,
            ticks,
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

    if std::env::args().any(|arg| arg == "--check-pickups") {
        let campaign = save.expect("finished campaign");
        let collected = check_pickups(&library, campaign.clone());
        std::fs::create_dir_all("target/grey").expect("create replay folder");
        std::fs::write("target/grey/clears.json", campaign).expect("save replay result");
        std::fs::write("target/grey/assisted.json", collected).expect("save pickup result");
    }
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
    let data = decode(&save).expect("final save");
    assert_eq!(data.secrets.len(), library.secret_stage_ids().len());
    for stage in library.stages() {
        let level = &library.0[stage.index].level;
        assert_eq!(
            data.purse.count_taken(stage.id, level.coins()),
            level.coins().count()
        );
    }
    save
}

//! Grey routes that collect every pickup or avoid every coin using only movement and jump.
#[path = "common/collection.rs"]
mod collection;
#[allow(dead_code)]
#[path = "common/keylog.rs"]
mod keylog;
#[path = "common/keys.rs"]
mod keys;
#[allow(dead_code)]
#[path = "common/setup.rs"]
mod setup;

use lynxwolf::level::LevelLibrary;
use lynxwolf::save::{SaveData, SaveStore, decode, encode};

fn verify(id: u32) {
    let library = LevelLibrary::load();
    let stage = library
        .stages()
        .into_iter()
        .find(|stage| stage.id == id)
        .unwrap();
    let entry = &library.0[stage.index];
    // Isolate the level. The campaign example also checks unlocking from a fresh save.
    let start = encode(&SaveData {
        unlocked_stage: id,
        ..SaveData::default()
    })
    .unwrap();
    let (run, _, _) = collection::play(entry.file, id, Some(start), true);
    assert!(run.caught().is_some());
    let text = run
        .app
        .world()
        .resource::<SaveStore>()
        .read()
        .unwrap()
        .unwrap();
    let saved = decode(&text).unwrap();
    assert!(saved.secrets.contains(&id));
    assert_eq!(
        saved.purse.count_taken(id, entry.level.coins()),
        entry.level.coins().count()
    );
}

#[test]
fn fog_walk_from_spawn_to_the_costume_room() {
    verify(5);
}

#[test]
fn aurora_steps_before_the_rope() {
    verify(12);
}

#[test]
fn eclipse_before_the_rope() {
    verify(15);
}

#[test]
fn swing_hall_before_the_rope() {
    verify(17);
}

#[test]
fn first_light_before_the_rope() {
    verify(20);
}

#[test]
fn vegetarian_wolf_can_avoid_every_coin_in_sunken_belfry() {
    // A short hop across the crumbling floor passes below the coin at column 87.
    let mut run = keylog::Run::new("stage_18.ron", 18);
    for held in keylog::read_keys(
        "90r 9l 288. 106r 9l 3. 96r 9l 102. 8r 20rj 25r 20rj 25r
         9l 311. 8r 20rj 33r 20rj 34r 20rj 35r 9l 3. 6r 20rj 123r
         9l 202. 173r 9l 3. 59r 1rj 40r 20rj 40r 9l 79. 91r 9l 3. 120r",
    ) {
        run.press(held);
    }
    assert!(run.caught().is_some());
    assert_eq!(run.deaths(), 0);
    let text = run
        .app
        .world()
        .resource::<SaveStore>()
        .read()
        .unwrap()
        .unwrap();
    let saved = decode(&text).unwrap();
    assert!(saved.records.feats.avoided_coins);
    assert!(!saved.purse.taken.contains_key(&18));
}

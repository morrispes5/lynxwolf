//! Check the five pickup routes that the range-only search could not validate.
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

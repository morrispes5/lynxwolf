//! A save this build cannot read is not thrown away. It is copied aside before the game
//! starts fresh and writes over it, and a later build that can read the copy takes it back.
//!
//! It happens when an older build meets a newer save (a cached page, an older APK put back)
//! or when the stored text is damaged. Then the parts that make sense are used right away
//! (`salvage.rs`).

use bevy::log::warn;

use super::salvage::salvage;
use super::{SaveData, SaveStore, decode};

/// The save to start from.
pub(super) fn load(store: &SaveStore) -> SaveData {
    let main = match store.read() {
        Ok(None) => None,
        Ok(Some(text)) => match decode(&text) {
            Ok(data) => Some(data),
            Err(err) => {
                keep(store);
                let part = salvage(&text);
                let next = if part.is_some() {
                    "using the rest"
                } else {
                    "starting fresh"
                };
                warn!("save not readable, {next}: {err}");
                part
            }
        },
        Err(err) => {
            warn!("save could not be read, starting fresh: {err}");
            keep(store);
            None
        }
    };
    let main = main.unwrap_or_default();
    // Only ever a gain: what was played since the copy was made wins if it got further.
    match store.read_aside().and_then(|text| decode(&text).ok()) {
        Some(old) if far(&old) > far(&main) => {
            warn!("an earlier save can be read again and is taken back");
            old
        }
        _ => main,
    }
}

fn keep(store: &SaveStore) {
    if let Err(err) = store.set_aside() {
        warn!("the unreadable save could not be copied: {err}");
    }
}

/// How far a save got: stages cleared first, then what was found and earned on the way.
fn far(save: &SaveData) -> (usize, usize, u32) {
    let found = save.secrets.len() + save.coats.len() + save.purse.owned.len();
    (save.cleared.len(), found, save.purse.coins)
}

#[cfg(test)]
#[cfg(not(target_arch = "wasm32"))]
mod tests {
    use super::super::{SAVE_VERSION, encode};
    use super::*;

    /// A store in its own empty folder.
    fn store(name: &str) -> SaveStore {
        let dir =
            std::env::temp_dir().join(format!("lynxwolf-aside-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        SaveStore::File(dir.join("save.json"))
    }

    fn cleared(stages: &[u32]) -> SaveData {
        SaveData {
            cleared: stages.to_vec(),
            ..SaveData::default()
        }
    }

    #[test]
    fn a_newer_save_survives_a_visit_to_an_older_build() {
        let mut store = store("newer");
        let newer = encode(&cleared(&[1, 2, 3])).unwrap().replace(
            &format!("\"version\":{SAVE_VERSION}"),
            &format!("\"version\":{}", SAVE_VERSION + 1),
        );
        store.write(&newer).unwrap();
        assert_eq!(load(&store), SaveData::default(), "starts fresh");
        // The older build plays on and writes over the slot.
        store.write(&encode(&cleared(&[1])).unwrap()).unwrap();
        assert_eq!(store.read_aside(), Some(newer), "the copy is whole");
        assert_eq!(load(&store), cleared(&[1]), "still not readable here");
    }

    #[test]
    fn a_copy_that_can_be_read_again_comes_back_only_if_it_got_further() {
        let mut store = store("back");
        store.write(&encode(&cleared(&[1, 2, 3])).unwrap()).unwrap();
        store.set_aside().unwrap();
        store.write(&encode(&cleared(&[1])).unwrap()).unwrap();
        assert_eq!(load(&store), cleared(&[1, 2, 3]));
        let further = cleared(&[1, 2, 3, 4]);
        store.write(&encode(&further).unwrap()).unwrap();
        assert_eq!(load(&store), further);
    }

    #[test]
    fn a_damaged_save_keeps_what_can_be_read_and_the_whole_copy() {
        let mut store = store("damaged");
        let damaged = r#"{"version":11,"cleared":[1,2],"deaths_total":-1}"#;
        store.write(damaged).unwrap();
        assert_eq!(load(&store), cleared(&[1, 2]));
        assert_eq!(store.read_aside().as_deref(), Some(damaged));
    }

    #[test]
    fn a_file_that_is_not_text_is_kept_too() {
        let store = store("bytes");
        let SaveStore::File(path) = &store else {
            unreachable!()
        };
        std::fs::write(path, [0xff, 0xfe, 0x00]).unwrap();
        assert_eq!(load(&store), SaveData::default());
        let copy = std::fs::read(path.with_extension("json.unread")).unwrap();
        assert_eq!(copy, [0xff, 0xfe, 0x00]);
    }

    #[test]
    fn no_save_and_no_copy_is_a_new_game() {
        assert_eq!(load(&store("none")), SaveData::default());
        assert_eq!(load(&SaveStore::Memory(None)), SaveData::default());
    }
}

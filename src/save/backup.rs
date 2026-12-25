//! Portable save codes with bounded decompression and corruption detection.

use super::{SaveData, SaveError, SaveStore, decode, encode, flush::SaveState, from_save, to_save};
use crate::quests::data::QUESTS_PER_DAY;
use crate::run::feats::{BITES, CAMPAIGN, SAME_TRAP};
use crate::settings::{MAX_TOUCH_STEP, MAX_VOLUME};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use bevy::prelude::*;
use miniz_oxide::{deflate::compress_to_vec_zlib, inflate::decompress_to_vec_zlib_with_limit};

pub const MAX_CODE: usize = 128 * 1024;
const MAX_JSON: usize = 256 * 1024;
const PREFIX: &str = "LYNX1.";
pub const INVALID: &str = "INVALID OR DAMAGED BACKUP";

/// The checksum covers the packed bytes, including any trailing data. It is not a signature.
pub fn pack(data: &SaveData) -> Result<String, &'static str> {
    let json = encode(data).map_err(|_| INVALID)?;
    if json.len() > MAX_JSON {
        return Err("SAVE TOO LARGE");
    }
    let bytes = compress_to_vec_zlib(json.as_bytes(), 6);
    let digest = blake3::hash(&bytes);
    let mut code = format!("{PREFIX}{}.", &digest.to_hex()[..16]);
    URL_SAFE_NO_PAD.encode_string(bytes, &mut code);
    if code.len() > MAX_CODE {
        return Err("SAVE TOO LARGE");
    }
    Ok(code)
}

/// Accept line wrapping by notes apps. Never run the startup salvage/default path here.
pub fn unpack(text: &str, last: u32) -> Result<SaveData, &'static str> {
    if text.len() > MAX_CODE {
        return Err(INVALID);
    }
    let code: String = text.split_whitespace().collect();
    let (digest, payload) = code
        .strip_prefix(PREFIX)
        .and_then(|s| s.split_once('.'))
        .ok_or(INVALID)?;
    let bytes = URL_SAFE_NO_PAD.decode(payload).map_err(|_| INVALID)?;
    if digest != &blake3::hash(&bytes).to_hex()[..16] {
        return Err(INVALID);
    }
    let json = decompress_to_vec_zlib_with_limit(&bytes, MAX_JSON).map_err(|_| INVALID)?;
    let text = std::str::from_utf8(&json).map_err(|_| INVALID)?;
    let fields: serde_json::Value = serde_json::from_str(text).map_err(|_| INVALID)?;
    for key in [
        "version",
        "unlocked_stage",
        "cleared",
        "deaths_total",
        "deaths_per_stage",
    ] {
        if fields.get(key).is_none() {
            return Err(INVALID);
        }
    }
    let data = decode(text).map_err(|e| match e {
        SaveError::Version(_) => "UNSUPPORTED SAVE VERSION",
        _ => INVALID,
    })?;
    validate(&data, last)?;
    Ok(data)
}

fn validate(data: &SaveData, last: u32) -> Result<(), &'static str> {
    let stages = 1..=last;
    let mut ids = data
        .cleared
        .iter()
        .chain(&data.secrets)
        .chain(data.catches.keys())
        .chain(data.deaths_per_stage.keys())
        .chain(data.records.best_runs.keys())
        .chain(data.purse.taken.keys())
        .chain(&data.purse.paid_clears)
        .chain(&data.purse.paid_pages);
    let settings = &data.settings;
    let quests = &data.quests;
    let feats = &data.records.feats;
    let keys = &settings.keys;
    if !stages.contains(&data.unlocked_stage)
        || ids.any(|id| !stages.contains(id))
        || data.cleared.len() > last as usize
        || data.secrets.len() > last as usize
        || [&keys.left, &keys.right, &keys.jump]
            .iter()
            .any(|k| crate::settings::key_from_name(k).is_none())
        || settings.volume > MAX_VOLUME
        || settings.music > MAX_VOLUME
        || settings.touch.size > MAX_TOUCH_STEP
        || settings.touch.opacity > MAX_TOUCH_STEP
        || data.purse.clone().check() != data.purse
        || feats.perfect_through > CAMPAIGN
        || feats.bites > BITES
        || feats.most_deaths() > SAME_TRAP
        || quests.quests.len() > QUESTS_PER_DAY
        || [quests.day, quests.last_streak_day, quests.rewarded_day]
            .into_iter()
            .flatten()
            .any(|d| i32::try_from(d).is_err())
        || [&data.records.nickname, &data.records.player_name]
            .into_iter()
            .any(|name| !name.is_empty() && lynxwolf_api::rules::normalize_nickname(name).is_err())
    {
        return Err(INVALID);
    }
    Ok(())
}

#[derive(Resource)]
pub(crate) struct Previous(pub SaveStore);

/// Capture live progress even if the last automatic write failed.
pub(crate) fn snapshot(world: &World) -> SaveData {
    let mut data = to_save(
        world.resource(),
        world.resource(),
        world.resource(),
        world.resource(),
    );
    data.quests = world.resource::<crate::quests::QuestBook>().clone();
    data.purse = world.resource::<crate::shop::Purse>().clone();
    data
}

pub(crate) fn previous(world: &World, last: u32) -> Result<SaveData, &'static str> {
    let code = world
        .resource::<Previous>()
        .0
        .read()
        .map_err(|_| "CANNOT READ UNDO SAVE")?
        .ok_or("NO PREVIOUS RESTORE")?;
    unpack(&code, last)
}

/// Write the undo copy first. A failed disk or localStorage write must leave the live
/// resources alone, including the autosaver's last-written cache.
pub(crate) fn restore(world: &mut World, data: SaveData) -> Result<(), &'static str> {
    let last = world
        .resource::<crate::level::LevelLibrary>()
        .last_stage_id();
    validate(&data, last)?;
    let snapshot = snapshot(world);
    validate(&snapshot, last)?;
    let current = pack(&snapshot)?;
    let json = encode(&data).map_err(|_| INVALID)?;
    let old_undo = world
        .resource::<Previous>()
        .0
        .read()
        .map_err(|_| "CANNOT READ UNDO SAVE")?;
    world
        .resource_mut::<Previous>()
        .0
        .write(&current)
        .map_err(|_| "CANNOT KEEP THE CURRENT SAVE")?;
    if world.resource_mut::<SaveStore>().write(&json).is_err() {
        if let Some(old) = old_undo {
            world
                .resource_mut::<Previous>()
                .0
                .write(&old)
                .map_err(|_| "RESTORE FAILED. CHECK UNDO SAVE")?;
        }
        return Err("RESTORE FAILED. CHECK STORAGE");
    }
    let mut state = world.resource_mut::<SaveState>();
    state.last_written = Some(json);
    state.dirty = false;
    state.retry.finish();
    world.insert_resource(data.quests.clone());
    world.insert_resource(data.purse.clone());
    let (progress, counter, settings, records) = from_save(data);
    world.insert_resource(progress);
    world.insert_resource(counter);
    world.insert_resource(settings);
    world.insert_resource(records);
    world.insert_resource(crate::trophies::Known::default());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::LevelLibrary;
    use crate::save::{SAVE_VERSION, SavePlugin};

    fn save() -> SaveData {
        let mut data = SaveData {
            unlocked_stage: 17,
            cleared: (1..17).collect(),
            secrets: vec![1, 4, 8],
            deaths_total: 122,
            ..default()
        };
        data.purse.coins = 411;
        data.purse.taken.entry(17).or_default().insert((1, 13));
        data.records.player_name = "GREY7".into();
        data.records.feats.bites = 12;
        data.quests.streak = 7;
        data.settings.touch.swap = true;
        data
    }

    #[test]
    fn complete_code_with_line_wrap_and_older_version() {
        let data = save();
        let code = pack(&data).unwrap();
        let wrapped = format!("  {}\r\n{} ", &code[..42], &code[42..]);
        assert_eq!(unpack(&wrapped, 30).unwrap(), data);
        let mut older = data.clone();
        older.version -= 1;
        assert_eq!(unpack(&pack(&older).unwrap(), 30).unwrap(), data);
    }

    #[test]
    fn reject_truncation_corruption_invalid_values_and_future_versions() {
        let mut data = save();
        let code = pack(&data).unwrap();
        for bad in [
            "",
            "{}",
            &code[..code.len() - 1],
            &format!("{code}AAAA"),
            &"a".repeat(MAX_CODE + 1),
        ] {
            assert!(unpack(bad, 30).is_err());
        }
        let mut corrupt = code.clone();
        corrupt.replace_range(6..9, "zzz");
        assert!(unpack(&corrupt, 30).is_err());
        assert!(unpack(&code, 10).is_err());
        data.version = SAVE_VERSION + 1;
        assert_eq!(
            unpack(&pack(&data).unwrap(), 30),
            Err("UNSUPPORTED SAVE VERSION")
        );
        data.version = SAVE_VERSION;
        data.quests.last_streak_day = Some(i64::MAX);
        assert!(unpack(&pack(&data).unwrap(), 30).is_err());
        let bytes = compress_to_vec_zlib(&vec![0; MAX_JSON + 1], 6);
        let bomb = format!(
            "{PREFIX}{}.{}",
            &blake3::hash(&bytes).to_hex()[..16],
            URL_SAFE_NO_PAD.encode(bytes)
        );
        assert!(unpack(&bomb, 30).is_err());
    }

    fn open(store: SaveStore) -> App {
        let mut app = App::new();
        app.add_plugins(SavePlugin { store });
        app.insert_resource(LevelLibrary::load());
        app
    }

    #[test]
    fn restore_reopens_and_undo_swaps_every_resource() {
        let mut app = open(SaveStore::Memory(None));
        let world = app.world_mut();
        let before = snapshot(world);
        let data = save();
        restore(world, data.clone()).unwrap();
        assert_eq!(snapshot(world), data);
        assert_eq!(previous(world, 30).unwrap(), before);
        let reopened = open(world.resource::<SaveStore>().clone());
        assert_eq!(snapshot(reopened.world()), data);
        restore(world, previous(world, 30).unwrap()).unwrap();
        assert_eq!(snapshot(world), before);
        assert_eq!(previous(world, 30).unwrap(), data);
    }

    #[test]
    fn failing_either_write_keeps_live_progress_and_the_existing_undo() {
        let mut app = open(SaveStore::Memory(None));
        let world = app.world_mut();
        let before = snapshot(world);
        let blocked = SaveStore::File(std::path::PathBuf::from("Cargo.toml/not-a-folder"));
        world.insert_resource(Previous(blocked.clone()));
        assert!(restore(world, save()).is_err());
        assert_eq!(snapshot(world), before);
        assert_eq!(world.resource::<SaveStore>().read().unwrap(), None);
        let old = save();
        world.insert_resource(Previous(SaveStore::Memory(Some(pack(&old).unwrap()))));
        world.insert_resource(blocked);
        assert!(restore(world, save()).is_err());
        assert_eq!(snapshot(world), before);
        assert_eq!(previous(world, 30).unwrap(), old);
    }
}

//! Reads what can be read of a damaged save. One value that makes no sense must not cost the
//! player everything else; the whole text is kept aside as well (`aside.rs`).

use serde_json::{Map, Value};

use super::{SaveData, migrate};

/// The save without the values this build cannot read. `None` if the text is no save at all,
/// or one whose version cannot be told or is newer than this build.
pub(super) fn salvage(text: &str) -> Option<SaveData> {
    let whole: Value = serde_json::from_str(text).ok()?;
    // Serde would also take a list for a struct, field by field.
    let versioned = whole.as_object()?.contains_key("version");
    let kept = sift(whole, &|v| serde_json::from_value::<SaveData>(v).is_ok())?;
    if versioned && kept.get("version").is_none() {
        return None;
    }
    migrate(serde_json::from_value(kept).ok()?).ok()
}

/// `value` without the parts that keep `reads` from accepting it.
fn sift(value: Value, reads: &dyn Fn(Value) -> bool) -> Option<Value> {
    if reads(value.clone()) {
        return Some(value);
    }
    let rest = match value {
        Value::Object(fields) => Value::Object(
            fields
                .into_iter()
                .filter_map(|(name, part)| {
                    let alone = |v| reads(Value::Object(Map::from_iter([(name.clone(), v)])));
                    sift(part, &alone).map(|part| (name.clone(), part))
                })
                .collect(),
        ),
        Value::Array(items) => Value::Array(
            items
                .into_iter()
                .filter_map(|item| sift(item, &|v| reads(Value::Array(vec![v]))))
                .collect(),
        ),
        _ => return None,
    };
    reads(rest.clone()).then_some(rest)
}

#[cfg(test)]
mod tests {
    use super::super::SAVE_VERSION;
    use super::*;

    #[test]
    fn one_bad_value_costs_only_itself() {
        let save = salvage(
            r#"{"version":11,"unlocked_stage":9,"deaths_total":-1,"cleared":[1,2,"x",3],
                "deaths_per_stage":{"1":30,"two":4},
                "records":{"best_runs":{"1":{"deaths":2,"time_ms":9000},"2":{"deaths":1}}},
                "settings":{"volume":"loud","music":2},
                "purse":{"coins":192,"taken":{"1":[[3,4],[5]]},"owned":[{"Gear":"Cape"}]}}"#,
        )
        .unwrap();
        assert_eq!((save.unlocked_stage, save.deaths_total), (9, 0));
        assert_eq!(save.cleared, [1, 2, 3]);
        assert!(save.deaths_per_stage.iter().eq([(&1, &30)]));
        assert!(save.records.best_runs.keys().eq([&1]));
        assert_eq!(save.settings.music, 2);
        assert_eq!(save.settings.volume, SaveData::default().settings.volume);
        assert_eq!(save.purse.coins, 192);
        assert_eq!(save.purse.taken[&1].len(), 1);
        assert!(save.purse.owned.is_empty());
    }

    #[test]
    fn an_old_damaged_save_is_brought_up_to_date() {
        let save = salvage(r#"{"version":3,"settings":{"volume":3},"cleared":"all"}"#).unwrap();
        assert_eq!(save.version, SAVE_VERSION);
        assert_eq!(save.settings.music, 3, "as the step from version 3 does");
    }

    #[test]
    fn what_is_no_save_of_this_build_is_not_guessed_at() {
        let newer = format!(r#"{{"version":{},"cleared":"all"}}"#, SAVE_VERSION + 1);
        for text in [
            "",
            "{",
            "[]",
            "7",
            r#"{"version":"x","cleared":[1]}"#,
            &newer,
        ] {
            assert_eq!(salvage(text), None, "{text}");
        }
    }
}

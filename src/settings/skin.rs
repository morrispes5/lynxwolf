//! Which coat the wolf wears. The grey wolf is the default; the others come from the Wild
//! Trails pack (`assets/art/wild_trails/`). Since M17 each other coat has one skill and is
//! owned only once its totem is found (`crate::coats`). The hitbox and the colour rule (red
//! danger, amber help) stay the same in every coat.

use serde::{Deserialize, Deserializer, Serialize};

/// The wolf's coat. Stored by name in the save, added in save version 7.
#[derive(Serialize, Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "lowercase")]
pub enum WolfSkin {
    #[default]
    Grey,
    Bracken,
    Cinder,
    Glacier,
    Orchid,
    Dune,
    Tempest,
}

impl WolfSkin {
    /// Every coat, in the order the settings screen steps through them.
    pub const ALL: [WolfSkin; 7] = [
        WolfSkin::Grey,
        WolfSkin::Bracken,
        WolfSkin::Cinder,
        WolfSkin::Glacier,
        WolfSkin::Orchid,
        WolfSkin::Dune,
        WolfSkin::Tempest,
    ];

    /// What the settings screen shows.
    pub fn label(self) -> &'static str {
        match self {
            WolfSkin::Grey => "GREY",
            WolfSkin::Bracken => "BRACKEN",
            WolfSkin::Cinder => "CINDER",
            WolfSkin::Glacier => "GLACIER",
            WolfSkin::Orchid => "ORCHID",
            WolfSkin::Dune => "DUNE",
            WolfSkin::Tempest => "TEMPEST",
        }
    }

    /// The art sheet with this coat's frames. The grey wolf's frames are the base sheet.
    pub fn sheet(self) -> &'static str {
        match self {
            WolfSkin::Grey => "wolf",
            WolfSkin::Bracken => "bracken",
            WolfSkin::Cinder => "cinder",
            WolfSkin::Glacier => "glacier",
            WolfSkin::Orchid => "orchid",
            WolfSkin::Dune => "dune",
            WolfSkin::Tempest => "tempest",
        }
    }

    /// The coat one step left (-1) or right (1), wrapping around.
    pub fn step(self, dx: i32) -> WolfSkin {
        let len = Self::ALL.len() as i32;
        let at = Self::ALL.iter().position(|s| *s == self).unwrap_or(0) as i32;
        let next = (at + dx.signum()).rem_euclid(len);
        Self::ALL[next as usize]
    }
}

/// An unknown name (a hand-edited save, or a coat a newer version added) reads as the grey
/// wolf, so the rest of the save still loads.
impl<'de> Deserialize<'de> for WolfSkin {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let name = String::deserialize(deserializer)?;
        Ok(WolfSkin::ALL
            .into_iter()
            .find(|s| s.sheet() == name || (name == "grey" && *s == WolfSkin::Grey))
            .unwrap_or_default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stepping_wraps_both_ways() {
        assert_eq!(WolfSkin::Grey.step(1), WolfSkin::Bracken);
        assert_eq!(WolfSkin::Grey.step(-1), WolfSkin::Tempest);
        assert_eq!(WolfSkin::Tempest.step(1), WolfSkin::Grey);
        assert_eq!(WolfSkin::Dune.step(0), WolfSkin::Dune);
    }

    #[test]
    fn names_are_stable_in_the_save() {
        let json = serde_json::to_string(&WolfSkin::Glacier).unwrap();
        assert_eq!(json, "\"glacier\"");
        let back: WolfSkin = serde_json::from_str("\"tempest\"").unwrap();
        assert_eq!(back, WolfSkin::Tempest);
    }

    #[test]
    fn labels_use_the_font() {
        for skin in WolfSkin::ALL {
            assert!(skin.label().chars().all(|c| c.is_ascii_uppercase()));
        }
    }
}

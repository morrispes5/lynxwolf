//! A coat's totem in the level file (M17, ROADMAP 12). The gameplay side lives in
//! `crate::coats::totem`.

use serde::Deserialize;

use super::data::Level;
use super::secret::check_spot;
use crate::coats::Skill;
use crate::settings::WolfSkin;

/// `coat: Some((at: (col, row), coat: "glacier", needs: Some(HighJump)))` in a level file.
#[derive(Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct TotemDef {
    /// Tile (column, row from top) the totem stands in.
    pub at: (usize, usize),
    /// The coat it gives, by its art name (`WolfSkin::sheet`).
    pub coat: WolfSkin,
    /// The skill the totem is out of reach without, as the COATS screen tells the player.
    /// Tests check both that it is in reach with that skill and out of reach in grey.
    #[serde(default)]
    pub needs: Option<Skill>,
}

/// The totem stands in open air like a page, never on the page itself, and gives a real
/// coat whose skill is not the one it needs.
pub fn check_totem(level: &Level) -> Result<(), String> {
    let Some(totem) = &level.data.coat else {
        return Ok(());
    };
    check_spot(level, totem.at, "coat totem")?;
    if totem.coat == WolfSkin::Grey {
        return Err("a coat totem cannot give the grey wolf, which every player has".into());
    }
    if level.data.secret.as_ref().is_some_and(|s| s.at == totem.at) {
        return Err(format!(
            "coat totem at {:?} is on the secret page",
            totem.at
        ));
    }
    if totem.needs.is_some() && totem.needs == totem.coat.skill() {
        return Err("a coat totem cannot need its own coat's skill".into());
    }
    Ok(())
}

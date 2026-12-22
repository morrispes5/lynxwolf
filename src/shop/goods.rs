//! What the shop sells. A good only changes how the wolf looks or what the title plays:
//! nothing here may touch movement, traps or the clock.

use serde::{Deserialize, Serialize};

use crate::audio::music::song;
use crate::level::data::Music;

/// Something the wolf wears.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Gear {
    Scarf,
    BellCollar,
    StrawHat,
    FlowerCrown,
    NightCap,
    Goggles,
    WitchHat,
    Crown,
}

/// What the wolf leaves behind it while it runs.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Trail {
    Leaves,
    Bubbles,
    Snow,
    Sparks,
    Stars,
}

/// One thing on a shelf.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Good {
    Gear(Gear),
    Trail(Trail),
    /// A song for the title screen and the menus.
    Song(Music),
}

impl Gear {
    pub const ALL: [Gear; 8] = [
        Gear::Scarf,
        Gear::BellCollar,
        Gear::StrawHat,
        Gear::FlowerCrown,
        Gear::NightCap,
        Gear::Goggles,
        Gear::WitchHat,
        Gear::Crown,
    ];
}

impl Trail {
    pub const ALL: [Trail; 5] = [
        Trail::Leaves,
        Trail::Bubbles,
        Trail::Snow,
        Trail::Sparks,
        Trail::Stars,
    ];
}

/// What a song costs, whichever it is.
const SONG_PRICE: u32 = 20;

impl Good {
    /// Everything on sale, shelf by shelf. The main theme is not here: everyone has it.
    pub fn all() -> impl Iterator<Item = Good> {
        let gear = Gear::ALL.into_iter().map(Good::Gear);
        let trails = Trail::ALL.into_iter().map(Good::Trail);
        let songs = Music::ALL
            .into_iter()
            .filter(|m| *m != Music::Moonrise)
            .map(Good::Song);
        gear.chain(trails).chain(songs)
    }

    /// The name on the shelf, in the bitmap font.
    pub fn name(self) -> &'static str {
        match self {
            Good::Gear(Gear::Scarf) => "WOOL SCARF",
            Good::Gear(Gear::BellCollar) => "BELL COLLAR",
            Good::Gear(Gear::StrawHat) => "STRAW HAT",
            Good::Gear(Gear::FlowerCrown) => "FLOWER CROWN",
            Good::Gear(Gear::NightCap) => "NIGHTCAP",
            Good::Gear(Gear::Goggles) => "GOGGLES",
            Good::Gear(Gear::WitchHat) => "WITCH HAT",
            Good::Gear(Gear::Crown) => "SHEEP KING'S CROWN",
            Good::Trail(Trail::Leaves) => "LEAVES",
            Good::Trail(Trail::Bubbles) => "BUBBLES",
            Good::Trail(Trail::Snow) => "SNOW",
            Good::Trail(Trail::Sparks) => "SPARKS",
            Good::Trail(Trail::Stars) => "STARS",
            Good::Song(music) => song(music).title,
        }
    }

    /// Price in coins.
    pub fn price(self) -> u32 {
        match self {
            Good::Gear(Gear::Scarf) => 15,
            Good::Gear(Gear::BellCollar) => 20,
            Good::Gear(Gear::StrawHat) => 30,
            Good::Gear(Gear::FlowerCrown) => 40,
            Good::Gear(Gear::NightCap) => 40,
            Good::Gear(Gear::Goggles) => 50,
            Good::Gear(Gear::WitchHat) => 75,
            Good::Gear(Gear::Crown) => 150,
            Good::Trail(Trail::Leaves) => 25,
            Good::Trail(Trail::Bubbles) => 30,
            Good::Trail(Trail::Snow) => 40,
            Good::Trail(Trail::Sparks) => 50,
            Good::Trail(Trail::Stars) => 80,
            Good::Song(_) => SONG_PRICE,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::font::has_glyph;

    #[test]
    fn every_good_has_a_name_the_font_can_draw_and_a_price() {
        let goods: Vec<Good> = Good::all().collect();
        assert_eq!(goods.len(), 8 + 5 + 11);
        for good in &goods {
            assert!(good.price() > 0, "{good:?}");
            assert!(good.name().chars().all(has_glyph), "{good:?}");
            assert!(good.name().len() <= 20, "{good:?} is too long for its row");
        }
        let names: std::collections::BTreeSet<&str> = goods.iter().map(|g| g.name()).collect();
        assert_eq!(names.len(), goods.len(), "two goods share a name");
    }

    #[test]
    fn the_main_theme_is_not_for_sale() {
        assert!(!Good::all().any(|g| g == Good::Song(Music::Moonrise)));
    }
}

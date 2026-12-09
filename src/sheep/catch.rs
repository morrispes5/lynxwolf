//! How the sheep was caught (ROADMAP 6.2). A stage can be cleared more than one way; the
//! clear panel names the way and the save remembers which ways each stage has seen.

use serde::{Deserialize, Serialize};

/// One way to catch the sheep.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum CatchMethod {
    /// The wolf ran into a Runner.
    Cornered,
    /// The wolf landed on a wolf in sheep's skin.
    Stomped,
    /// A cage fell on the sheep.
    Caged,
    /// The wolf caught a Runner while a bell was pulling it.
    Lured,
    /// A crate fell on the sheep. It is unhurt, only shamed.
    Crushed,
}

impl CatchMethod {
    /// Every method, in the order the stage select lists them.
    pub const ALL: [CatchMethod; 5] = [
        CatchMethod::Cornered,
        CatchMethod::Stomped,
        CatchMethod::Caged,
        CatchMethod::Lured,
        CatchMethod::Crushed,
    ];

    /// The clear panel's headline.
    pub fn headline(self) -> &'static str {
        match self {
            CatchMethod::Cornered => "CAUGHT!",
            CatchMethod::Stomped => "STOMPED!",
            CatchMethod::Caged => "CAGED!",
            CatchMethod::Lured => "LURED!",
            CatchMethod::Crushed => "CRUSHED!",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headlines_differ_and_are_short() {
        let mut seen = std::collections::HashSet::new();
        for method in CatchMethod::ALL {
            assert!(seen.insert(method.headline()));
            // Size-3 text is 18 px a glyph; 9 glyphs fit the 480 px screen with margin.
            assert!(method.headline().len() <= 9, "{method:?}");
        }
    }
}

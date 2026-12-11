//! How visible a trap's warning is, how it grows after deaths, and what a death resets.

use serde::Deserialize;

/// How visible the warning for a trap is.
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Telegraph {
    /// Fully hidden.
    None,
    /// Only visible if you look for it.
    #[default]
    Subtle,
    /// Obvious, at least after one death.
    Clear,
}

impl Telegraph {
    /// One step more visible. Used after the wolf dies to the same trap twice.
    pub fn upgraded(self) -> Telegraph {
        match self {
            Telegraph::None => Telegraph::Subtle,
            Telegraph::Subtle | Telegraph::Clear => Telegraph::Clear,
        }
    }
}

/// Deaths on the same trap after which its telegraph gets stronger (`GAME_DESIGN.md` 7.3).
pub const TELEGRAPH_UPGRADE_DEATHS: u32 = 2;

/// The telegraph to show, given how often this trap has killed the wolf.
pub fn effective_telegraph(base: Telegraph, deaths_caused: u32) -> Telegraph {
    if deaths_caused >= TELEGRAPH_UPGRADE_DEATHS {
        base.upgraded()
    } else {
        base
    }
}

/// What happens to a trap when the wolf dies.
#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ResetRule {
    /// Back to its starting state, so the trick can be learned and tried again.
    #[default]
    OnDeath,
    /// Stays as it is (for example, a bridge that stays broken).
    Never,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn telegraph_upgrades_after_two_deaths() {
        assert_eq!(effective_telegraph(Telegraph::Subtle, 1), Telegraph::Subtle);
        assert_eq!(effective_telegraph(Telegraph::Subtle, 2), Telegraph::Clear);
        assert_eq!(effective_telegraph(Telegraph::None, 5), Telegraph::Subtle);
        assert_eq!(effective_telegraph(Telegraph::Clear, 9), Telegraph::Clear);
    }
}

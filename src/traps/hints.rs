//! The one-line hints shown when the same trap keeps killing the wolf (ROADMAP 5.2). They
//! name the trap's telegraph, so a stuck player learns what to look for; the telegraph
//! upgrade after two deaths (`kinds::effective_telegraph`) makes that clue easier to see.

use super::kinds::TrapKind;

/// A hint shows on this many deaths by one trap, and again on every multiple of it.
pub const HINT_EVERY: u32 = 3;

/// The hint for the wolf in sheep's skin, both the trap and the stage's disguised sheep.
pub const BITE_HINT: &str = "TEETH? LAND ON ITS HEAD";

/// Whether a trap that has now killed the wolf `deaths` times should show its hint.
pub fn hint_due(deaths: u32) -> bool {
    deaths > 0 && deaths.is_multiple_of(HINT_EVERY)
}

/// The hint for a trap kind. Only glyphs the bitmap font has (a test checks this).
pub fn hint_for(kind: &TrapKind) -> &'static str {
    match kind {
        TrapKind::FakeGround { .. } => "DARK TURF CRUMBLES. DON'T STAND STILL",
        TrapKind::HiddenSpike { .. } => "SHADOW UNDER THE GRASS? JUMP IT",
        TrapKind::FallingCrate { .. } => "LISTEN FOR THE ROPE, THEN DASH",
        TrapKind::TrollPlatform { .. } => "THE LOG TURNS EARLY. JUMP OFF FIRST",
        TrapKind::FlameJet { .. } => "SHIMMER MEANS FIRE. WAIT, THEN GO",
        TrapKind::FogInverter { .. } => "RED FOG: LEFT IS RIGHT FOR A BIT",
        TrapKind::CeilingFangs { .. } => "WATCH FOR THE DRIP",
        TrapKind::BounceBale { .. } => "THE BALE THROWS HIGH. LOOK UP FIRST",
        TrapKind::GhostBlocks { .. } => "FLICKER MEANS GONE. KEEP MOVING",
        TrapKind::WindGust { .. } => "LEAVES BLOW FIRST. WAIT IT OUT",
        TrapKind::FakeCheckpoint {} => "RED FLAGS DON'T SAVE. ONLY AMBER",
        TrapKind::IronGate { .. } => "WAIT FOR THE SHAKE, THEN RUN",
        TrapKind::DecoySheep { .. } => "THAT SHEEP IS A DOLL. LOOK CLOSER",
        TrapKind::WolfInSheepSkin { .. } => BITE_HINT,
        TrapKind::Pendulum { .. } => "GO RIGHT BEHIND THE LOG, NOT UNDER IT",
        TrapKind::MudTide { .. } => "BUBBLES MEAN THE BOG RISES. GET UP",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::signs::check_words;

    #[test]
    fn hints_come_on_every_third_death() {
        let due: Vec<u32> = (0..10).filter(|&d| hint_due(d)).collect();
        assert_eq!(due, [3, 6, 9]);
    }

    #[test]
    fn every_hint_is_drawable_and_short() {
        let kinds = [
            "FakeGround()",
            "HiddenSpike()",
            "FallingCrate()",
            "TrollPlatform()",
            "FlameJet()",
            "FogInverter()",
            "CeilingFangs()",
            "BounceBale()",
            "GhostBlocks()",
            "WindGust()",
            "FakeCheckpoint()",
            "IronGate()",
            "DecoySheep()",
            "WolfInSheepSkin()",
            "Pendulum()",
            "MudTide()",
        ];
        for text in kinds {
            let kind: TrapKind = ron::from_str(text).unwrap();
            let hint = hint_for(&kind);
            assert!(check_words(hint).is_ok(), "{}: {hint}", kind.id());
        }
    }
}

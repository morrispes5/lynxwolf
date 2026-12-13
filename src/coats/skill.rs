//! What each coat does (M17, ROADMAP section 12). The numbers are tuning knobs: the point
//! of each is the line in [`Skill::effect`], and the tests pin the reach that the stages'
//! totems depend on.

use serde::Deserialize;

use crate::player::tuning::MovementTuning;
use crate::settings::WolfSkin;

/// Jump speed with High Jump, in px/s (the grey wolf's is 230). Rises about 55 px, so a
/// 3-tile (48 px) ledge is in reach and a 4-tile one is not.
pub const HIGH_JUMP_VELOCITY: f32 = 262.0;
/// Speed of Double Jump's second jump, in px/s. Weaker than the first, so the two together
/// reach about 4.7 tiles: a 4-tile ledge, not a 5-tile one.
pub const AIR_JUMP_VELOCITY: f32 = 200.0;

/// One coat's skill. The grey wolf has none.
#[derive(Deserialize, Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Skill {
    /// Glacier: a higher jump.
    HighJump,
    /// Tempest: one more jump in the air.
    DoubleJump,
    /// Cinder: flame jets do not burn.
    FireHide,
    /// Orchid: every trap warns as if it were Clear.
    ClearSight,
    /// Bracken: dark turf does not crumble.
    LightStep,
    /// Dune: wind gusts do not push.
    Steady,
}

impl Skill {
    /// The skill's name, in the bitmap font.
    pub fn name(self) -> &'static str {
        match self {
            Skill::HighJump => "HIGH JUMP",
            Skill::DoubleJump => "DOUBLE JUMP",
            Skill::FireHide => "FIRE HIDE",
            Skill::ClearSight => "CLEAR SIGHT",
            Skill::LightStep => "LIGHT STEP",
            Skill::Steady => "STEADY",
        }
    }

    /// What it does, in one short line of the bitmap font.
    pub fn effect(self) -> &'static str {
        match self {
            Skill::HighJump => "JUMPS ONE TILE HIGHER",
            Skill::DoubleJump => "JUMP AGAIN IN THE AIR",
            Skill::FireHide => "FLAME JETS DO NOT BURN",
            Skill::ClearSight => "EVERY TRAP SHOWS ITS WARNING",
            Skill::LightStep => "DARK TURF DOES NOT CRUMBLE",
            Skill::Steady => "WIND DOES NOT PUSH YOU",
        }
    }

    /// The coat that carries this skill.
    pub fn coat(self) -> WolfSkin {
        match self {
            Skill::HighJump => WolfSkin::Glacier,
            Skill::DoubleJump => WolfSkin::Tempest,
            Skill::FireHide => WolfSkin::Cinder,
            Skill::ClearSight => WolfSkin::Orchid,
            Skill::LightStep => WolfSkin::Bracken,
            Skill::Steady => WolfSkin::Dune,
        }
    }

    /// The wolf's movement with this skill. Only the jumping skills change it.
    pub fn tune(self, base: MovementTuning) -> MovementTuning {
        match self {
            Skill::HighJump => MovementTuning {
                jump_velocity: HIGH_JUMP_VELOCITY,
                ..base
            },
            Skill::DoubleJump => MovementTuning {
                air_jumps: 1,
                air_jump_velocity: AIR_JUMP_VELOCITY,
                ..base
            },
            _ => base,
        }
    }
}

impl WolfSkin {
    /// The coat's skill; the grey wolf has none.
    pub fn skill(self) -> Option<Skill> {
        match self {
            WolfSkin::Grey => None,
            WolfSkin::Glacier => Some(Skill::HighJump),
            WolfSkin::Tempest => Some(Skill::DoubleJump),
            WolfSkin::Cinder => Some(Skill::FireHide),
            WolfSkin::Orchid => Some(Skill::ClearSight),
            WolfSkin::Bracken => Some(Skill::LightStep),
            WolfSkin::Dune => Some(Skill::Steady),
        }
    }
}

/// Movement for an optional skill: the grey wolf moves as `base`.
pub fn tuned(skill: Option<Skill>, base: MovementTuning) -> MovementTuning {
    skill.map_or(base, |s| s.tune(base))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::TILE_SIZE;
    use crate::physics::PhysicsConfig;

    /// Highest rise of one jump at `v` px/s, in px.
    fn rise(v: f32) -> f32 {
        v * v / (2.0 * PhysicsConfig::default().gravity)
    }

    #[test]
    fn every_coat_but_grey_has_its_own_skill() {
        let skills: Vec<Skill> = WolfSkin::ALL.iter().filter_map(|c| c.skill()).collect();
        assert_eq!(skills.len(), WolfSkin::ALL.len() - 1);
        for skill in &skills {
            assert_eq!(skill.coat().skill(), Some(*skill));
            // The COATS screen and the toast are one line wide.
            assert!(skill.effect().len() <= 30, "{}", skill.effect());
        }
    }

    #[test]
    fn the_reach_the_totems_depend_on() {
        let base = MovementTuning::default();
        let grey = rise(base.jump_velocity);
        let high = rise(tuned(Some(Skill::HighJump), base).jump_velocity);
        let double = grey + rise(tuned(Some(Skill::DoubleJump), base).air_jump_velocity);
        let tile = TILE_SIZE;
        assert!(
            grey < 3.0 * tile,
            "grey must not reach a 3-tile ledge: {grey}"
        );
        assert!(
            high > 3.0 * tile + 4.0 && high < 4.0 * tile,
            "high jump: {high}"
        );
        assert!(
            double > 4.0 * tile + 4.0 && double < 5.0 * tile,
            "double: {double}"
        );
        assert_eq!(tuned(None, base).jump_velocity, base.jump_velocity);
        assert_eq!(tuned(Some(Skill::Steady), base).air_jumps, 0);
    }
}

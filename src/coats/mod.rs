//! `CoatsPlugin` (M17): coats with skills, won by finding their totems in the stages.
//!
//! A new save owns only the grey wolf. Each other coat is owned once its totem is found
//! (`totem.rs`), and the worn coat's skill ([`ActiveSkill`]) is read by the systems it
//! changes: the jump (`player`), flame jets, dark turf, wind and telegraphs (`traps`).
//! A run in any coat but grey never becomes a best run, so the board stays grey-only
//! (`run.rs`).

use bevy::prelude::*;

use crate::physics::PhysicsSet;
use crate::run::StageRun;
use crate::save::Progress;
use crate::settings::{Settings, WolfSkin};

mod skill;
pub mod totem;

pub use skill::{AIR_JUMP_VELOCITY, HIGH_JUMP_VELOCITY, Skill, tuned};
pub use totem::{CoatFound, TOTEM_HALF, spawn_totem};

/// Where [`ActiveSkill`] is set each frame (`PreUpdate`). Systems that copy the skill
/// elsewhere run after it.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SkillSet;

/// The skill of the coat worn now, or `None` in the grey wolf.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ActiveSkill(pub Option<Skill>);

/// Registers the coat rules: only owned coats are worn, the worn coat's skill, totems.
pub struct CoatsPlugin;

impl Plugin for CoatsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ActiveSkill>()
            .add_message::<CoatFound>()
            .add_systems(
                PreUpdate,
                (keep_owned_coat, share_skill).chain().in_set(SkillSet),
            )
            .add_systems(
                FixedUpdate,
                (
                    totem::find_totem.in_set(PhysicsSet::Interact),
                    mark_coat_run.in_set(PhysicsSet::Control),
                ),
            )
            .add_systems(Update, totem::record_coat);
    }
}

/// A coat that is not owned (an old save, or a hand-edited one) goes back to grey.
fn keep_owned_coat(progress: Option<Res<Progress>>, settings: Option<ResMut<Settings>>) {
    let (Some(progress), Some(mut settings)) = (progress, settings) else {
        return;
    };
    if !progress.owns(settings.skin) {
        settings.skin = WolfSkin::Grey;
    }
}

fn share_skill(settings: Option<Res<Settings>>, mut active: ResMut<ActiveSkill>) {
    let skill = settings.and_then(|s| s.skin.skill());
    active.set_if_neq(ActiveSkill(skill));
}

/// Any tick of the attempt in a coat with a skill keeps it off the board.
fn mark_coat_run(active: Res<ActiveSkill>, run: Option<ResMut<StageRun>>) {
    if let Some(mut run) = run
        && active.0.is_some()
        && !run.finished
        && !run.coat_worn
    {
        run.coat_worn = true;
    }
}

/// The next owned coat `dx` steps from `current` (-1 left, 1 right), wrapping. With only
/// the grey wolf owned it stays grey.
pub fn step_owned(current: WolfSkin, dx: i32, progress: &Progress) -> WolfSkin {
    let mut coat = current;
    for _ in 0..WolfSkin::ALL.len() {
        coat = coat.step(dx);
        if progress.owns(coat) {
            return coat;
        }
    }
    WolfSkin::Grey
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stepping_skips_coats_not_owned() {
        let mut progress = Progress::default();
        assert_eq!(step_owned(WolfSkin::Grey, 1, &progress), WolfSkin::Grey);
        progress.coats.insert(WolfSkin::Glacier);
        progress.coats.insert(WolfSkin::Tempest);
        assert_eq!(step_owned(WolfSkin::Grey, 1, &progress), WolfSkin::Glacier);
        assert_eq!(
            step_owned(WolfSkin::Glacier, 1, &progress),
            WolfSkin::Tempest
        );
        assert_eq!(step_owned(WolfSkin::Tempest, 1, &progress), WolfSkin::Grey);
        assert_eq!(step_owned(WolfSkin::Grey, -1, &progress), WolfSkin::Tempest);
    }
}

//! Sounds the audio plugin hears for itself, from public messages and components, so
//! gameplay code does not have to ask for them.

use std::collections::HashMap;

use bevy::prelude::*;

use super::{Cue, Sfx};
use crate::death::PlayerDied;
use crate::level::checkpoint::Checkpoint;
use crate::sheep::ai::RunnerState;
use crate::sheep::{SheepBrain, StageCleared};
use crate::traps::Trap;
use crate::traps::behaviors::{FakeGround, HiddenSpike};
use crate::traps::classic::{FakeGroundPhase, SpikePhase};
use crate::traps::kinds::TrapKind;
use crate::traps::mech::Mech;
use crate::traps::timeline::Phase;

/// The sound of a trap moving from `before` to `after`, if that step makes one.
///
/// Every trap state is expressed as a [`Phase`]: crumbling turf holds (`Warning`) and falls
/// (`Active`); a hidden spike rises (`Active`) and stays up (`Holding`). Steps back to
/// `Idle` are resets after a death and stay quiet. Cycling traps (flames, ghost blocks,
/// wind) are not here: a sound every few seconds from every one on screen would be noise,
/// and their warnings are visual (`docs/GAME_DESIGN.md` 7).
pub fn trap_cue(kind: &TrapKind, before: Phase, after: Phase) -> Option<Cue> {
    if before == after {
        return None;
    }
    use Phase::*;
    let cue = match (kind, after) {
        (TrapKind::FakeGround { .. }, Warning) => Cue::Creak,
        (TrapKind::FakeGround { .. }, Active) => Cue::Crumble,
        (TrapKind::HiddenSpike { .. }, Active) => Cue::Spike,
        (TrapKind::FallingCrate { .. } | TrapKind::IronGate { .. }, Warning) => Cue::Creak,
        (TrapKind::CeilingFangs { .. }, Warning) => Cue::Drop,
        (
            TrapKind::FallingCrate { .. }
            | TrapKind::IronGate { .. }
            | TrapKind::CeilingFangs { .. },
            Holding,
        ) => Cue::Slam,
        (TrapKind::DecoySheep { .. }, Spent) => Cue::Bleat,
        (TrapKind::WolfInSheepSkin { .. }, Active) => Cue::Growl,
        // Knocked out by a stomp.
        (TrapKind::WolfInSheepSkin { .. }, Spent) => Cue::Bounce,
        // The fake flag sounds exactly like a real one. That is the joke.
        (TrapKind::FakeCheckpoint {}, Active) => Cue::Checkpoint,
        (TrapKind::FogInverter { .. }, Active) => Cue::Whoosh,
        _ => return None,
    };
    Some(cue)
}

/// A trap's state as a [`Phase`], whichever component holds it.
fn trap_phase(
    mech: Option<&Mech>,
    ground: Option<&FakeGround>,
    spike: Option<&HiddenSpike>,
) -> Phase {
    if let Some(ground) = ground {
        return match ground.0 {
            FakeGroundPhase::Intact => Phase::Idle,
            FakeGroundPhase::Holding(_) => Phase::Warning,
            FakeGroundPhase::Fallen(_) => Phase::Active,
        };
    }
    if let Some(spike) = spike {
        return match spike.0 {
            SpikePhase::Hidden => Phase::Idle,
            SpikePhase::Rising(_) => Phase::Active,
            SpikePhase::Up => Phase::Holding,
        };
    }
    mech.map_or(Phase::Idle, |m| m.drop.phase)
}

type TrapState<'a> = (
    Entity,
    &'a Trap,
    Option<&'a Mech>,
    Option<&'a FakeGround>,
    Option<&'a HiddenSpike>,
);

/// Compares every trap with the state it had last frame. The map is rebuilt each frame, so
/// despawned traps drop out and a freshly spawned one starts quiet.
pub fn on_traps(
    traps: Query<TrapState<'_>>,
    mut heard: Local<HashMap<Entity, Phase>>,
    mut sfx: MessageWriter<Sfx>,
) {
    let mut now = HashMap::with_capacity(heard.len());
    for (entity, trap, mech, ground, spike) in &traps {
        let phase = trap_phase(mech, ground, spike);
        if let Some(&before) = heard.get(&entity)
            && let Some(cue) = trap_cue(&trap.kind, before, phase)
        {
            sfx.write(Sfx(cue));
        }
        now.insert(entity, phase);
    }
    *heard = now;
}

/// The sheep bleats when it bolts: from grazing, or after walking back to tease the wolf.
pub fn on_sheep(
    sheep: Query<(Entity, &SheepBrain)>,
    mut was_running: Local<HashMap<Entity, bool>>,
    mut sfx: MessageWriter<Sfx>,
) {
    let mut now = HashMap::with_capacity(was_running.len());
    for (entity, brain) in &sheep {
        let running = matches!(brain.0, RunnerState::Fleeing(_) | RunnerState::Cornered(_));
        if running && was_running.get(&entity) == Some(&false) {
            sfx.write(Sfx(Cue::Bleat));
        }
        now.insert(entity, running);
    }
    *was_running = now;
}

pub fn on_death(mut deaths: MessageReader<PlayerDied>, mut sfx: MessageWriter<Sfx>) {
    if deaths.read().count() > 0 {
        sfx.write(Sfx(Cue::Death));
    }
}

pub fn on_clear(mut cleared: MessageReader<StageCleared>, mut sfx: MessageWriter<Sfx>) {
    if cleared.read().count() > 0 {
        sfx.write(Sfx(Cue::Clear));
    }
}

/// A flag just reached. A freshly loaded stage spawns its flags unreached, so they stay quiet.
pub fn on_checkpoint(checkpoints: Query<Ref<Checkpoint>>, mut sfx: MessageWriter<Sfx>) {
    let reached = checkpoints
        .iter()
        .any(|c| c.reached && c.is_changed() && !c.is_added());
    if reached {
        sfx.write(Sfx(Cue::Checkpoint));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kind(ron: &str) -> TrapKind {
        ron::from_str(ron).unwrap()
    }

    #[test]
    fn traps_sound_on_the_way_in_and_stay_quiet_on_reset() {
        let crate_ = kind("FallingCrate()");
        assert_eq!(
            trap_cue(&crate_, Phase::Idle, Phase::Warning),
            Some(Cue::Creak)
        );
        assert_eq!(
            trap_cue(&crate_, Phase::Active, Phase::Holding),
            Some(Cue::Slam)
        );
        assert_eq!(trap_cue(&crate_, Phase::Holding, Phase::Idle), None);
        assert_eq!(trap_cue(&crate_, Phase::Warning, Phase::Warning), None);
    }

    #[test]
    fn the_fake_flag_sounds_like_a_real_one() {
        let flag = kind("FakeCheckpoint()");
        assert_eq!(
            trap_cue(&flag, Phase::Idle, Phase::Active),
            Some(Cue::Checkpoint)
        );
    }

    #[test]
    fn cycling_traps_are_silent() {
        let jet = kind("FlameJet()");
        assert_eq!(trap_cue(&jet, Phase::Idle, Phase::Active), None);
    }
}

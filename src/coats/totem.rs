//! Coat totems (M17): a carved post somewhere in a stage. Touching one wins its coat for
//! good. A coat already owned leaves its totem faded, like a page found before.

use bevy::prelude::*;

use crate::audio::{Cue, Sfx};
use crate::config::palette;
use crate::level::{ActiveStage, StageEntity};
use crate::physics::aabb::Aabb;
use crate::physics::{Body, Position};
use crate::player::Player;
use crate::save::Progress;
use crate::settings::WolfSkin;

/// The totem's box: what the wolf has to touch.
pub const TOTEM_HALF: Vec2 = Vec2::new(6.0, 8.0);
/// Totems stand with the objects, in front of the ground.
const TOTEM_Z: f32 = 0.6;

/// A coat's totem, waiting to be found. It goes away once it is.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub struct CoatTotem {
    pub coat: WolfSkin,
}

/// Sent when the wolf finds a coat's totem.
#[derive(Message, Clone, Copy, Debug, PartialEq, Eq)]
pub struct CoatFound {
    pub coat: WolfSkin,
    /// False on dev levels: the coat is shown but not kept.
    pub counted: bool,
}

/// The totem's art key, `totems/<coat>`.
pub fn totem_key(coat: WolfSkin) -> String {
    format!("totems/{}", coat.sheet())
}

/// Spawns `coat`'s totem standing in the tile whose center is `at`.
pub fn spawn_totem(commands: &mut Commands, at: Vec2, coat: WolfSkin) {
    commands.spawn((
        Name::new("Coat totem"),
        StageEntity,
        CoatTotem { coat },
        Position(at),
        Sprite::from_color(palette::AMBER, TOTEM_HALF * 2.0),
        Transform::from_translation(at.extend(TOTEM_Z)),
    ));
}

/// True when the totem's coat is already owned on a counted stage. A dev level's totem
/// always gives its coat again, for testing.
pub fn owned(coat: WolfSkin, stage: &ActiveStage, progress: Option<&Progress>) -> bool {
    stage.counted && progress.is_some_and(|p| p.owns(coat))
}

pub(super) fn find_totem(
    mut commands: Commands,
    wolves: Query<(&Position, &Body), With<Player>>,
    totems: Query<(Entity, &Position, &CoatTotem)>,
    (stage, progress): (Res<ActiveStage>, Option<Res<Progress>>),
    mut found: MessageWriter<CoatFound>,
    mut sfx: MessageWriter<Sfx>,
) {
    let Some(wolf) = wolves.iter().next().map(|(p, b)| Aabb::new(p.0, b.half)) else {
        return;
    };
    for (entity, pos, totem) in &totems {
        if owned(totem.coat, &stage, progress.as_deref()) {
            continue;
        }
        if wolf.overlaps(&Aabb::new(pos.0, TOTEM_HALF)) {
            commands.entity(entity).despawn();
            found.write(CoatFound {
                coat: totem.coat,
                counted: stage.counted,
            });
            sfx.write(Sfx(Cue::Secret));
        }
    }
}

/// Keeps a found coat in the save.
pub(super) fn record_coat(mut found: MessageReader<CoatFound>, progress: Option<ResMut<Progress>>) {
    let Some(mut progress) = progress else {
        return;
    };
    for coat in found.read().filter(|c| c.counted) {
        progress.coats.insert(coat.coat);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_coat_but_grey_has_totem_art() {
        for coat in WolfSkin::ALL.into_iter().filter(|c| *c != WolfSkin::Grey) {
            let sprite = crate::art::sprite(&totem_key(coat))
                .unwrap_or_else(|| panic!("no art for {coat:?}"));
            assert_eq!((sprite.width, sprite.height), (12, 18));
        }
    }

    #[test]
    fn only_a_counted_stage_keeps_an_owned_totem_faded() {
        let mut progress = Progress::default();
        progress.coats.insert(WolfSkin::Glacier);
        let stage = |counted| ActiveStage {
            counted,
            ..default()
        };
        assert!(owned(WolfSkin::Glacier, &stage(true), Some(&progress)));
        assert!(!owned(WolfSkin::Tempest, &stage(true), Some(&progress)));
        assert!(!owned(WolfSkin::Glacier, &stage(false), Some(&progress)));
    }
}

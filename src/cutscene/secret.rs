//! A stage's secret spot (ROADMAP 6.4): a scrapbook page somewhere off the main path.
//! Reaching it plays the stage's scene and marks the secret found.

use bevy::prelude::*;

use super::PlayCutscene;
use crate::audio::{Cue, Sfx};
use crate::config::palette;
use crate::level::{ActiveStage, StageEntity};
use crate::physics::aabb::Aabb;
use crate::physics::{Body, Position};
use crate::player::Player;

/// The page's box: what the wolf has to touch.
pub const PAGE_HALF: Vec2 = Vec2::new(6.0, 7.5);
/// Pages sit with the objects, in front of the ground.
const PAGE_Z: f32 = 0.6;

/// The page, waiting to be found. It goes away once it is.
#[derive(Component, Clone, Debug)]
pub struct SecretSpot {
    /// The scene it plays (a file name in `assets/cutscenes/` without `.ron`).
    pub scene: String,
}

/// Sent when the wolf finds a stage's secret. Names the stage, like `StageCleared`.
#[derive(Message, Clone, Debug, PartialEq, Eq)]
pub struct SecretFound {
    pub stage: u32,
    /// False for dev levels, whose secrets are not saved.
    pub counted: bool,
}

/// Spawns the page at `at` (the center of its tile).
pub fn spawn_secret(commands: &mut Commands, at: Vec2, scene: &str) {
    commands.spawn((
        Name::new("Secret page"),
        StageEntity,
        SecretSpot {
            scene: scene.to_owned(),
        },
        Position(at),
        Sprite::from_color(palette::SHEEP_WHITE, PAGE_HALF * 2.0),
        Transform::from_translation(at.extend(PAGE_Z)),
    ));
}

pub(super) fn find_secret(
    mut commands: Commands,
    wolves: Query<(&Position, &Body), With<Player>>,
    spots: Query<(Entity, &Position, &SecretSpot)>,
    stage: Res<ActiveStage>,
    mut found: MessageWriter<SecretFound>,
    mut scenes: MessageWriter<PlayCutscene>,
    mut sfx: MessageWriter<Sfx>,
) {
    let Some(wolf) = wolves.iter().next().map(|(p, b)| Aabb::new(p.0, b.half)) else {
        return;
    };
    for (entity, pos, spot) in &spots {
        if wolf.overlaps(&Aabb::new(pos.0, PAGE_HALF)) {
            commands.entity(entity).despawn();
            found.write(SecretFound {
                stage: stage.id,
                counted: stage.counted,
            });
            scenes.write(PlayCutscene(spot.scene.clone()));
            sfx.write(Sfx(Cue::Secret));
        }
    }
}

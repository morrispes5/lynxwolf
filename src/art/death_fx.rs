//! The wolf's death, drawn: a short squash where it died. The physics respawns the wolf at
//! its checkpoint in the same tick, so the squash is a separate sprite left behind at the
//! wolf's last drawn place, and play is never slowed down.

use bevy::prelude::*;

use super::Art;
use super::effects::{Strip, one_shot};
use crate::death::PlayerDied;
use crate::physics::Position;
use crate::player::{Facing, Player};

pub const DIE: Strip = Strip {
    frames: &["wolf/die_0", "wolf/die_1", "wolf/die_2"],
    frame_s: 0.08,
};

/// Where the wolf was at the end of the last frame, and which way it faced. A death
/// moves it to the checkpoint first, so this is the last place it was seen alive.
#[derive(Component, Clone, Copy, Debug, Default)]
pub(super) struct LastPose {
    pub at: Vec3,
    pub facing_left: bool,
}

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, (watch_wolf, squash_on_death).chain())
        .add_systems(PostUpdate, remember_pose);
}

fn watch_wolf(mut commands: Commands, wolves: Query<Entity, Added<Player>>) {
    for entity in &wolves {
        commands.entity(entity).insert(LastPose::default());
    }
}

fn squash_on_death(
    mut commands: Commands,
    art: Res<Art>,
    mut deaths: MessageReader<PlayerDied>,
    wolves: Query<&LastPose, With<Player>>,
) {
    if deaths.read().count() == 0 {
        return;
    }
    for pose in &wolves {
        // A pose still at the origin was never drawn (a death on the first frame).
        if pose.at == Vec3::ZERO {
            continue;
        }
        if let Some(squash) = one_shot(&art, DIE, pose.at, pose.facing_left) {
            commands.spawn(squash);
        }
    }
}

fn remember_pose(mut wolves: Query<(&Position, &Transform, &Facing, &mut LastPose), With<Player>>) {
    for (position, transform, facing, mut pose) in &mut wolves {
        pose.at = position.0.extend(transform.translation.z);
        pose.facing_left = *facing == Facing::Left;
    }
}

//! Screen shake on heavy deaths (`docs/GAME_DESIGN.md` 5): 3 px for 0.2 s, off when the
//! player turns it off in the settings.

use bevy::prelude::*;

use super::CameraFocus;
use crate::config::{VIEW_HEIGHT, VIEW_WIDTH};
use crate::death::{DeathCause, PlayerDied};
use crate::settings::Settings;
use crate::traps::Trap;
use crate::traps::kinds::TrapKind;

/// Largest shake offset, in px.
pub const SHAKE_PX: f32 = 3.0;
/// How long a shake lasts, in seconds.
pub const SHAKE_S: f32 = 0.2;

/// Seconds of shake left.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq)]
pub struct Shake(pub f32);

/// True for a death that should shake the screen: something that drops or slams onto the
/// wolf (crate, fangs, gate), or any trap that started outside the view, so the player
/// feels a hit they could not see coming.
pub fn shakes(kind: &TrapKind, trap_home: Vec2, view_center: Vec2) -> bool {
    let heavy = matches!(
        kind,
        TrapKind::FallingCrate { .. } | TrapKind::CeilingFangs { .. } | TrapKind::IronGate { .. }
    );
    let half_view = Vec2::new(VIEW_WIDTH, VIEW_HEIGHT) / 2.0;
    let off_screen = (trap_home - view_center).abs().cmpgt(half_view).any();
    heavy || off_screen
}

/// Camera offset with `left_s` of shake to go: a fixed jitter pattern that shrinks to
/// nothing, in whole pixels so the art stays crisp.
pub fn shake_offset(left_s: f32) -> Vec2 {
    if left_s <= 0.0 {
        return Vec2::ZERO;
    }
    const PATTERN: [Vec2; 6] = [
        Vec2::new(1.0, 0.0),
        Vec2::new(-1.0, 1.0),
        Vec2::new(0.0, -1.0),
        Vec2::new(1.0, 1.0),
        Vec2::new(-1.0, -1.0),
        Vec2::new(0.0, 1.0),
    ];
    let step = ((SHAKE_S - left_s).max(0.0) * 60.0) as usize % PATTERN.len();
    let size = (SHAKE_PX * (left_s / SHAKE_S).min(1.0)).round();
    PATTERN[step] * size
}

/// Starts a shake on a heavy death, if the player wants shakes.
pub(super) fn start_shake(
    mut deaths: MessageReader<PlayerDied>,
    settings: Option<Res<Settings>>,
    traps: Query<&Trap>,
    cameras: Query<&CameraFocus>,
    mut shake: ResMut<Shake>,
) {
    let wanted = settings.is_none_or(|s| s.shake);
    let view_center = cameras.iter().next().map_or(Vec2::ZERO, |f| f.0);
    for death in deaths.read() {
        let DeathCause::Trap(entity) = death.cause else {
            continue;
        };
        if let Ok(trap) = traps.get(entity)
            && wanted
            && shakes(&trap.kind, trap.home, view_center)
        {
            shake.0 = SHAKE_S;
        }
    }
}

/// Counts the shake down. Game time, so a pause freezes it.
pub(super) fn tick_shake(time: Res<Time>, mut shake: ResMut<Shake>) {
    if shake.0 > 0.0 {
        shake.0 = (shake.0 - time.delta_secs()).max(0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shake_fades_out_in_whole_pixels() {
        assert_eq!(shake_offset(0.0), Vec2::ZERO);
        let first = shake_offset(SHAKE_S);
        assert_eq!(first.abs().max_element(), SHAKE_PX);
        for i in 0..=12 {
            let o = shake_offset(SHAKE_S - i as f32 / 60.0);
            assert_eq!(o, o.round());
            assert!(o.abs().max_element() <= SHAKE_PX);
        }
    }

    #[test]
    fn only_heavy_or_unseen_traps_shake() {
        let spike: TrapKind = ron::from_str("HiddenSpike()").unwrap();
        let crate_: TrapKind = ron::from_str("FallingCrate()").unwrap();
        assert!(shakes(&crate_, Vec2::ZERO, Vec2::ZERO));
        assert!(!shakes(&spike, Vec2::new(10.0, 0.0), Vec2::ZERO));
        assert!(shakes(&spike, Vec2::new(VIEW_WIDTH, 0.0), Vec2::ZERO));
    }
}

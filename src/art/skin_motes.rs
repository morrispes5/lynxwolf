//! A burst of the coat's own motes when the wolf lights a checkpoint, over the base
//! sparkle (`effects.rs`). The grey wolf has only the sparkle.

use bevy::prelude::*;

use super::Art;
use super::effects::{Strip, one_shot};
use crate::level::checkpoint::Checkpoint;
use crate::settings::{Settings, WolfSkin};

/// Seconds per mote frame (the pack's README: 90 ms).
const MOTE_FRAME_S: f32 = 0.09;
/// Where the motes burst, from the flag's center: above its cloth.
const BURST_AT: Vec3 = Vec3::new(0.0, 22.0, 3.0);

/// The coat's mote strip, played once.
pub fn mote_strip(skin: WolfSkin) -> Option<Strip> {
    let frames: &'static [&'static str] = match skin {
        WolfSkin::Grey => return None,
        WolfSkin::Bracken => &[
            "bracken_motes/mote_0",
            "bracken_motes/mote_1",
            "bracken_motes/mote_2",
            "bracken_motes/mote_3",
            "bracken_motes/mote_4",
            "bracken_motes/mote_5",
        ],
        WolfSkin::Cinder => &[
            "cinder_motes/mote_0",
            "cinder_motes/mote_1",
            "cinder_motes/mote_2",
            "cinder_motes/mote_3",
            "cinder_motes/mote_4",
            "cinder_motes/mote_5",
        ],
        WolfSkin::Glacier => &[
            "glacier_motes/mote_0",
            "glacier_motes/mote_1",
            "glacier_motes/mote_2",
            "glacier_motes/mote_3",
            "glacier_motes/mote_4",
            "glacier_motes/mote_5",
        ],
        WolfSkin::Orchid => &[
            "orchid_motes/mote_0",
            "orchid_motes/mote_1",
            "orchid_motes/mote_2",
            "orchid_motes/mote_3",
            "orchid_motes/mote_4",
            "orchid_motes/mote_5",
        ],
        WolfSkin::Dune => &[
            "dune_motes/mote_0",
            "dune_motes/mote_1",
            "dune_motes/mote_2",
            "dune_motes/mote_3",
            "dune_motes/mote_4",
            "dune_motes/mote_5",
        ],
        WolfSkin::Tempest => &[
            "tempest_motes/mote_0",
            "tempest_motes/mote_1",
            "tempest_motes/mote_2",
            "tempest_motes/mote_3",
            "tempest_motes/mote_4",
            "tempest_motes/mote_5",
        ],
    };
    Some(Strip {
        frames,
        frame_s: MOTE_FRAME_S,
    })
}

pub(super) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        burst_on_checkpoint.run_if(resource_exists::<Settings>),
    );
}

fn burst_on_checkpoint(
    mut commands: Commands,
    art: Res<Art>,
    settings: Res<Settings>,
    flags: Query<(Entity, &Checkpoint), Changed<Checkpoint>>,
) {
    let Some(strip) = mote_strip(settings.skin) else {
        return;
    };
    for (entity, flag) in &flags {
        if flag.reached
            && let Some(burst) = one_shot(&art, strip, BURST_AT, false)
        {
            commands.entity(entity).with_child(burst);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art::skins::{MOTE_FRAMES, mote_key};

    #[test]
    fn each_coat_strip_is_its_motes_in_order() {
        assert!(mote_strip(WolfSkin::Grey).is_none());
        for skin in WolfSkin::ALL.into_iter().filter(|s| *s != WolfSkin::Grey) {
            let strip = mote_strip(skin).unwrap();
            assert_eq!(strip.frames.len(), MOTE_FRAMES);
            for (i, frame) in strip.frames.iter().enumerate() {
                assert_eq!(Some((*frame).to_owned()), mote_key(skin, i));
            }
        }
    }
}

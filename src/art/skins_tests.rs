//! Every coat has its art and its colours.

use super::*;
use crate::art::sprite;

#[test]
fn every_coat_has_every_frame_at_the_wolf_size() {
    for skin in WolfSkin::ALL {
        for (base, coat) in swaps(skin) {
            let base_sprite = sprite(&base).unwrap_or_else(|| panic!("{base} missing"));
            let coat_sprite = sprite(&coat).unwrap_or_else(|| panic!("{coat} missing"));
            assert_eq!(
                (coat_sprite.width, coat_sprite.height),
                (base_sprite.width, base_sprite.height),
                "{coat} must match {base}, or the wolf jumps on a coat change"
            );
        }
    }
}

#[test]
fn the_grey_wolf_swaps_nothing() {
    for (base, coat) in swaps(WolfSkin::Grey) {
        assert_eq!(base, coat);
    }
    assert!(scene_key(WolfSkin::Grey, "sky").is_none());
    assert!(mote_key(WolfSkin::Grey, 0).is_none());
}

#[test]
fn every_coat_has_a_scene_and_motes() {
    for skin in WolfSkin::ALL.into_iter().filter(|s| *s != WolfSkin::Grey) {
        for layer in SCENE_LAYERS {
            let key = scene_key(skin, layer).unwrap();
            let s = sprite(&key).unwrap_or_else(|| panic!("{key} missing"));
            assert_eq!((s.width, s.height), (160, 80), "{key}");
        }
        for i in 0..MOTE_FRAMES {
            let key = mote_key(skin, i).unwrap();
            assert!(sprite(&key).is_some(), "{key} missing");
        }
        assert_eq!(mote_key(skin, MOTE_FRAMES), mote_key(skin, 0), "motes loop");
    }
}

/// Coats may be warm (the player always knows where the wolf is), but none may use the
/// danger red itself, or the wolf would look like a trap. "Near" is a small distance in
/// 8-bit RGB: rust and orange coats stay clear of it.
#[test]
fn no_coat_wears_danger_red() {
    let red = crate::config::palette::DANGER_RED.to_srgba();
    let red = [red.red, red.green, red.blue].map(|c| c * 255.0);
    for skin in WolfSkin::ALL {
        for (_, coat) in swaps(skin) {
            let s = sprite(&coat).unwrap();
            for px in s.rgba.chunks(4).filter(|px| px[3] > 0) {
                let d: f32 = (0..3)
                    .map(|i| (f32::from(px[i]) - red[i]).powi(2))
                    .sum::<f32>()
                    .sqrt();
                assert!(d > 48.0, "{coat} has a pixel {px:?} near the danger red");
            }
        }
    }
}

#[test]
fn every_preview_is_a_coat_frame_that_is_never_repointed() {
    for skin in WolfSkin::ALL {
        let key = preview_key(skin);
        assert!(sprite(&key).is_some(), "{key} missing");
        assert!(
            swaps(WolfSkin::Grey)
                .iter()
                .chain(swaps(skin).iter())
                .all(|(base, _)| *base != key),
            "{key} is re-pointed by a coat change"
        );
    }
}

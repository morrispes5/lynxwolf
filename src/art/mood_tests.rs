//! Danger red and help amber stay readable on every mood.

use super::*;

const DANGER_RED: [u8; 3] = [214, 38, 61];
const AMBER: [u8; 3] = [255, 176, 0];

fn linear(c: u8) -> f32 {
    let c = c as f32 / 255.0;
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Relative luminance (WCAG), optionally after a deuteranopia simulation (Machado
/// et al. 2009, severity 1, applied to linear RGB).
fn luminance(rgb: [u8; 3], deuteranopia: bool) -> f32 {
    let [r, g, b] = rgb.map(linear);
    let [r, g, b] = if deuteranopia {
        [
            0.367_322 * r + 0.860_646 * g - 0.227_968 * b,
            0.280_085 * r + 0.672_501 * g + 0.047_413 * b,
            -0.011_820 * r + 0.042_940 * g + 0.968_881 * b,
        ]
        .map(|c| c.clamp(0.0, 1.0))
    } else {
        [r, g, b]
    };
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn contrast(a: [u8; 3], b: [u8; 3], deuteranopia: bool) -> f32 {
    let (la, lb) = (luminance(a, deuteranopia), luminance(b, deuteranopia));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// Every color a trap can be seen against: both sky ends, each tree row, and the fog
/// over the far row.
fn backgrounds(mood: Mood) -> Vec<[u8; 3]> {
    let c = mood_colors(mood);
    let rgb = |l: [u8; 4]| [l[0], l[1], l[2]];
    let [far, fog, mid, near] = c.layers;
    let a = fog[3] as f32 / 255.0;
    let fogged = [0, 1, 2].map(|i| (far[i] as f32 * (1.0 - a) + fog[i] as f32 * a) as u8);
    vec![
        c.sky_top,
        c.sky_horizon,
        rgb(far),
        fogged,
        rgb(mid),
        rgb(near),
    ]
}

/// The lowest contrast of `color` against any background of `mood`.
fn worst(mood: Mood, color: [u8; 3], deuteranopia: bool) -> f32 {
    backgrounds(mood)
        .into_iter()
        .map(|bg| contrast(color, bg, deuteranopia))
        .fold(f32::MAX, f32::min)
}

#[test]
fn danger_and_help_stay_as_readable_as_on_the_original_night() {
    let mut too_low = Vec::new();
    for deuteranopia in [false, true] {
        for (name, color) in [("danger red", DANGER_RED), ("help amber", AMBER)] {
            // A little under the original, so a mood may be as dark or as pale as it
            // needs while staying in the same range.
            let floor = worst(Mood::Night, color, deuteranopia) * 0.9;
            for mood in Mood::ALL {
                let got = worst(mood, color, deuteranopia);
                if got < floor {
                    too_low.push(format!(
                        "{name} on {mood:?} (deuteranopia {deuteranopia}): {got:.2} < {floor:.2}"
                    ));
                }
            }
        }
    }
    assert!(too_low.is_empty(), "{}", too_low.join("\n"));
}

#[test]
fn danger_and_help_never_look_alike_to_red_green_color_blindness() {
    assert!(contrast(DANGER_RED, AMBER, true) > 2.0);
}

#[test]
fn no_mood_is_red_or_amber() {
    for mood in Mood::ALL {
        for [r, g, b] in backgrounds(mood) {
            let warm = r as i32 - b as i32 > 24 && r as i32 - g as i32 > 24;
            assert!(!warm, "{mood:?} has a warm color {r},{g},{b}");
        }
    }
}

#[test]
fn the_moons_are_round_and_have_patches() {
    for mood in Mood::ALL {
        let Some(moon) = mood_colors(mood).moon else {
            continue;
        };
        let px = moon_pixels(&moon);
        let size = moon.radius * 2;
        assert_eq!(px.len(), (size * size * 4) as usize);
        assert_eq!(px[3], 0, "{mood:?}: the corner is clear");
        let dark = px
            .chunks(4)
            .filter(|p| p[3] == 255 && p[0] < moon.color[0])
            .count();
        assert!(dark > 0, "{mood:?}: no patches");
    }
}

#[test]
fn the_win_screen_text_reads_on_the_dawn() {
    use crate::art::mood_extras::{DAWN_HORIZON, DAWN_TOP};
    // The win screen's colors: help amber, sheep white and wolf grey.
    for text in [AMBER, [242, 242, 242], [158, 163, 173]] {
        for sky in [DAWN_TOP, DAWN_HORIZON] {
            let c = contrast(text, sky, false);
            assert!(c >= 3.0, "{text:?} on {sky:?}: {c:.2}");
        }
    }
}

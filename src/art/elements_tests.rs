//! Fire and fog repeat without a seam, and the drawn warning is not fainter than the plain one.

use super::*;
use crate::art::sprite;

#[test]
fn flames_and_fog_have_no_seam() {
    // The next frame is the same picture moved (4 px up, or 8 px to the left), so what
    // leaves on one side comes in on the other.
    for (keys, (dx, dy)) in [(FLAME, (0, 4)), (SHIMMER, (0, 4)), (FOG, (8, 0))] {
        let frames = keys.map(|k| sprite(k).unwrap());
        for (i, now) in frames.iter().enumerate() {
            let next = &frames[(i + 1) % 4];
            let (w, h) = (now.width, now.height);
            let all = (0..h).flat_map(|y| (0..w).map(move |x| (x, y)));
            let moved =
                all.filter(|&(x, y)| next.pixel(x, y) == now.pixel((x + dx) % w, (y + dy) % h));
            let share = moved.count() as f32 / (w * h) as f32;
            assert!(share > 0.8, "{} jumps: {share}", keys[i]);
        }
    }
}

#[test]
fn the_drawn_warning_is_not_fainter_than_the_plain_column() {
    // The headless game's column (`traps::cycles::flame_look`): 0.4 on Clear, 0.18 on
    // Subtle, over every pixel. The shimmer has holes and is stronger where it is drawn.
    for key in SHIMMER {
        let image = sprite(key).unwrap();
        let drawn = image.rgba.chunks(4).filter(|p| p[3] > 0).count();
        let share = drawn as f32 / (image.width * image.height) as f32;
        assert!(share * WARN_CLEAR >= 0.4, "{key}: {share}");
        assert!(share * WARN_SUBTLE >= 0.18, "{key}: {share}");
    }
}

#[test]
fn fog_covers_its_whole_tile() {
    for key in FOG {
        let fog = sprite(key).unwrap();
        assert!(fog.rgba.chunks(4).all(|p| p[3] == 255), "{key} has a hole");
    }
}

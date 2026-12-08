//! Where the touch controls sit on the screen. Pure functions of the window size, so the
//! layout is tested without a window.
//!
//! "Screen space" is the whole window measured in game pixels (one game pixel is as big as
//! a pixel of the 480x270 play area on screen), with the origin at the window's center and
//! y up. The play area is the rectangle of half size 240 x 135 around the origin, so a
//! point in screen space is also a point relative to the gameplay camera.

use bevy::prelude::*;

use crate::config::{VIEW_HEIGHT, VIEW_WIDTH};

/// CSS pixels per millimetre. Browsers define a CSS pixel as 1/96 inch, and phones size
/// their CSS pixel close to that, so sizes in mm come out roughly right on any phone.
const CSS_PX_PER_MM: f32 = 96.0 / 25.4;

/// The window in game pixels, and how to turn a touch position into screen space.
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct ScreenSpace {
    /// Half the window size, in game px.
    pub half: Vec2,
    /// Logical (CSS) px per game px.
    pub logical_per_px: f32,
}

impl Default for ScreenSpace {
    /// A window exactly the size of the play area, at 1x. Headless tests use this.
    fn default() -> Self {
        Self {
            half: Vec2::new(VIEW_WIDTH, VIEW_HEIGHT) / 2.0,
            logical_per_px: 1.0,
        }
    }
}

impl ScreenSpace {
    /// The screen space of a window `physical` pixels big, drawn at `scale` physical px per
    /// game px, with `scale_factor` physical px per logical px.
    pub fn new(physical: UVec2, scale: u32, scale_factor: f32) -> Self {
        let scale = scale.max(1) as f32;
        Self {
            half: physical.as_vec2() / scale / 2.0,
            logical_per_px: scale / scale_factor.max(0.1),
        }
    }

    /// A window position (logical px from the top left, as touches report it) in screen space.
    pub fn to_screen(&self, logical: Vec2) -> Vec2 {
        let p = logical / self.logical_per_px;
        Vec2::new(p.x - self.half.x, self.half.y - p.y)
    }

    /// The inverse of [`Self::to_screen`] (tests use it to aim a touch).
    pub fn to_logical(&self, screen: Vec2) -> Vec2 {
        Vec2::new(screen.x + self.half.x, self.half.y - screen.y) * self.logical_per_px
    }

    /// Game px per millimetre on the glass.
    pub fn px_per_mm(&self) -> f32 {
        CSS_PX_PER_MM / self.logical_per_px
    }

    /// Taller than wide: a phone held upright.
    pub fn is_portrait(&self) -> bool {
        self.half.y > self.half.x
    }
}

/// Player choices for the controls (settings, M7).
#[derive(Resource, Clone, Copy, Debug, PartialEq)]
pub struct TouchOptions {
    /// Size multiplier: 0.8 small, 1.0 medium, 1.25 large.
    pub size: f32,
    /// Opacity of the controls where they cover the play area.
    pub opacity: f32,
    /// Stick on the right, jump on the left.
    pub swap: bool,
}

impl Default for TouchOptions {
    fn default() -> Self {
        Self {
            size: 1.0,
            opacity: 0.35,
            swap: false,
        }
    }
}

/// A round button.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Circle {
    pub center: Vec2,
    pub radius: f32,
}

impl Circle {
    pub fn contains(&self, point: Vec2) -> bool {
        point.distance_squared(self.center) <= self.radius * self.radius
    }
}

/// Where every control is, in screen space.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TouchLayout {
    /// The stick's radius: how far the knob travels.
    pub stick_radius: f32,
    /// Where the stick is drawn while no thumb is on it, as a hint.
    pub stick_rest: Vec2,
    /// Touches with x on this side of the line start the stick: `x * side < line * side`.
    pub stick_line: f32,
    /// -1 when the stick is on the left (default), 1 when sides are swapped.
    pub stick_side: f32,
    pub jump: Circle,
    pub pause: Circle,
    /// True when the jump button overlaps the play area (no side bars wide enough).
    pub over_play: bool,
    /// Opacity to draw the controls with.
    pub alpha: f32,
}

/// Stick radius in mm at size 1 (ROADMAP 3.1).
const STICK_MM: f32 = 14.0;
/// Jump button diameter as a share of the screen's short side (ROADMAP 3.1).
const JUMP_SHARE: f32 = 0.18;
const PAUSE_MM: f32 = 4.5;
const MARGIN_MM: f32 = 3.0;
/// The stick zone: this share of the screen width, from the stick's edge.
const STICK_ZONE: f32 = 0.45;
/// Opacity of the controls when they sit in the side bars, off the play area.
const BAR_ALPHA: f32 = 0.8;

impl TouchLayout {
    /// Lays the controls out on `space` with the player's `options`.
    pub fn new(space: &ScreenSpace, options: &TouchOptions) -> Self {
        let mm = space.px_per_mm();
        let size = options.size.clamp(0.5, 2.0);
        let half = space.half;
        let margin = (MARGIN_MM * mm).round();
        let stick_radius = (STICK_MM * mm * size).round().max(8.0);
        let short = half.x.min(half.y) * 2.0;
        let jump_radius = (short * JUMP_SHARE / 2.0 * size).round().max(8.0);
        let pause_radius = (PAUSE_MM * mm * size).round().max(6.0);

        // Stick on the left by default; swapping mirrors the stick and the jump button.
        let stick_side = if options.swap { 1.0 } else { -1.0 };
        let jump_side = -stick_side;
        let jump = Circle {
            center: Vec2::new(
                jump_side * (half.x - margin - jump_radius),
                -half.y + margin + jump_radius,
            )
            .round(),
            radius: jump_radius,
        };
        // The pause button stays top right, where the keyboard hint used to be.
        let pause = Circle {
            center: Vec2::new(
                half.x - margin - pause_radius,
                half.y - margin - pause_radius,
            )
            .round(),
            radius: pause_radius,
        };
        let stick_rest = Vec2::new(
            stick_side * (half.x - margin - stick_radius),
            -half.y + margin + stick_radius,
        )
        .round();
        // The zone runs from the stick's screen edge inward.
        let stick_line = stick_side * (half.x - 2.0 * half.x * STICK_ZONE);

        // Only the jump button is fixed. The stick floats under the thumb, so it covers the
        // play area wherever the player puts it, bars or not.
        let over_play = jump.center.x.abs() - jump.radius < VIEW_WIDTH / 2.0;
        let alpha = if over_play {
            options.opacity.clamp(0.1, 1.0)
        } else {
            BAR_ALPHA.max(options.opacity)
        };
        Self {
            stick_radius,
            stick_rest,
            stick_line,
            stick_side,
            jump,
            pause,
            over_play,
            alpha,
        }
    }

    /// True when a touch at `point` should start the stick.
    pub fn in_stick_zone(&self, point: Vec2) -> bool {
        point.x * self.stick_side > self.stick_line * self.stick_side
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 1080 x 2400 phone held sideways, device pixel ratio 2.625: 4x with side bars.
    fn phone() -> ScreenSpace {
        ScreenSpace::new(UVec2::new(2400, 1080), 4, 2.625)
    }

    #[test]
    fn touches_map_to_screen_space_and_back() {
        let space = phone();
        assert_eq!(space.half, Vec2::new(300.0, 135.0));
        // The window's center is the origin; the top left corner is (-half.x, half.y).
        let center = Vec2::new(2400.0, 1080.0) / 2.625 / 2.0;
        assert!(space.to_screen(center).length() < 0.01);
        let corner = space.to_screen(Vec2::ZERO);
        assert!((corner - Vec2::new(-300.0, 135.0)).length() < 0.01);
        let back = space.to_logical(Vec2::new(12.0, -30.0));
        assert!((space.to_screen(back) - Vec2::new(12.0, -30.0)).length() < 0.01);
    }

    #[test]
    fn controls_sit_in_the_side_bars_when_there_is_room() {
        let layout = TouchLayout::new(&phone(), &TouchOptions::default());
        assert!(!layout.over_play, "{layout:?}");
        assert!(layout.jump.center.x - layout.jump.radius >= 240.0);
        assert!(layout.stick_rest.x < 0.0);
        assert_eq!(layout.alpha, BAR_ALPHA);
        // Inside the window.
        assert!(layout.jump.center.y - layout.jump.radius >= -135.0);
        assert!(layout.pause.center.y + layout.pause.radius <= 135.0);
    }

    #[test]
    fn without_bars_the_controls_go_see_through() {
        // 1280 x 720 at 2x: the play area fills the width, no bars.
        let space = ScreenSpace::new(UVec2::new(960, 540), 2, 2.0);
        let layout = TouchLayout::new(&space, &TouchOptions::default());
        assert!(layout.over_play);
        assert_eq!(layout.alpha, 0.35);
    }

    #[test]
    fn the_stick_zone_is_the_left_part_unless_swapped() {
        let space = phone();
        let layout = TouchLayout::new(&space, &TouchOptions::default());
        assert!(layout.in_stick_zone(Vec2::new(-200.0, 0.0)));
        assert!(!layout.in_stick_zone(Vec2::new(0.0, 0.0)));
        assert!(!layout.in_stick_zone(layout.jump.center));
        let swapped = TouchLayout::new(
            &space,
            &TouchOptions {
                swap: true,
                ..default()
            },
        );
        assert!(swapped.in_stick_zone(Vec2::new(200.0, 0.0)));
        assert!(swapped.jump.center.x < 0.0);
        assert!(!swapped.in_stick_zone(swapped.jump.center));
    }

    #[test]
    fn bigger_controls_are_bigger() {
        let space = phone();
        let small = TouchLayout::new(
            &space,
            &TouchOptions {
                size: 0.8,
                ..default()
            },
        );
        let large = TouchLayout::new(
            &space,
            &TouchOptions {
                size: 1.25,
                ..default()
            },
        );
        assert!(small.jump.radius < large.jump.radius);
        assert!(small.stick_radius < large.stick_radius);
    }
}

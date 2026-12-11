//! Ambient life: fireflies near the props, falling leaves and snow, mist puffs, bats, and
//! birds that fly off when the wolf comes near. This file is the plan and the motion, as pure functions;
//! `ambient_draw.rs` spawns and moves the sprites.
//!
//! It is drawn only (no collider, no effect on play) and sits behind tiles and traps, so
//! it never covers a telegraph. Each stage is seeded by its id, so it looks the same on
//! every run, and at most [`MAX_ON_SCREEN`] motes are drawn at once (a phone budget).

use bevy::prelude::*;

use crate::config::{VIEW_HEIGHT, VIEW_WIDTH};
use crate::level::data::Mood;
use crate::level::decor::DecorKind;

/// The most motes drawn at once.
pub const MAX_ON_SCREEN: usize = 40;

/// How much of each kind a mood has. Fireflies are a chance per prop (in percent);
/// leaves and mist are on screen at all times; birds perch on rocks and stumps.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ambience {
    pub firefly_chance: u32,
    pub leaves: usize,
    pub mist: usize,
    pub birds: usize,
    /// Snowflakes on screen at all times.
    pub snow: usize,
    /// Bats flitting across the view.
    pub bats: usize,
    /// How far below the top of the view the bats fly, in px (lowest, highest). In the
    /// cavern the top of the view is solid ceiling, so they fly lower there.
    pub bat_band: (f32, f32),
}

/// The ambient mix of a mood: fireflies in the warm-ish forest nights and the bog, mist
/// where the mood is fog, no leaves underground, snow in the whiteout and on the ridge,
/// bats in the cavern and the hollow.
pub fn ambience(mood: Mood) -> Ambience {
    let (firefly_chance, leaves, mist, birds, snow, bats) = match mood {
        Mood::Night => (40, 4, 0, 1, 0, 0),
        Mood::Dusk => (25, 6, 0, 2, 0, 0),
        Mood::Nightfall => (45, 4, 0, 1, 0, 0),
        Mood::Moonrise => (35, 6, 0, 2, 0, 0),
        Mood::Bog => (60, 0, 6, 0, 0, 0),
        Mood::Whiteout => (0, 0, 8, 0, 14, 0),
        Mood::LanternCamp => (35, 3, 2, 1, 0, 0),
        Mood::Hollow => (20, 8, 3, 1, 0, 2),
        Mood::Cavern => (0, 0, 4, 0, 0, 3),
        Mood::Ridge => (10, 6, 0, 3, 4, 0),
        Mood::FullMoon => (45, 4, 2, 2, 0, 1),
        // Act II: the storm blows leaves, the deepwood glows, the ash falls like snow.
        Mood::Storm => (0, 12, 4, 0, 0, 1),
        Mood::Aurora => (15, 0, 0, 1, 6, 0),
        Mood::Deepwood => (70, 6, 3, 2, 0, 1),
        Mood::Ashfall => (0, 2, 3, 0, 12, 0),
        Mood::Eclipse => (20, 0, 2, 0, 0, 3),
        // The birds wake first.
        Mood::Dawn => (10, 4, 3, 4, 0, 0),
    };
    Ambience {
        firefly_chance,
        leaves,
        mist,
        birds,
        snow,
        bats,
        bat_band: if mood == Mood::Cavern {
            CAVE_BAT_BAND
        } else {
            (20.0, 70.0)
        },
    }
}

/// The cavern's bats fly in the open air under its ceiling: stage 8's ceiling fills the
/// top half of the view, and the wolf's full jump tops out well below this band.
pub const CAVE_BAT_BAND: (f32, f32) = (140.0, 160.0);

/// One ambient sprite and where it lives.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mote {
    /// Drifts around `home` (world px).
    Firefly { home: Vec2, phase: f32 },
    /// Falls through the view; `start` is its place in the view's wrap box at t = 0.
    Leaf { start: Vec2, speed: f32, phase: f32 },
    /// Drifts sideways near the bottom of the view, like ground fog.
    Mist { start: Vec2, speed: f32, phase: f32 },
    /// Sits at `perch` (world px, its feet: the top of a rock or stump) until the wolf
    /// comes near.
    Bird { perch: Vec2 },
    /// Falls slowly through the view, like a leaf with less sway.
    Snow { start: Vec2, speed: f32, phase: f32 },
    /// Flits across the top of the view; `start.y` is how far below the top.
    Bat { start: Vec2, speed: f32, phase: f32 },
}

/// A tiny xorshift generator: the same seed gives the same stage every run, with no
/// dependency on `rand`.
#[derive(Clone, Copy, Debug)]
pub struct Seeded(u32);

impl Seeded {
    pub fn new(seed: u32) -> Self {
        // Never zero: xorshift would stay at zero forever.
        Self(seed.wrapping_mul(2_654_435_761) | 1)
    }

    pub fn next_u32(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }

    /// A float in `[lo, hi)`.
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        let unit = (self.next_u32() >> 8) as f32 / (1u32 << 24) as f32;
        lo + unit * (hi - lo)
    }

    /// True `percent` times in a hundred.
    pub fn chance(&mut self, percent: u32) -> bool {
        self.next_u32() % 100 < percent
    }
}

/// The wrap box leaves and mist move in, a little larger than the view so they enter
/// and leave off screen.
pub const WRAP: Vec2 = Vec2::new(VIEW_WIDTH + 32.0, VIEW_HEIGHT + 16.0);

/// Every mote of a stage, from its id, mood and props (kind and feet position).
pub fn plan(stage_id: u32, mood: Mood, props: &[(DecorKind, Vec2)]) -> Vec<Mote> {
    let mix = ambience(mood);
    let mut rng = Seeded::new(stage_id);
    let mut motes = Vec::new();
    for _ in 0..mix.mist {
        motes.push(Mote::Mist {
            start: Vec2::new(rng.range(0.0, WRAP.x), rng.range(16.0, 48.0)),
            speed: rng.range(3.0, 7.0),
            phase: rng.range(0.0, std::f32::consts::TAU),
        });
    }
    for _ in 0..mix.leaves {
        motes.push(Mote::Leaf {
            start: Vec2::new(rng.range(0.0, WRAP.x), rng.range(0.0, WRAP.y)),
            speed: rng.range(10.0, 18.0),
            phase: rng.range(0.0, std::f32::consts::TAU),
        });
    }
    for _ in 0..mix.snow {
        motes.push(Mote::Snow {
            start: Vec2::new(rng.range(0.0, WRAP.x), rng.range(0.0, WRAP.y)),
            speed: rng.range(6.0, 12.0),
            phase: rng.range(0.0, std::f32::consts::TAU),
        });
    }
    for _ in 0..mix.bats {
        motes.push(Mote::Bat {
            start: Vec2::new(
                rng.range(0.0, WRAP.x),
                rng.range(mix.bat_band.0, mix.bat_band.1),
            ),
            speed: rng.range(25.0, 40.0) * if rng.chance(50) { 1.0 } else { -1.0 },
            phase: rng.range(0.0, std::f32::consts::TAU),
        });
    }
    let mut birds = 0;
    for &(kind, feet) in props {
        // A firefly floats a little above a plant or a stump, never on the owl or under
        // a hanging prop (its position is the ceiling).
        if kind != DecorKind::Owl && !kind.hangs() && rng.chance(mix.firefly_chance) {
            motes.push(Mote::Firefly {
                home: feet + Vec2::new(rng.range(-6.0, 6.0), rng.range(10.0, 22.0)),
                phase: rng.range(0.0, std::f32::consts::TAU),
            });
        }
        if birds < mix.birds && matches!(kind, DecorKind::Rock | DecorKind::Stump) {
            birds += 1;
            // On top of the prop, not behind it.
            let top = if kind == DecorKind::Rock { 6.0 } else { 9.0 };
            motes.push(Mote::Bird {
                perch: feet + Vec2::new(0.0, top),
            });
        }
    }
    motes
}

/// Puts `v` in `[-span/2, span/2)`.
pub fn wrap(v: f32, span: f32) -> f32 {
    (v + span / 2.0).rem_euclid(span) - span / 2.0
}

/// A firefly's world position at `t` seconds: a slow loop around its home.
pub fn firefly_at(home: Vec2, phase: f32, t: f32) -> Vec2 {
    home + Vec2::new((t * 0.7 + phase).sin() * 5.0, (t * 1.1 + phase).cos() * 3.0)
}

/// A firefly's brightness (sprite alpha) at `t`: it glows and dims.
pub fn firefly_glow(phase: f32, t: f32) -> f32 {
    0.35 + 0.65 * (0.5 + 0.5 * (t * 2.3 + phase * 1.7).sin())
}

/// A leaf's offset from the camera center at `t`. It falls, sways, and moves with the
/// world as the camera scrolls (`camera_x`), wrapping around the view.
pub fn leaf_at(start: Vec2, speed: f32, phase: f32, camera_x: f32, t: f32) -> Vec2 {
    let sway = (t * 1.6 + phase).sin() * 6.0;
    Vec2::new(
        wrap(start.x - camera_x + t * speed * 0.4 + sway, WRAP.x),
        wrap(start.y - t * speed, WRAP.y),
    )
}

/// A snowflake's offset from the camera center at `t`: falls slower than a leaf, with a
/// small sway, wrapping around the view.
pub fn snow_at(start: Vec2, speed: f32, phase: f32, camera_x: f32, t: f32) -> Vec2 {
    let sway = (t * 0.9 + phase).sin() * 3.0;
    Vec2::new(
        wrap(start.x - camera_x + sway, WRAP.x),
        wrap(start.y - t * speed, WRAP.y),
    )
}

/// A bat's offset from the camera center at `t`: across the view, `start.y` below its top
/// (`speed` is signed: its direction), with a jittery bob, wrapping at the sides.
pub fn bat_at(start: Vec2, speed: f32, phase: f32, camera_x: f32, t: f32) -> Vec2 {
    let bob = (t * 5.0 + phase).sin() * 4.0 + (t * 1.3 + phase).sin() * 6.0;
    Vec2::new(
        wrap(start.x - camera_x * 0.8 + t * speed, WRAP.x),
        VIEW_HEIGHT / 2.0 - start.y + bob,
    )
}

/// A mist puff's offset from the camera center at `t`, low in the view.
pub fn mist_at(start: Vec2, speed: f32, camera_x: f32, t: f32) -> Vec2 {
    Vec2::new(
        wrap(start.x - camera_x * 0.9 + t * speed, WRAP.x),
        -VIEW_HEIGHT / 2.0 + 8.0 + start.y,
    )
}

/// A mist puff's alpha at `t`: faint, breathing.
pub fn mist_alpha(phase: f32, t: f32) -> f32 {
    0.30 + 0.08 * (t * 0.5 + phase).sin()
}

/// How near the wolf comes before a bird flies, in px.
pub const BIRD_SCARE: Vec2 = Vec2::new(56.0, 40.0);
/// How long a bird flies before it is gone, in seconds.
pub const BIRD_FLIGHT_S: f32 = 2.0;

/// Whether the wolf at `wolf` (its center) scares the bird perched at `perch`.
pub fn scares(perch: Vec2, wolf: Vec2) -> bool {
    let d = (wolf - perch).abs();
    d.x < BIRD_SCARE.x && d.y < BIRD_SCARE.y
}

/// A flying bird's position `s` seconds after it took off, away from the wolf
/// (`away` is -1 or 1), or `None` once it is gone.
pub fn bird_flight(perch: Vec2, away: f32, s: f32) -> Option<Vec2> {
    (s < BIRD_FLIGHT_S).then(|| perch + Vec2::new(away * 60.0 * s, 20.0 * s + 30.0 * s * s))
}

/// Which motes to draw: in spawn order, those inside the view (`offsets` from the camera
/// center, `None` for a mote that is gone), up to [`MAX_ON_SCREEN`].
pub fn within_budget(offsets: &[Option<Vec2>]) -> Vec<bool> {
    let half = Vec2::new(VIEW_WIDTH, VIEW_HEIGHT) / 2.0 + 8.0;
    let mut shown = 0;
    offsets
        .iter()
        .map(|offset| {
            let on_screen = offset.is_some_and(|o| o.x.abs() < half.x && o.y.abs() < half.y);
            let draw = on_screen && shown < MAX_ON_SCREEN;
            shown += usize::from(draw);
            draw
        })
        .collect()
}

#[cfg(test)]
#[path = "ambient_tests.rs"]
mod tests;

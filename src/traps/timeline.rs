//! Pure step logic for the M3 traps: timers on a cycle, things that drop, platforms that
//! move, and "did the wolf stomp it or walk into it". No Bevy systems, so all of it is
//! unit tested here.

use bevy::math::Vec2;

use crate::physics::aabb::Aabb;

/// Where a periodic trap is in its cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cycle {
    Off,
    /// The telegraph: it fires next.
    Warn,
    On,
}

/// Seconds into the cycle at clock `t`, with `offset_s` shifting the start.
fn cycle_time(t: f32, period_s: f32, offset_s: f32) -> f32 {
    if period_s <= 0.0 {
        return 0.0;
    }
    (t + offset_s).rem_euclid(period_s)
}

/// A cycle of `period_s`: off, then `warn_s` of warning, then `on_s` on at its end.
/// Starting off gives the player a moment to read the trap when a stage (re)starts.
pub fn cycle(t: f32, period_s: f32, on_s: f32, warn_s: f32, offset_s: f32) -> Cycle {
    let c = cycle_time(t, period_s, offset_s);
    let on_from = (period_s - on_s).max(0.0);
    let warn_from = (on_from - warn_s).max(0.0);
    if c >= on_from {
        Cycle::On
    } else if c >= warn_from {
        Cycle::Warn
    } else {
        Cycle::Off
    }
}

/// Ghost blocks: `(solid, flickering)` at clock `t`. Solid for the first `solid_s` of each
/// cycle, flickering during its last `flicker_s`.
pub fn ghost(t: f32, period_s: f32, solid_s: f32, flicker_s: f32, offset_s: f32) -> (bool, bool) {
    let c = cycle_time(t, period_s, offset_s);
    let solid = c < solid_s;
    (solid, solid && c >= solid_s - flicker_s)
}

/// Phase of a one-shot trap.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Phase {
    /// Waiting for the wolf.
    #[default]
    Idle,
    /// Triggered; the telegraph plays.
    Warning,
    /// Doing its thing (falling, revealed, lit).
    Active,
    /// Finished its move and holding there (landed, shut).
    Holding,
    /// Done for this life: knocked out, used up, or lifting away.
    Spent,
}

/// How a dropping trap (crate, fangs, gate) moves.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DropRules {
    /// Seconds of warning between the trigger and the drop.
    pub delay_s: f32,
    /// Falls with this gravity (px/s²) when set, else at a constant `speed`.
    pub gravity: Option<f32>,
    pub speed: f32,
    /// How far it falls before it stops, in px.
    pub distance: f32,
    /// Seconds it stays down before it lifts for good (the gate). `None` stays down.
    pub hold_s: Option<f32>,
}

/// State of a dropping trap.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Drop {
    pub phase: Phase,
    /// Seconds in the current phase.
    pub t: f32,
    /// How far it has fallen, in px.
    pub fallen: f32,
    pub speed: f32,
}

/// Speed at which a reopening gate lifts, in px/s.
pub const LIFT_SPEED: f32 = 60.0;

/// Advances a dropping trap by one tick.
pub fn step_drop(d: Drop, triggered: bool, dt: f32, rules: &DropRules) -> Drop {
    let mut d = d;
    d.t += dt;
    match d.phase {
        Phase::Idle if triggered => {
            d.phase = Phase::Warning;
            d.t = 0.0;
        }
        Phase::Idle => {}
        Phase::Warning if d.t >= rules.delay_s => {
            d.phase = Phase::Active;
            d.t = 0.0;
            d.speed = if rules.gravity.is_some() {
                0.0
            } else {
                rules.speed
            };
        }
        Phase::Warning => {}
        Phase::Active => {
            if let Some(g) = rules.gravity {
                d.speed += g * dt;
            }
            d.fallen += d.speed * dt;
            if d.fallen >= rules.distance {
                d.fallen = rules.distance.max(0.0);
                d.phase = Phase::Holding;
                d.t = 0.0;
            }
        }
        Phase::Holding => {
            if rules.hold_s.is_some_and(|h| d.t >= h) {
                d.phase = Phase::Spent;
                d.t = 0.0;
            }
        }
        Phase::Spent => {
            if rules.hold_s.is_some() {
                d.fallen = (d.fallen - LIFT_SPEED * dt).max(0.0);
            }
        }
    }
    d
}

/// Moves a platform along its path. `offset` is the distance from its start along the path
/// (same sign as `path_px`), `dir` is +1 or -1. Returns the new `(offset, dir)`.
pub fn step_platform(offset: f32, dir: f32, speed: f32, path_px: f32, dt: f32) -> (f32, f32) {
    let (lo, hi) = (path_px.min(0.0), path_px.max(0.0));
    let mut next = offset + dir * speed * dt;
    let mut dir = dir;
    if next >= hi {
        next = hi;
        dir = -1.0;
    } else if next <= lo {
        next = lo;
        dir = 1.0;
    }
    (next, dir)
}

/// How the wolf met a stompable enemy this tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Contact {
    None,
    /// Landed on its head.
    Stomp,
    /// Anything else: side or below.
    Bite,
}

/// Classifies a touch: a stomp when the wolf is falling and its feet were above the
/// enemy's head at the start of the tick (with a little slack for fast falls).
pub fn contact(wolf: Aabb, wolf_prev: Vec2, wolf_vy: f32, enemy: Aabb) -> Contact {
    if !wolf.overlaps(&enemy) {
        return Contact::None;
    }
    let feet_before = wolf_prev.y - wolf.half.y;
    if wolf_vy <= 0.0 && feet_before >= enemy.max().y - 3.0 {
        Contact::Stomp
    } else {
        Contact::Bite
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    #[test]
    fn cycle_is_off_then_warns_then_fires() {
        // period 2.4, on 0.8, warn 0.6: off [0, 1.0), warn [1.0, 1.6), on [1.6, 2.4).
        assert_eq!(cycle(0.5, 2.4, 0.8, 0.6, 0.0), Cycle::Off);
        assert_eq!(cycle(1.2, 2.4, 0.8, 0.6, 0.0), Cycle::Warn);
        assert_eq!(cycle(2.0, 2.4, 0.8, 0.6, 0.0), Cycle::On);
        assert_eq!(cycle(2.5, 2.4, 0.8, 0.6, 0.0), Cycle::Off, "wraps");
        // The offset shifts the whole cycle.
        assert_eq!(cycle(0.5, 2.4, 0.8, 0.6, 1.5), Cycle::On);
        assert_eq!(
            cycle(1.0, 0.0, 0.8, 0.6, 0.0),
            Cycle::On,
            "no period: always on"
        );
    }

    #[test]
    fn ghost_blocks_flicker_before_vanishing() {
        assert_eq!(ghost(0.5, 3.0, 1.8, 0.6, 0.0), (true, false));
        assert_eq!(ghost(1.5, 3.0, 1.8, 0.6, 0.0), (true, true));
        assert_eq!(ghost(2.0, 3.0, 1.8, 0.6, 0.0), (false, false));
    }

    fn crate_rules() -> DropRules {
        DropRules {
            delay_s: 0.2,
            gravity: Some(620.0),
            speed: 0.0,
            distance: 48.0,
            hold_s: None,
        }
    }

    #[test]
    fn crate_waits_warns_falls_and_stays() {
        let rules = crate_rules();
        let mut d = step_drop(Drop::default(), false, DT, &rules);
        assert_eq!(d.phase, Phase::Idle);
        d = step_drop(d, true, DT, &rules);
        assert_eq!(d.phase, Phase::Warning);
        let mut ticks = 0;
        while d.phase != Phase::Holding {
            d = step_drop(d, false, DT, &rules);
            ticks += 1;
            assert!(ticks < 120, "never landed");
        }
        assert_eq!(d.fallen, 48.0);
        for _ in 0..600 {
            d = step_drop(d, false, DT, &rules);
        }
        assert_eq!(d.phase, Phase::Holding, "a crate stays where it lands");
    }

    #[test]
    fn gate_shuts_then_lifts_for_good() {
        let rules = DropRules {
            delay_s: 0.3,
            gravity: None,
            speed: 400.0,
            distance: 48.0,
            hold_s: Some(2.0),
        };
        let mut d = step_drop(Drop::default(), true, DT, &rules);
        while d.phase != Phase::Holding {
            d = step_drop(d, false, DT, &rules);
        }
        let mut ticks = 0;
        while d.phase == Phase::Holding {
            d = step_drop(d, false, DT, &rules);
            ticks += 1;
        }
        assert!((119..=121).contains(&ticks), "held for {ticks} ticks");
        for _ in 0..120 {
            d = step_drop(d, true, DT, &rules);
        }
        assert_eq!(d.phase, Phase::Spent, "does not trigger again");
        assert_eq!(d.fallen, 0.0, "fully lifted");
    }

    #[test]
    fn platform_ping_pongs_inside_its_path() {
        let (mut off, mut dir) = (0.0, 1.0);
        for _ in 0..190 {
            (off, dir) = step_platform(off, dir, 40.0, 64.0, DT);
            assert!((0.0..=64.0).contains(&off));
        }
        // 190 ticks at 40 px/s = 127 px: out to 64, back down to about 1.
        assert!(off < 5.0, "came back, at {off}");
        // Leftward path.
        let (off, dir) = step_platform(-63.5, -1.0, 40.0, -64.0, DT);
        assert_eq!((off, dir), (-64.0, 1.0));
    }

    #[test]
    fn stomp_needs_feet_above_the_head() {
        let enemy = Aabb::new(Vec2::new(0.0, 5.0), Vec2::new(6.0, 5.0));
        // Wolf half height 9; head of the enemy at y = 10.
        let falling_onto = Aabb::new(Vec2::new(0.0, 17.0), Vec2::new(7.0, 9.0));
        assert_eq!(
            contact(falling_onto, Vec2::new(0.0, 20.0), -100.0, enemy),
            Contact::Stomp
        );
        let from_side = Aabb::new(Vec2::new(10.0, 9.0), Vec2::new(7.0, 9.0));
        assert_eq!(
            contact(from_side, Vec2::new(12.0, 9.0), 0.0, enemy),
            Contact::Bite
        );
        let far = Aabb::new(Vec2::new(40.0, 9.0), Vec2::new(7.0, 9.0));
        assert_eq!(
            contact(far, Vec2::new(40.0, 9.0), 0.0, enemy),
            Contact::None
        );
    }
}

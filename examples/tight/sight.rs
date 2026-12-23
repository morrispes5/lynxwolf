//! What the player could have seen: the camera as the game moves it, and, for a death, what
//! killed, where it stands, how long it was on screen and how long after its first sign.

use bevy::prelude::*;

use crate::keylog::Held;
use crate::sim::Sim;
use lynxwolf::camera::clamp_to_bounds;
use lynxwolf::config::{TILE_SIZE, VIEW_HEIGHT, VIEW_WIDTH};
use lynxwolf::death::DeathCause;
use lynxwolf::level::LevelBounds;
use lynxwolf::traps::Trap;
use lynxwolf::traps::behaviors::{FakeGround, HiddenSpike};
use lynxwolf::traps::classic::{FakeGroundPhase, SpikePhase};
use lynxwolf::traps::kinds::TrapKind;
use lynxwolf::traps::mech::Mech;
use lynxwolf::traps::swings::tide;
use lynxwolf::traps::timeline::{Cycle, Phase, cycle, ghost};

/// The camera's centre after each tick, following the wolf as `camera::follow_player` does.
pub fn camera(positions: &[Vec2], bounds: &LevelBounds) -> Vec<Vec2> {
    let mut focus = None;
    positions
        .iter()
        .map(|&wolf| {
            let target = clamp_to_bounds(wolf, bounds);
            let next = match focus {
                Some(f) if Vec2::distance(f, target) <= VIEW_WIDTH => Vec2::lerp(f, target, 0.12),
                _ => target,
            };
            focus = Some(next);
            next
        })
        .collect()
}

pub fn on_screen(centre: Vec2, at: Vec2, half: Vec2) -> bool {
    let reach = Vec2::new(VIEW_WIDTH, VIEW_HEIGHT) / 2.0 + half;
    (at - centre).abs().cmplt(reach).all()
}

/// Level-file tile (column, row from the top) of a world point.
pub fn tile(at: Vec2, bounds: &LevelBounds) -> (i32, i32) {
    let rows = (bounds.max.y / TILE_SIZE).round() as i32;
    (
        (at.x / TILE_SIZE).floor() as i32,
        rows - 1 - (at.y / TILE_SIZE).floor() as i32,
    )
}

/// What killed, seen from the player's chair.
pub struct Kill {
    pub what: String,
    pub at: (i32, i32),
    /// Seconds it had been on screen, without a break, when it killed.
    pub seen_s: f32,
    /// Seconds from its first moving sign (trigger, shimmer, bubbles) to the death. `None`
    /// for what gives none (a swinging log, a pit).
    pub cue_s: Option<f32>,
}

/// True while this trap shows that it is doing something.
fn stirring(world: &World, e: Entity) -> bool {
    if let Some(g) = world.get::<FakeGround>(e) {
        return g.0 != FakeGroundPhase::Intact;
    }
    if let Some(s) = world.get::<HiddenSpike>(e) {
        return s.0 != SpikePhase::Hidden;
    }
    let (Some(trap), Some(mech)) = (world.get::<Trap>(e), world.get::<Mech>(e)) else {
        return false;
    };
    match trap.kind {
        TrapKind::FlameJet {
            period_s,
            on_s,
            telegraph_s,
            offset_s,
            ..
        } => cycle(mech.clock, period_s, on_s, telegraph_s, offset_s) != Cycle::Off,
        TrapKind::MudTide {
            period_s,
            rise_s,
            high_s,
            telegraph_s,
            offset_s,
            ..
        } => {
            let (level, bubbling) =
                tide(mech.clock, period_s, rise_s, high_s, telegraph_s, offset_s);
            bubbling || level > 0.0
        }
        TrapKind::GhostBlocks {
            period_s,
            solid_s,
            flicker_s,
            offset_s,
        } => {
            let (on, flicker) = ghost(mech.clock, period_s, solid_s, flicker_s, offset_s);
            flicker || !on
        }
        _ => mech.drop.phase != Phase::Idle,
    }
}

/// Plays the failing run again and looks at what killed it.
pub fn inspect(stage: u32, keys: &[Held], died_at: usize, cause: DeathCause) -> Option<Kill> {
    let mut sim = Sim::new(stage);
    let traps: Vec<Entity> = {
        let world = sim.run.app.world_mut();
        let mut q = world.query_filtered::<Entity, With<Trap>>();
        q.iter(world).collect()
    };
    let mut at = Vec::new();
    let mut since: Vec<Option<usize>> = vec![None; traps.len()];
    for i in 0..=died_at {
        let t = sim.step(keys.get(i).copied().unwrap_or_default());
        at.push(t.at);
        if i == died_at {
            break;
        }
        for (start, &e) in since.iter_mut().zip(&traps) {
            *start = stirring(sim.run.app.world(), e).then(|| start.unwrap_or(i));
        }
    }
    let world = sim.run.app.world();
    let bounds = *world.resource::<LevelBounds>();
    let entity = match cause {
        DeathCause::Trap(e) => Some(e),
        DeathCause::Fell { last_ground } => last_ground.filter(|&e| {
            world.get::<Trap>(e).is_some_and(|t| {
                matches!(
                    t.kind,
                    TrapKind::FakeGround { .. } | TrapKind::GhostBlocks { .. }
                )
            })
        }),
        DeathCause::Bitten => None,
    };
    let cam = camera(&at, &bounds);
    // The last tick before the respawn moved the wolf.
    let before = at.len().saturating_sub(2);
    let (what, spot, half, place) = match entity.and_then(|e| world.get::<Trap>(e)) {
        Some(trap) => {
            let id = trap.kind.id();
            let what = format!("{id} ({:?})", trap.telegraph).to_lowercase();
            let left = trap.home.x - trap.size.x / 2.0 + 1.0;
            let low = trap.home.y - trap.size.y / 2.0 + 1.0;
            (what, trap.home, trap.size / 2.0, Vec2::new(left, low))
        }
        None => {
            let what = match cause {
                DeathCause::Bitten => "the disguised sheep",
                _ => "a pit",
            };
            let x = at.get(before).map_or(0.0, |p| p.x);
            // Where it went in: the column of the fall, at the last floor it left.
            let y = (0..before)
                .rev()
                .find(|&i| (at[i].y - at[i.saturating_sub(1)].y).abs() < 0.01);
            let spot = Vec2::new(x, y.map_or(0.0, |i| at[i].y - 17.0));
            (what.to_string(), spot, Vec2::splat(TILE_SIZE / 2.0), spot)
        }
    };
    // The death tick itself is left out: the wolf is already back at its flag.
    let seen = cam
        .iter()
        .take(died_at)
        .rev()
        .take_while(|&&c| on_screen(c, spot, half))
        .count();
    let cue_s = entity.and_then(|e| {
        let i = traps.iter().position(|&t| t == e)?;
        since[i].map(|from| (died_at - from) as f32 / 60.0)
    });
    Some(Kill {
        what,
        at: tile(place, &bounds),
        seen_s: seen as f32 / 60.0,
        cue_s,
    })
}

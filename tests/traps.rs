//! Headless tests for the M3 traps and the disguised sheep, on the dev level
//! `trap_lab.ron` (one of each, left to right). The wolf is teleported next to each one.

mod common;

use bevy::prelude::*;

use common::{app_with, standing_in, teleport_wolf, tick, wolf};
use lynxwolf::config::TILE_SIZE;
use lynxwolf::death::DeathCounter;
use lynxwolf::physics::{Position, Velocity};
use lynxwolf::player::{ControlEffects, Player};
use lynxwolf::sheep::Sheep;
use lynxwolf::traps::Trap;
use lynxwolf::traps::kinds::Telegraph;
use lynxwolf::traps::lures::FlagNotch;
use lynxwolf::traps::mech::Mech;
use lynxwolf::traps::timeline::Phase;

const LAB: &str = "trap_lab.ron";

fn lab() -> App {
    app_with(LAB)
}

/// Deaths on the lab so far (dev levels count per stage, id 0).
fn deaths(app: &App) -> u32 {
    app.world()
        .resource::<DeathCounter>()
        .per_stage
        .get(&0)
        .copied()
        .unwrap_or(0)
}

/// The trap with this id (`TrapKind::id`), its runtime state, and where it is now.
fn trap(app: &mut App, id: &str) -> (Trap, Mech, Vec2) {
    let world = app.world_mut();
    world
        .query::<(&Trap, &Mech, &Position)>()
        .iter(world)
        .find(|(t, _, _)| t.kind.id() == id)
        .map(|(t, m, p)| (*t, *m, p.0))
        .unwrap_or_else(|| panic!("no {id} in the lab"))
}

fn effects(app: &mut App) -> ControlEffects {
    let world = app.world_mut();
    *world
        .query_filtered::<&ControlEffects, With<Player>>()
        .single(world)
        .expect("one wolf")
}

fn set_wolf_velocity(app: &mut App, v: Vec2) {
    let world = app.world_mut();
    let mut q = world.query_filtered::<&mut Velocity, With<Player>>();
    q.single_mut(world).expect("one wolf").0 = v;
}

/// Stands the wolf on tile `at` and waits `frames`; returns true if it died meanwhile.
fn dies_standing_at(app: &mut App, at: (usize, usize), frames: usize) -> bool {
    let before = deaths(app);
    let spot = standing_in(app, at);
    teleport_wolf(app, spot);
    tick(app, frames);
    deaths(app) > before
}

#[test]
fn falling_crate_crushes_a_wolf_standing_under_it() {
    let mut app = lab();
    assert!(dies_standing_at(&mut app, (8, 11), 60));
    let (crate_trap, mech, pos) = trap(&mut app, "falling_crate");
    assert_eq!(crate_trap.deaths_caused, 1);
    assert_eq!(mech.drop.phase, Phase::Idle, "re-armed after the death");
    assert_eq!(mech.drop.fallen, 0.0);
    assert_eq!(pos, crate_trap.home, "back up in the air");
}

#[test]
fn ceiling_fangs_drip_then_drop() {
    let mut app = lab();
    assert!(dies_standing_at(&mut app, (16, 11), 90));
    assert_eq!(trap(&mut app, "ceiling_fangs").0.deaths_caused, 1);
}

#[test]
fn iron_gate_slams_on_a_wolf_in_its_doorway() {
    let mut app = lab();
    assert!(dies_standing_at(&mut app, (24, 11), 60));
    assert_eq!(trap(&mut app, "iron_gate").0.deaths_caused, 1);
}

#[test]
fn flame_jet_burns_on_its_timer_only() {
    let mut app = lab();
    // Off for the first second of its 2.4 s cycle (minus the 10 settling frames).
    assert!(!dies_standing_at(&mut app, (32, 11), 40));
    tick(&mut app, 100);
    assert_eq!(trap(&mut app, "flame_jet").0.deaths_caused, 1);
}

#[test]
fn ghost_blocks_vanish_and_the_fall_is_theirs() {
    let mut app = lab();
    // Standing on the middle block of the three over the pit.
    assert!(!dies_standing_at(&mut app, (41, 11), 30), "solid at first");
    tick(&mut app, 240);
    assert!(deaths(&app) >= 1, "fell when they faded");
    assert!(trap(&mut app, "ghost_blocks").0.deaths_caused >= 1);
}

#[test]
fn wind_gust_pushes_the_wolf() {
    let mut app = lab();
    let spot = standing_in(&app, (48, 11));
    teleport_wolf(&mut app, spot);
    // A full 3 s cycle guarantees one 1.2 s gust.
    tick(&mut app, 180);
    let (pos, _) = wolf(&mut app);
    assert!(
        pos.x < spot.x - TILE_SIZE,
        "blown left: {} -> {}",
        spot.x,
        pos.x
    );
}

#[test]
fn fog_flips_the_controls_on_entry() {
    let mut app = lab();
    let spot = standing_in(&app, (56, 11));
    teleport_wolf(&mut app, spot);
    tick(&mut app, 2);
    assert!(effects(&mut app).inverted_s > 2.0);
    let (_, mech, _) = trap(&mut app, "fog_inverter");
    assert_eq!(mech.drop.phase, Phase::Active);
}

#[test]
fn troll_platform_moves_and_carries_the_wolf() {
    let mut app = lab();
    let (_, _, start) = trap(&mut app, "troll_platform");
    tick(&mut app, 30);
    let (_, mech, moved) = trap(&mut app, "troll_platform");
    assert!(moved.x > start.x + 8.0, "moving right: {start} -> {moved}");
    assert!(mech.offset > 0.0);

    // Drop the wolf onto it: it rides along instead of falling through.
    let on_top = moved + Vec2::new(0.0, 4.0 + 9.0 + 1.0);
    teleport_wolf(&mut app, on_top);
    tick(&mut app, 20);
    let (pos, _) = wolf(&mut app);
    let (_, _, now) = trap(&mut app, "troll_platform");
    assert_eq!(deaths(&app), 0);
    assert!((pos.x - now.x).abs() < 16.0, "wolf {pos} rides log {now}");
}

#[test]
fn bounce_bale_launches_the_wolf_high() {
    let mut app = lab();
    let (bale, _, _) = trap(&mut app, "bounce_bale");
    teleport_wolf(&mut app, bale.home + Vec2::new(0.0, 8.0 + 9.0 + 2.0));
    set_wolf_velocity(&mut app, Vec2::new(0.0, -60.0));
    let mut peak = f32::MIN;
    for _ in 0..60 {
        tick(&mut app, 1);
        peak = peak.max(wolf(&mut app).0.y);
    }
    // A normal jump reaches about 2.6 tiles; the bale gives about 5.
    assert!(
        peak > bale.home.y + 4.0 * TILE_SIZE,
        "peak {peak} over bale {}",
        bale.home.y
    );
}

#[test]
fn fake_checkpoint_lights_up_but_saves_nothing() {
    let mut app = lab();
    let (_, start) = wolf(&mut app);
    let spot = standing_in(&app, (88, 11));
    teleport_wolf(&mut app, spot);
    tick(&mut app, 2);
    assert_eq!(
        trap(&mut app, "fake_checkpoint").1.drop.phase,
        Phase::Active
    );
    let (_, spawn) = wolf(&mut app);
    assert_eq!(spawn, start, "respawn point unchanged");
}

#[test]
fn decoy_sheep_stuns_once() {
    let mut app = lab();
    let spot = standing_in(&app, (92, 11));
    teleport_wolf(&mut app, spot);
    tick(&mut app, 2);
    assert!(effects(&mut app).stunned_s > 1.5);
    assert_eq!(trap(&mut app, "decoy_sheep").1.drop.phase, Phase::Spent);
    assert_eq!(deaths(&app), 0, "a doll does not bite");
}

#[test]
fn wolf_in_sheep_skin_bites_from_the_side() {
    let mut app = lab();
    assert!(dies_standing_at(&mut app, (96, 11), 5));
    assert_eq!(trap(&mut app, "wolf_in_sheep_skin").0.deaths_caused, 1);
}

#[test]
fn wolf_in_sheep_skin_can_be_stomped() {
    let mut app = lab();
    let (skin, _, _) = trap(&mut app, "wolf_in_sheep_skin");
    teleport_wolf(&mut app, skin.home + Vec2::new(0.0, 5.0 + 9.0 + 12.0));
    tick(&mut app, 20);
    assert_eq!(deaths(&app), 0);
    assert_eq!(
        trap(&mut app, "wolf_in_sheep_skin").1.drop.phase,
        Phase::Spent
    );
}

fn sheep_count(app: &mut App) -> usize {
    let world = app.world_mut();
    world.query::<&Sheep>().iter(world).count()
}

#[test]
fn disguised_goal_bites_from_the_side() {
    let mut app = lab();
    assert!(dies_standing_at(&mut app, (100, 11), 5));
    assert_eq!(sheep_count(&mut app), 1, "still there");
}

#[test]
fn disguised_goal_is_caught_by_landing_on_it() {
    let mut app = lab();
    let home = {
        let world = app.world_mut();
        world
            .query::<&Sheep>()
            .single(world)
            .expect("one sheep")
            .home
    };
    teleport_wolf(&mut app, home + Vec2::new(0.0, 5.0 + 9.0 + 12.0));
    tick(&mut app, 20);
    assert_eq!(deaths(&app), 0);
    // Caught: the sheep is gone (or the next level already loaded a new one).
    let world = app.world_mut();
    let still_home = world.query::<&Sheep>().iter(world).any(|s| s.home == home);
    assert!(!still_home, "the disguised sheep was caught");
}

fn notch_shown(app: &mut App) -> bool {
    let world = app.world_mut();
    let mut notches = world.query_filtered::<&Visibility, With<FlagNotch>>();
    notches.iter(world).any(|v| *v != Visibility::Hidden)
}

#[test]
fn fake_flag_shows_a_notch_only_when_clear() {
    let mut app = lab();
    tick(&mut app, 2);
    assert!(!notch_shown(&mut app), "Subtle: color only");
    let world = app.world_mut();
    let mut traps = world.query::<&mut Trap>();
    for mut trap in traps.iter_mut(world) {
        if trap.kind.id() == "fake_checkpoint" {
            trap.telegraph = Telegraph::Clear;
        }
    }
    tick(&mut app, 2);
    assert!(
        notch_shown(&mut app),
        "Clear: the notch tells it apart by shape"
    );
    let spot = standing_in(&app, (88, 11));
    teleport_wolf(&mut app, spot);
    tick(&mut app, 2);
    assert!(!notch_shown(&mut app), "lit like a real flag once touched");
}

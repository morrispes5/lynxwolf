//! Headless tests for the six coat totems in the stages (M17): every coat can be won, in
//! an order the skills allow, and a totem that needs a skill is out of reach without it.
//!
//! "Out of reach" is a sweep, not a single try: from every tile a wolf can stand in near
//! the totem, it jumps straight up, runs and jumps both ways, and (in a coat with an air
//! jump) jumps twice. Coats without a movement skill move like the grey wolf, so the
//! sweeps run in grey and in the best jumper that should still fail.

mod common;
#[path = "common/keys.rs"]
mod keys;

use std::collections::BTreeSet;

use bevy::prelude::*;

use common::{app_with, standing_in, teleport_wolf, tick, wolf};
use keys::key;
use lynxwolf::coats::Skill;
use lynxwolf::coats::totem::CoatTotem;
use lynxwolf::config::TILE_SIZE;
use lynxwolf::death::DeathCounter;
use lynxwolf::level::{CurrentLevel, LevelLibrary};
use lynxwolf::save::Progress;
use lynxwolf::settings::{Settings, WolfSkin};

fn wear(app: &mut App, coat: WolfSkin) {
    if coat != WolfSkin::Grey {
        let mut progress = app.world_mut().resource_mut::<Progress>();
        progress.coats.insert(coat);
    }
    app.world_mut().resource_mut::<Settings>().skin = coat;
    tick(app, 1);
}

fn stage(file: &str, coat: WolfSkin) -> App {
    let mut app = app_with(file);
    wear(&mut app, coat);
    app
}

/// The stage's totem: (tile from top, coat it gives).
fn totem(app: &App) -> ((usize, usize), WolfSkin) {
    let library = app.world().resource::<LevelLibrary>();
    let level = &library.0[app.world().resource::<CurrentLevel>().0].level;
    let def = level.data.coat.as_ref().expect("the stage has a totem");
    (def.at, def.coat)
}

fn taken(app: &mut App, coat: WolfSkin) -> bool {
    let world = app.world_mut();
    let left = world.query::<&CoatTotem>().iter(world).count();
    left == 0 || app.world().resource::<Progress>().owns(coat)
}

fn deaths(app: &App, id: u32) -> u32 {
    app.world().resource::<DeathCounter>().stage(id)
}

/// Tiles (from top) near `at` that a wolf can stand in: open, open above, floor below.
fn stands_near(app: &App, at: (usize, usize)) -> Vec<(usize, usize)> {
    let library = app.world().resource::<LevelLibrary>();
    let level = &library.0[app.world().resource::<CurrentLevel>().0].level;
    let layout = &level.layout;
    let mut out = Vec::new();
    for row in at.1.saturating_sub(8)..(at.1 + 9).min(layout.height - 1) {
        for col in at.0.saturating_sub(10)..(at.0 + 11).min(layout.width) {
            let (c, r) = level.from_top((col, row));
            if r == 0 || layout.is_floor(c, r) || !layout.is_floor(c, r - 1) {
                continue;
            }
            if r + 1 < layout.height && layout.is_floor(c, r + 1) {
                continue;
            }
            out.push((col, row));
        }
    }
    out
}

/// One try from standing in `from`: `dir` held (or none), jump after `wait` frames, and
/// with `again`, a second press near the top of the first jump.
fn attempt(app: &mut App, from: (usize, usize), dir: Option<KeyCode>, wait: usize, again: bool) {
    let spot = standing_in(app, from);
    teleport_wolf(app, spot);
    tick(app, 4);
    if let Some(dir) = dir {
        key(app, dir, true);
    }
    tick(app, wait);
    key(app, KeyCode::Space, true);
    if again {
        tick(app, 20);
        key(app, KeyCode::Space, false);
        tick(app, 1);
        key(app, KeyCode::Space, true);
    }
    tick(app, 70);
    key(app, KeyCode::Space, false);
    if let Some(dir) = dir {
        key(app, dir, false);
    }
    tick(app, 2);
}

/// Every try from every tile near the totem, in `coat`, except from `behind` (the totem's
/// own ledge, or the tiles past the jet that guards it): the totem must stay where it is.
fn sweep_fails(file: &str, coat: WolfSkin, behind: &[(usize, usize)]) {
    let mut app = stage(file, coat);
    let (at, gives) = totem(&app);
    assert!(
        behind.contains(&at),
        "{file}: the totem's own tile is behind"
    );
    let starts: Vec<_> = stands_near(&app, at)
        .into_iter()
        .filter(|t| !behind.contains(t))
        .collect();
    assert!(
        starts.len() > 10,
        "{file}: only {} tiles to try",
        starts.len()
    );
    let doubles: &[bool] = if coat.skill() == Some(Skill::DoubleJump) {
        &[false, true]
    } else {
        &[false]
    };
    for &from in &starts {
        for dir in [None, Some(KeyCode::ArrowLeft), Some(KeyCode::ArrowRight)] {
            for wait in [0, 12] {
                for &again in doubles {
                    attempt(&mut app, from, dir, wait, again);
                    assert!(
                        !taken(&mut app, gives),
                        "{file}: the {gives:?} totem was taken in {coat:?} from {from:?} \
                         ({dir:?}, wait {wait}, again {again})"
                    );
                }
            }
        }
    }
}

#[test]
fn every_coat_has_one_totem_and_the_skills_allow_an_order() {
    let app = app_with("stage_01.ron");
    let library = app.world().resource::<LevelLibrary>();
    let mut totems: Vec<(u32, WolfSkin, Option<Skill>)> = library
        .0
        .iter()
        .filter_map(|entry| {
            let level = &entry.level;
            let def = level.data.coat.as_ref()?;
            (level.data.id > 0).then_some((level.data.id, def.coat, def.needs))
        })
        .collect();
    let coats: BTreeSet<WolfSkin> = totems.iter().map(|t| t.1).collect();
    assert_eq!(totems.len(), 6, "one totem per coat: {totems:?}");
    assert_eq!(coats.len(), 6, "{totems:?}");
    assert!(!coats.contains(&WolfSkin::Grey));

    // Win them in any order the skills allow: every needed skill must already be owned.
    let mut skills: BTreeSet<Skill> = BTreeSet::new();
    while !totems.is_empty() {
        let before = totems.len();
        totems.retain(|(_, coat, needs)| {
            let open = needs.is_none_or(|s| skills.contains(&s));
            if open {
                skills.extend(coat.skill());
            }
            !open
        });
        assert!(totems.len() < before, "no totem can be reached: {totems:?}");
    }
    assert_eq!(skills.len(), 6);
}

#[test]
fn stage_04_glacier_waits_inside_the_second_plateau() {
    let mut app = stage("stage_04.ron", WolfSkin::Grey);
    let spot = standing_in(&app, (46, 14));
    teleport_wolf(&mut app, spot);
    key(&mut app, KeyCode::ArrowLeft, true);
    tick(&mut app, 60);
    assert!(app.world().resource::<Progress>().owns(WolfSkin::Glacier));
    assert_eq!(deaths(&app, 4), 0);
}

#[test]
fn stage_08_bracken_waits_at_the_tunnel_start() {
    let mut app = stage("stage_08.ron", WolfSkin::Grey);
    let spot = standing_in(&app, (33, 15));
    teleport_wolf(&mut app, spot);
    key(&mut app, KeyCode::ArrowLeft, true);
    tick(&mut app, 60);
    assert!(app.world().resource::<Progress>().owns(WolfSkin::Bracken));
    assert_eq!(deaths(&app, 8), 0);
}

#[test]
fn stage_10_orchid_waits_past_the_end_of_the_shelf() {
    let mut app = stage("stage_10.ron", WolfSkin::Grey);
    let spot = standing_in(&app, (112, 7));
    teleport_wolf(&mut app, spot);
    key(&mut app, KeyCode::ArrowRight, true);
    for _ in 0..120 {
        tick(&mut app, 1);
        if wolf(&mut app).0.x / TILE_SIZE > 116.6 {
            break;
        }
    }
    key(&mut app, KeyCode::Space, true);
    tick(&mut app, 140);
    assert!(app.world().resource::<Progress>().owns(WolfSkin::Orchid));
    assert_eq!(deaths(&app, 10), 0);
}

#[test]
fn stage_12_tempest_needs_a_high_jump() {
    let mut app = stage("stage_12.ron", WolfSkin::Glacier);
    attempt(&mut app, (4, 14), Some(KeyCode::ArrowLeft), 0, false);
    assert!(app.world().resource::<Progress>().owns(WolfSkin::Tempest));
    sweep_fails("stage_12.ron", WolfSkin::Grey, &[(1, 11), (2, 11)]);
}

#[test]
fn stage_06_cinder_needs_a_double_jump() {
    let mut app = stage("stage_06.ron", WolfSkin::Tempest);
    attempt(&mut app, (22, 10), Some(KeyCode::ArrowRight), 0, true);
    assert!(app.world().resource::<Progress>().owns(WolfSkin::Cinder));
    let ledge = [(24, 6), (25, 6), (26, 6)];
    sweep_fails("stage_06.ron", WolfSkin::Grey, &ledge);
    sweep_fails("stage_06.ron", WolfSkin::Glacier, &ledge);
}

#[test]
fn stage_14_dune_needs_fire_hide() {
    let mut app = stage("stage_14.ron", WolfSkin::Cinder);
    attempt(&mut app, (3, 12), Some(KeyCode::ArrowRight), 0, false);
    key(&mut app, KeyCode::ArrowRight, true);
    tick(&mut app, 60);
    assert!(app.world().resource::<Progress>().owns(WolfSkin::Dune));
    assert_eq!(deaths(&app, 14), 0, "the kiln jet does not burn fire hide");
    // The jet stands in col 7; cols 8 and 9 are past it.
    let past_jet = [(8, 10), (9, 10)];
    sweep_fails("stage_14.ron", WolfSkin::Grey, &past_jet);
    sweep_fails("stage_14.ron", WolfSkin::Tempest, &past_jet);
}

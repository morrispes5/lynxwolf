//! One trial: the real headless game plays a list of keys and remembers, tick by tick, where
//! the wolf was and what killed it.

use bevy::app::MainScheduleOrder;
use bevy::prelude::*;

use crate::keylog::{Held, Run};
use lynxwolf::death::{DeathCause, PlayerDied};
use lynxwolf::physics::Velocity;
use lynxwolf::physics::aabb::Contacts;
use lynxwolf::physics::Position;
use lynxwolf::player::{Player, SpawnPoint};

/// The wolf after one tick.
#[derive(Clone, Copy)]
pub struct Tick {
    pub at: Vec2,
    pub vel: Vec2,
    pub floor: bool,
    pub spawn: Vec2,
}

#[derive(Resource, Default)]
struct Deaths(Vec<DeathCause>);

fn record(mut died: MessageReader<PlayerDied>, mut seen: ResMut<Deaths>) {
    seen.0.extend(died.read().map(|d| d.cause));
}

/// A game on one stage, being played.
pub struct Sim {
    pub run: Run,
}

impl Sim {
    pub fn new(stage: u32) -> Self {
        let mut run = Run::new(&format!("stage_{stage:02}.ron"), stage);
        run.app
            .init_resource::<Deaths>()
            .add_systems(FixedPostUpdate, record);
        // Nothing in PostUpdate changes the game (it places sprites), and leaving it out
        // makes a trial three times faster.
        let mut order = run.app.world_mut().resource_mut::<MainScheduleOrder>();
        order.labels.retain(|l| format!("{l:?}") != "PostUpdate");
        Self { run }
    }

    /// One tick with these keys down.
    pub fn step(&mut self, held: Held) -> Tick {
        self.run.press(held);
        // The keys are kept by the trial itself.
        self.run.keys.clear();
        let world = self.run.app.world_mut();
        let (at, vel, contacts, spawn) = world
            .query_filtered::<(&Position, &Velocity, &Contacts, &SpawnPoint), With<Player>>()
            .single(world)
            .expect("one wolf");
        Tick {
            at: at.0,
            vel: vel.0,
            floor: contacts.floor,
            spawn: spawn.0,
        }
    }

    pub fn died(&self) -> Option<DeathCause> {
        self.run.app.world().resource::<Deaths>().0.first().copied()
    }

    pub fn caught(&self) -> bool {
        self.run.caught().is_some()
    }
}

//! The hint line (ROADMAP 5.2): when the same trap kills the wolf three times, its hint
//! from `crate::traps::hints` shows under the top of the screen for a few seconds. The
//! HINTS setting turns it off.

use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::camera::MainCamera;
use crate::config::{VIEW_HEIGHT, palette};
use crate::death::{DeathCause, PlayerDied};
use crate::settings::Settings;
use crate::traps::Trap;
use crate::traps::hints::{BITE_HINT, HINT_EVERY, hint_due, hint_for};
use crate::ui::sign_view::panel_size;
use crate::ui::text::PixelText;

/// How long a hint stays up.
pub const HINT_S: f32 = 4.0;
/// The hint's center: under the stage name banner, clear of the death counter.
const HINT_Y: f32 = VIEW_HEIGHT / 2.0 - 34.0;
/// In front of the stage, with the HUD. Relative to the camera.
const HINT_Z: f32 = 100.0;

/// The hint on screen, removed when its timer ends.
#[derive(Component, Debug)]
pub struct HintLine {
    pub text: &'static str,
    timer: Timer,
}

/// What the hint line remembers between frames.
#[derive(Default)]
struct Seen {
    /// The death count each trap last hinted at.
    shown: HashMap<Entity, u32>,
    /// Bites by the disguised sheep, which no trap counts.
    bites: u32,
}

pub struct HintViewPlugin;

impl Plugin for HintViewPlugin {
    fn build(&self, app: &mut App) {
        // Fade first: a line that ends this frame is gone before a new one replaces it.
        app.add_systems(Update, (fade_hint, show_hint).chain());
    }
}

/// The trap entity a death is charged to, if any. The disguised sheep's bite has none.
fn trap_of(cause: DeathCause) -> Option<Entity> {
    match cause {
        DeathCause::Trap(entity) => Some(entity),
        DeathCause::Fell { last_ground } => last_ground,
        DeathCause::Bitten => None,
    }
}

/// Shows the hint when a death brings a trap's count to a multiple of three. `seen`
/// remembers the count each trap last hinted at, so a fall that the trap did not count
/// (it was solid ground at the time) does not show the hint again. The disguised sheep's
/// bite shows its hint the first time, not the third: no sign says to stomp it.
fn show_hint(
    mut commands: Commands,
    mut deaths: MessageReader<PlayerDied>,
    settings: Option<Res<Settings>>,
    traps: Query<&Trap>,
    cameras: Query<Entity, With<MainCamera>>,
    lines: Query<Entity, With<HintLine>>,
    mut seen: Local<Seen>,
) {
    let on = settings.is_none_or(|s| s.hints);
    let mut next = None;
    for died in deaths.read() {
        if died.cause == DeathCause::Bitten {
            if seen.bites.is_multiple_of(HINT_EVERY) {
                next = Some(BITE_HINT);
            }
            seen.bites = seen.bites.saturating_add(1);
        }
        let Some(entity) = trap_of(died.cause) else {
            continue;
        };
        let Ok(trap) = traps.get(entity) else {
            continue;
        };
        let count = trap.deaths_caused;
        if hint_due(count) && seen.shown.get(&entity) != Some(&count) {
            seen.shown.insert(entity, count);
            next = Some(hint_for(&trap.kind));
        }
    }
    // Despawned traps (a reload) would keep their entries; their ids may be reused, and a
    // reused id must start fresh.
    seen.shown.retain(|entity, _| traps.contains(*entity));
    let (Some(text), true) = (next, on) else {
        return;
    };
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    for old in &lines {
        commands.entity(old).despawn();
    }
    let panel = panel_size(text);
    commands.entity(camera).with_child((
        Name::new("Hint"),
        HintLine {
            text,
            timer: Timer::from_seconds(HINT_S, TimerMode::Once),
        },
        Transform::from_xyz(0.0, HINT_Y, HINT_Z),
        Visibility::default(),
        children![
            Sprite::from_color(palette::AMBER_DIM, panel + 2.0),
            (
                Sprite::from_color(palette::SHADOW, panel),
                Transform::from_xyz(0.0, 0.0, 0.1),
            ),
            (
                PixelText::new(text, 1, palette::SHEEP_WHITE),
                Anchor::CENTER,
                Transform::from_xyz(0.0, 0.0, 0.2),
            ),
        ],
    ));
}

fn fade_hint(mut commands: Commands, time: Res<Time>, mut lines: Query<(Entity, &mut HintLine)>) {
    for (entity, mut line) in &mut lines {
        if line.timer.tick(time.delta()).is_finished() {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
#[path = "hint_view_tests.rs"]
mod tests;

//! The sheep's words on screen (ROADMAP 5.3): its taunt in a bubble over it the first time
//! it comes into view, a joke line after each death, and one under the CAUGHT panel.
//! The words are in `crate::sheep::jokes` and the level files.

use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use bevy::transform::TransformSystems;

use crate::camera::{CameraFollow, MainCamera};
use crate::config::{VIEW_HEIGHT, VIEW_WIDTH, palette};
use crate::death::PlayerDied;
use crate::level::signs::Sign;
use crate::level::{CLEAR_DELAY_S, LevelBounds};
use crate::physics::Position;
use crate::sheep::jokes::{CLEAR_JOKES, DEATH_JOKES, JokeDeck, Taunts};
use crate::sheep::{Sheep, StageCleared};
use crate::ui::sign_view::{keep_inside, panel_size, spawn_panel};

/// How long the taunt stays over the sheep.
const TAUNT_S: f32 = 3.0;
/// The taunt's center above the sheep's center.
const TAUNT_RISE: f32 = 22.0;
/// How much higher the taunt goes with a sign near the sheep, to clear the sign's bubble
/// (`sign_view`): the wolf may be reading it at that moment.
const OVER_SIGN: f32 = 20.0;
/// How near a sign counts: half the widest taunt and half the widest bubble, about.
const SIGN_NEAR: f32 = 180.0;
/// How far inside the screen edge the sheep must be before it taunts, in px.
const IN_VIEW_MARGIN: Vec2 = Vec2::new(48.0, 24.0);
/// How long a death joke stays up.
const DEATH_JOKE_S: f32 = 3.0;
/// The death joke's center: in the sky under the hint line (`hint_view`), never over
/// the ground where the wolf and the traps are. The quest toast goes under it.
pub(super) const DEATH_JOKE_Y: f32 = VIEW_HEIGHT / 2.0 - 52.0;
/// As long as the CAUGHT panel; its center is under the panel's two lines.
const CLEAR_JOKE_S: f32 = CLEAR_DELAY_S;
const CLEAR_JOKE_Y: f32 = -26.0;
/// With the HUD, in front of the stage. Relative to the camera.
const JOKE_Z: f32 = 100.0;
/// In front of the wolf and the sheep. Relative to the sheep.
const TAUNT_Z: f32 = 20.0;
/// From the top of the screen to the middle of a bubble that clears the stage's title.
const TITLE_ROOM: f32 = 27.0;
/// Lower than this the bubble would cover the sheep.
const TAUNT_LOWEST: f32 = 13.0;

/// A line on screen that goes away after its timer.
#[derive(Component, Debug)]
pub struct JokeLine {
    pub text: String,
    pub kind: JokeKind,
    timer: Timer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum JokeKind {
    Taunt,
    Death,
    Clear,
}

/// The sheep has taunted in this load of the stage.
#[derive(Component, Debug)]
struct Taunted;

/// One picker per kind of line, so "never the same line twice in a row" holds within each
/// pool: a taunt between two deaths must not reset the death pool's memory. Each is seeded
/// from the game clock at its first use, which differs between sessions (load times
/// vary), so no platform clock is needed.
#[derive(Resource, Debug, Default)]
struct Deck(HashMap<JokeKind, JokeDeck>);

impl Deck {
    fn pick(&mut self, kind: JokeKind, len: usize, time: &Time) -> usize {
        self.0
            .entry(kind)
            .or_insert_with(|| JokeDeck::new(time.elapsed().as_nanos() as u64 ^ kind as u64))
            .pick(len)
    }
}

pub struct JokeViewPlugin;

impl Plugin for JokeViewPlugin {
    fn build(&self, app: &mut App) {
        // Fade first: a line that ends this frame is gone before a new one replaces it.
        app.init_resource::<Deck>()
            .add_systems(Update, (fade_jokes, joke_on_death, joke_on_clear).chain())
            // "In view" needs the camera where it will be drawn this frame: after it
            // follows the wolf (on a stage's first frame it snaps there from the origin).
            // Before propagation, so a new bubble is placed in the same frame.
            .add_systems(
                PostUpdate,
                (taunt_when_seen, keep_taunt_inside)
                    .chain()
                    .after(CameraFollow)
                    .before(TransformSystems::Propagate),
            );
    }
}

/// Whether a point at `offset` from the camera's center is well inside the view.
pub fn in_view(offset: Vec2) -> bool {
    let half = Vec2::new(VIEW_WIDTH, VIEW_HEIGHT) / 2.0 - IN_VIEW_MARGIN;
    offset.x.abs() <= half.x && offset.y.abs() <= half.y
}

fn line(text: &str, kind: JokeKind, seconds: f32) -> JokeLine {
    JokeLine {
        text: text.to_string(),
        kind,
        timer: Timer::from_seconds(seconds, TimerMode::Once),
    }
}

/// How high a taunt hangs over its sheep when there is room.
#[derive(Component, Clone, Copy, Debug)]
struct Rise(f32);

/// A sheep that has not taunted yet in this load.
type QuietSheep = (With<Sheep>, Without<Taunted>);

fn taunt_when_seen(
    mut commands: Commands,
    time: Res<Time>,
    mut deck: ResMut<Deck>,
    cameras: Query<&Transform, With<MainCamera>>,
    sheep: Query<(Entity, &Taunts, &Position), QuietSheep>,
    signs: Query<&Transform, (With<Sign>, Without<MainCamera>)>,
) {
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    // The sheep's physics position is right from its first frame; its transform is not
    // propagated yet when it was just spawned.
    for (entity, taunts, at) in &sheep {
        let offset = at.0 - camera.translation.truncate();
        if taunts.0.is_empty() || !in_view(offset) {
            continue;
        }
        let words = &taunts.0[deck.pick(JokeKind::Taunt, taunts.0.len(), &time)];
        let by_a_sign = signs
            .iter()
            .any(|post| (post.translation.x - at.0.x).abs() < SIGN_NEAR);
        let rise = TAUNT_RISE + if by_a_sign { OVER_SIGN } else { 0.0 };
        commands
            .entity(entity)
            .insert(Taunted)
            .with_children(|sheep| {
                sheep
                    .spawn((
                        Name::new("Taunt"),
                        line(words, JokeKind::Taunt, TAUNT_S),
                        Rise(rise),
                        Transform::from_xyz(0.0, rise, TAUNT_Z),
                        Visibility::default(),
                    ))
                    .with_children(|parts| spawn_panel(parts, words, palette::SHEEP_WHITE));
            });
    }
}

/// The sheep runs to the walls and is often seen first at the edge of the screen, so its
/// bubble moves along to stay inside both.
fn keep_taunt_inside(
    bounds: Res<LevelBounds>,
    cameras: Query<&Transform, (With<MainCamera>, Without<JokeLine>)>,
    sheep: Query<&Position, With<Sheep>>,
    mut taunts: Query<(&JokeLine, &Rise, &ChildOf, &mut Transform)>,
) {
    for (joke, rise, parent, mut transform) in &mut taunts {
        let Ok(at) = sheep.get(parent.parent()) else {
            continue;
        };
        let width = panel_size(&joke.text).x + 2.0;
        let mut seen = *bounds;
        if let Some(camera) = cameras.iter().next() {
            seen.min.x = seen.min.x.max(camera.translation.x - VIEW_WIDTH / 2.0);
            seen.max.x = seen.max.x.min(camera.translation.x + VIEW_WIDTH / 2.0);
            // A sheep on the top floor of the screen speaks under the stage's title.
            let room = camera.translation.y + VIEW_HEIGHT / 2.0 - TITLE_ROOM - at.0.y;
            transform.translation.y = rise.0.min(room.round()).max(TAUNT_LOWEST);
        }
        // Never further than over the sheep: once it is out of sight, so are its words.
        let reach = width / 2.0;
        transform.translation.x = keep_inside(at.0.x.round(), width, &seen).clamp(-reach, reach);
    }
}

/// Puts a joke line on the camera, replacing any line of the same kind.
fn show_on_camera(
    commands: &mut Commands,
    camera: Entity,
    lines: &Query<(Entity, &JokeLine)>,
    joke: JokeLine,
    y: f32,
) {
    for (old, existing) in lines {
        if existing.kind == joke.kind {
            commands.entity(old).despawn();
        }
    }
    let words = joke.text.clone();
    commands.entity(camera).with_children(|hud| {
        hud.spawn((
            Name::new("Joke"),
            joke,
            Transform::from_xyz(0.0, y, JOKE_Z),
            Visibility::default(),
        ))
        .with_children(|parts| spawn_panel(parts, &words, palette::WOLF_GREY));
    });
}

fn joke_on_death(
    mut commands: Commands,
    time: Res<Time>,
    mut deaths: MessageReader<PlayerDied>,
    mut deck: ResMut<Deck>,
    cameras: Query<Entity, With<MainCamera>>,
    lines: Query<(Entity, &JokeLine)>,
) {
    if deaths.read().count() == 0 {
        return;
    }
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    let text = DEATH_JOKES[deck.pick(JokeKind::Death, DEATH_JOKES.len(), &time)];
    let joke = line(text, JokeKind::Death, DEATH_JOKE_S);
    show_on_camera(&mut commands, camera, &lines, joke, DEATH_JOKE_Y);
}

fn joke_on_clear(
    mut commands: Commands,
    time: Res<Time>,
    mut cleared: MessageReader<StageCleared>,
    mut deck: ResMut<Deck>,
    cameras: Query<Entity, With<MainCamera>>,
    lines: Query<(Entity, &JokeLine)>,
) {
    if cleared.read().count() == 0 {
        return;
    }
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    // A death joke from the last moment would sit under the panel; the catch wins.
    for (old, existing) in &lines {
        if existing.kind == JokeKind::Death {
            commands.entity(old).despawn();
        }
    }
    let text = CLEAR_JOKES[deck.pick(JokeKind::Clear, CLEAR_JOKES.len(), &time)];
    let joke = line(text, JokeKind::Clear, CLEAR_JOKE_S);
    show_on_camera(&mut commands, camera, &lines, joke, CLEAR_JOKE_Y);
}

fn fade_jokes(mut commands: Commands, time: Res<Time>, mut lines: Query<(Entity, &mut JokeLine)>) {
    for (entity, mut joke) in &mut lines {
        if joke.timer.tick(time.delta()).is_finished() {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
#[path = "joke_view_tests.rs"]
mod tests;

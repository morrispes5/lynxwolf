//! The bubble over a tutorial sign (`crate::level::signs`): it shows the sign's words while
//! the wolf stands near the post, one sign at a time, with the words for the current device.

use bevy::prelude::*;

use crate::config::palette;
use crate::level::LevelBounds;
use crate::level::signs::{Sign, SwingCue};
use crate::player::Player;
use crate::player::input::InputDevice;
use crate::player::tuning::MovementTuning;
use crate::settings::Settings;
use crate::traps::Trap;
use crate::traps::mech::Mech;
use crate::ui::font::{GLYPH_HEIGHT, text_width};
use crate::ui::text::PixelText;

/// How far from the post the wolf can read it: a few tiles either side, about one tile
/// above or below its feet.
pub const READ_RANGE: Vec2 = Vec2::new(40.0, 28.0);
/// The bubble's center above the post's feet: over the 16 px board, with a gap.
const BUBBLE_RISE: f32 = 30.0;
/// In front of the wolf (z 10) and traps, behind the HUD. Relative to the post.
const BUBBLE_Z: f32 = 20.0;
/// Empty space between the words and the bubble's edge, in px.
const PAD: Vec2 = Vec2::new(4.0, 3.0);
/// Space kept between the bubble and the level's side walls.
const EDGE: f32 = 4.0;

/// The bubble entity of one sign, and the words it currently shows.
#[derive(Component, Debug)]
struct Bubble {
    sign: Entity,
    words: String,
}

pub struct SignViewPlugin;

impl Plugin for SignViewPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (add_bubbles, show_bubbles).chain());
    }
}

/// The sign the wolf reads: the nearest post within [`READ_RANGE`] of `wolf_feet`.
pub fn sign_in_reach(
    wolf_feet: Vec2,
    posts: impl IntoIterator<Item = (Entity, Vec2)>,
) -> Option<Entity> {
    posts
        .into_iter()
        .map(|(entity, at)| (entity, (at - wolf_feet).abs()))
        .filter(|(_, d)| d.x <= READ_RANGE.x && d.y <= READ_RANGE.y)
        .min_by(|a, b| a.1.x.total_cmp(&b.1.x))
        .map(|(entity, _)| entity)
}

/// Size of the bubble's inner panel for `words`, in px. Both sides are even, so a bubble
/// centered on a whole pixel keeps every edge on a whole pixel.
pub fn panel_size(words: &str) -> Vec2 {
    let even = |n: u32| (n + n % 2) as f32;
    // The text bitmap is one shadow pixel larger than the glyphs, padded to even.
    let text = Vec2::new(even(text_width(words) + 1), even(GLYPH_HEIGHT + 1));
    text + PAD * 2.0
}

/// The parts of a bubble, as children of `parts`' entity: a 1 px `border`, a dark panel
/// and the words, centered on the entity. Signs, taunts and jokes all use it.
pub fn spawn_panel(parts: &mut ChildSpawnerCommands, words: &str, border: Color) {
    let panel = panel_size(words);
    parts.spawn((
        Sprite::from_color(border, panel + 2.0),
        Transform::default(),
    ));
    parts.spawn((
        Sprite::from_color(palette::SHADOW, panel),
        Transform::from_xyz(0.0, 0.0, 0.1),
    ));
    parts.spawn((
        PixelText::new(words, 1, palette::SHEEP_WHITE),
        Transform::from_xyz(0.0, 0.0, 0.2),
    ));
}

/// Sideways shift that keeps a bubble of `width` over a post at `post_x` inside the level.
pub fn keep_inside(post_x: f32, width: f32, bounds: &LevelBounds) -> f32 {
    let half = width / 2.0 + 1.0 + EDGE;
    let lo = bounds.min.x + half;
    let hi = bounds.max.x - half;
    if lo > hi {
        return 0.0;
    }
    post_x.clamp(lo, hi).round() - post_x
}

fn add_bubbles(mut commands: Commands, signs: Query<Entity, Added<Sign>>) {
    for sign in &signs {
        commands.entity(sign).with_child((
            Name::new("Sign bubble"),
            Bubble {
                sign,
                words: String::new(),
            },
            Transform::from_xyz(0.0, BUBBLE_RISE, BUBBLE_Z),
            Visibility::Hidden,
        ));
    }
}

fn show_bubbles(
    mut commands: Commands,
    (device, settings): (Res<InputDevice>, Option<Res<Settings>>),
    (bounds, tuning): (Res<LevelBounds>, Res<MovementTuning>),
    wolf: Query<&Transform, With<Player>>,
    signs: Query<(Entity, &Sign, &GlobalTransform, Option<&SwingCue>)>,
    traps: Query<(&Trap, &Mech)>,
    mut bubbles: Query<(Entity, &mut Bubble, &mut Visibility, &mut Transform), Without<Player>>,
) {
    // The wolf's transform is the middle of its hitbox.
    let player = wolf.iter().next();
    let reading = player.and_then(|transform| {
        let feet = transform.translation.truncate() - Vec2::new(0.0, tuning.hitbox.y / 2.0);
        sign_in_reach(
            feet,
            signs
                .iter()
                .filter(|(_, _, _, cue)| cue.is_none() || settings.as_ref().is_none_or(|s| s.hints))
                .map(|(entity, _, at, _)| (entity, at.translation().truncate())),
        )
    });
    let touch = *device == InputDevice::Touch;
    for (entity, mut bubble, mut visibility, mut transform) in &mut bubbles {
        let shown = reading == Some(bubble.sign);
        visibility.set_if_neq(if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if !shown {
            continue;
        }
        let Ok((_, sign, at, cue)) = signs.get(bubble.sign) else {
            continue;
        };
        let go = cue.filter(|cue| {
            player.is_some_and(|wolf| {
                let dx = wolf.translation.x - at.translation().x;
                cue.ready(dx, tuning.max_run_speed, traps.iter())
            })
        });
        let words = go.map_or_else(|| sign.words(touch), |cue| cue.go.as_str());
        if bubble.words == words {
            continue;
        }
        bubble.words = words.to_string();
        // Keep the signal clear of the swinging log.
        if cue.is_some() {
            transform.translation.y = 64.0;
        }
        let border = if go.is_some() {
            palette::AMBER
        } else {
            palette::WOLF_GREY
        };
        let panel = panel_size(words);
        transform.translation.x = keep_inside(at.translation().x, panel.x + 2.0, &bounds);
        commands
            .entity(entity)
            .despawn_children()
            .with_children(|parts| spawn_panel(parts, words, border));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bounds(width: f32) -> LevelBounds {
        LevelBounds {
            min: Vec2::ZERO,
            max: Vec2::new(width, 270.0),
        }
    }

    #[test]
    fn the_wolf_reads_the_nearest_sign_in_reach() {
        let mut world = World::new();
        let (a, b) = (world.spawn_empty().id(), world.spawn_empty().id());
        let posts = [(a, Vec2::new(100.0, 32.0)), (b, Vec2::new(150.0, 32.0))];
        assert_eq!(sign_in_reach(Vec2::new(110.0, 32.0), posts), Some(a));
        assert_eq!(sign_in_reach(Vec2::new(135.0, 32.0), posts), Some(b));
        assert_eq!(sign_in_reach(Vec2::new(300.0, 32.0), posts), None);
        // Far above the post (on a ledge two tiles up) does not count.
        assert_eq!(sign_in_reach(Vec2::new(100.0, 70.0), posts), None);
    }

    #[test]
    fn panels_are_even_and_fit_the_words() {
        for words in ["HI", "RED: IT HURTS", "THIS SIGN IS NOT A TRAP"] {
            let size = panel_size(words);
            assert_eq!(size.x % 2.0, 0.0, "{words}");
            assert_eq!(size.y % 2.0, 0.0, "{words}");
            assert!(size.x >= text_width(words) as f32 + PAD.x * 2.0);
        }
    }

    #[test]
    fn bubbles_stay_inside_the_level() {
        let level = bounds(480.0);
        assert_eq!(keep_inside(240.0, 60.0, &level), 0.0);
        // Near the left wall the bubble moves right, by whole pixels.
        let shift = keep_inside(24.0, 60.0, &level);
        assert!(shift > 0.0 && shift.fract() == 0.0);
        assert!(24.0 + shift - 31.0 >= 0.0);
        assert!(keep_inside(470.0, 60.0, &level) < 0.0);
    }
}

//! Wolf and sheep sprites: swap in the drawn frames and pick one each frame from motion.

use bevy::prelude::*;

use super::Art;
use crate::physics::Velocity;
use crate::physics::aabb::Contacts;
use crate::player::{Facing, Player, WolfEye};
use crate::sheep::Sheep;

/// Every frame this module draws, for the startup check and the tests.
pub const KEYS: [&str; 10] = [
    "wolf/idle_0",
    "wolf/idle_1",
    "wolf/run_0",
    "wolf/run_1",
    "wolf/jump",
    "wolf/fall",
    "sheep/idle_0",
    "sheep/idle_1",
    "sheep/run_0",
    "sheep/run_1",
];

/// Below this horizontal speed (px/s) a body counts as standing still.
const STILL_SPEED: f32 = 8.0;
/// Seconds per run frame.
const RUN_FRAME_S: f32 = 0.1;
/// Seconds per idle breath frame.
const IDLE_FRAME_S: f32 = 0.5;
/// The sheep blinks for this long once per `BLINK_EVERY_S`.
const BLINK_S: f32 = 0.15;
const BLINK_EVERY_S: f32 = 2.6;

/// Seconds since this sprite was dressed; drives frame cycling.
#[derive(Component, Debug, Default)]
struct AnimClock(f32);

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (
            dress_wolf,
            hide_placeholder_eye,
            dress_sheep,
            animate_wolf,
            animate_sheep,
        )
            .chain(),
    );
}

/// Which frame the wolf shows, from its velocity, whether it stands on something and
/// how long the animation has run.
pub fn wolf_frame(velocity: Vec2, on_floor: bool, t: f32) -> &'static str {
    if !on_floor {
        return if velocity.y > 0.0 {
            "wolf/jump"
        } else {
            "wolf/fall"
        };
    }
    if velocity.x.abs() > STILL_SPEED {
        return alternate(t, RUN_FRAME_S, "wolf/run_0", "wolf/run_1");
    }
    alternate(t, IDLE_FRAME_S, "wolf/idle_0", "wolf/idle_1")
}

/// Which frame the sheep shows. It blinks now and then while it stands still.
pub fn sheep_frame(velocity: Vec2, t: f32) -> &'static str {
    if velocity.x.abs() > STILL_SPEED {
        return alternate(t, RUN_FRAME_S, "sheep/run_0", "sheep/run_1");
    }
    if t.rem_euclid(BLINK_EVERY_S) < BLINK_S {
        "sheep/idle_1"
    } else {
        "sheep/idle_0"
    }
}

fn alternate(t: f32, frame_s: f32, a: &'static str, b: &'static str) -> &'static str {
    if (t / frame_s).floor() as i64 % 2 == 0 {
        a
    } else {
        b
    }
}

/// Puts a drawn image on a placeholder rectangle at its natural size.
fn dress(sprite: &mut Sprite, image: Handle<Image>) {
    sprite.image = image;
    sprite.custom_size = None;
    sprite.color = Color::WHITE;
}

/// Changes the image only when it differs, so unchanged frames do not re-trigger
/// sprite change detection.
fn show(sprite: &mut Mut<Sprite>, art: &Art, key: &str) {
    if let Some(image) = art.get(key)
        && sprite.image != image
    {
        sprite.image = image;
    }
}

fn dress_wolf(
    mut commands: Commands,
    art: Res<Art>,
    mut wolves: Query<(Entity, &mut Sprite), Added<Player>>,
) {
    let Some(image) = art.get("wolf/idle_0") else {
        return;
    };
    for (entity, mut sprite) in &mut wolves {
        dress(&mut sprite, image.clone());
        commands.entity(entity).insert(AnimClock::default());
    }
}

/// The drawn wolf has its own amber eye, so the placeholder dot goes away.
fn hide_placeholder_eye(art: Res<Art>, mut eyes: Query<&mut Visibility, Added<WolfEye>>) {
    if art.get("wolf/idle_0").is_none() {
        return;
    }
    for mut visibility in &mut eyes {
        *visibility = Visibility::Hidden;
    }
}

fn dress_sheep(
    mut commands: Commands,
    art: Res<Art>,
    mut sheep: Query<(Entity, &mut Sprite), Added<Sheep>>,
) {
    let Some(image) = art.get("sheep/idle_0") else {
        return;
    };
    for (entity, mut sprite) in &mut sheep {
        dress(&mut sprite, image.clone());
        // Facing left: toward a wolf arriving from the start of the stage.
        sprite.flip_x = true;
        commands.entity(entity).insert(AnimClock::default());
    }
}

type WolfParts<'a> = (
    &'a Velocity,
    &'a Contacts,
    &'a Facing,
    &'a mut Sprite,
    &'a mut AnimClock,
);

fn animate_wolf(time: Res<Time>, art: Res<Art>, mut wolves: Query<WolfParts<'_>, With<Player>>) {
    for (velocity, contacts, facing, mut sprite, mut clock) in &mut wolves {
        clock.0 += time.delta_secs();
        show(
            &mut sprite,
            &art,
            wolf_frame(velocity.0, contacts.floor, clock.0),
        );
        let flip = *facing == Facing::Left;
        if sprite.flip_x != flip {
            sprite.flip_x = flip;
        }
    }
}

fn animate_sheep(
    time: Res<Time>,
    art: Res<Art>,
    mut sheep: Query<(&Velocity, &mut Sprite, &mut AnimClock), With<Sheep>>,
) {
    for (velocity, mut sprite, mut clock) in &mut sheep {
        clock.0 += time.delta_secs();
        show(&mut sprite, &art, sheep_frame(velocity.0, clock.0));
        // Keep the last direction while standing still.
        if velocity.0.x.abs() > STILL_SPEED {
            let flip = velocity.0.x < 0.0;
            if sprite.flip_x != flip {
                sprite.flip_x = flip;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wolf_pose_follows_motion() {
        assert_eq!(wolf_frame(Vec2::new(0.0, 200.0), false, 0.0), "wolf/jump");
        assert_eq!(wolf_frame(Vec2::new(90.0, -10.0), false, 0.0), "wolf/fall");
        assert_eq!(wolf_frame(Vec2::new(90.0, 0.0), true, 0.05), "wolf/run_0");
        assert_eq!(wolf_frame(Vec2::new(-90.0, 0.0), true, 0.15), "wolf/run_1");
        assert_eq!(wolf_frame(Vec2::new(3.0, 0.0), true, 0.2), "wolf/idle_0");
        assert_eq!(wolf_frame(Vec2::ZERO, true, 0.7), "wolf/idle_1");
    }

    #[test]
    fn sheep_blinks_only_briefly() {
        assert_eq!(sheep_frame(Vec2::ZERO, 0.05), "sheep/idle_1");
        assert_eq!(sheep_frame(Vec2::ZERO, 1.0), "sheep/idle_0");
        assert_eq!(sheep_frame(Vec2::new(60.0, 0.0), 0.15), "sheep/run_1");
    }
}

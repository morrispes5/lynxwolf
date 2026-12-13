//! Secrets (ROADMAP 6.4). Secret walls (`%`, `crate::level::SecretWall`) are ground tiles
//! with a hairline crack on one of them, faded to half while the wolf is inside, so the
//! player sees they found something; the tiles themselves come from `terrain`, like any
//! ground run. The secret spot is a scrapbook page (`crate::cutscene::SecretSpot`); a coat's
//! totem (M17) is drawn here too.

use bevy::prelude::*;

use super::Art;
use super::actors::dress;
use super::terrain::TerrainTile;
use crate::coats::totem::{CoatTotem, owned, totem_key};
use crate::config::TILE_SIZE;
use crate::cutscene::SecretSpot;
use crate::cutscene::secret::already_found;
use crate::level::ActiveStage;
use crate::level::SecretWall;
use crate::physics::aabb::Aabb;
use crate::physics::{Body, Position};
use crate::player::Player;
use crate::save::Progress;

/// The crack, drawn over the wall's first tile.
pub const CRACK: &str = "objects/crack";
/// The secret page.
pub const PAGE: &str = "objects/page";

/// How see-through a wall is with the wolf inside.
pub const INSIDE_ALPHA: f32 = 0.5;
/// How fast the alpha moves toward its target, per second.
const FADE_PER_S: f32 = 4.0;

/// Marks the crack, so the fade treats it like the tiles.
#[derive(Component, Debug)]
struct Crack;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, (crack_walls, fade_walls, dress_pages, dress_totems));
}

/// A page found on an earlier visit is drawn this see-through.
pub const FOUND_ALPHA: f32 = 0.35;

fn dress_pages(
    art: Res<Art>,
    stage: Option<Res<ActiveStage>>,
    progress: Option<Res<Progress>>,
    mut pages: Query<&mut Sprite, Added<SecretSpot>>,
) {
    let found = stage.is_some_and(|s| already_found(&s, progress.as_deref()));
    for mut sprite in &mut pages {
        if let Some(image) = art.get(PAGE) {
            dress(&mut sprite, image);
        }
        if found {
            sprite.color.set_alpha(FOUND_ALPHA);
        }
    }
}

/// Coat totems (M17) wear their coat's art, faded like a found page once the coat is owned.
fn dress_totems(
    art: Res<Art>,
    stage: Option<Res<ActiveStage>>,
    progress: Option<Res<Progress>>,
    mut totems: Query<(&CoatTotem, &mut Sprite), Added<CoatTotem>>,
) {
    for (totem, mut sprite) in &mut totems {
        if let Some(image) = art.get(&totem_key(totem.coat)) {
            dress(&mut sprite, image);
        }
        if stage
            .as_deref()
            .is_some_and(|s| owned(totem.coat, s, progress.as_deref()))
        {
            sprite.color.set_alpha(FOUND_ALPHA);
        }
    }
}

fn crack_walls(
    mut commands: Commands,
    art: Res<Art>,
    walls: Query<(Entity, &SecretWall), Added<SecretWall>>,
) {
    let Some(image) = art.get(CRACK) else {
        return;
    };
    for (entity, wall) in &walls {
        let x = -(wall.half.x - TILE_SIZE / 2.0);
        commands.entity(entity).with_child((
            Crack,
            Sprite {
                image: image.clone(),
                ..default()
            },
            Transform::from_xyz(x, 0.0, 0.01),
        ));
    }
}

/// Moves `alpha` toward `target` by at most `step`.
pub fn approach(alpha: f32, target: f32, step: f32) -> f32 {
    if alpha < target {
        (alpha + step).min(target)
    } else {
        (alpha - step).max(target)
    }
}

/// What a secret wall fades: its tiles and its crack.
type WallParts = Or<(With<TerrainTile>, With<Crack>)>;

fn fade_walls(
    time: Res<Time<Real>>,
    wolves: Query<(&Position, &Body), With<Player>>,
    walls: Query<(&Position, &SecretWall, &Children)>,
    mut sprites: Query<&mut Sprite, WallParts>,
) {
    let wolf = wolves.iter().next().map(|(p, b)| Aabb::new(p.0, b.half));
    let step = FADE_PER_S * time.delta_secs();
    for (pos, wall, children) in &walls {
        let inside = wolf.is_some_and(|w| w.overlaps(&Aabb::new(pos.0, wall.half)));
        let target = if inside { INSIDE_ALPHA } else { 1.0 };
        for child in children {
            if let Ok(mut sprite) = sprites.get_mut(*child) {
                let alpha = sprite.color.alpha();
                if alpha != target {
                    sprite.color.set_alpha(approach(alpha, target, step));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_scene_draws_art_that_exists() {
        let library = crate::cutscene::CutsceneLibrary::load();
        for (name, scene) in &library.0 {
            for step in &scene.steps {
                for key in step.art_keys() {
                    assert!(
                        super::super::sprite(key).is_some(),
                        "{name}: no art {key:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn approach_stops_at_the_target() {
        assert_eq!(approach(1.0, 0.5, 0.2), 0.8);
        assert_eq!(approach(0.6, 0.5, 0.2), 0.5);
        assert_eq!(approach(0.5, 1.0, 0.2), 0.7);
        assert_eq!(approach(0.9, 1.0, 0.2), 1.0);
    }
}

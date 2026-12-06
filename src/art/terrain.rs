//! Ground and plank tiles. Each ground run becomes one sprite per tile: a mossy top
//! where nothing solid sits above, packed soil below.

use std::collections::HashSet;

use bevy::prelude::*;
use bevy::sprite::SpriteImageMode;

use super::Art;
use crate::config::TILE_SIZE;
use crate::level::{Ground, Plank};
use crate::physics::{Position, Solid};

/// Every tile this module draws, for the startup check and the tests.
pub const KEYS: [&str; 5] = [
    "tiles/top_0",
    "tiles/top_1",
    "tiles/fill_0",
    "tiles/fill_1",
    "tiles/plank",
];

pub fn plugin(app: &mut App) {
    app.add_systems(Update, (dress_ground, dress_planks));
}

/// Grid cell (column, row) of the tile whose center is `center`.
fn cell(center: Vec2) -> IVec2 {
    (center / TILE_SIZE - 0.5).round().as_ivec2()
}

/// The tile image for `cell`: a top tile when the cell above is open. Variants are
/// picked by a fixed hash of the cell so the pattern does not visibly repeat but is the
/// same on every load.
pub fn tile_key(cell: IVec2, solid: &HashSet<IVec2>) -> &'static str {
    let open_above = !solid.contains(&(cell + IVec2::Y));
    let hash = (cell.x.wrapping_mul(73_856_093) ^ cell.y.wrapping_mul(19_349_663)) & 0xff;
    match (open_above, hash % 3 == 0) {
        (true, false) => "tiles/top_0",
        (true, true) => "tiles/top_1",
        (false, false) => "tiles/fill_0",
        (false, true) => "tiles/fill_1",
    }
}

/// Cells covered by one ground run.
fn run_cells(center: Vec2, half: Vec2) -> impl Iterator<Item = IVec2> {
    let first = cell(center - Vec2::new(half.x - TILE_SIZE / 2.0, 0.0));
    let len = (half.x * 2.0 / TILE_SIZE).round() as i32;
    (0..len).map(move |i| first + IVec2::X * i)
}

fn dress_ground(
    mut commands: Commands,
    art: Res<Art>,
    added: Query<(), Added<Ground>>,
    runs: Query<(Entity, &Position, &Solid), With<Ground>>,
) {
    // A level spawns all its ground in one frame; rebuild only then.
    if added.is_empty() || art.get("tiles/fill_0").is_none() {
        return;
    }
    let solid: HashSet<IVec2> = runs
        .iter()
        .flat_map(|(_, pos, s)| run_cells(pos.0, s.half))
        .collect();
    for (entity, pos, s) in &runs {
        let first = cell(pos.0 - Vec2::new(s.half.x - TILE_SIZE / 2.0, 0.0));
        let mut ground = commands.entity(entity);
        ground.remove::<Sprite>();
        for c in run_cells(pos.0, s.half) {
            let Some(image) = art.get(tile_key(c, &solid)) else {
                continue;
            };
            let x = (c.x - first.x) as f32 * TILE_SIZE - (s.half.x - TILE_SIZE / 2.0);
            ground.with_child((Sprite::from_image(image), Transform::from_xyz(x, 0.0, 0.0)));
        }
    }
}

fn dress_planks(art: Res<Art>, mut planks: Query<&mut Sprite, Added<Plank>>) {
    let Some(image) = art.get("tiles/plank") else {
        return;
    };
    for mut sprite in &mut planks {
        sprite.image = image.clone();
        sprite.color = Color::WHITE;
        // Keep the run's width; repeat the 16 px board along it.
        sprite.image_mode = SpriteImageMode::Tiled {
            tile_x: true,
            tile_y: false,
            stretch_value: 1.0,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn top_tiles_only_where_open_above() {
        let solid: HashSet<IVec2> = [IVec2::new(0, 0), IVec2::new(0, 1), IVec2::new(1, 0)]
            .into_iter()
            .collect();
        assert!(tile_key(IVec2::new(0, 1), &solid).starts_with("tiles/top"));
        assert!(tile_key(IVec2::new(1, 0), &solid).starts_with("tiles/top"));
        assert!(tile_key(IVec2::new(0, 0), &solid).starts_with("tiles/fill"));
    }

    #[test]
    fn runs_cover_their_cells() {
        // Columns 2..5 of row 1: centers at 40..88, run center x = 64.
        let cells: Vec<IVec2> = run_cells(Vec2::new(64.0, 24.0), Vec2::new(32.0, 8.0)).collect();
        assert_eq!(cells, (2..6).map(|x| IVec2::new(x, 1)).collect::<Vec<_>>());
    }
}

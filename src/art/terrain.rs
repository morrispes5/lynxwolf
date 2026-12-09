//! Ground and plank tiles. Each ground run, and each fake ground trap, becomes one
//! sprite per tile: a mossy top where nothing solid sits above, packed soil below.

use std::collections::HashSet;

use bevy::prelude::*;
use bevy::sprite::SpriteImageMode;

use super::Art;
use super::mood_extras::tint_color;
use crate::config::TILE_SIZE;
use crate::level::data::{Biome, Mood};
use crate::level::{ActiveStage, Ground, Plank, SecretWall};
use crate::physics::{Position, Solid};
use crate::traps::Trap;
use crate::traps::behaviors::fake_ground_shade;
use crate::traps::kinds::{TrapKind, effective_telegraph};

/// Every tile this module draws, for the startup check and the tests.
pub const KEYS: [&str; 13] = [
    FOREST[0],
    FOREST[1],
    FOREST[2],
    FOREST[3],
    "tiles/plank",
    ROCKY[0],
    ROCKY[1],
    ROCKY[2],
    ROCKY[3],
    LOGS[0],
    LOGS[1],
    LOGS[2],
    LOGS[3],
];

/// A biome's ground tiles: two tops (open above) and two fills.
type Sheet = [&'static str; 4];
const FOREST: Sheet = ["tiles/top_0", "tiles/top_1", "tiles/fill_0", "tiles/fill_1"];
const ROCKY: Sheet = ["rocky/top_0", "rocky/top_1", "rocky/fill_0", "rocky/fill_1"];
const LOGS: Sheet = ["logs/top_0", "logs/top_1", "logs/fill_0", "logs/fill_1"];

fn sheet(biome: Biome) -> Sheet {
    match biome {
        Biome::Forest => FOREST,
        Biome::Rocky => ROCKY,
        Biome::Logs => LOGS,
    }
}

pub fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        (dress_ground, shade_fake_ground, dress_planks).chain(),
    );
}

/// Grid cell (column, row) of the tile whose center is `center`.
fn cell(center: Vec2) -> IVec2 {
    (center / TILE_SIZE - 0.5).round().as_ivec2()
}

/// The tile image for `cell` in `biome`: a top tile when the cell above is open.
/// Variants are picked by a fixed hash of the cell so the pattern does not visibly repeat
/// but is the same on every load. Fake ground goes through here too, so it always looks
/// like the ground around it.
pub fn tile_key(cell: IVec2, solid: &HashSet<IVec2>, biome: Biome) -> &'static str {
    let open_above = !solid.contains(&(cell + IVec2::Y));
    let hash = (cell.x.wrapping_mul(73_856_093) ^ cell.y.wrapping_mul(19_349_663)) & 0xff;
    let [top_0, top_1, fill_0, fill_1] = sheet(biome);
    match (open_above, hash % 3 == 0) {
        (true, false) => top_0,
        (true, true) => top_1,
        (false, false) => fill_0,
        (false, true) => fill_1,
    }
}

/// Cells covered by one ground run.
fn run_cells(center: Vec2, half: Vec2) -> impl Iterator<Item = IVec2> {
    let first = cell(center - Vec2::new(half.x - TILE_SIZE / 2.0, 0.0));
    let len = (half.x * 2.0 / TILE_SIZE).round() as i32;
    (0..len).map(move |i| first + IVec2::X * i)
}

/// Marks one drawn tile (a child of a ground run or of fake ground).
#[derive(Component, Debug)]
pub(super) struct TerrainTile;

fn is_fake_ground(trap: &Trap) -> bool {
    matches!(trap.kind, TrapKind::FakeGround { .. })
}

/// Tint for fake ground's tiles: the stage's light times the same shading its placeholder
/// got from the trap plugin, so the telegraph reads the same with art and next to real
/// ground in the same light.
fn fake_tint(trap: &Trap, mood: Mood) -> Color {
    let shade = fake_ground_shade(effective_telegraph(trap.telegraph, trap.deaths_caused));
    tint_color(mood, shade)
}

/// A ground run as the dressing system needs it.
type GroundRun<'a> = (
    Entity,
    &'a Position,
    AnyOf<(&'a Solid, &'a SecretWall)>,
    Ref<'a, Ground>,
    &'a mut Sprite,
);

/// Half size of a ground run: a solid one, or a secret wall that has no collider.
fn run_half(shape: (Option<&Solid>, Option<&SecretWall>)) -> Vec2 {
    match shape {
        (Some(solid), _) => solid.half,
        (None, Some(wall)) => wall.half,
        (None, None) => Vec2::ZERO,
    }
}

fn dress_ground(
    mut commands: Commands,
    art: Res<Art>,
    stage: Option<Res<ActiveStage>>,
    mut runs: Query<GroundRun<'_>, Without<Trap>>,
    mut traps: Query<(Entity, Ref<Trap>, &mut Sprite)>,
) {
    let fresh = runs.iter().any(|r| r.3.is_added())
        || traps
            .iter()
            .any(|(_, t, _)| t.is_added() && is_fake_ground(&t));
    if !fresh || art.get("tiles/fill_0").is_none() {
        return;
    }
    let biome = stage.as_ref().map_or(Biome::Forest, |s| s.biome);
    let mood = stage.map_or(Mood::Night, |s| s.mood);
    // Fake ground counts as ground here: it must be drawn exactly like its neighbors.
    let mut solid: HashSet<IVec2> = HashSet::new();
    for (_, pos, shape, _, _) in &runs {
        solid.extend(run_cells(pos.0, run_half(shape)));
    }
    for (_, trap, _) in traps.iter().filter(|(_, t, _)| is_fake_ground(t)) {
        solid.extend(run_cells(trap.home, trap.size / 2.0));
    }
    for (entity, pos, shape, ground, mut sprite) in &mut runs {
        if ground.is_added() {
            let tiles = Tiles {
                center: pos.0,
                half: run_half(shape),
                tint: tint_color(mood, 1.0),
                biome,
            };
            tiles.attach(&mut commands, entity, &mut sprite, &solid, &art);
        }
    }
    for (entity, trap, mut sprite) in &mut traps {
        if trap.is_added() && is_fake_ground(&trap) {
            let tiles = Tiles {
                center: trap.home,
                half: trap.size / 2.0,
                tint: fake_tint(&trap, mood),
                biome,
            };
            tiles.attach(&mut commands, entity, &mut sprite, &solid, &art);
        }
    }
}

/// One row of tiles to draw as children of a solid.
struct Tiles {
    center: Vec2,
    half: Vec2,
    tint: Color,
    biome: Biome,
}

impl Tiles {
    /// Replaces the placeholder rectangle with one tile sprite per cell.
    ///
    /// The placeholder shrinks to nothing instead of losing its `Sprite`: Bevy draws a
    /// sprite through a mesh it attaches once, which stays (and keeps drawing the old
    /// rectangle) if the `Sprite` is removed. Fake ground also keeps getting its color
    /// set by the trap plugin, which must not bring the rectangle back.
    fn attach(
        &self,
        commands: &mut Commands,
        entity: Entity,
        placeholder: &mut Sprite,
        solid: &HashSet<IVec2>,
        art: &Art,
    ) {
        placeholder.custom_size = Some(Vec2::ZERO);
        let first = cell(self.center - Vec2::new(self.half.x - TILE_SIZE / 2.0, 0.0));
        let mut parent = commands.entity(entity);
        for c in run_cells(self.center, self.half) {
            let Some(image) = art.get(tile_key(c, solid, self.biome)) else {
                continue;
            };
            let x = (c.x - first.x) as f32 * TILE_SIZE - (self.half.x - TILE_SIZE / 2.0);
            parent.with_child((
                TerrainTile,
                Sprite {
                    image,
                    color: self.tint,
                    ..default()
                },
                Transform::from_xyz(x, 0.0, 0.0),
            ));
        }
    }
}

/// Re-tints fake ground when its telegraph gets stronger after it has killed.
fn shade_fake_ground(
    stage: Option<Res<ActiveStage>>,
    traps: Query<(&Trap, &Children), Changed<Trap>>,
    mut tiles: Query<&mut Sprite, With<TerrainTile>>,
) {
    let mood = stage.map_or(Mood::Night, |s| s.mood);
    for (trap, children) in &traps {
        if !is_fake_ground(trap) {
            continue;
        }
        let tint = fake_tint(trap, mood);
        for child in children {
            if let Ok(mut sprite) = tiles.get_mut(*child)
                && sprite.color != tint
            {
                sprite.color = tint;
            }
        }
    }
}

fn dress_planks(
    art: Res<Art>,
    stage: Option<Res<ActiveStage>>,
    mut planks: Query<&mut Sprite, Added<Plank>>,
) {
    let Some(image) = art.get("tiles/plank") else {
        return;
    };
    let tint = tint_color(stage.map_or(Mood::Night, |s| s.mood), 1.0);
    for mut sprite in &mut planks {
        sprite.image = image.clone();
        sprite.color = tint;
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
        let key = |c: IVec2| tile_key(c, &solid, Biome::Forest);
        assert!(key(IVec2::new(0, 1)).starts_with("tiles/top"));
        assert!(key(IVec2::new(1, 0)).starts_with("tiles/top"));
        assert!(key(IVec2::new(0, 0)).starts_with("tiles/fill"));
    }

    #[test]
    fn each_biome_draws_from_its_own_sheet() {
        let solid: HashSet<IVec2> = [IVec2::ZERO].into_iter().collect();
        for (biome, prefix) in [
            (Biome::Forest, "tiles/"),
            (Biome::Rocky, "rocky/"),
            (Biome::Logs, "logs/"),
        ] {
            for x in 0..8 {
                let key = tile_key(IVec2::new(x, 0), &solid, biome);
                assert!(key.starts_with(prefix), "{biome:?}: {key}");
            }
        }
    }

    #[test]
    fn runs_cover_their_cells() {
        // Columns 2..5 of row 1: centers at 40..88, run center x = 64.
        let cells: Vec<IVec2> = run_cells(Vec2::new(64.0, 24.0), Vec2::new(32.0, 8.0)).collect();
        assert_eq!(cells, (2..6).map(|x| IVec2::new(x, 1)).collect::<Vec<_>>());
    }
}

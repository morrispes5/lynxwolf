//! A level as the reach search sees it: what holds the wolf up, what throws it, where the
//! wind blows and where burrows lead. How moving things are simplified: `mod.rs`.

use std::collections::{BTreeSet, HashMap};

use bevy::math::Vec2;

use lynxwolf::config::TILE_SIZE;
use lynxwolf::level::data::Level;
use lynxwolf::objects::{ObjectKind, SPRING_BOOST, SPRING_SIZE};
use lynxwolf::physics::aabb::Aabb;
use lynxwolf::traps::kinds::TrapKind;

/// A grid tile, (column, row from the top).
pub type Tile = (i32, i32);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Block {
    /// Ground.
    Full,
    /// Holds from above only.
    Plank,
    /// Holds from above, or is gone.
    Soft,
    /// Throws the wolf up at this many times its jump speed.
    Launcher(f32),
    /// A spring: the same, but low.
    Spring,
}

pub struct Grid {
    blocks: HashMap<Tile, Block>,
    /// Ground that gives way under a wolf that rests on it.
    pub brittle: BTreeSet<Tile>,
    /// Every tile a moving platform passes through.
    pub lifts: BTreeSet<Tile>,
    /// Shut doors. A door the search may pass is left out.
    doors: Vec<Tile>,
    /// Burrow mouths and where each lets out, in px.
    pub burrows: Vec<(Vec2, Vec2)>,
    /// Zones of wind and how hard they push.
    pub gusts: Vec<(Aabb, f32)>,
    pub height: i32,
}

impl Grid {
    /// `half` is half the wolf's size.
    pub fn new(level: &Level, half: Vec2) -> Self {
        let layout = &level.layout;
        let height = layout.height as i32;
        let mut blocks = HashMap::new();
        let mut gusts = Vec::new();
        let mut brittle = BTreeSet::new();
        let mut lifts = BTreeSet::new();
        for row in 0..layout.height {
            for col in 0..layout.width {
                let tile = (col as i32, height - 1 - row as i32);
                if layout.is_solid(col, row) {
                    blocks.insert(tile, Block::Full);
                } else if layout.is_platform(col, row) {
                    blocks.insert(tile, Block::Plank);
                }
            }
        }
        // Where something dropped from a tile comes to rest.
        let landing = |(col, row): (usize, usize)| {
            let below = (row..layout.height).find(|r| {
                let (c, r) = level.from_top((col, *r));
                layout.is_solid(c, r)
            });
            (col as i32, below.unwrap_or(row + 1) as i32 - 1)
        };
        for trap in &level.data.traps {
            let at = (trap.at.0 as i32, trap.at.1 as i32);
            let wide = trap.width as i32;
            let mut put = |dx: i32, dy: i32, block: Block| {
                blocks.entry((at.0 + dx, at.1 + dy)).or_insert(block);
            };
            match trap.kind {
                TrapKind::FakeGround { .. } | TrapKind::GhostBlocks { .. } => {
                    (0..wide).for_each(|dx| put(dx, 0, Block::Soft));
                    brittle.extend((0..wide).map(|dx| (at.0 + dx, at.1)));
                }
                TrapKind::BounceBale { boost } => {
                    (0..wide).for_each(|dx| put(dx, 0, Block::Launcher(boost)));
                }
                TrapKind::TrollPlatform {
                    path_tiles,
                    vertical,
                    ..
                } => {
                    let far = path_tiles.abs();
                    for step in 0..=far {
                        let step = step * path_tiles.signum();
                        for dx in 0..wide {
                            // A path up is positive; rows count down.
                            let (x, y) = if vertical {
                                (dx, -step)
                            } else {
                                (dx + step, 0)
                            };
                            put(x, y, Block::Soft);
                            lifts.insert((at.0 + x, at.1 + y));
                        }
                    }
                }
                TrapKind::FallingCrate { .. } => {
                    let rest = landing(trap.at);
                    put(0, rest.1 - at.1, Block::Full);
                    // Not a place to stop, with it still up there.
                    brittle.extend((-1..=1).map(|dx| (at.0 + dx, rest.1 + 1)));
                }
                TrapKind::WindGust {
                    force, height: h, ..
                } => {
                    let low = Vec2::new(at.0 as f32, (height - 1 - at.1) as f32) * TILE_SIZE;
                    let half = Vec2::new(wide as f32, h as f32) * TILE_SIZE / 2.0;
                    gusts.push((Aabb::new(low + half, half), force));
                }
                _ => {}
            }
        }
        for object in &level.data.objects {
            let at = (object.at.0 as i32, object.at.1 as i32);
            match object.kind {
                ObjectKind::Spring => {
                    blocks.insert(at, Block::Spring);
                }
                ObjectKind::Rope { .. } => {
                    blocks.insert(landing(object.at), Block::Plank);
                }
                _ => {}
            }
        }
        Self {
            blocks,
            brittle,
            lifts,
            doors: Vec::new(),
            burrows: burrows(level, half),
            gusts,
            height,
        }
    }

    /// Doors whose lever id is not in `open` stand in the way.
    pub fn shut_doors(&mut self, level: &Level, open: &[u8]) {
        self.doors = level
            .data
            .objects
            .iter()
            .filter_map(|o| match o.kind {
                ObjectKind::Door { id, height } if !open.contains(&id) => {
                    Some((0..i32::from(height)).map(move |up| (o.at.0 as i32, o.at.1 as i32 - up)))
                }
                _ => None,
            })
            .flatten()
            .collect();
    }

    /// The boxes next to `body`: ground, and what only holds from above.
    pub fn near(&self, body: Aabb, fallen: bool) -> (Vec<Aabb>, Vec<Aabb>) {
        let (mut full, mut planks) = (Vec::new(), Vec::new());
        for (tile, center) in self.tiles_near(body) {
            let square = Aabb::new(center, Vec2::splat(TILE_SIZE / 2.0));
            if self.doors.contains(&tile) {
                full.push(square);
            }
            match self.blocks.get(&tile) {
                Some(Block::Full | Block::Launcher(_)) => full.push(square),
                Some(Block::Spring) => full.push(spring_box(center)),
                Some(Block::Plank) => planks.push(square),
                Some(Block::Soft) if !fallen => planks.push(square),
                _ => {}
            }
        }
        (full, planks)
    }

    /// Everything under these feet is one of `tiles`.
    pub fn stands_only_on(&self, feet: Aabb, tiles: &BTreeSet<Tile>) -> bool {
        let mut under = self
            .tiles_near(feet)
            .filter(|(_, c)| feet.is_standing_on(&Aabb::new(*c, Vec2::splat(TILE_SIZE / 2.0))))
            .filter(|(tile, _)| self.blocks.contains_key(tile))
            .peekable();
        under.peek().is_some() && under.all(|(tile, _)| tiles.contains(&tile))
    }

    /// How hard what is under these feet throws the wolf up, in times its jump speed.
    pub fn launcher_under(&self, feet: Aabb) -> Option<f32> {
        self.tiles_near(feet).find_map(|(tile, center)| {
            let square = Aabb::new(center, Vec2::splat(TILE_SIZE / 2.0));
            match self.blocks.get(&tile) {
                Some(Block::Spring) if feet.is_standing_on(&spring_box(center)) => {
                    Some(SPRING_BOOST)
                }
                Some(Block::Launcher(boost)) if feet.is_standing_on(&square) => Some(*boost),
                _ => None,
            }
        })
    }

    fn tiles_near(&self, body: Aabb) -> impl Iterator<Item = (Tile, Vec2)> + '_ {
        let low = ((body.min() - 6.0) / TILE_SIZE).floor();
        let high = ((body.max() + 6.0) / TILE_SIZE).floor();
        (low.x as i32..=high.x as i32).flat_map(move |col| {
            (low.y as i32..=high.y as i32).map(move |up| {
                let center = (Vec2::new(col as f32, up as f32) + 0.5) * TILE_SIZE;
                ((col, self.height - 1 - up), center)
            })
        })
    }
}

/// A spring is lower than the tile it stands in.
fn spring_box(center: Vec2) -> Aabb {
    let low = center - Vec2::new(0.0, (TILE_SIZE - SPRING_SIZE.y) / 2.0);
    Aabb::new(low, SPRING_SIZE / 2.0)
}

/// Burrow mouths and where each lets out, in px.
fn burrows(level: &Level, half: Vec2) -> Vec<(Vec2, Vec2)> {
    let place = |at: (usize, usize)| {
        let (col, row) = level.from_top(at);
        (Vec2::new(col as f32, row as f32) + 0.5) * TILE_SIZE
    };
    let mouths: Vec<(u8, Vec2)> = level
        .data
        .objects
        .iter()
        .filter_map(|o| match o.kind {
            ObjectKind::Burrow { id } => Some((id, place(o.at))),
            _ => None,
        })
        .collect();
    let out_of = |mouth: Vec2| mouth + Vec2::new(0.0, half.y - TILE_SIZE / 2.0);
    let mut ways = Vec::new();
    for (i, (id, mouth)) in mouths.iter().enumerate() {
        for (j, (other, out)) in mouths.iter().enumerate() {
            if i != j && id == other {
                ways.push((*mouth, out_of(*out)));
            }
        }
    }
    ways
}

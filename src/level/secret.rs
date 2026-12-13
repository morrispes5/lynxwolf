//! Secrets in the level file (ROADMAP 6.4): the secret walls (`%`) and the stage's secret
//! spot. The gameplay side of the spot lives in `crate::cutscene::secret`.

use serde::Deserialize;

use super::data::Level;

type Tile = (usize, usize);

/// `secret: Some((at: (col, row), scene: "stage_03"))` in a level file.
#[derive(Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SecretDef {
    /// Tile (column, row from top) the page floats in.
    pub at: (usize, usize),
    /// The scene it plays: a file in `assets/cutscenes/` without `.ron`.
    pub scene: String,
}

/// The page floats in open air, off the spawn, the checkpoints and the sheep. Whether the
/// scene exists is checked by `tests/cutscenes.rs`, which sees both libraries.
pub fn check_secret(level: &Level) -> Result<(), String> {
    let Some(secret) = &level.data.secret else {
        return Ok(());
    };
    check_spot(level, secret.at, "secret")?;
    let name = &secret.scene;
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return Err(format!("secret scene {name:?} is not a plain file name"));
    }
    Ok(())
}

/// A pickup (`what`) at `at` floats in open air inside the grid, off the spawn, the
/// checkpoints and the sheep.
pub(super) fn check_spot(level: &Level, at: Tile, what: &str) -> Result<(), String> {
    let layout = &level.layout;
    if at.0 >= layout.width || at.1 >= layout.height {
        return Err(format!("{what} at {at:?} is outside the grid"));
    }
    let tile = level.from_top(at);
    if layout.is_floor(tile.0, tile.1) {
        return Err(format!("{what} at {at:?} is inside solid ground"));
    }
    if tile == layout.spawn || layout.checkpoints.contains(&tile) || at == level.data.sheep.at {
        return Err(format!(
            "{what} at {at:?} is on the spawn, a checkpoint or the sheep"
        ));
    }
    Ok(())
}

/// A secret wall is a friendly trick, not a trap: each block of `%` tiles must hide in
/// ground (touch a solid tile on some side), and the wolf who walks into it must land on a
/// floor below, never fall out of the level.
pub fn check_secret_walls(level: &Level) -> Result<(), String> {
    let layout = &level.layout;
    let mut left: Vec<Tile> = layout
        .secrets
        .iter()
        .flat_map(|run| (run.col..run.col + run.len).map(move |c| (c, run.row)))
        .collect();
    let top = |(c, r): Tile| (c, layout.height - 1 - r);
    for &(c, r) in &left {
        if !(0..r).any(|below| layout.is_floor(c, below)) {
            return Err(format!(
                "secret wall at {:?} has no floor below it: the wolf would fall out",
                top((c, r))
            ));
        }
    }
    let near = |(c, r): Tile| {
        [
            (c.wrapping_sub(1), r),
            (c + 1, r),
            (c, r + 1),
            (c, r.wrapping_sub(1)),
        ]
    };
    // One block at a time: grow it from any tile, then check it touches ground.
    while let Some(first) = left.pop() {
        let mut block = vec![first];
        let mut i = 0;
        while i < block.len() {
            for next in near(block[i]) {
                if let Some(at) = left.iter().position(|&t| t == next) {
                    block.push(left.swap_remove(at));
                }
            }
            i += 1;
        }
        let hidden = block
            .iter()
            .any(|&t| near(t).into_iter().any(|(c, r)| layout.is_solid(c, r)));
        if !hidden {
            return Err(format!(
                "secret wall at {:?} touches no ground; hide it inside a wall or a floor",
                top(first)
            ));
        }
    }
    Ok(())
}

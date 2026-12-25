//! A trophy's emblem, requirement and progress on the shelf.

use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::art::{Art, CUP, CUP_DIM, trophy_icon};
use crate::config::palette;
use crate::flow::trophies::CELL_SIZE;
use crate::trophies::{Score, Trophy};
use crate::ui::menu::text;

pub(super) fn draw(
    root: &mut ChildSpawnerCommands,
    art: Option<&Art>,
    trophy: &Trophy,
    score: Score,
    at: Vec2,
) {
    let won = score.won();
    let plate = palette::STONE.with_alpha(if won { 0.9 } else { 0.3 });
    root.spawn((
        Sprite::from_color(plate, CELL_SIZE),
        Transform::from_translation(at.extend(0.2)),
    ));
    let left = at.x - CELL_SIZE.x / 2.0;
    let key = trophy_icon(trophy.goal);
    let key = if !won && key == CUP { CUP_DIM } else { key };
    if let Some(image) = art.and_then(|a| a.get(key)) {
        let mut badge = Sprite::from_image(image);
        if !won && key != CUP_DIM {
            badge.color = palette::WOLF_GREY;
        }
        root.spawn((badge, Transform::from_xyz(left + 12.0, at.y, 1.0)));
    }
    let name = if won {
        palette::AMBER
    } else {
        palette::SHEEP_WHITE
    };
    let line = if won {
        palette::SHEEP_WHITE
    } else {
        palette::WOLF_GREY
    };
    let x = left + 24.0;
    let top = at.y + 6.0;
    root.spawn(text(
        trophy.name,
        1,
        name,
        Anchor::CENTER_LEFT,
        Vec2::new(x, top),
    ));
    root.spawn(text(
        trophy.line,
        1,
        line,
        Anchor::CENTER_LEFT,
        Vec2::new(x, at.y - 4.0),
    ));
    root.spawn(text(
        super::progress_line(score),
        1,
        name,
        Anchor::CENTER_RIGHT,
        Vec2::new(at.x + CELL_SIZE.x / 2.0 - 6.0, top),
    ));
    let width = CELL_SIZE.x - 30.0;
    let fill = (width * score.have as f32 / score.need.max(1) as f32).round();
    for (length, color, z) in [(width, palette::SHADOW, 0.3), (fill, palette::AMBER, 0.4)] {
        if length > 0.0 {
            root.spawn((
                Sprite::from_color(color, Vec2::new(length, 1.0)),
                Transform::from_xyz(x + length / 2.0, at.y - 10.0, z),
            ));
        }
    }
}

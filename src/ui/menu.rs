//! Stage select and win screen, drawn with the bitmap font. The logic (cursor, locks, state
//! changes) is in `crate::flow`; this file only draws it.
//!
//! Menus are camera children, like the HUD, so they stay put whatever the camera did last.

use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::art::mood_extras::dawn_image;
use crate::art::{Art, ICON_CHECKPOINT};
use crate::camera::MainCamera;
use crate::config::{VIEW_HEIGHT, VIEW_WIDTH, palette};
use crate::death::DeathCounter;
use crate::flow::hits::{CELL, STAGES_BACK, STAGES_BOARD, cell_center};
use crate::flow::{GameState, StageCursor, is_unlocked};
use crate::leaderboard::BoardConfig;
use crate::level::LevelLibrary;
use crate::save::Progress;
use crate::ui::font::{LOCK, SKULL};
use crate::ui::hud::total_deaths_text;
use crate::ui::screens::button;
use crate::ui::text::PixelText;
use crate::ui::touch_view::{KeyboardOnly, TouchOnly};

/// In front of the (empty) stage, behind nothing.
const MENU_Z: f32 = 200.0;
/// Width of the highlight frame around the selected cell.
const FRAME: f32 = 2.0;

/// Root of whichever menu is on screen.
#[derive(Component, Debug)]
struct MenuRoot;

/// Draws the menus for their game states.
pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            draw_stage_select.run_if(in_state(GameState::StageSelect)),
        )
        .add_systems(OnEnter(GameState::Won), draw_win_screen)
        .add_systems(OnExit(GameState::StageSelect), clear_menu)
        .add_systems(OnExit(GameState::Won), clear_menu);
    }
}

pub(super) fn text(
    content: impl Into<String>,
    scale: u32,
    color: Color,
    anchor: Anchor,
    at: Vec2,
) -> impl Bundle {
    (
        PixelText::new(content, scale, color),
        anchor,
        Transform::from_translation(at.extend(1.0)),
    )
}

fn clear_menu(mut commands: Commands, menus: Query<Entity, With<MenuRoot>>) {
    for menu in &menus {
        commands.entity(menu).despawn();
    }
}

/// Redraws the whole stage select when the cursor moves. Ten cells of text are cheap to
/// rebuild, and one code path is easier to keep right than per-cell updates.
fn draw_stage_select(
    mut commands: Commands,
    cursor: Res<StageCursor>,
    (library, progress, counter, config): (
        Res<LevelLibrary>,
        Res<Progress>,
        Res<DeathCounter>,
        Option<Res<BoardConfig>>,
    ),
    art: Option<Res<Art>>,
    cameras: Query<Entity, With<MainCamera>>,
    menus: Query<Entity, With<MenuRoot>>,
) {
    if !cursor.is_changed() && !progress.is_changed() && !menus.is_empty() {
        return;
    }
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    for menu in &menus {
        commands.entity(menu).despawn();
    }

    let stages = library.stages();
    let top = VIEW_HEIGHT / 2.0 - 12.0;
    let bottom = -VIEW_HEIGHT / 2.0 + 10.0;
    commands.entity(camera).with_children(|menu| {
        menu.spawn((
            Name::new("Stage select"),
            MenuRoot,
            Transform::from_xyz(0.0, 0.0, MENU_Z),
            Visibility::default(),
        ))
        .with_children(|root| {
            root.spawn(text(
                "LYNXWOLF",
                3,
                palette::WOLF_GREY,
                Anchor::TOP_CENTER,
                Vec2::new(0.0, top),
            ));
            root.spawn(text(
                "PICK A STAGE",
                1,
                palette::AMBER,
                Anchor::TOP_CENTER,
                Vec2::new(0.0, top - 24.0),
            ));

            for (i, stage) in stages.iter().enumerate() {
                let center = cell_center(i);
                let open = is_unlocked(stage, &progress);
                if i == cursor.0 {
                    root.spawn((
                        Sprite::from_color(palette::AMBER, CELL + Vec2::splat(FRAME * 2.0)),
                        Transform::from_translation(center.extend(0.0)),
                    ));
                }
                // Locked stages are dark grey so they read as "not yet" (GAME_DESIGN 10).
                let fill = if open {
                    palette::STONE
                } else {
                    palette::NIGHT_FOG
                };
                root.spawn((
                    Sprite::from_color(fill, CELL),
                    Transform::from_translation(center.extend(0.5)),
                ));
                let (label, color) = if !open {
                    (LOCK.to_string(), palette::STONE)
                } else if progress.cleared.contains(&stage.id) {
                    (stage.id.to_string(), palette::AMBER)
                } else {
                    (stage.id.to_string(), palette::SHEEP_WHITE)
                };
                root.spawn(text(label, 3, color, Anchor::CENTER, center));
                // A small flag in the corner of a cleared stage, besides its amber number.
                if open && progress.cleared.contains(&stage.id) {
                    let at = center + CELL / 2.0 - Vec2::splat(9.0);
                    if let Some(image) = art.as_deref().and_then(|a| a.get(ICON_CHECKPOINT)) {
                        root.spawn((
                            Sprite::from_image(image),
                            Transform::from_translation(at.extend(1.0)),
                        ));
                    }
                }
            }

            if let Some(stage) = stages.get(cursor.0) {
                let open = is_unlocked(stage, &progress);
                let name = if open {
                    stage.name.clone()
                } else {
                    "LOCKED".to_owned()
                };
                root.spawn(text(
                    name,
                    2,
                    palette::SHEEP_WHITE,
                    Anchor::TOP_CENTER,
                    Vec2::new(0.0, -54.0),
                ));
                if open {
                    root.spawn(text(
                        format!("{SKULL} {}", counter.stage(stage.id)),
                        2,
                        palette::AMBER,
                        Anchor::TOP_CENTER,
                        Vec2::new(0.0, -74.0),
                    ));
                }
            }

            root.spawn(text(
                total_deaths_text(counter.total),
                1,
                palette::WOLF_GREY,
                Anchor::BOTTOM_LEFT,
                Vec2::new(-232.0, bottom),
            ));
            root.spawn((
                KeyboardOnly,
                text(
                    "ARROWS: PICK   ENTER: PLAY   ESC: BACK",
                    1,
                    palette::WOLF_GREY,
                    Anchor::BOTTOM_RIGHT,
                    Vec2::new(232.0, bottom),
                ),
            ));
            root.spawn((
                TouchOnly,
                text(
                    "TAP A STAGE TO PLAY",
                    1,
                    palette::WOLF_GREY,
                    Anchor::BOTTOM_CENTER,
                    Vec2::new(0.0, bottom),
                ),
            ));
            button(root, &STAGES_BACK);
            if config.as_ref().is_some_and(|c| c.enabled()) {
                button(root, &STAGES_BOARD);
            }
        });
    });
}

/// Shown once after the last stage, over the dawn after the night of ten stages. Enter
/// goes back to the stage select.
fn draw_win_screen(
    mut commands: Commands,
    art: Option<Res<Art>>,
    mut images: ResMut<Assets<Image>>,
    counter: Res<DeathCounter>,
    progress: Res<Progress>,
    library: Res<LevelLibrary>,
    cameras: Query<Entity, With<MainCamera>>,
) {
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    let deaths = format!("{SKULL} TOTAL DEATHS: {}", counter.total);
    let cleared = cleared_line(progress.cleared.len(), library.stages().len());
    let lines = [
        ("THE SHEEP WAS REAL", 3, palette::SHEEP_WHITE, 60.0),
        (cleared.as_str(), 2, palette::WOLF_GREY, 30.0),
        (deaths.as_str(), 2, palette::AMBER, 0.0),
        ("TRUST NOTHING WITH WOOL.", 1, palette::WOLF_GREY, -34.0),
    ];
    commands.entity(camera).with_children(|menu| {
        menu.spawn((
            Name::new("Win screen"),
            MenuRoot,
            Transform::from_xyz(0.0, 0.0, MENU_Z),
            Visibility::default(),
        ))
        .with_children(|root| {
            root.spawn((
                Sprite {
                    image: images.add(dawn_image()),
                    custom_size: Some(Vec2::new(VIEW_WIDTH, VIEW_HEIGHT)),
                    ..default()
                },
                Transform::from_xyz(0.0, 0.0, -0.5),
            ));
            if let Some(art) = art {
                for (key, x, flip) in [
                    ("portraits/wolf_clear", -176.0, false),
                    ("portraits/sheep_smirk", 176.0, true),
                ] {
                    if let Some(image) = art.get(key) {
                        root.spawn((
                            Sprite {
                                image,
                                flip_x: flip,
                                ..default()
                            },
                            Transform::from_xyz(x, -16.0, 1.0),
                        ));
                    }
                }
            }
            for (line, scale, color, y) in lines {
                root.spawn(text(line, scale, color, Anchor::CENTER, Vec2::new(0.0, y)));
            }
            let at = Vec2::new(0.0, -80.0);
            root.spawn((
                KeyboardOnly,
                text(
                    "ENTER: STAGE SELECT",
                    1,
                    palette::WOLF_GREY,
                    Anchor::CENTER,
                    at,
                ),
            ));
            root.spawn((
                TouchOnly,
                text("TAP TO GO ON", 1, palette::WOLF_GREY, Anchor::CENTER, at),
            ));
        });
    });
}

/// The win screen's progress line. Only claims every stage when the save says so: the
/// playtest shortcut (Tab, see `crate::dev`) can reach the last stage without clearing the others.
fn cleared_line(cleared: usize, stages: usize) -> String {
    if cleared >= stages {
        "ALL STAGES CLEARED".to_string()
    } else {
        format!("{cleared} OF {stages} STAGES CLEARED")
    }
}

#[cfg(test)]
mod tests {
    use super::cleared_line;

    #[test]
    fn win_line_counts_real_clears() {
        assert_eq!(cleared_line(10, 10), "ALL STAGES CLEARED");
        assert_eq!(cleared_line(4, 10), "4 OF 10 STAGES CLEARED");
    }
}

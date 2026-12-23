//! Stage select and win screen, drawn with the bitmap font. The logic (cursor, locks, state
//! changes) is in `crate::flow`; this file only draws it.
//!
//! Menus are camera children, like the HUD, so they stay put whatever the camera did last.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::art::Art;
use crate::camera::MainCamera;
use crate::config::{VIEW_HEIGHT, palette};
use crate::death::DeathCounter;
use crate::flow::hits::{
    CELL, STAGES_BACK, STAGES_BOARD, STAGES_NEXT, STAGES_PER_PAGE, STAGES_PREV, cell_center,
    page_of,
};
use crate::flow::{GameState, StageCursor, is_unlocked};
use crate::leaderboard::BoardConfig;
use crate::level::LevelLibrary;
use crate::run::Records;
use crate::save::Progress;
use crate::shop::Purse;
use crate::ui::font::{LOCK, SKULL};
use crate::ui::hud::total_deaths_text;
use crate::ui::medals::{coins_line, extras_line, medals, spawn_legend, spawn_medals};
use crate::ui::screens::button;
use crate::ui::text::PixelText;
use crate::ui::touch_view::{KeyboardOnly, TouchOnly};

/// In front of the (empty) stage, behind nothing.
pub(super) const MENU_Z: f32 = 200.0;
/// Width of the highlight frame around the selected cell.
const FRAME: f32 = 2.0;

/// Root of whichever menu is on screen.
#[derive(Component, Debug)]
pub(super) struct MenuRoot;

/// Draws the menus for their game states.
pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            draw_stage_select.run_if(in_state(GameState::StageSelect)),
        )
        .add_systems(OnEnter(GameState::Won), super::win_view::draw_win_screen)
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

/// The line under the logo: which act (page) is shown, when there is more than one.
pub fn act_title(page: usize, pages: usize) -> String {
    const ACTS: [&str; 4] = [
        "ACT I: THE FIRST NIGHT",
        "ACT II: THE SECOND NIGHT",
        "ACT III: THE LONG NIGHT",
        "ACT IV: THE LAST NIGHT",
    ];
    if pages <= 1 {
        return "PICK A STAGE".to_owned();
    }
    let name = ACTS
        .get(page)
        .map_or_else(|| format!("ACT {}", page + 1), |s| (*s).to_owned());
    format!("{name}   {}/{pages}", page + 1)
}

/// What the stage select shows.
#[derive(SystemParam)]
struct StageData<'w> {
    library: Res<'w, LevelLibrary>,
    progress: Res<'w, Progress>,
    counter: Res<'w, DeathCounter>,
    config: Option<Res<'w, BoardConfig>>,
    records: Option<Res<'w, Records>>,
    purse: Option<Res<'w, Purse>>,
}

/// Redraws the whole stage select when the cursor moves. Ten cells of text are cheap to
/// rebuild, and one code path is easier to keep right than per-cell updates.
fn draw_stage_select(
    mut commands: Commands,
    cursor: Res<StageCursor>,
    StageData {
        library,
        progress,
        counter,
        config,
        records,
        purse,
    }: StageData,
    art: Option<Res<Art>>,
    cameras: Query<Entity, With<MainCamera>>,
    menus: Query<Entity, With<MenuRoot>>,
) {
    let records_changed = records.as_ref().is_some_and(|r| r.is_changed());
    if !cursor.is_changed() && !progress.is_changed() && !records_changed && !menus.is_empty() {
        return;
    }
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    for menu in &menus {
        commands.entity(menu).despawn();
    }

    let stages = library.stages();
    let no_records = Records::default();
    let records = records.as_deref().unwrap_or(&no_records);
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
            let page = page_of(cursor.0);
            let pages = stages.len().div_ceil(STAGES_PER_PAGE);
            root.spawn(text(
                act_title(page, pages),
                1,
                palette::AMBER,
                Anchor::TOP_CENTER,
                Vec2::new(0.0, top - 24.0),
            ));

            let first = page * STAGES_PER_PAGE;
            let on_page = stages.iter().enumerate().skip(first).take(STAGES_PER_PAGE);
            for (i, stage) in on_page {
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
                // The medal row along the bottom of an open stage's cell.
                if open
                    && let (Some(art), Some(entry)) = (art.as_deref(), library.0.get(stage.index))
                {
                    let row = medals(stage.id, &entry.level.data, &progress, records);
                    spawn_medals(root, center, &row, art);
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
                    if let Some(entry) = library.0.get(stage.index) {
                        let coins = purse.as_deref().and_then(|p| coins_line(&entry.level, p));
                        let extras = extras_line(stage.id, &entry.level.data, &progress);
                        let line = [Some(extras), coins]
                            .into_iter()
                            .flatten()
                            .filter(|part| !part.is_empty())
                            .collect::<Vec<_>>()
                            .join("   ");
                        root.spawn(text(
                            line,
                            1,
                            palette::WOLF_GREY,
                            Anchor::TOP_CENTER,
                            Vec2::new(0.0, -94.0),
                        ));
                        if let Some(art) = art.as_deref() {
                            let row = medals(stage.id, &entry.level.data, &progress, records);
                            spawn_legend(root, -109.0, &row, art);
                        }
                    }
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
            if pages > 1 {
                button(root, &STAGES_PREV);
                button(root, &STAGES_NEXT);
            }
            if config.as_ref().is_some_and(|c| c.enabled()) {
                button(root, &STAGES_BOARD);
            }
        });
    });
}

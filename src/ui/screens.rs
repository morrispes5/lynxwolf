//! Title, pause, and settings screens, drawn with the bitmap font. The logic is in
//! `crate::flow`; this file only draws it. Like the other menus, they are camera children.

use bevy::prelude::*;
use bevy::sprite::Anchor;

use super::menu::text;
use super::settings_view::draw_settings;
use crate::art::{Art, ICON_RETRY, LOGO};
use crate::camera::MainCamera;
use crate::config::{VIEW_HEIGHT, VIEW_WIDTH, palette};
use crate::flow::hits::{Button, LIST_BAR, PAUSE_LIST_TOP, TITLE_LIST_TOP, list_row_y};
use crate::flow::{GameState, MenuCursor, MenuItem, Overlay, PAUSE_ITEMS, PlayPhase, title_items};
use crate::player::input::InputDevice;
use crate::quests::{QuestBook, Today};
use crate::ui::text::PixelText;
use crate::ui::touch_view::{KeyboardOnly, TouchOnly};

/// Above the stage select (200) and the HUD (100). Settings go over the pause menu.
const TITLE_Z: f32 = 200.0;
const PAUSE_Z: f32 = 250.0;
pub(super) const SETTINGS_Z: f32 = 300.0;

#[derive(Component, Debug)]
struct TitleRoot;

#[derive(Component, Debug)]
struct PauseRoot;

#[derive(Component, Debug)]
pub(super) struct SettingsRoot;

/// Draws the title, pause, and settings screens for their states.
pub struct ScreensPlugin;

impl Plugin for ScreensPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                draw_title.run_if(in_state(GameState::Title)),
                draw_pause.run_if(in_state(PlayPhase::Paused)),
                draw_settings.run_if(in_state(Overlay::Settings)),
            ),
        )
        .add_systems(OnExit(GameState::Title), clear::<TitleRoot>)
        .add_systems(OnExit(PlayPhase::Paused), clear::<PauseRoot>)
        .add_systems(OnExit(Overlay::Settings), clear::<SettingsRoot>);
    }
}

fn clear<T: Component>(mut commands: Commands, roots: Query<Entity, With<T>>) {
    for root in &roots {
        commands.entity(root).despawn();
    }
}

/// Spawns an empty screen root under the camera, replacing the old one.
pub(super) fn new_root(
    commands: &mut Commands,
    camera: Entity,
    old: &Query<Entity, impl bevy::ecs::query::QueryFilter>,
    root: impl Bundle,
    z: f32,
) -> Entity {
    for entity in old {
        commands.entity(entity).despawn();
    }
    let root = commands
        .spawn((
            root,
            Transform::from_xyz(0.0, 0.0, z),
            Visibility::default(),
        ))
        .id();
    commands.entity(camera).add_child(root);
    root
}

/// A full-screen panel that darkens what is under it.
pub(super) fn backdrop(alpha: f32) -> impl Bundle {
    (
        Sprite::from_color(
            palette::CHARCOAL.with_alpha(alpha),
            Vec2::new(VIEW_WIDTH, VIEW_HEIGHT),
        ),
        Transform::default(),
    )
}

/// A vertical list of menu items, the selected one on a bar.
fn spawn_list(
    root: &mut ChildSpawnerCommands,
    art: Option<&Art>,
    items: &[MenuItem],
    cursor: usize,
    top: f32,
) {
    for (i, item) in items.iter().enumerate() {
        let y = list_row_y(top, i);
        // Inside the bar's left end, clear of the longest label.
        let at = Vec2::new(-LIST_BAR.x / 2.0 + 12.0, y);
        if let Some(mark) = item_icon(*item).and_then(|key| icon(art, key, at)) {
            root.spawn(mark);
        }
        let selected = i == cursor;
        if selected {
            root.spawn((
                Sprite::from_color(palette::STONE, LIST_BAR),
                Transform::from_xyz(0.0, y, 0.5),
            ));
        }
        let color = if selected {
            palette::AMBER
        } else {
            palette::WOLF_GREY
        };
        root.spawn(text(
            item.label(),
            1,
            color,
            Anchor::CENTER,
            Vec2::new(0.0, y),
        ));
    }
}

/// The icon drawn on a menu row, if it has one.
fn item_icon(item: MenuItem) -> Option<&'static str> {
    match item {
        MenuItem::Restart => Some(ICON_RETRY),
        _ => None,
    }
}

/// The hint line at the bottom: `keys` for keyboard players, `touch` for touch players.
pub(super) fn hint(root: &mut ChildSpawnerCommands, keys: &str, touch: &str) {
    let at = Vec2::new(0.0, -VIEW_HEIGHT / 2.0 + 10.0);
    root.spawn((
        KeyboardOnly,
        text(keys, 1, palette::WOLF_GREY, Anchor::BOTTOM_CENTER, at),
    ));
    root.spawn((
        TouchOnly,
        text(touch, 1, palette::WOLF_GREY, Anchor::BOTTOM_CENTER, at),
    ));
}

/// A button for touch players: its label on a box the size of its hit box (`flow::hits`).
pub(super) fn button(root: &mut ChildSpawnerCommands, button: &Button) {
    let hit = button.hit;
    root.spawn((
        TouchOnly,
        Sprite::from_color(palette::STONE, hit.half * 2.0),
        Transform::from_translation(hit.center.extend(2.0)),
        Visibility::default(),
        children![(
            PixelText::new(button.label, 1, palette::SHEEP_WHITE),
            Anchor::CENTER,
            Transform::from_xyz(0.0, 0.0, 1.0),
        )],
    ));
}

#[derive(bevy::ecs::system::SystemParam)]
struct TitleProgress<'w> {
    book: Option<Res<'w, QuestBook>>,
    today: Option<Res<'w, Today>>,
    records: Option<Res<'w, crate::run::Records>>,
}

fn draw_title(
    mut commands: Commands,
    cursor: Res<MenuCursor>,
    device: Res<InputDevice>,
    art: Option<Res<Art>>,
    progress: TitleProgress,
    cameras: Query<Entity, With<MainCamera>>,
    roots: Query<Entity, With<TitleRoot>>,
) {
    let TitleProgress {
        book,
        today,
        records,
    } = progress;
    let quests_changed = book.as_ref().is_some_and(|b| b.is_changed())
        || today.as_ref().is_some_and(|t| t.is_changed());
    // The list has one more line for touch players, so the device redraws it too.
    let name_changed = records.as_ref().is_some_and(|r| r.is_changed());
    if !name_changed
        && !cursor.is_changed()
        && !device.is_changed()
        && !quests_changed
        && !roots.is_empty()
    {
        return;
    }
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    let root = new_root(
        &mut commands,
        camera,
        &roots,
        (Name::new("Title"), TitleRoot),
        TITLE_Z,
    );
    let art = art.as_deref();
    let logo = art.and_then(|a| a.get(LOGO));
    commands.entity(root).with_children(|root| {
        // The two leads, calm before the chase: the win screen shows them again, changed.
        for (key, x, flip) in [
            ("portraits/wolf", -176.0, false),
            ("portraits/sheep", 176.0, true),
        ] {
            if let Some(image) = art.and_then(|a| a.get(key)) {
                root.spawn((
                    Sprite {
                        image,
                        flip_x: flip,
                        ..default()
                    },
                    Transform::from_xyz(x, -16.0, 0.5),
                ));
            }
        }
        if let Some(image) = logo {
            // 32 px art at 2x: big enough to read as the game's face, still pixel-exact.
            root.spawn((
                Sprite {
                    image,
                    custom_size: Some(Vec2::splat(64.0)),
                    ..default()
                },
                Transform::from_xyz(0.0, 76.0, 0.5),
            ));
        }
        root.spawn(text(
            "LYNXWOLF",
            3,
            palette::WOLF_GREY,
            Anchor::CENTER,
            Vec2::new(0.0, 26.0),
        ));
        root.spawn(text(
            "CATCH THE SHEEP. TRUST NOTHING.",
            1,
            palette::AMBER,
            Anchor::CENTER,
            Vec2::new(0.0, 6.0),
        ));
        if let Some(records) = records.filter(|r| !r.player_name.is_empty()) {
            root.spawn(text(
                format!("PLAYER  {}", records.player_name),
                1,
                palette::AMBER,
                Anchor::TOP_LEFT,
                Vec2::new(-232.0, VIEW_HEIGHT / 2.0 - 10.0),
            ));
        }
        spawn_list(root, art, title_items(*device), cursor.0, TITLE_LIST_TOP);
        if *device == InputDevice::Keyboard {
            root.spawn(text(
                "ARROWS: MOVE   ENTER: PICK",
                1,
                palette::WOLF_GREY,
                Anchor::BOTTOM_RIGHT,
                Vec2::new(232.0, -VIEW_HEIGHT / 2.0 + 10.0),
            ));
        }
        if let (Some(book), Some(today)) = (&book, &today) {
            // The day's score in a corner, so a returning player sees the streak at once.
            let done = book.quests.iter().filter(|q| q.done()).count();
            root.spawn(text(
                format!(
                    "QUESTS {done}/{}  STREAK {}",
                    book.quests.len(),
                    book.streak_on(today.day)
                ),
                1,
                palette::AMBER,
                Anchor::BOTTOM_LEFT,
                Vec2::new(-232.0, -VIEW_HEIGHT / 2.0 + 10.0),
            ));
        }
    });
}

fn draw_pause(
    mut commands: Commands,
    cursor: Res<MenuCursor>,
    art: Option<Res<Art>>,
    cameras: Query<Entity, With<MainCamera>>,
    roots: Query<Entity, With<PauseRoot>>,
) {
    if !cursor.is_changed() && !roots.is_empty() {
        return;
    }
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    let root = new_root(
        &mut commands,
        camera,
        &roots,
        (Name::new("Pause"), PauseRoot),
        PAUSE_Z,
    );
    commands.entity(root).with_children(|root| {
        root.spawn(backdrop(0.75));
        root.spawn(text(
            "PAUSED",
            3,
            palette::SHEEP_WHITE,
            Anchor::CENTER,
            Vec2::new(0.0, 52.0),
        ));
        spawn_list(root, art.as_deref(), &PAUSE_ITEMS, cursor.0, PAUSE_LIST_TOP);
        hint(
            root,
            "ARROWS: MOVE   ENTER: PICK   ESC: RESUME",
            "TAP TO PICK",
        );
    });
}

/// A 16 px icon from the art at `at` (its center), or `None` without art (headless tests).
pub(super) fn icon(art: Option<&Art>, key: &str, at: Vec2) -> Option<impl Bundle> {
    let image = art?.get(key)?;
    Some((
        Sprite::from_image(image),
        Transform::from_translation(at.extend(1.0)),
    ))
}

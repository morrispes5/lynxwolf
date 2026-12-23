//! A menu screen without a stage: the title, or an overlay opened over it, for a given save.

use bevy::asset::AssetPlugin;
use bevy::prelude::*;

use lynxwolf::art::ArtPlugin;
use lynxwolf::camera::CameraPlugin;
use lynxwolf::flow::{GameState, Overlay, TrophyMenu};
use lynxwolf::player::input::InputDevice;
use lynxwolf::quests::Today;
use lynxwolf::ui::UiPlugin;

use super::canvas::{Canvas, draw};
use super::common::{setup, tick};

/// The overlay called `name`; `title` is the title with nothing over it.
fn overlay(name: &str) -> Option<Overlay> {
    Some(match name {
        "title" => Overlay::None,
        "quests" => Overlay::Quests,
        "coats" => Overlay::Coats,
        "shop" => Overlay::Shop,
        "settings" => Overlay::Settings,
        "trophies" => Overlay::Trophies,
        _ => return None,
    })
}

/// The screen `name` as a player with `save` sees it on `day`, by keys or by touch.
pub fn screen(
    name: &str,
    save: Option<String>,
    day: Option<i64>,
    touch: bool,
    page: usize,
) -> Option<Canvas> {
    let overlay = overlay(name)?;
    let mut app = setup::base_app_at(save, GameState::Title);
    app.add_message::<bevy::window::WindowResized>()
        .add_plugins(AssetPlugin::default())
        .init_asset::<Image>()
        .add_plugins((CameraPlugin, ArtPlugin, UiPlugin));
    if let Some(day) = day {
        app.insert_resource(Today::fixed(day));
    }
    tick(&mut app, 3);
    if touch {
        app.insert_resource(InputDevice::Touch);
    }
    app.world_mut()
        .resource_mut::<NextState<Overlay>>()
        .set(overlay);
    tick(&mut app, 5);
    // Opening the trophies starts on the first page, so turn after it.
    if page > 0 {
        app.insert_resource(TrophyMenu { page });
        tick(&mut app, 2);
    }
    Some(draw(&mut app, true).canvas)
}

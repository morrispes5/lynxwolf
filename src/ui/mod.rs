//! `UiPlugin`: on-screen text drawn with our bitmap font, the in-game HUD, and the menus
//! (stage select and win screen in `menu`, title, pause, and settings in `screens`), and the
//! touch controls (`touch_view`), the tutorial sign bubbles (`sign_view`) the hint line (`hint_view`) and the sheep's taunts and jokes (`joke_view`).

mod backup_view;
mod board_view;
mod coats_view;
mod coin_label;
pub mod cutscene_view;
pub mod font;
mod fps;
pub mod hint_view;
pub mod hud;
pub mod joke_view;
pub mod medals;
pub mod menu;
mod profile_view;
mod quest_view;
pub mod screens;
mod settings_view;
mod shop_view;
pub mod sign_view;
mod streak_view;
pub mod text;
mod title_scene;
pub mod touch_view;
mod trophy_view;
mod win_view;

use bevy::prelude::*;

/// Registers the pixel-text renderer and the HUD. Needs a renderer (`Assets<Image>`), so the
/// headless gameplay tests leave it out.
pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            text::PixelTextPlugin,
            hud::HudPlugin,
            menu::MenuPlugin,
            screens::ScreensPlugin,
            board_view::BoardViewPlugin,
            touch_view::TouchViewPlugin,
            fps::FpsPlugin,
            sign_view::SignViewPlugin,
            hint_view::HintViewPlugin,
            joke_view::JokeViewPlugin,
            title_scene::plugin,
            cutscene_view::plugin,
            // Nested: one tuple holds no more plugins.
            (
                quest_view::plugin,
                trophy_view::plugin,
                profile_view::plugin,
                backup_view::plugin,
            ),
            coats_view::plugin,
            shop_view::plugin,
        ));
    }
}

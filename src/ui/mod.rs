//! `UiPlugin`: on-screen text drawn with our bitmap font, the in-game HUD, and the menus.

pub mod font;
pub mod hud;
pub mod menu;
pub mod text;

use bevy::prelude::*;

/// Registers the pixel-text renderer and the HUD. Needs a renderer (`Assets<Image>`), so the
/// headless gameplay tests leave it out.
pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((text::PixelTextPlugin, hud::HudPlugin, menu::MenuPlugin));
    }
}

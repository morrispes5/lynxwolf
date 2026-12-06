//! `UiPlugin`: on-screen text drawn with our bitmap font, and the in-game HUD.

pub mod font;
pub mod hud;
pub mod text;

use bevy::prelude::*;

/// Registers the pixel-text renderer and the HUD. Needs a renderer (`Assets<Image>`), so the
/// headless gameplay tests leave it out.
pub struct UiPlugin;

impl Plugin for UiPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((text::PixelTextPlugin, hud::HudPlugin));
    }
}

//! `PixelText`: a sprite whose texture is a line of bitmap-font text, redrawn when it changes.

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use crate::config::palette;
use crate::ui::font::{TextStyle, rasterize};

/// One line of text drawn with the bitmap font. Pair it with an `Anchor` to align it.
#[derive(Component, Clone, Debug, PartialEq)]
#[require(Sprite)]
pub struct PixelText {
    pub text: String,
    /// Screen pixels per font pixel, at the 480x270 play area.
    pub scale: u32,
    pub color: Color,
}

impl PixelText {
    pub fn new(text: impl Into<String>, scale: u32, color: Color) -> Self {
        Self {
            text: text.into(),
            scale,
            color,
        }
    }
}

/// Redraws `PixelText` sprites after any system changed them this frame.
pub struct PixelTextPlugin;

impl Plugin for PixelTextPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostUpdate, render_pixel_text);
    }
}

/// Swaps in a freshly rasterized image. Dropping the old handle frees the old texture, so
/// text that changes (the death counter) does not leak images.
fn render_pixel_text(
    mut images: ResMut<Assets<Image>>,
    mut texts: Query<(&PixelText, &mut Sprite), Changed<PixelText>>,
) {
    for (text, mut sprite) in &mut texts {
        let bitmap = rasterize(
            &text.text,
            TextStyle {
                scale: text.scale,
                color: text.color.to_srgba().to_u8_array(),
                shadow: Some(palette::SHADOW.to_srgba().to_u8_array()),
            },
        );
        let image = Image::new(
            Extent3d {
                width: bitmap.width,
                height: bitmap.height,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            bitmap.rgba,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        );
        sprite.image = images.add(image);
        sprite.custom_size = None;
    }
}

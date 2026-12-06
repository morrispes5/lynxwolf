//! Shared constants for the fixed low-resolution render and the tile grid.

/// Width of the logical play area in pixels (see `docs/GAME_DESIGN.md` section 4).
pub const VIEW_WIDTH: f32 = 480.0;
/// Height of the logical play area in pixels.
pub const VIEW_HEIGHT: f32 = 270.0;
/// Size of one level tile in pixels.
pub const TILE_SIZE: f32 = 16.0;
/// Physics tick rate. Input feel depends on this, so it is fixed and not tied to the monitor.
pub const FIXED_HZ: f64 = 60.0;

/// Placeholder palette from the PRD art direction: grey/charcoal, amber accents, red only for danger.
pub mod palette {
    use bevy::color::Color;

    /// Letterbox and night sky.
    pub const CHARCOAL: Color = Color::srgb(0.07, 0.07, 0.09);
    /// Play-area background (foggy night).
    pub const NIGHT_FOG: Color = Color::srgb(0.13, 0.14, 0.17);
    /// Solid ground tiles.
    pub const STONE: Color = Color::srgb(0.30, 0.31, 0.35);
    /// The wolf's fur.
    pub const WOLF_GREY: Color = Color::srgb(0.62, 0.64, 0.68);
    /// The wolf's eye: amber marks the player and things that help (`GAME_DESIGN.md` 11).
    pub const AMBER: Color = Color::srgb(1.0, 0.69, 0.0);
    /// A checkpoint flag that has not been reached yet.
    pub const AMBER_DIM: Color = Color::srgb(0.45, 0.33, 0.08);
    /// Only for things that hurt you or lie to you.
    pub const DANGER_RED: Color = Color::srgb(0.84, 0.15, 0.24);
    /// The sheep.
    pub const SHEEP_WHITE: Color = Color::srgb(0.95, 0.95, 0.95);
    /// Darkest shading, used for trap telegraph shadows.
    pub const SHADOW: Color = Color::srgb(0.05, 0.05, 0.07);
    /// Crates, logs and hay: warm brown, so they read as objects, not ground.
    pub const WOOD: Color = Color::srgb(0.45, 0.32, 0.2);
    /// Hay bales.
    pub const HAY: Color = Color::srgb(0.78, 0.66, 0.32);
    /// Ghost blocks.
    pub const GHOST: Color = Color::srgb(0.55, 0.6, 0.75);
    /// Fog patches (drawn semi-transparent).
    pub const FOG: Color = Color::srgba(0.7, 0.72, 0.78, 0.28);
}

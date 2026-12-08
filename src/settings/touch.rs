//! Settings of the on-screen controls on phones (M7, ROADMAP 3.1 and 3.4).

use serde::{Deserialize, Serialize};

/// Highest step of the touch control size and opacity (0, 1, 2).
pub const MAX_TOUCH_STEP: u8 = 2;

/// The touch controls (ROADMAP 3.1 and 3.4).
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(default)]
pub struct TouchSettings {
    /// 0 small, 1 medium, 2 large.
    pub size: u8,
    /// How solid the controls are over the play area: 0 low, 1 medium, 2 high.
    pub opacity: u8,
    /// Stick on the right, jump on the left, for left-handed players.
    pub swap: bool,
    /// A short buzz on a death and on a catch (Android only; other browsers ignore it).
    pub vibrate: bool,
}

impl Default for TouchSettings {
    fn default() -> Self {
        Self {
            size: 1,
            opacity: 1,
            swap: false,
            vibrate: true,
        }
    }
}

impl TouchSettings {
    /// Size multiplier of the controls.
    pub fn size_factor(&self) -> f32 {
        [0.8, 1.0, 1.25][usize::from(self.size.min(MAX_TOUCH_STEP))]
    }

    /// Opacity of the controls where they cover the play area.
    pub fn alpha(&self) -> f32 {
        [0.2, 0.35, 0.55][usize::from(self.opacity.min(MAX_TOUCH_STEP))]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn touch_steps_map_to_sizes_and_opacities() {
        let mut touch = TouchSettings::default();
        assert_eq!(touch.size_factor(), 1.0);
        assert_eq!(touch.alpha(), 0.35);
        touch.size = 9; // A hand-edited save: clamped, not a panic.
        assert_eq!(touch.size_factor(), 1.25);
        touch.opacity = 0;
        assert_eq!(touch.alpha(), 0.2);
    }
}

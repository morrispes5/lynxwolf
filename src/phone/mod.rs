//! `PhonePlugin`: what the Android app has to ask of Android that winit does not do for it.
//! It ends the process with its activity (`exit.rs`), keeps the system bars off the screen
//! (`bars.rs`) and reads the time zone for the daily quests (`zone.rs`). On the web and the
//! desktop it does nothing.

#[cfg(target_os = "android")]
mod bars;
pub mod exit;
#[cfg(target_os = "android")]
pub mod zone;

use bevy::prelude::*;

/// Registers the Android app's own systems; nothing anywhere else.
pub struct PhonePlugin;

impl Plugin for PhonePlugin {
    fn build(&self, _app: &mut App) {
        #[cfg(target_os = "android")]
        {
            exit::watch();
            _app.add_systems(Startup, bars::hide)
                .add_systems(Update, bars::hide_on_focus);
        }
    }
}

//! Whether the player has left the app: the home button, a call, the screen going off.
//! Sound plays on by itself then, so the Android app (`android.rs`) lets go of its output and
//! of audio focus while [`Away`] is set.

use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::prelude::*;
use bevy::window::{AppLifecycle, WindowFocused};

/// Why the app counts as left. Kept apart, so a window that comes back without focus (behind
/// a lock screen) stays quiet.
#[derive(Resource, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Away {
    /// Android took the window away.
    pub suspended: bool,
    /// The window lost focus.
    pub unfocused: bool,
}

impl Away {
    /// True when nothing should be heard.
    pub fn is_away(self) -> bool {
        self.suspended || self.unfocused
    }
}

/// The sound output went while it was playing: headphones pulled out or plugged in, a
/// Bluetooth speaker gone. A running stage pauses on it (`touch/page.rs`).
#[derive(Message, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OutputLost;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Away>()
        .add_message::<OutputLost>()
        .add_message::<AppLifecycle>()
        .add_message::<WindowFocused>()
        .add_message::<TouchInput>()
        .add_systems(PreUpdate, follow_app);
}

/// The suspend event comes with the last update before the app stops, so this must act on
/// it in that same update.
fn follow_app(
    mut lifecycle: MessageReader<AppLifecycle>,
    mut focus: MessageReader<WindowFocused>,
    mut touches: MessageReader<TouchInput>,
    mut away: ResMut<Away>,
) {
    let mut next = *away;
    for event in lifecycle.read() {
        match event {
            AppLifecycle::WillSuspend | AppLifecycle::Suspended => next.suspended = true,
            AppLifecycle::WillResume | AppLifecycle::Running => next.suspended = false,
            AppLifecycle::Idle => {}
        }
    }
    for event in focus.read() {
        next.unfocused = !event.focused;
    }
    // Only a game on screen can be touched. Should Android ever leave out the event that
    // says so, the sound comes back with the first touch instead of never.
    if touches.read().any(|t| t.phase == TouchPhase::Started) {
        next = Away::default();
    }
    away.set_if_neq(next);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn away_after(app: &mut App, lifecycle: Option<AppLifecycle>, focus: Option<bool>) -> bool {
        if let Some(event) = lifecycle {
            app.world_mut().write_message(event);
        }
        if let Some(focused) = focus {
            app.world_mut().write_message(WindowFocused {
                window: Entity::PLACEHOLDER,
                focused,
            });
        }
        app.update();
        app.world().resource::<Away>().is_away()
    }

    #[test]
    fn a_suspend_is_seen_in_its_own_update_and_a_resume_ends_it() {
        let mut app = App::new();
        app.add_plugins(plugin);
        assert!(!away_after(&mut app, Some(AppLifecycle::Running), None));
        assert!(away_after(&mut app, Some(AppLifecycle::Suspended), None));
        assert!(away_after(&mut app, None, None), "stays until it is back");
        assert!(!away_after(&mut app, Some(AppLifecycle::Running), None));
    }

    #[test]
    fn no_sound_until_the_window_has_focus_again() {
        let mut app = App::new();
        app.add_plugins(plugin);
        assert!(away_after(&mut app, None, Some(false)));
        assert!(away_after(&mut app, Some(AppLifecycle::Suspended), None));
        assert!(away_after(&mut app, Some(AppLifecycle::Running), None));
        assert!(!away_after(&mut app, None, Some(true)));
    }

    #[test]
    fn a_touch_proves_the_player_is_back() {
        let mut app = App::new();
        app.add_plugins(plugin);
        assert!(away_after(
            &mut app,
            Some(AppLifecycle::Suspended),
            Some(false)
        ));
        app.world_mut().write_message(TouchInput {
            phase: TouchPhase::Started,
            position: Vec2::ZERO,
            window: Entity::PLACEHOLDER,
            force: None,
            id: 1,
        });
        assert!(!away_after(&mut app, None, None));
    }
}

//! The Android app: Android loads this library and calls `android_main`, which
//! `#[bevy_main]` generates around `main`. All the game is in the `lynxwolf` crate.

#[bevy::prelude::bevy_main]
fn main() {
    lynxwolf::run();
}

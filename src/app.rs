//! `AppPlugin`: window, Bevy default plugins, fixed timestep, and every game plugin.

use bevy::prelude::*;
use bevy::window::WindowResolution;

use crate::art::ArtPlugin;
use crate::audio::AudioPlugin;
use crate::camera::CameraPlugin;
use crate::coats::CoatsPlugin;
use crate::config::{FIXED_HZ, VIEW_HEIGHT, VIEW_WIDTH, palette};
use crate::cutscene::CutscenePlugin;
use crate::death::DeathPlugin;
use crate::flow::FlowPlugin;
use crate::leaderboard::LeaderboardPlugin;
use crate::level::LevelPlugin;
use crate::objects::ObjectsPlugin;
use crate::phone::PhonePlugin;
use crate::physics::PhysicsPlugin;
use crate::player::PlayerPlugin;
use crate::quests::QuestPlugin;
use crate::run::RunPlugin;
use crate::save::SavePlugin;
use crate::sheep::SheepPlugin;
use crate::shop::ShopPlugin;
use crate::touch::TouchPlugin;
use crate::traps::TrapPlugin;
use crate::ui::UiPlugin;

/// Root plugin that assembles the whole game.
pub struct AppPlugin;

impl Plugin for AppPlugin {
    fn build(&self, app: &mut App) {
        let window = Window {
            title: "Lynxwolf".into(),
            // 2x the play area is a comfortable default on most laptops.
            resolution: WindowResolution::new(VIEW_WIDTH as u32 * 2, VIEW_HEIGHT as u32 * 2),
            // Web: draw into the canvas from index.html and size it to its container.
            canvas: Some("#lynxwolf-canvas".into()),
            fit_canvas_to_parent: true,
            ..default()
        };

        app.add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(window),
                    ..default()
                })
                // Nearest-neighbor sampling keeps pixel art crisp when scaled up.
                .set(ImagePlugin::default_nearest()),
        )
        .insert_resource(ClearColor(palette::CHARCOAL))
        .insert_resource(Time::<Fixed>::from_hz(FIXED_HZ))
        .add_plugins((
            PhysicsPlugin,
            DeathPlugin,
            PlayerPlugin,
            (TouchPlugin, PhonePlugin),
            (TrapPlugin, ObjectsPlugin, CutscenePlugin),
            SheepPlugin,
            LevelPlugin,
            (RunPlugin, QuestPlugin, CoatsPlugin, ShopPlugin),
            LeaderboardPlugin,
            CameraPlugin,
            SavePlugin::default(),
            FlowPlugin::default(),
            UiPlugin,
            AudioPlugin,
            // Last: it only dresses what the gameplay plugins spawn.
            ArtPlugin,
        ));
    }
}

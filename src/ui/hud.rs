//! In-game HUD (`docs/GAME_DESIGN.md` section 10): the death counter top-left, total deaths
//! under it, and the stage name top-center for 2 s when a stage starts.
//!
//! HUD entities are children of the camera. The camera snaps to whole pixels and the HUD
//! offsets are whole pixels, so the text never lands between pixels.

use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::camera::MainCamera;
use crate::config::{VIEW_HEIGHT, VIEW_WIDTH, palette};
use crate::death::DeathCounter;
use crate::level::ActiveStage;
use crate::ui::font::{GLYPH_HEIGHT, SKULL};
use crate::ui::text::PixelText;

/// Gap between the screen edge and the HUD, in px.
const MARGIN: f32 = 6.0;
/// In front of everything in the stage. Relative to the camera.
const HUD_Z: f32 = 100.0;
/// How long the stage name stays up.
const BANNER_S: f32 = 2.0;
/// Text scale of the death counter and the stage name.
const BIG: u32 = 2;

/// Root of the HUD, a child of the main camera.
#[derive(Component, Debug)]
pub struct HudRoot;

#[derive(Component, Debug)]
struct StageDeathsLabel;

#[derive(Component, Debug)]
struct TotalDeathsLabel;

#[derive(Component, Debug)]
struct StageBanner(Timer);

/// Spawns and updates the HUD.
pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                spawn_hud.run_if(not(any_with_component::<HudRoot>)),
                update_counters,
                show_banner,
            )
                .chain(),
        );
    }
}

/// Text of the big counter: skull icon and this stage's deaths.
pub fn stage_deaths_text(deaths: u32) -> String {
    format!("{SKULL} {deaths}")
}

/// Text of the small counter under it.
pub fn total_deaths_text(total: u64) -> String {
    format!("TOTAL {total}")
}

fn spawn_hud(mut commands: Commands, cameras: Query<Entity, With<MainCamera>>) {
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    let left = -VIEW_WIDTH / 2.0 + MARGIN;
    let top = VIEW_HEIGHT / 2.0 - MARGIN;
    let below_big = top - (GLYPH_HEIGHT * BIG) as f32 - 4.0;

    commands.entity(camera).with_children(|hud| {
        hud.spawn((
            Name::new("HUD"),
            HudRoot,
            Transform::from_xyz(0.0, 0.0, HUD_Z),
            Visibility::default(),
            children![
                (
                    StageDeathsLabel,
                    PixelText::new(stage_deaths_text(0), BIG, palette::AMBER),
                    Anchor::TOP_LEFT,
                    Transform::from_xyz(left, top, 0.0),
                ),
                (
                    TotalDeathsLabel,
                    PixelText::new(total_deaths_text(0), 1, palette::WOLF_GREY),
                    Anchor::TOP_LEFT,
                    Transform::from_xyz(left, below_big, 0.0),
                ),
                (
                    StageBanner(Timer::from_seconds(BANNER_S, TimerMode::Once)),
                    PixelText::new("", BIG, palette::SHEEP_WHITE),
                    Anchor::TOP_CENTER,
                    Transform::from_xyz(0.0, top, 0.0),
                    Visibility::Hidden,
                ),
            ],
        ));
    });
}

type StageLabelOnly = (With<StageDeathsLabel>, Without<TotalDeathsLabel>);
type TotalLabelOnly = (With<TotalDeathsLabel>, Without<StageDeathsLabel>);

fn update_counters(
    counter: Res<DeathCounter>,
    stage: Res<ActiveStage>,
    mut stage_label: Query<&mut PixelText, StageLabelOnly>,
    mut total_label: Query<&mut PixelText, TotalLabelOnly>,
    added: Query<(), Added<HudRoot>>,
) {
    if !(counter.is_changed() || stage.is_changed() || !added.is_empty()) {
        return;
    }
    for mut label in &mut stage_label {
        set_text(&mut label, stage_deaths_text(counter.stage(stage.id)));
    }
    for mut label in &mut total_label {
        set_text(&mut label, total_deaths_text(counter.total));
    }
}

fn show_banner(
    time: Res<Time>,
    stage: Res<ActiveStage>,
    mut banners: Query<(&mut StageBanner, &mut PixelText, &mut Visibility)>,
    added: Query<(), Added<HudRoot>>,
) {
    let new_stage = stage.is_changed() || !added.is_empty();
    for (mut banner, mut text, mut visibility) in &mut banners {
        if new_stage && !stage.name.is_empty() {
            set_text(&mut text, stage.name.clone());
            banner.0.reset();
            *visibility = Visibility::Inherited;
        }
        if banner.0.tick(time.delta()).just_finished() {
            *visibility = Visibility::Hidden;
        }
    }
}

/// Only touches the text when it differs, so the texture is not rebuilt every frame.
fn set_text(label: &mut Mut<PixelText>, text: String) {
    if label.text != text {
        label.text = text;
    }
}

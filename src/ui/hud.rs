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
use crate::flow::{GameState, PlayPhase};
use crate::level::{ActiveStage, CLEAR_DELAY_S};
use crate::run::{StageRun, format_time};
use crate::sheep::StageCleared;
use crate::shop::CoinTaken;
use crate::ui::coin_label::{CoinsLabel, coin_note, coins_text, update_coins};
use crate::ui::font::{GLYPH_HEIGHT, SKULL};
use crate::ui::text::PixelText;
use crate::ui::touch_view::KeyboardOnly;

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

/// "CAUGHT!" panel shown between the catch and the next stage.
#[derive(Component, Debug)]
struct ClearPanel(Timer);

#[derive(Component, Debug)]
struct ClearDeathsLabel;

/// Deaths and time of the attempt that caught the sheep: what the leaderboard posts.
#[derive(Component, Debug)]
struct ClearRunLabel;

/// The panel's big line: how the sheep was caught (`CatchMethod::headline`).
#[derive(Component)]
struct ClearHeadline;

/// The dark plate behind its three lines. The sheep's last joke (`joke_view`) is under it.
const CLEAR_PLATE: Vec2 = Vec2::new(212.0, 56.0);

/// Spawns and updates the HUD.
pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<CoinTaken>().add_systems(
            Update,
            (
                spawn_hud.run_if(not(any_with_component::<HudRoot>)),
                update_counters,
                update_coins,
                coin_note,
                show_banner,
                show_clear_panel,
                hud_visibility,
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
                    CoinsLabel,
                    PixelText::new(coins_text(0, 0, 0), 1, palette::AMBER),
                    Anchor::TOP_LEFT,
                    Transform::from_xyz(left, below_big - 9.0, 0.0),
                ),
                // GAME_DESIGN 10: the pause control sits top-right. Restart lives in the
                // pause menu, so it is not hit by accident.
                // Touch players get the pause button instead (`touch_view`).
                (
                    KeyboardOnly,
                    PixelText::new("ESC: PAUSE", 1, palette::WOLF_GREY),
                    Anchor::TOP_RIGHT,
                    Transform::from_xyz(-left, top, 0.0),
                ),
                (
                    StageBanner(Timer::from_seconds(BANNER_S, TimerMode::Once)),
                    PixelText::new("", BIG, palette::SHEEP_WHITE),
                    Anchor::TOP_CENTER,
                    Transform::from_xyz(0.0, top, 0.0),
                    Visibility::Hidden,
                ),
                (
                    ClearPanel(Timer::from_seconds(CLEAR_DELAY_S, TimerMode::Once)),
                    Transform::from_xyz(0.0, 24.0, 0.0),
                    Visibility::Hidden,
                    children![
                        // A dark plate: the page or a bright sky may be right behind.
                        (
                            Sprite::from_color(palette::SHADOW.with_alpha(0.92), CLEAR_PLATE),
                            Transform::from_xyz(0.0, -13.0, -0.5),
                        ),
                        (
                            ClearHeadline,
                            PixelText::new("CAUGHT!", 3, palette::SHEEP_WHITE),
                            Anchor::CENTER,
                            Transform::default(),
                        ),
                        (
                            ClearDeathsLabel,
                            PixelText::new("", 1, palette::AMBER),
                            Anchor::CENTER,
                            Transform::from_xyz(0.0, -22.0, 0.0),
                        ),
                        (
                            ClearRunLabel,
                            PixelText::new("", 1, palette::SHEEP_WHITE),
                            Anchor::CENTER,
                            Transform::from_xyz(0.0, -34.0, 0.0),
                        ),
                    ],
                ),
            ],
        ));
    });
}

type StageLabelOnly = (With<StageDeathsLabel>, Without<TotalDeathsLabel>);
type ClearLabels = Or<(
    With<ClearDeathsLabel>,
    With<ClearRunLabel>,
    With<ClearHeadline>,
)>;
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

/// The stage's number and name: the number makes the jump after a catch read as progress.
fn banner_text(stage: &ActiveStage) -> String {
    if stage.counted {
        format!("{}. {}", stage.id, stage.name)
    } else {
        stage.name.clone()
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
            set_text(&mut text, banner_text(&stage));
            banner.0.reset();
            *visibility = Visibility::Inherited;
        }
        if banner.0.tick(time.delta()).just_finished() {
            *visibility = Visibility::Hidden;
        }
    }
}

fn show_clear_panel(
    time: Res<Time>,
    mut cleared: MessageReader<StageCleared>,
    counter: Res<DeathCounter>,
    stage: Res<ActiveStage>,
    run: Res<StageRun>,
    mut panels: Query<(&mut ClearPanel, &mut Visibility)>,
    mut labels: Query<(&mut PixelText, Has<ClearRunLabel>, Has<ClearHeadline>), ClearLabels>,
) {
    let caught = cleared.read().last().copied();
    for (mut panel, mut visibility) in &mut panels {
        if let Some(clear) = caught {
            let deaths = counter.stage(clear.stage);
            for (mut label, is_run, is_headline) in &mut labels {
                let line = if is_headline {
                    clear.how.headline().to_owned()
                } else if is_run {
                    format!(
                        "THIS RUN: {SKULL} {}  {}",
                        run.deaths,
                        format_time(run.time_ms())
                    )
                } else {
                    format!("{SKULL} {deaths} ON THIS STAGE, ALL TRIES")
                };
                set_text(&mut label, line);
            }
            panel.0.reset();
            *visibility = Visibility::Inherited;
        }
        let expired = panel.0.tick(time.delta()).just_finished();
        if expired || (stage.is_changed() && caught.is_none()) {
            *visibility = Visibility::Hidden;
        }
    }
}

/// The HUD belongs to `Playing`; menus draw their own text.
/// A cutscene draws its own bars, so the HUD steps aside for it.
fn hud_visibility(
    state: Res<State<GameState>>,
    phase: Option<Res<State<PlayPhase>>>,
    mut roots: Query<&mut Visibility, With<HudRoot>>,
) {
    let scene = phase.is_some_and(|p| *p.get() == PlayPhase::Cutscene);
    let wanted = if *state.get() == GameState::Playing && !scene {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    for mut visibility in &mut roots {
        visibility.set_if_neq(wanted);
    }
}

/// Only touches the text when it differs, so the texture is not rebuilt every frame.
pub(super) fn set_text(label: &mut Mut<PixelText>, text: String) {
    if label.text != text {
        label.text = text;
    }
}

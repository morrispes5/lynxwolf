//! The COATS screen (M17, logic in `flow::coats`): every coat, its skill, and for a locked
//! one where its totem is and what it needs. Plus the "NEW COAT" toast in play.

use bevy::prelude::*;
use bevy::sprite::Anchor;

use super::menu::text;
use super::screens::{SETTINGS_Z, backdrop, button, hint, new_root};
use crate::art::Art;
use crate::art::skins::preview_key;
use crate::camera::MainCamera;
use crate::coats::CoatFound;
use crate::config::palette;
use crate::flow::coats::{COAT_STEP, COATS_BACK, coat_row_box, coat_row_y};
use crate::flow::{CoatsMenu, Overlay, PlayPhase};
use crate::level::LevelLibrary;
use crate::save::Progress;
use crate::settings::{Settings, WolfSkin};
use crate::ui::text::PixelText;

const HINT_KEYS: &str = "AMBER: WORN NOW.   ARROWS: PICK   ENTER: WEAR   ESC: BACK";
const HINT_TOUCH: &str = "AMBER: WORN NOW. TAP A COAT TO WEAR IT.";
/// How long the toast stays up: it is the longest note in the game.
const TOAST_S: f32 = 7.0;
/// Under the quest toast (`quest_view`), so both can show at once.
const TOAST_Y: f32 = super::streak_view::NOTE_Y - 15.0;

#[derive(Component, Debug)]
struct CoatsRoot;

/// The toast on screen, removed when its timer ends.
#[derive(Component, Debug)]
struct CoatToast(Timer);

pub(super) fn plugin(app: &mut App) {
    app.add_message::<CoatFound>()
        .add_systems(Update, draw_coats.run_if(in_state(Overlay::Coats)))
        .add_systems(OnExit(Overlay::Coats), clear_root)
        .add_systems(Update, (fade_toast, show_toast).chain());
}

fn clear_root(mut commands: Commands, roots: Query<Entity, With<CoatsRoot>>) {
    for root in &roots {
        commands.entity(root).despawn();
    }
}

/// Where a coat's totem is: the stage id and the skill it needs, from the level files.
pub fn totem_place(library: &LevelLibrary, coat: WolfSkin) -> Option<(u32, Option<&str>)> {
    library
        .0
        .iter()
        .filter(|e| e.file.starts_with("stage_"))
        .find_map(|e| {
            let totem = e.level.data.coat.as_ref()?;
            (totem.coat == coat).then(|| (e.level.data.id, totem.needs.map(|s| s.name())))
        })
}

/// The right-hand text of a coat's row.
pub fn coat_line(coat: WolfSkin, owned: bool, library: &LevelLibrary) -> String {
    match (coat.skill(), owned) {
        (None, _) => "NO SKILL. THE ONLY COAT ON THE BOARD".to_owned(),
        (Some(skill), true) => format!("{}: {}", skill.name(), skill.effect()),
        (Some(skill), false) => match totem_place(library, coat) {
            Some((stage, Some(needs))) => {
                format!("{}. STAGE {stage}, NEEDS {needs}", skill.name())
            }
            Some((stage, None)) => format!("{}. HIDDEN IN STAGE {stage}", skill.name()),
            None => format!("{}. NOT IN THE STAGES YET", skill.name()),
        },
    }
}

/// The stage whose totem needs `coat`'s skill: how a player learns that a skill opens places.
pub fn opens_line(coat: WolfSkin, library: &LevelLibrary) -> Option<String> {
    let skill = coat.skill()?;
    library
        .0
        .iter()
        .filter(|e| e.file.starts_with("stage_"))
        .find(|e| {
            e.level
                .data
                .coat
                .as_ref()
                .is_some_and(|t| t.needs == Some(skill))
        })
        .map(|e| format!("IT REACHES A TOTEM IN STAGE {}", e.level.data.id))
}

/// The line under the title: how coats are won, or why the last pick did nothing.
fn subtitle(locked: bool) -> &'static str {
    if locked {
        "LOCKED. FIND ITS TOTEM FIRST."
    } else {
        "FIND A TOTEM IN A STAGE TO WIN ITS COAT"
    }
}

fn draw_coats(
    mut commands: Commands,
    (progress, settings): (Res<Progress>, Res<Settings>),
    (library, menu): (Res<LevelLibrary>, Res<CoatsMenu>),
    art: Option<Res<Art>>,
    cameras: Query<Entity, With<MainCamera>>,
    roots: Query<Entity, With<CoatsRoot>>,
) {
    if !progress.is_changed() && !settings.is_changed() && !menu.is_changed() && !roots.is_empty() {
        return;
    }
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    let root = new_root(
        &mut commands,
        camera,
        &roots,
        (Name::new("Coats"), CoatsRoot),
        SETTINGS_Z,
    );
    let owned_count = WolfSkin::ALL.iter().filter(|c| progress.owns(**c)).count();
    commands.entity(root).with_children(|root| {
        root.spawn(backdrop(1.0));
        root.spawn(text(
            format!("COATS {owned_count}/{}", WolfSkin::ALL.len()),
            2,
            palette::SHEEP_WHITE,
            Anchor::TOP_CENTER,
            Vec2::new(0.0, 118.0),
        ));
        root.spawn(text(
            subtitle(menu.locked),
            1,
            if menu.locked {
                palette::AMBER
            } else {
                palette::WOLF_GREY
            },
            Anchor::TOP_CENTER,
            Vec2::new(0.0, 96.0),
        ));
        for (i, coat) in WolfSkin::ALL.into_iter().enumerate() {
            let y = coat_row_y(i);
            if i == menu.row {
                let bar = coat_row_box(i);
                root.spawn((
                    Sprite::from_color(
                        palette::STONE,
                        Vec2::new(bar.half.x * 2.0, COAT_STEP - 2.0),
                    ),
                    Transform::from_translation(bar.center.extend(0.5)),
                ));
            }
            let owned = progress.owns(coat);
            let worn = settings.skin == coat;
            if let Some(image) = art.as_deref().and_then(|a| a.get(&preview_key(coat))) {
                let mut sprite = Sprite::from_image(image);
                if !owned {
                    // A dark shape: the player sees there is a coat, not what it looks like.
                    sprite.color = Color::BLACK.with_alpha(0.7);
                }
                root.spawn((sprite, Transform::from_xyz(-214.0, y + 1.0, 1.0)));
            }
            let name_color = match (worn, owned) {
                (true, _) => palette::AMBER,
                (false, true) => palette::SHEEP_WHITE,
                (false, false) => palette::WOLF_GREY,
            };
            root.spawn(text(
                coat.label(),
                1,
                name_color,
                Anchor::CENTER_LEFT,
                Vec2::new(-196.0, y),
            ));
            root.spawn(text(
                coat_line(coat, owned, &library),
                1,
                if owned {
                    palette::SHEEP_WHITE
                } else {
                    palette::WOLF_GREY
                },
                Anchor::CENTER_LEFT,
                Vec2::new(-120.0, y),
            ));
        }
        button(root, &COATS_BACK);
        hint(root, HINT_KEYS, HINT_TOUCH);
    });
}

fn show_toast(
    mut commands: Commands,
    mut found: MessageReader<CoatFound>,
    cameras: Query<Entity, With<MainCamera>>,
    toasts: Query<Entity, With<CoatToast>>,
    library: Option<Res<LevelLibrary>>,
) {
    let Some(last) = found.read().last() else {
        return;
    };
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    for old in &toasts {
        commands.entity(old).despawn();
    }
    let effect = last
        .coat
        .skill()
        .map(|s| format!("{}: {}", s.name(), s.effect()))
        .unwrap_or_default();
    let opens = library.and_then(|l| opens_line(last.coat, &l));
    let toast = commands
        .spawn((
            Name::new("Coat toast"),
            CoatToast(Timer::from_seconds(TOAST_S, TimerMode::Once)),
            PixelText::new(
                format!("NEW COAT: {}!", last.coat.label()),
                1,
                palette::AMBER,
            ),
            Anchor::CENTER,
            Transform::from_xyz(0.0, TOAST_Y, 150.0),
        ))
        .with_children(|toast| {
            toast.spawn((
                PixelText::new(effect, 1, palette::SHEEP_WHITE),
                Anchor::CENTER,
                Transform::from_xyz(0.0, -9.0, 0.0),
            ));
            toast.spawn((
                PixelText::new("WEAR IT IN COATS, ON THE TITLE", 1, palette::WOLF_GREY),
                Anchor::CENTER,
                Transform::from_xyz(0.0, -18.0, 0.0),
            ));
            if let Some(line) = opens {
                toast.spawn((
                    PixelText::new(line, 1, palette::AMBER),
                    Anchor::CENTER,
                    Transform::from_xyz(0.0, -27.0, 0.0),
                ));
            }
        })
        .id();
    commands.entity(camera).add_child(toast);
}

fn fade_toast(
    mut commands: Commands,
    time: Res<Time<Real>>,
    phase: Option<Res<State<PlayPhase>>>,
    mut toasts: Query<(Entity, &mut CoatToast)>,
) {
    // The pause menu covers the note: it waits, so it is still there afterwards.
    if phase.is_some_and(|p| *p.get() == PlayPhase::Paused) {
        return;
    }
    for (entity, mut toast) in &mut toasts {
        if toast.0.tick(time.delta()).is_finished() {
            commands.entity(entity).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::font::has_glyph;

    #[test]
    fn the_hints_and_subtitles_fit_the_screen_and_the_font() {
        for line in [HINT_KEYS, HINT_TOUCH, subtitle(false), subtitle(true)] {
            assert!(line.len() * 6 <= 470, "{line}");
            assert!(line.chars().all(has_glyph), "{line}");
        }
    }

    #[test]
    fn a_coat_that_opens_a_totem_says_where() {
        let library = LevelLibrary::load();
        assert_eq!(
            opens_line(WolfSkin::Glacier, &library).as_deref(),
            Some("IT REACHES A TOTEM IN STAGE 12")
        );
        assert_eq!(opens_line(WolfSkin::Bracken, &library), None);
        assert_eq!(opens_line(WolfSkin::Grey, &library), None);
    }

    #[test]
    fn every_coat_line_fits_the_screen_and_the_font() {
        let library = LevelLibrary::load();
        for coat in WolfSkin::ALL {
            for owned in [false, true] {
                let line = coat_line(coat, owned, &library);
                // Starts at x = -120 on a 480 px screen, 6 px per letter.
                assert!(line.len() * 6 <= 350, "{line}");
                assert!(line.chars().all(has_glyph), "{line}");
            }
        }
    }

    #[test]
    fn the_toast_waits_while_the_stage_is_paused() {
        let mut app = App::new();
        app.init_resource::<Time<Real>>()
            .insert_resource(State::new(PlayPhase::Paused))
            .add_systems(Update, fade_toast);
        let toast = app
            .world_mut()
            .spawn(CoatToast(Timer::from_seconds(TOAST_S, TimerMode::Once)))
            .id();
        let long = std::time::Duration::from_secs(60);
        app.world_mut()
            .resource_mut::<Time<Real>>()
            .advance_by(long);
        app.update();
        assert!(app.world().get_entity(toast).is_ok());
        app.insert_resource(State::new(PlayPhase::Running));
        app.update();
        assert!(app.world().get_entity(toast).is_err());
    }
}

//! The win screen: shown once after the last stage, over the dawn after the night of ten
//! stages.

use bevy::prelude::*;
use bevy::sprite::Anchor;

use super::menu::{MENU_Z, MenuRoot, text};
use crate::art::Art;
use crate::art::mood_extras::dawn_image;
use crate::camera::MainCamera;
use crate::config::{VIEW_HEIGHT, VIEW_WIDTH, palette};
use crate::death::DeathCounter;
use crate::level::LevelLibrary;
use crate::save::Progress;
use crate::ui::font::SKULL;
use crate::ui::touch_view::{KeyboardOnly, TouchOnly};

/// Shown once after the last stage, over the dawn after the night of ten stages. Enter
/// goes back to the stage select.
pub(super) fn draw_win_screen(
    mut commands: Commands,
    art: Option<Res<Art>>,
    mut images: ResMut<Assets<Image>>,
    counter: Res<DeathCounter>,
    progress: Res<Progress>,
    library: Res<LevelLibrary>,
    cameras: Query<Entity, With<MainCamera>>,
) {
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    let deaths = format!("{SKULL} TOTAL DEATHS: {}", counter.total);
    let cleared = cleared_line(progress.cleared.len(), library.stages().len());
    let lines = [
        ("THE SHEEP WAS REAL", 3, palette::SHEEP_WHITE, 60.0),
        (cleared.as_str(), 2, palette::WOLF_GREY, 30.0),
        (deaths.as_str(), 2, palette::AMBER, 0.0),
        ("TRUST NOTHING WITH WOOL.", 1, palette::WOLF_GREY, -34.0),
    ];
    commands.entity(camera).with_children(|menu| {
        menu.spawn((
            Name::new("Win screen"),
            MenuRoot,
            Transform::from_xyz(0.0, 0.0, MENU_Z),
            Visibility::default(),
        ))
        .with_children(|root| {
            root.spawn((
                Sprite {
                    image: images.add(dawn_image()),
                    custom_size: Some(Vec2::new(VIEW_WIDTH, VIEW_HEIGHT)),
                    ..default()
                },
                Transform::from_xyz(0.0, 0.0, -0.5),
            ));
            if let Some(art) = art {
                for (key, x, flip) in [
                    ("portraits/wolf_clear", -176.0, false),
                    ("portraits/sheep_smirk", 176.0, true),
                ] {
                    if let Some(image) = art.get(key) {
                        root.spawn((
                            Sprite {
                                image,
                                flip_x: flip,
                                ..default()
                            },
                            Transform::from_xyz(x, -16.0, 1.0),
                        ));
                    }
                }
            }
            for (line, scale, color, y) in lines {
                root.spawn(text(line, scale, color, Anchor::CENTER, Vec2::new(0.0, y)));
            }
            let at = Vec2::new(0.0, -80.0);
            root.spawn((
                KeyboardOnly,
                text(
                    "ENTER: STAGE SELECT",
                    1,
                    palette::WOLF_GREY,
                    Anchor::CENTER,
                    at,
                ),
            ));
            root.spawn((
                TouchOnly,
                text("TAP TO GO ON", 1, palette::WOLF_GREY, Anchor::CENTER, at),
            ));
        });
    });
}

/// The win screen's progress line. Only claims every stage when the save says so: the
/// playtest shortcut (Tab, see `crate::dev`) can reach the last stage without clearing the others.
fn cleared_line(cleared: usize, stages: usize) -> String {
    if cleared >= stages {
        "ALL STAGES CLEARED".to_string()
    } else {
        format!("{cleared} OF {stages} STAGES CLEARED")
    }
}

#[cfg(test)]
mod tests {
    use super::cleared_line;

    #[test]
    fn win_line_counts_real_clears() {
        assert_eq!(cleared_line(10, 10), "ALL STAGES CLEARED");
        assert_eq!(cleared_line(4, 10), "4 OF 10 STAGES CLEARED");
    }
}

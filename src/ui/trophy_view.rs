//! The TROPHIES screen (logic in `flow::trophies`), its button on the daily quests screen,
//! and the "TROPHY" toast in play. Trophies won at once, or while another screen or a scene
//! is up, wait their turn.

use std::collections::VecDeque;

use bevy::prelude::*;
use bevy::sprite::Anchor;

use super::menu::text;
use super::screens::{SETTINGS_Z, backdrop, button, hint, icon, new_root};
use crate::art::{Art, CUP, CUP_DIM};
use crate::camera::MainCamera;
use crate::config::palette;
use crate::flow::trophies::{
    CELL_SIZE, NEXT, OPEN_TROPHIES, PAGES, PER_PAGE, PREV, TROPHIES_BACK, cell_center,
};
use crate::flow::{Overlay, PlayPhase, TrophyMenu};
use crate::trophies::{Saved, Score, TROPHIES, TrophyWon};
use crate::ui::font::text_width;
use crate::ui::text::PixelText;

const SUBTITLE: &str = "NO PRIZES. ONLY THE RIGHT TO BRAG.";
const HINT_KEYS: &str = "LEFT AND RIGHT: PAGE   ENTER OR ESC: BACK";
const HINT_TOUCH: &str = "PREV AND NEXT TURN THE PAGE";
/// How long one toast stays up.
const TOAST_S: f32 = 3.0;
/// The toast's place: under the pause hint in the top right. It ends left of the touch
/// pause button and starts right of the widest joke, hint and toast in the middle.
const TOAST_RIGHT: f32 = 206.0;
const TOAST_Y: f32 = 110.0;
const TOAST_HEIGHT: f32 = 22.0;
/// Over the title and the pause menu.
const TOAST_Z: f32 = 260.0;

#[derive(Component, Debug)]
struct TrophiesRoot;

/// The button on the quests screen: its own root, so that screen's drawing is left alone.
#[derive(Component, Debug)]
struct OpenButton;

/// Indices of [`TROPHIES`] still to announce; the front one is on screen.
#[derive(Resource, Default, Debug)]
struct Toasts(VecDeque<usize>);

#[derive(Component, Debug)]
struct TrophyToast(Timer);

pub(super) fn plugin(app: &mut App) {
    app.add_message::<TrophyWon>()
        .init_resource::<Toasts>()
        .add_systems(
            Update,
            (
                draw_trophies.run_if(in_state(Overlay::Trophies)),
                draw_button.run_if(in_state(Overlay::Quests)),
                toast,
            ),
        )
        .add_systems(OnExit(Overlay::Trophies), clear::<TrophiesRoot>)
        .add_systems(OnExit(Overlay::Quests), clear::<OpenButton>);
}

fn clear<T: Component>(mut commands: Commands, roots: Query<Entity, With<T>>) {
    for root in &roots {
        commands.entity(root).despawn();
    }
}

/// The right end of a cell.
fn progress_line(score: Score) -> String {
    if score.won() {
        "WON".to_owned()
    } else {
        format!("{}/{}", score.have, score.need)
    }
}

fn draw_button(
    mut commands: Commands,
    saved: Saved,
    art: Option<Res<Art>>,
    cameras: Query<Entity, With<MainCamera>>,
    roots: Query<Entity, With<OpenButton>>,
) {
    if !roots.is_empty() {
        return;
    }
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    let root = new_root(
        &mut commands,
        camera,
        &roots,
        (Name::new("Trophies button"), OpenButton),
        SETTINGS_Z + 5.0,
    );
    let label = format!("TROPHIES {}/{} >", saved.book().won(), TROPHIES.len());
    commands.entity(root).with_children(|root| {
        let at = OPEN_TROPHIES.center;
        root.spawn((
            Sprite::from_color(palette::STONE, OPEN_TROPHIES.half * 2.0),
            Transform::from_translation(at.extend(0.0)),
        ));
        let left = at.x - OPEN_TROPHIES.half.x;
        if let Some(cup) = icon(art.as_deref(), CUP, Vec2::new(left + 9.0, at.y)) {
            root.spawn(cup);
        }
        root.spawn(text(
            label,
            1,
            palette::AMBER,
            Anchor::CENTER,
            at + Vec2::new(8.0, 0.0),
        ));
    });
}

fn draw_trophies(
    mut commands: Commands,
    saved: Saved,
    menu: Res<TrophyMenu>,
    art: Option<Res<Art>>,
    cameras: Query<Entity, With<MainCamera>>,
    roots: Query<Entity, With<TrophiesRoot>>,
) {
    if !menu.is_changed() && !roots.is_empty() {
        return;
    }
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    let root = new_root(
        &mut commands,
        camera,
        &roots,
        (Name::new("Trophies"), TrophiesRoot),
        SETTINGS_Z,
    );
    let scores = saved.book().scores();
    let won = scores.iter().filter(|s| s.won()).count();
    let art = art.as_deref();
    commands.entity(root).with_children(|root| {
        root.spawn(backdrop(1.0));
        root.spawn(text(
            format!("TROPHIES {won}/{}", TROPHIES.len()),
            2,
            palette::SHEEP_WHITE,
            Anchor::TOP_CENTER,
            Vec2::new(0.0, 126.0),
        ));
        root.spawn(text(
            SUBTITLE,
            1,
            palette::WOLF_GREY,
            Anchor::TOP_CENTER,
            Vec2::new(0.0, 105.0),
        ));
        let shown = TROPHIES.iter().zip(&scores).skip(menu.page * PER_PAGE);
        for (i, (trophy, score)) in shown.take(PER_PAGE).enumerate() {
            let at = cell_center(i);
            let won = score.won();
            let plate = palette::STONE.with_alpha(if won { 0.9 } else { 0.3 });
            root.spawn((
                Sprite::from_color(plate, CELL_SIZE),
                Transform::from_translation(at.extend(0.2)),
            ));
            let left = at.x - CELL_SIZE.x / 2.0;
            let key = if won { CUP } else { CUP_DIM };
            if let Some(cup) = icon(art, key, Vec2::new(left + 12.0, at.y)) {
                root.spawn(cup);
            }
            let (name, line) = if won {
                (palette::AMBER, palette::SHEEP_WHITE)
            } else {
                (palette::WOLF_GREY, palette::WOLF_GREY)
            };
            let x = left + 24.0;
            let top = at.y + 6.0;
            let bottom = at.y - 6.0;
            root.spawn(text(
                trophy.name,
                1,
                name,
                Anchor::CENTER_LEFT,
                Vec2::new(x, top),
            ));
            root.spawn(text(
                trophy.line,
                1,
                line,
                Anchor::CENTER_LEFT,
                Vec2::new(x, bottom),
            ));
            root.spawn(text(
                progress_line(*score),
                1,
                name,
                Anchor::CENTER_RIGHT,
                Vec2::new(at.x + CELL_SIZE.x / 2.0 - 6.0, top),
            ));
        }
        // Always drawn, unlike `screens::button`: a mouse turns the pages too.
        for (side, page) in [(PREV, 0), (NEXT, PAGES - 1)] {
            let ink = if menu.page == page {
                palette::WOLF_GREY
            } else {
                palette::SHEEP_WHITE
            };
            root.spawn((
                Sprite::from_color(palette::STONE, side.hit.half * 2.0),
                Transform::from_translation(side.hit.center.extend(0.5)),
            ));
            root.spawn(text(side.label, 1, ink, Anchor::CENTER, side.hit.center));
        }
        root.spawn(text(
            format!("{}/{PAGES}", menu.page + 1),
            1,
            palette::SHEEP_WHITE,
            Anchor::CENTER,
            Vec2::new(0.0, PREV.hit.center.y),
        ));
        button(root, &TROPHIES_BACK);
        hint(root, HINT_KEYS, HINT_TOUCH);
    });
}

/// Width of a toast's plate: the cup, the name and a margin.
fn toast_width(name: &str) -> f32 {
    (text_width(name) + 28) as f32
}

/// Shows the queue one at a time. It waits, hidden and with its clock stopped, while a menu,
/// the pause screen or a scene is up: a toast nobody can see would be lost.
fn toast(
    mut commands: Commands,
    (mut won, mut queue): (MessageReader<TrophyWon>, ResMut<Toasts>),
    time: Res<Time<Real>>,
    art: Option<Res<Art>>,
    (overlay, phase): (Res<State<Overlay>>, Option<Res<State<PlayPhase>>>),
    cameras: Query<Entity, With<MainCamera>>,
    mut toasts: Query<(Entity, &mut TrophyToast, &mut Visibility)>,
) {
    for TrophyWon(i) in won.read() {
        queue.0.push_back(*i);
    }
    let free =
        *overlay.get() == Overlay::None && phase.is_none_or(|p| *p.get() == PlayPhase::Running);
    if let Some((entity, mut toast, mut visibility)) = toasts.iter_mut().next() {
        visibility.set_if_neq(if free {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if free && toast.0.tick(time.delta()).is_finished() {
            commands.entity(entity).despawn();
            queue.0.pop_front();
        }
        return;
    }
    let next = queue.0.front().and_then(|&i| TROPHIES.get(i));
    let (true, Some(trophy), Some(camera)) = (free, next, cameras.iter().next()) else {
        return;
    };
    let size = Vec2::new(toast_width(trophy.name), TOAST_HEIGHT);
    let left = -size.x / 2.0;
    let art = art.as_deref();
    let plate = commands
        .spawn((
            Name::new("Trophy toast"),
            TrophyToast(Timer::from_seconds(TOAST_S, TimerMode::Once)),
            Sprite::from_color(palette::SHADOW.with_alpha(0.92), size),
            Transform::from_xyz(TOAST_RIGHT - size.x / 2.0, TOAST_Y, TOAST_Z),
        ))
        .with_children(|toast| {
            if let Some(cup) = icon(art, CUP, Vec2::new(left + 11.0, 0.0)) {
                toast.spawn(cup);
            }
            for (line, color, y) in [
                ("TROPHY!", palette::SHEEP_WHITE, 5.0),
                (trophy.name, palette::AMBER, -5.0),
            ] {
                toast.spawn((
                    PixelText::new(line, 1, color),
                    Anchor::CENTER_LEFT,
                    Transform::from_xyz(left + 22.0, y, 1.0),
                ));
            }
        })
        .id();
    commands.entity(camera).add_child(plate);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::font::has_glyph;

    #[test]
    fn every_line_fits_its_place_and_the_font() {
        for line in [SUBTITLE, HINT_KEYS, HINT_TOUCH] {
            assert!(text_width(line) <= 470, "{line}");
            assert!(line.chars().all(has_glyph), "{line}");
        }
        for trophy in TROPHIES {
            let (name, line) = (trophy.name, trophy.line);
            assert!(name.chars().chain(line.chars()).all(has_glyph), "{name}");
            // Beside the cup, and the name beside "1000/1000".
            assert!(text_width(line) + 30 <= CELL_SIZE.x as u32, "{line}");
            assert!(text_width(name) + 70 <= CELL_SIZE.x as u32, "{name}");
            // Right of everything that stands in the middle of the screen.
            assert!(TOAST_RIGHT - toast_width(name) >= 90.0, "{name}");
        }
    }
}

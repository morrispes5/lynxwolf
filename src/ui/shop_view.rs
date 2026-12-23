//! The SHOP screen (M18, logic in `crate::flow::shop`): the owl's counter. Left, the wolf
//! trying on what is under the cursor; right, the shelf with names and prices.

use bevy::prelude::*;
use bevy::sprite::Anchor;

use super::menu::text;
use super::screens::{SETTINGS_Z, backdrop, button, hint, new_root};
use crate::art::Art;
use crate::art::gear::{GEAR_LIFT, gear_key, trail_strip};
use crate::art::skins::preview_key;
use crate::camera::MainCamera;
use crate::config::{VIEW_WIDTH, palette};
use crate::flow::hits::HitBox;
use crate::flow::shop::{
    ROW_LEFT, ROW_RIGHT, ROW_STEP, SHOP_BACK, SHOP_PICK, Shelf, ShopMenu, row_box, row_y, shelf_box,
};
use crate::flow::{GameState, Overlay};
use crate::player::input::InputDevice;
use crate::settings::Settings;
use crate::shop::purse::Deal;
use crate::shop::{Good, Purse};
use crate::ui::font::COIN;

/// Where the wolf stands to try things on, and how much larger than in play.
const WOLF_AT: Vec2 = Vec2::new(-168.0, 28.0);
const WOLF_SCALE: f32 = 4.0;
/// The owl who keeps the shop.
const OWL_AT: Vec2 = Vec2::new(-168.0, -54.0);

#[derive(Component, Debug)]
struct ShopRoot;

/// The purse on the title screen.
#[derive(Component, Debug)]
struct TitlePurse;

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, draw_shop.run_if(in_state(Overlay::Shop)))
        .add_systems(OnExit(Overlay::Shop), clear::<ShopRoot>)
        .add_systems(Update, title_purse.run_if(in_state(GameState::Title)))
        .add_systems(OnExit(GameState::Title), clear::<TitlePurse>);
}

fn clear<T: Component>(mut commands: Commands, roots: Query<Entity, With<T>>) {
    for root in &roots {
        commands.entity(root).despawn();
    }
}

/// The coins in the title's corner, across from the quests and the streak.
fn title_purse(
    mut commands: Commands,
    purse: Res<Purse>,
    cameras: Query<Entity, With<MainCamera>>,
    old: Query<Entity, With<TitlePurse>>,
) {
    if !purse.is_changed() && !old.is_empty() {
        return;
    }
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    let root = new_root(&mut commands, camera, &old, TitlePurse, 200.0);
    commands.entity(root).with_child(text(
        format!("{COIN} {}", purse.coins),
        1,
        palette::AMBER,
        Anchor::BOTTOM_RIGHT,
        Vec2::new(232.0, -125.0),
    ));
}

/// What the owl says: about the last deal, or about the good under the cursor.
pub fn owl_line(good: Option<Good>, said: Option<Deal>, purse: &Purse) -> String {
    let Some(good) = good else {
        return String::new();
    };
    match said {
        Some(Deal::Bought) => "SOLD. NO REFUNDS. I AM AN OWL.".into(),
        Some(Deal::PutOn) => "SUITS YOU. PROBABLY.".into(),
        Some(Deal::TakenOff) => "BACK TO PLAIN, THEN.".into(),
        Some(Deal::Short(more)) => format!("{more} COINS SHORT. TRY THE STAGES."),
        None if purse.owns(good) => "YOURS ALREADY.".into(),
        None => match good {
            Good::Song(_) => "LISTEN FIRST. IT IS ON NOW.".into(),
            _ => "FIND COINS IN STAGES. QUESTS PAY TOO.".into(),
        },
    }
}

/// The right end of a row: the price, or what an owned good is doing.
pub fn row_state(good: Good, purse: &Purse) -> String {
    if purse.uses(good) {
        return match good {
            Good::Song(_) => "ON THE TITLE".into(),
            _ => "ON".into(),
        };
    }
    if purse.owns(good) {
        return "YOURS".into();
    }
    format!("{COIN} {}", good.price())
}

/// The label of the button that picks the row.
pub fn pick_label(good: Good, purse: &Purse) -> String {
    match (purse.owns(good), purse.uses(good)) {
        (false, _) => format!("BUY: {}", good.price()),
        (true, false) => "USE".into(),
        (true, true) => "TAKE OFF".into(),
    }
}

fn draw_shop(
    mut commands: Commands,
    (menu, purse): (Res<ShopMenu>, Res<Purse>),
    settings: Option<Res<Settings>>,
    device: Res<InputDevice>,
    art: Option<Res<Art>>,
    cameras: Query<Entity, With<MainCamera>>,
    roots: Query<Entity, With<ShopRoot>>,
) {
    if !menu.is_changed() && !purse.is_changed() && !device.is_changed() && !roots.is_empty() {
        return;
    }
    let Some(camera) = cameras.iter().next() else {
        return;
    };
    let root = new_root(
        &mut commands,
        camera,
        &roots,
        (Name::new("Shop"), ShopRoot),
        SETTINGS_Z,
    );
    let art = art.as_deref();
    let coat = settings.map(|s| s.skin).unwrap_or_default();
    commands.entity(root).with_children(|root| {
        root.spawn(backdrop(1.0));
        root.spawn(text(
            "THE OWL'S SHOP",
            2,
            palette::SHEEP_WHITE,
            Anchor::TOP_CENTER,
            Vec2::new(0.0, 126.0),
        ));
        root.spawn(text(
            format!("{COIN} {}", purse.coins),
            2,
            palette::AMBER,
            Anchor::TOP_RIGHT,
            Vec2::new(ROW_RIGHT, 126.0),
        ));
        for shelf in Shelf::ALL {
            let on = shelf == menu.shelf;
            let fill = if on {
                palette::STONE
            } else {
                palette::NIGHT_FOG
            };
            let ink = if on {
                palette::AMBER
            } else {
                palette::WOLF_GREY
            };
            panel(root, shelf_box(shelf), fill, shelf.label().into(), ink);
        }
        let goods = menu.shelf.goods();
        for (i, good) in goods.iter().enumerate() {
            let y = row_y(i);
            if i == menu.row {
                let bar = row_box(i);
                root.spawn((
                    Sprite::from_color(palette::STONE, Vec2::new(bar.half.x * 2.0, ROW_STEP - 1.0)),
                    Transform::from_translation(bar.center.extend(0.5)),
                ));
            }
            let ink = match (i == menu.row, purse.owns(*good)) {
                (true, _) => palette::AMBER,
                (false, true) => palette::SHEEP_WHITE,
                (false, false) => palette::WOLF_GREY,
            };
            root.spawn(text(
                good.name(),
                1,
                ink,
                Anchor::CENTER_LEFT,
                Vec2::new(ROW_LEFT + 8.0, y),
            ));
            root.spawn(text(
                row_state(*good, &purse),
                1,
                ink,
                Anchor::CENTER_RIGHT,
                Vec2::new(ROW_RIGHT - 8.0, y),
            ));
        }
        if let Some(art) = art {
            try_on(root, art, coat, menu.good(), &purse);
        }
        root.spawn(text(
            owl_line(menu.good(), menu.said, &purse),
            1,
            palette::SHEEP_WHITE,
            Anchor::CENTER_LEFT,
            Vec2::new(-232.0, -98.0),
        ));
        if let Some(good) = menu.good() {
            let label = pick_label(good, &purse);
            panel(root, SHOP_PICK, palette::STONE, label, palette::SHEEP_WHITE);
        }
        button(root, &SHOP_BACK);
        hint(
            root,
            "ARROWS: LOOK   ENTER: PICK   ESC: BACK",
            "TAP TWICE TO PICK",
        );
    });
}

fn panel(root: &mut ChildSpawnerCommands, at: HitBox, fill: Color, label: String, ink: Color) {
    root.spawn((
        Sprite::from_color(fill, at.half * 2.0),
        Transform::from_translation(at.center.extend(0.5)),
    ));
    root.spawn(text(label, 1, ink, Anchor::CENTER, at.center));
}

/// The wolf in its coat with the good under the cursor on, or else what it wears now.
fn try_on(
    root: &mut ChildSpawnerCommands,
    art: &Art,
    coat: crate::settings::WolfSkin,
    good: Option<Good>,
    purse: &Purse,
) {
    root.spawn((
        Sprite::from_color(palette::NIGHT_FOG, Vec2::new(VIEW_WIDTH * 0.25, 4.0)),
        Transform::from_translation((WOLF_AT - Vec2::new(0.0, 38.0)).extend(0.4)),
    ));
    let mut big = |key: &str, at: Vec2, scale: f32, z: f32| {
        if let Some(image) = art.get(key) {
            root.spawn((
                Sprite::from_image(image),
                Transform::from_translation(at.extend(z)).with_scale(Vec3::splat(scale)),
            ));
        }
    };
    big(&preview_key(coat), WOLF_AT, WOLF_SCALE, 1.0);
    let gear = match good {
        Some(Good::Gear(gear)) => Some(gear),
        _ => purse.gear,
    };
    if let Some(gear) = gear {
        let at = WOLF_AT + Vec2::new(0.0, GEAR_LIFT * WOLF_SCALE);
        big(gear_key(gear), at, WOLF_SCALE, 1.5);
    }
    let trail = match good {
        Some(Good::Trail(trail)) => Some(trail),
        _ => purse.trail,
    };
    if let Some(trail) = trail {
        for (i, frame) in trail_strip(trail).frames.iter().enumerate() {
            let step = Vec2::new(-46.0 - i as f32 * 12.0, -16.0 + (i % 2) as f32 * 14.0);
            big(frame, WOLF_AT + step, 2.0, 1.2);
        }
    }
    big("decor/owl_0", OWL_AT, 3.0, 1.0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::font::{has_glyph, text_width};

    #[test]
    fn every_line_can_be_drawn_and_fits() {
        let mut rich = Purse::default();
        rich.earn(10_000);
        for good in Good::all() {
            rich.deal(good);
        }
        for purse in [Purse::default(), rich] {
            for good in Good::all() {
                let deals = [
                    None,
                    Some(Deal::Bought),
                    Some(Deal::PutOn),
                    Some(Deal::TakenOff),
                    Some(Deal::Short(150)),
                ];
                for said in deals {
                    let line = owl_line(Some(good), said, &purse);
                    assert!(line.chars().all(has_glyph), "{line}");
                    // From x -232 to the pick button.
                    assert!(text_width(&line) < 350, "{line}");
                }
                let row = format!("{} {}", good.name(), row_state(good, &purse));
                assert!(row.chars().all(has_glyph), "{row}");
                assert!(
                    text_width(&row) < (ROW_RIGHT - ROW_LEFT) as u32 - 30,
                    "{row}"
                );
                let label = pick_label(good, &purse);
                assert!(text_width(&label) < SHOP_PICK.half.x as u32 * 2, "{label}");
            }
        }
    }
}

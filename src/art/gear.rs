//! What the shop sells, drawn (M18): the spinning coins in a stage, the thing the wolf wears
//! and the trail behind it. Art: `assets/art/shop.pix`.

use bevy::prelude::*;

use super::Art;
use super::actors::{ShownFrame, animate_wolf, dress, show};
use super::effects::{Strip, one_shot};
use crate::level::{ActiveStage, StageEntity};
use crate::physics::aabb::Contacts;
use crate::physics::{Position, Velocity};
use crate::player::{Facing, Player};
use crate::shop::coin::spent;
use crate::shop::{Coin, CoinTaken, Gear, Purse, Trail};

const COIN_FRAMES: [&str; 4] = ["shop/coin_0", "shop/coin_1", "shop/coin_2", "shop/coin_3"];
const COIN_FRAME_S: f32 = 0.13;
/// A coin taken on an earlier visit is drawn this see-through.
const SPENT_ALPHA: f32 = 0.22;
const POP: Strip = Strip {
    frames: &["shop/pop_0", "shop/pop_1", "shop/pop_2"],
    frame_s: 0.06,
};

/// Seconds between two pieces of a trail, and how fast the wolf has to move for it.
const TRAIL_EVERY_S: f32 = 0.07;
const TRAIL_SPEED: f32 = 40.0;

/// Every key this module draws, for the startup check and the tests.
pub fn keys() -> impl Iterator<Item = &'static str> {
    COIN_FRAMES
        .into_iter()
        .chain(POP.frames.iter().copied())
        .chain(Gear::ALL.into_iter().map(gear_key))
        .chain(
            Trail::ALL
                .into_iter()
                .flat_map(|t| trail_strip(t).frames.iter().copied()),
        )
}

pub fn gear_key(gear: Gear) -> &'static str {
    match gear {
        Gear::Scarf => "shop/scarf",
        Gear::BellCollar => "shop/bell_collar",
        Gear::StrawHat => "shop/straw_hat",
        Gear::FlowerCrown => "shop/flower_crown",
        Gear::NightCap => "shop/night_cap",
        Gear::Goggles => "shop/goggles",
        Gear::WitchHat => "shop/witch_hat",
        Gear::Crown => "shop/crown",
    }
}

pub fn trail_strip(trail: Trail) -> Strip {
    let frames: &'static [&'static str] = match trail {
        Trail::Leaves => &["shop/leaves_0", "shop/leaves_1", "shop/leaves_2"],
        Trail::Bubbles => &["shop/bubbles_0", "shop/bubbles_1", "shop/bubbles_2"],
        Trail::Snow => &["shop/snow_0", "shop/snow_1", "shop/snow_2"],
        Trail::Sparks => &["shop/sparks_0", "shop/sparks_1", "shop/sparks_2"],
        Trail::Stars => &["shop/stars_0", "shop/stars_1", "shop/stars_2"],
    };
    Strip {
        frames,
        frame_s: 0.14,
    }
}

/// How far down the wolf's head is in `frame`, in px, against `idle_0`, the frame the gear
/// is drawn on.
pub fn head_drop(frame: &str) -> f32 {
    match frame {
        "wolf/run_0" | "wolf/run_1" | "wolf/fall" => 1.0,
        _ => 0.0,
    }
}

/// Gear images have eight rows above the wolf's own frame, so their center is this much
/// higher than the wolf's.
pub const GEAR_LIFT: f32 = 4.0;

/// The gear on a wolf, a child of it.
#[derive(Component, Debug)]
struct Worn(Gear);

pub(super) fn plugin(app: &mut App) {
    app.add_message::<CoinTaken>()
        .init_resource::<Purse>()
        .add_systems(
            Update,
            (
                (dress_coins, spin_coins, pop_coins).chain(),
                (put_on, place_gear).chain().after(animate_wolf),
                leave_trail,
            ),
        );
}

fn dress_coins(
    art: Res<Art>,
    (stage, purse): (Option<Res<ActiveStage>>, Res<Purse>),
    mut coins: Query<(&Coin, &mut Sprite), Added<Coin>>,
) {
    for (coin, mut sprite) in &mut coins {
        if let Some(image) = art.get(COIN_FRAMES[0]) {
            dress(&mut sprite, image);
        }
        if stage.as_deref().is_some_and(|s| spent(coin, s, &purse)) {
            sprite.color.set_alpha(SPENT_ALPHA);
        }
    }
}

/// All coins turn together. Spent ones lie still.
fn spin_coins(time: Res<Time>, art: Res<Art>, mut coins: Query<&mut Sprite, With<Coin>>) {
    let frame = (time.elapsed_secs() / COIN_FRAME_S) as usize % COIN_FRAMES.len();
    for mut sprite in &mut coins {
        if sprite.color.alpha() >= 1.0 {
            show(&mut sprite, &art, COIN_FRAMES[frame]);
        }
    }
}

fn pop_coins(mut commands: Commands, art: Res<Art>, mut taken: MessageReader<CoinTaken>) {
    for coin in taken.read() {
        if let Some(pop) = one_shot(&art, POP, coin.at.extend(11.0), false) {
            commands.spawn((pop, StageEntity));
        }
    }
}

/// Keeps one child on the wolf for what the purse says it wears.
fn put_on(
    mut commands: Commands,
    art: Res<Art>,
    purse: Res<Purse>,
    wolves: Query<Entity, With<Player>>,
    worn: Query<(Entity, &Worn, &ChildOf)>,
) {
    for wolf in &wolves {
        let on = worn.iter().find(|(_, _, of)| of.parent() == wolf);
        if on.map(|(_, w, _)| w.0) == purse.gear {
            continue;
        }
        if let Some((old, _, _)) = on {
            commands.entity(old).despawn();
        }
        if let Some(gear) = purse.gear
            && let Some(image) = art.get(gear_key(gear))
        {
            commands.entity(wolf).with_child((
                Worn(gear),
                Sprite::from_image(image),
                Transform::from_xyz(0.0, GEAR_LIFT, 0.5),
            ));
        }
    }
}

fn place_gear(
    wolves: Query<(&Facing, &ShownFrame), With<Player>>,
    mut worn: Query<(&ChildOf, &mut Sprite, &mut Transform), With<Worn>>,
) {
    for (of, mut sprite, mut transform) in &mut worn {
        let Ok((facing, frame)) = wolves.get(of.parent()) else {
            continue;
        };
        let flip = *facing == Facing::Left;
        if sprite.flip_x != flip {
            sprite.flip_x = flip;
        }
        let y = GEAR_LIFT - head_drop(frame.0);
        if transform.translation.y != y {
            transform.translation.y = y;
        }
    }
}

fn leave_trail(
    mut commands: Commands,
    time: Res<Time>,
    art: Res<Art>,
    purse: Res<Purse>,
    wolves: Query<(&Position, &Velocity, &Facing, &Contacts), With<Player>>,
    mut wait: Local<f32>,
    mut count: Local<u32>,
) {
    let Some(trail) = purse.trail else {
        return;
    };
    *wait -= time.delta_secs();
    if *wait > 0.0 {
        return;
    }
    for (at, velocity, facing, contacts) in &wolves {
        if velocity.0.length() < TRAIL_SPEED {
            continue;
        }
        *wait = TRAIL_EVERY_S;
        *count = count.wrapping_add(1);
        // Three heights in turn, so it reads as a swirl and not as a line.
        let low = if contacts.floor { -6.0 } else { -3.0 };
        let y = at.0.y + low + (*count % 3) as f32 * 4.0;
        let behind = if *facing == Facing::Left { 9.0 } else { -9.0 };
        // Behind the wolf (z 10), in front of the ground.
        let spot = Vec3::new((at.0.x + behind).round(), y.round(), 9.0);
        if let Some(piece) = one_shot(&art, trail_strip(trail), spot, *facing == Facing::Left) {
            commands.spawn((piece, StageEntity));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art::sprite;

    /// The wolf's eye is the only amber in its frames: its row is where the head is.
    fn eye_row(key: &str) -> Option<u32> {
        let s = sprite(key)?;
        let amber = [0xff, 0xb0, 0x00, 0xff];
        (0..s.height).find(|y| (0..s.width).any(|x| s.pixel(x, *y) == Some(amber)))
    }

    #[test]
    fn gear_follows_the_head_in_every_frame() {
        let base = eye_row("wolf/idle_0").unwrap() as f32;
        for frame in ["run_0", "run_1", "jump", "fall"] {
            let key = format!("wolf/{frame}");
            let drop = eye_row(&key).unwrap() as f32 - base;
            assert_eq!(head_drop(&key), drop, "{key}");
        }
    }

    #[test]
    fn gear_is_drawn_on_the_wolfs_frame() {
        let wolf = sprite("wolf/idle_0").unwrap();
        for gear in Gear::ALL {
            let s = sprite(gear_key(gear)).unwrap();
            assert_eq!(s.width, wolf.width, "{gear:?}");
            assert_eq!(s.height as f32, wolf.height as f32 + 2.0 * GEAR_LIFT);
        }
    }

    /// Red means danger in a stage, so nothing sold may look like it.
    #[test]
    fn nothing_in_the_shop_is_danger_red() {
        for key in keys() {
            let s = sprite(key).unwrap();
            for px in s.rgba.chunks(4).filter(|px| px[3] > 0) {
                let (r, g, b) = (px[0] as i32, px[1] as i32, px[2] as i32);
                assert!(!(r > 150 && g < 90 && b < 90), "{key}: {px:?}");
            }
        }
    }
}

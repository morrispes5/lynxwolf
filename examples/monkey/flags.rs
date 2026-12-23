//! Is every place the wolf comes back to safe? For the spawn and each flag: stand still for
//! 30 s, and hold each way, and say how soon the wolf dies.

use bevy::prelude::*;
use lynxwolf::level::data::Level;
use lynxwolf::level::tile_center;

use crate::keylog::{Held, Run};
use crate::put;

const IDLE: usize = 30 * 60;

pub fn check(id: u32, level: &Level) {
    let file = format!("stage_{id:02}.ron");
    let layout = &level.layout;
    let mut places = vec![("spawn", layout.spawn)];
    places.extend(layout.checkpoints.iter().map(|c| ("flag", *c)));
    for (what, (c, r)) in places {
        let top = (c, layout.height - 1 - r);
        let try_with = |held: Held, ticks: usize| {
            let mut run = Run::new(&file, id);
            if what == "flag" {
                put(&mut run, tile_center(c, r) + Vec2::new(0.0, 1.0));
                for _ in 0..5 {
                    run.press(Held::default());
                }
            }
            (0..ticks).find(|_| {
                run.press(held);
                run.deaths() > 0
            })
        };
        let idle = try_with(Held::default(), IDLE);
        let left = try_with(
            Held {
                left: true,
                ..default()
            },
            240,
        );
        let right = try_with(
            Held {
                right: true,
                ..default()
            },
            240,
        );
        let soon = |t: Option<usize>| t.is_some_and(|t| t < 45);
        if idle.is_some() || soon(left) || soon(right) {
            println!(
                "stage {id:02} {what} at {top:?}: idle {idle:?}, left {left:?}, right {right:?}"
            );
        }
    }
}

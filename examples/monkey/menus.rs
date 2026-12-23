//! Random keys and touches on every screen, with rules checked after each: the coat worn is
//! owned, what is worn from the shop was bought, and what is saved can be read again.

use bevy::input::touch::{TouchInput, TouchPhase};
use bevy::prelude::*;
use lynxwolf::audio::AudioPlugin;
use lynxwolf::config::{VIEW_HEIGHT, VIEW_WIDTH};
use lynxwolf::flow::{GameState, Overlay};
use lynxwolf::save::{Progress, SaveStore, decode};
use lynxwolf::settings::Settings;
use lynxwolf::shop::Purse;
use lynxwolf::touch::ScreenSpace;
use std::collections::BTreeMap;

use crate::Dice;
use crate::keys::key;
use crate::setup::{base_app, load};

const KEYS: [KeyCode; 14] = [
    KeyCode::ArrowUp,
    KeyCode::ArrowDown,
    KeyCode::ArrowLeft,
    KeyCode::ArrowRight,
    KeyCode::Enter,
    KeyCode::Enter,
    KeyCode::Space,
    KeyCode::Escape,
    KeyCode::KeyR,
    KeyCode::KeyA,
    KeyCode::KeyM,
    KeyCode::Backspace,
    KeyCode::Tab,
    KeyCode::KeyP,
];

const RICH: &str = r#"{"version":11,"unlocked_stage":30,"cleared":[1,2,3,4,5,6,7,8,9,10,11,12],
 "coats":["glacier","tempest"],"secrets":[1,2],"purse":{"coins":900}}"#;

fn touch(app: &mut App, id: u64, at: Vec2, phase: TouchPhase) {
    let space = *app.world().resource::<ScreenSpace>();
    app.world_mut().write_message(TouchInput {
        phase,
        position: space.to_logical(at),
        window: Entity::PLACEHOLDER,
        force: None,
        id,
    });
}

pub fn play(games: usize, steps: usize, dice: &mut Dice) {
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for game in 0..games {
        let save = [None, Some(RICH), Some("{}"), Some("not json")][game % 4];
        let mut app = base_app(save.map(str::to_owned));
        app.add_plugins(AudioPlugin);
        load(&mut app, "stage_01.ron");
        app.world_mut()
            .resource_mut::<NextState<GameState>>()
            .set(GameState::Title);
        let mut log: Vec<String> = Vec::new();
        for step in 0..steps {
            // A stage swallows most keys, so go back to the title now and then.
            if step % 30 == 29 {
                let screens = [GameState::Title, GameState::StageSelect, GameState::Won];
                let to = screens[[0, 0, 0, 1, 2][dice.roll(5)]];
                log.push(format!("to {to:?}"));
                app.world_mut()
                    .resource_mut::<NextState<GameState>>()
                    .set(to);
            }
            if dice.roll(2) == 0 {
                let code = KEYS[dice.roll(KEYS.len())];
                log.push(format!("{code:?}"));
                key(&mut app, code, true);
                (0..dice.between(1, 6)).for_each(|_| app.update());
                key(&mut app, code, false);
            } else {
                let spot = |dice: &mut Dice| {
                    Vec2::new(
                        dice.roll(VIEW_WIDTH as usize) as f32 - VIEW_WIDTH / 2.0,
                        dice.roll(VIEW_HEIGHT as usize) as f32 - VIEW_HEIGHT / 2.0,
                    )
                };
                let id = dice.roll(3) as u64;
                let at = spot(dice);
                log.push(format!("tap {at}"));
                touch(&mut app, id, at, TouchPhase::Started);
                (0..dice.between(1, 6)).for_each(|_| app.update());
                if dice.roll(4) == 0 {
                    touch(&mut app, id, spot(dice), TouchPhase::Moved);
                    app.update();
                }
                let end = [TouchPhase::Ended, TouchPhase::Ended, TouchPhase::Canceled];
                touch(&mut app, id, at, end[dice.roll(3)]);
            }
            (0..dice.between(1, 4)).for_each(|_| app.update());
            let world = app.world();
            let state = world.resource::<State<GameState>>().get();
            let over = world.resource::<State<Overlay>>().get();
            *seen.entry(format!("{state:?}/{over:?}")).or_default() += 1;
            let last = || log[log.len().saturating_sub(8)..].join(", ");
            let skin = world.resource::<Settings>().skin;
            if !world.resource::<Progress>().owns(skin) {
                println!(
                    "game {game}: wears {skin:?} without owning it after {}",
                    last()
                );
                break;
            }
            let purse = world.resource::<Purse>();
            if purse.clone().check() != *purse {
                println!("game {game}: purse {purse:?} after {}", last());
                break;
            }
            match world.resource::<SaveStore>().read() {
                Ok(Some(text)) if text != "not json" => {
                    if let Err(why) = decode(&text) {
                        println!("game {game}: save {why:?} after {}: {text}", last());
                        break;
                    }
                }
                _ => {}
            }
        }
    }
    println!("menus: {games} games of {steps} steps");
    for (what, times) in seen {
        println!("    {times:6} {what}");
    }
}

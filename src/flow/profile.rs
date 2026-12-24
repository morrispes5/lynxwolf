//! Local player name editor. Only an explicit save changes the profile.

use super::{Overlay, clear_presses, hits::keycap_at, typing::Typed};
use crate::player::input::InputState;
use crate::run::Records;
use bevy::input::keyboard::KeyboardInput;
use bevy::prelude::*;
use lynxwolf_api::rules::{NICKNAME_MAX, normalize_nickname};

#[derive(Resource, Default)]
pub(crate) struct ProfileMenu {
    pub draft: String,
    pub error: Option<String>,
}

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<ProfileMenu>()
        .add_systems(OnEnter(Overlay::Profile), (clear_presses, open))
        .add_systems(OnExit(Overlay::Profile), clear_presses)
        .add_systems(Update, edit);
}

fn open(records: Res<Records>, mut menu: ResMut<ProfileMenu>) {
    menu.draft.clone_from(&records.player_name);
    menu.error = None;
}

fn edit(
    state: Res<State<Overlay>>,
    mut next: ResMut<NextState<Overlay>>,
    mut keys: MessageReader<KeyboardInput>,
    mut input: ResMut<InputState>,
    mut menu: ResMut<ProfileMenu>,
    mut records: ResMut<Records>,
) {
    // The Enter that opens the editor must never save the draft.
    if *state.get() != Overlay::Profile {
        keys.clear();
        return;
    }
    let cap = input.tap.and_then(keycap_at).map(Typed::from_cap);
    input.clear_presses();
    let typed = keys
        .read()
        .filter(|k| k.state.is_pressed() && (!k.repeat || k.key_code == KeyCode::Backspace))
        .filter_map(|k| Typed::from_key(k.key_code, &k.logical_key));
    for key in typed.chain(cap) {
        menu.error = None;
        match key {
            Typed::Char(c) => {
                if menu.draft.len() < NICKNAME_MAX {
                    menu.draft.push(c);
                }
            }
            Typed::Delete => {
                menu.draft.pop();
            }
            Typed::Cancel => {
                next.set(Overlay::None);
                break;
            }
            Typed::Send => {
                let name = if menu.draft.is_empty() {
                    String::new()
                } else {
                    match normalize_nickname(&menu.draft) {
                        Ok(name) => name,
                        Err(reason) => {
                            menu.error = Some(reason.message().to_ascii_uppercase());
                            continue;
                        }
                    }
                };
                if records.player_name != name {
                    records.player_name = name;
                }
                next.set(Overlay::None);
                break;
            }
        }
    }
}

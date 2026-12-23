//! Marks that show which things belong together (M26): dice pips on a lever and on the door
//! or cage it works, and on the two mouths of a burrow. A stage gets them only where there
//! is more than one pair to mix up.

use bevy::prelude::*;

use super::Art;
use crate::objects::{Door, Object, ObjectKind};

/// Levers, doors and cages: a pale die. Index 0 is one pip.
const SWITCH: [&str; 5] = [
    "objects/mark_1",
    "objects/mark_2",
    "objects/mark_3",
    "objects/mark_4",
    "objects/mark_5",
];
/// Burrows: a wooden die, so "lever one" is not taken for "burrow one".
const TUNNEL: [&str; 5] = [
    "objects/hole_1",
    "objects/hole_2",
    "objects/hole_3",
    "objects/hole_4",
    "objects/hole_5",
];

/// A lever's or burrow's mark floats this far above its tile's center.
const RISE: f32 = 14.0;
/// A door wears its mark this far under its top edge.
const DOOR_DROP: f32 = 10.0;

/// Every sprite this module asks for.
pub fn keys() -> impl Iterator<Item = &'static str> {
    SWITCH.into_iter().chain(TUNNEL)
}

pub(super) fn plugin(app: &mut App) {
    app.add_systems(Update, mark_pairs);
}

/// The pair a kind belongs to: its marks, and its id.
fn pair(kind: ObjectKind) -> Option<(&'static [&'static str; 5], u8)> {
    match kind {
        ObjectKind::Lever { id, .. } | ObjectKind::Door { id, .. } | ObjectKind::Cage { id } => {
            Some((&SWITCH, id))
        }
        ObjectKind::Burrow { id } => Some((&TUNNEL, id)),
        _ => None,
    }
}

/// The mark `kind` wears in a stage that holds `all`: none while there is only one pair of
/// its sort, or for an id past five.
pub fn mark_for(
    kind: ObjectKind,
    all: impl IntoIterator<Item = ObjectKind>,
) -> Option<&'static str> {
    let (marks, id) = pair(kind)?;
    let several = all
        .into_iter()
        .filter_map(pair)
        .any(|(other, n)| other == marks && n != id);
    let index = usize::from(id).checked_sub(1)?;
    several.then(|| marks.get(index).copied()).flatten()
}

fn mark_pairs(
    mut commands: Commands,
    art: Res<Art>,
    added: Query<(Entity, &Object, Option<&Door>), Added<Object>>,
    all: Query<&Object>,
) {
    for (entity, object, door) in &added {
        let Some(key) = mark_for(object.kind, all.iter().map(|o| o.kind)) else {
            continue;
        };
        let Some(image) = art.get(key) else {
            continue;
        };
        let y = match (object.kind, door) {
            (_, Some(door)) => door.half.y - DOOR_DROP,
            (ObjectKind::Cage { .. }, _) => 0.0,
            _ => RISE,
        };
        commands.entity(entity).with_child((
            Name::new("Pair mark"),
            Sprite::from_image(image),
            Transform::from_xyz(0.0, y, 0.1),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn lever(id: u8) -> ObjectKind {
        ObjectKind::Lever { id, once: true }
    }

    #[test]
    fn a_lone_pair_wears_no_mark() {
        let all = [lever(1), ObjectKind::Door { id: 1, height: 3 }];
        assert_eq!(mark_for(all[0], all), None);
        assert_eq!(mark_for(all[1], all), None);
    }

    #[test]
    fn two_pairs_are_told_apart_and_burrows_look_their_own() {
        let burrow = |id| ObjectKind::Burrow { id };
        let all = [
            lever(1),
            ObjectKind::Door { id: 1, height: 3 },
            lever(2),
            ObjectKind::Cage { id: 2 },
            burrow(1),
            burrow(2),
        ];
        assert_eq!(mark_for(all[0], all), mark_for(all[1], all));
        assert_eq!(mark_for(all[2], all), mark_for(all[3], all));
        assert_ne!(mark_for(all[0], all), mark_for(all[2], all));
        assert_ne!(mark_for(burrow(1), all), mark_for(lever(1), all));
        assert_eq!(mark_for(ObjectKind::Bell, all), None);
    }
}

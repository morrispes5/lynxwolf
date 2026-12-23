//! Medals on the stage select (ROADMAP 6.5): a row of small icons along the bottom of each
//! stage's cell, bright once earned. A stage only shows the medals it can give: the secret
//! one if it has a secret, the "every way" one if the sheep can be caught more than one way.
//! A legend under the selected stage's numbers says what its icons mean.

use bevy::prelude::*;
use bevy::sprite::Anchor;

use crate::config::palette;
use crate::flow::hits::CELL;
use crate::level::data::{Level, LevelData};
use crate::run::Records;
use crate::save::Progress;
use crate::shop::Purse;
use crate::ui::font::text_width;
use crate::ui::text::PixelText;

/// One medal a stage can give.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Medal {
    Cleared,
    /// Cleared with no deaths in one attempt (the best run has none).
    Flawless,
    Secret,
    /// The sheep caught every way the stage allows.
    EveryWay,
}

impl Medal {
    /// What the legend calls it.
    pub fn word(self) -> &'static str {
        match self {
            Medal::Cleared => "CAUGHT",
            Medal::Flawless => "NO DEATHS",
            Medal::Secret => "PAGE",
            Medal::EveryWay => "EVERY WAY",
        }
    }

    pub fn art(self) -> &'static str {
        match self {
            Medal::Cleared => "medals/cleared",
            Medal::Flawless => "medals/flawless",
            Medal::Secret => "medals/secret",
            Medal::EveryWay => "medals/ways",
        }
    }
}

/// How a medal not yet earned is drawn: a faint outline of itself.
const UNEARNED: Color = Color::srgba(1.0, 1.0, 1.0, 0.2);
/// Space between medal centers.
const MEDAL_STEP: f32 = 11.0;
/// An unearned medal in the legend: plain enough to tell which icon it is.
const UNEARNED_LEGEND: Color = Color::srgba(1.0, 1.0, 1.0, 0.5);

/// The medals stage `id` can give, each with whether it is earned.
pub fn medals(
    id: u32,
    data: &LevelData,
    progress: &Progress,
    records: &Records,
) -> Vec<(Medal, bool)> {
    let mut out = vec![
        (Medal::Cleared, progress.cleared.contains(&id)),
        (
            Medal::Flawless,
            records
                .best_runs
                .get(&id)
                .is_some_and(|best| best.deaths == 0),
        ),
    ];
    if data.secret.is_some() {
        out.push((Medal::Secret, progress.secrets.contains(&id)));
    }
    let ways = data.catch_methods();
    if ways.len() > 1 {
        let used = progress.catches.get(&id);
        let all = ways.iter().all(|w| used.is_some_and(|u| u.contains(w)));
        out.push((Medal::EveryWay, all));
    }
    out
}

/// Room for an icon before its word, and after the word before the next icon.
const LEGEND_ICON: f32 = 11.0;
const LEGEND_GAP: f32 = 12.0;

/// Where each legend item of `row` starts, left to right, centered on x = 0.
fn legend_lefts(row: &[(Medal, bool)]) -> Vec<f32> {
    let wide = |m: Medal| LEGEND_ICON + text_width(m.word()) as f32;
    let total = row.iter().map(|(m, _)| wide(*m)).sum::<f32>()
        + LEGEND_GAP * row.len().saturating_sub(1) as f32;
    let mut x = (-total / 2.0).floor();
    row.iter()
        .map(|(medal, _)| {
            let left = x;
            x += wide(*medal) + LEGEND_GAP;
            left
        })
        .collect()
}

/// Spawns `row` with its words at height `y`, bright where earned, as children of `root`.
pub fn spawn_legend(
    root: &mut ChildSpawnerCommands,
    y: f32,
    row: &[(Medal, bool)],
    art: &crate::art::Art,
) {
    for ((medal, earned), left) in row.iter().zip(legend_lefts(row)) {
        let (tint, ink) = if *earned {
            (Color::WHITE, palette::AMBER)
        } else {
            (UNEARNED_LEGEND, palette::WOLF_GREY)
        };
        if let Some(image) = art.get(medal.art()) {
            root.spawn((
                Sprite {
                    image,
                    color: tint,
                    ..default()
                },
                Transform::from_xyz(left + 4.0, y, 1.0),
            ));
        }
        root.spawn((
            PixelText::new(medal.word(), 1, ink),
            Anchor::CENTER_LEFT,
            Transform::from_xyz(left + LEGEND_ICON, y, 1.0),
        ));
    }
}

/// "WAYS 1/3" for the selected stage, or nothing when there is only one way.
pub fn ways_line(id: u32, data: &LevelData, progress: &Progress) -> Option<String> {
    let ways = data.catch_methods();
    if ways.len() < 2 {
        return None;
    }
    let used = progress.catches.get(&id);
    let found = ways
        .iter()
        .filter(|w| used.is_some_and(|u| u.contains(w)))
        .count();
    Some(format!("WAYS {found}/{}", ways.len()))
}

/// The selected stage's line under its death count: its ways and its secret, if it has
/// either ("WAYS 1/3   SECRET: FOUND"), else empty.
pub fn extras_line(id: u32, data: &LevelData, progress: &Progress) -> String {
    let mut parts = Vec::new();
    if let Some(ways) = ways_line(id, data, progress) {
        parts.push(ways);
    }
    if data.secret.is_some() {
        let found = if progress.secrets.contains(&id) {
            "FOUND"
        } else {
            "NOT YET"
        };
        parts.push(format!("SECRET: {found}"));
    }
    parts.join("   ")
}

/// "COINS 3/12" for a stage with coins, else nothing.
pub fn coins_line(level: &Level, purse: &Purse) -> Option<String> {
    let all = level.coins().count();
    let taken = purse.count_taken(level.data.id, level.coins());
    (all > 0).then(|| format!("COINS {taken}/{all}"))
}

/// Spawns the medal row of the cell centered on `center`, as children of `root`.
pub fn spawn_medals(
    root: &mut ChildSpawnerCommands,
    center: Vec2,
    row: &[(Medal, bool)],
    art: &crate::art::Art,
) {
    let y = center.y - CELL.y / 2.0 + 7.0;
    let first = center.x - (row.len() as f32 - 1.0) * MEDAL_STEP / 2.0;
    for (i, (medal, earned)) in row.iter().enumerate() {
        let Some(image) = art.get(medal.art()) else {
            continue;
        };
        let color = if *earned { Color::WHITE } else { UNEARNED };
        root.spawn((
            Sprite {
                image,
                color,
                ..default()
            },
            Transform::from_xyz(first + i as f32 * MEDAL_STEP, y, 1.0),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::level::data::parse_level;
    use crate::run::BestRun;
    use crate::sheep::CatchMethod;

    fn lab() -> LevelData {
        let text = crate::level::LEVEL_FILES
            .iter()
            .find(|(f, _)| *f == "object_lab.ron")
            .map(|(_, t)| *t)
            .unwrap();
        parse_level(text).unwrap().data
    }

    #[test]
    fn a_fresh_stage_shows_only_what_it_can_give() {
        let data = lab();
        let row = medals(0, &data, &Progress::default(), &Records::default());
        assert_eq!(
            row,
            [
                (Medal::Cleared, false),
                (Medal::Flawless, false),
                (Medal::EveryWay, false)
            ],
            "no secret in Object Lab"
        );
        assert_eq!(
            ways_line(0, &data, &Progress::default()).unwrap(),
            "WAYS 0/4"
        );
        assert_eq!(extras_line(0, &data, &Progress::default()), "WAYS 0/4");
    }

    #[test]
    fn the_legend_of_all_four_medals_fits_and_does_not_overlap() {
        let row = [
            (Medal::Cleared, true),
            (Medal::Flawless, false),
            (Medal::Secret, false),
            (Medal::EveryWay, false),
        ];
        let lefts = legend_lefts(&row);
        for (i, (medal, _)) in row.iter().enumerate() {
            let right = lefts[i] + LEGEND_ICON + text_width(medal.word()) as f32;
            assert!(lefts[i] >= -232.0 && right <= 232.0, "{lefts:?}");
            assert!(lefts.get(i + 1).is_none_or(|next| *next > right));
            assert!(medal.word().chars().all(crate::ui::font::has_glyph));
        }
    }

    #[test]
    fn medals_light_up_as_they_are_earned() {
        let data = lab();
        let mut progress = Progress::default();
        progress.cleared.insert(0);
        let ways = progress.catches.entry(0).or_default();
        ways.extend(CatchMethod::ALL);
        let mut records = Records::default();
        records.best_runs.insert(
            0,
            BestRun {
                deaths: 0,
                time_ms: 1,
            },
        );
        let row = medals(0, &data, &progress, &records);
        assert!(row.iter().all(|(_, earned)| *earned), "{row:?}");
        assert_eq!(ways_line(0, &data, &progress).unwrap(), "WAYS 4/4");
    }
}

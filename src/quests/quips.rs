//! One line under the "QUEST DONE" toast: the wolf brags, or the sheep needles back. Each
//! quest family has its own lines, so the toast reads as a reply to what the player just did.

use super::kind::{Family, QuestKind};

/// Who says the line, so the toast can colour it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Speaker {
    Wolf,
    Sheep,
}

const CLEAR: &[(Speaker, &str)] = &[
    (Speaker::Wolf, "WOLF: ONE MORE NIGHT, ONE MORE SHEEP."),
    (Speaker::Sheep, "SHEEP: LUCKY. THE NEXT ONE BITES BACK."),
    (Speaker::Wolf, "WOLF: THE FOREST IS GETTING SMALLER."),
];
const FLAWLESS: &[(Speaker, &str)] = &[
    (Speaker::Wolf, "WOLF: NOT A SCRATCH. NOT ONE."),
    (Speaker::Sheep, "SHEEP: CHEATER. NOBODY IS THAT CAREFUL."),
    (Speaker::Wolf, "WOLF: THE TRAPS SAW ME AND GAVE UP."),
];
const SPEED: &[(Speaker, &str)] = &[
    (Speaker::Wolf, "WOLF: TOO FAST TO TROLL."),
    (Speaker::Sheep, "SHEEP: SLOW DOWN, I HAD MORE JOKES!"),
    (Speaker::Wolf, "WOLF: THE CLOCK CAN KEEP UP OR NOT."),
];
const CATCH: &[(Speaker, &str)] = &[
    (Speaker::Sheep, "SHEEP: THAT WAS NOT IN MY PLAN."),
    (Speaker::Wolf, "WOLF: A NEW WAY TO SAY GOTCHA."),
    (Speaker::Sheep, "SHEEP: I WANT A REMATCH. TOMORROW."),
];
const SECRET: &[(Speaker, &str)] = &[
    (Speaker::Wolf, "WOLF: ANOTHER PAGE FOR THE BOOK."),
    (Speaker::Sheep, "SHEEP: HEY! THAT WALL WAS PRIVATE."),
    (Speaker::Wolf, "WOLF: WALLS ARE MORE LIKE SUGGESTIONS."),
];
const TROLLED: &[(Speaker, &str)] = &[
    (Speaker::Sheep, "SHEEP: BEST DAY OF MY LIFE."),
    (Speaker::Wolf, "WOLF: I MEANT TO DO THAT. ALL OF IT."),
    (Speaker::Sheep, "SHEEP: SAME TIME TOMORROW?"),
];

const COINS: &[(Speaker, &str)] = &[
    (Speaker::Wolf, "WOLF: FINDERS KEEPERS."),
    (Speaker::Sheep, "SHEEP: THOSE WERE MY SAVINGS!"),
    (Speaker::Wolf, "WOLF: THE OWL WILL BE PLEASED."),
];
const COAT: &[(Speaker, &str)] = &[
    (Speaker::Wolf, "WOLF: DRESSED FOR THE HUNT."),
    (Speaker::Sheep, "SHEEP: NICE COAT. IS IT WOOL?"),
    (Speaker::Wolf, "WOLF: NEW FUR, SAME APPETITE."),
];

fn lines(family: Family) -> &'static [(Speaker, &'static str)] {
    match family {
        Family::Clear => CLEAR,
        Family::Flawless => FLAWLESS,
        Family::Speed => SPEED,
        Family::Catch => CATCH,
        Family::Secret => SECRET,
        Family::Trolled => TROLLED,
        Family::Coins => COINS,
        Family::Coat => COAT,
    }
}

/// The line for `kind` on `day`. It changes from day to day, so a streak does not hear the
/// same joke every morning, but stays the same all day.
pub fn quip(kind: QuestKind, day: i64) -> (Speaker, &'static str) {
    let pool = lines(kind.family());
    let index = day.rem_euclid(pool.len() as i64) as usize;
    pool[index]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sheep::CatchMethod;

    const KINDS: [QuestKind; 8] = [
        QuestKind::ClearAny { count: 2 },
        QuestKind::Flawless,
        QuestKind::Speed {
            stage: 1,
            ms: 30_000,
        },
        QuestKind::Catch {
            method: CatchMethod::Stomped,
        },
        QuestKind::Secret,
        QuestKind::Trolled { count: 5 },
        QuestKind::Coins { count: 5 },
        QuestKind::Coat {
            coat: crate::settings::WolfSkin::Dune,
        },
    ];

    #[test]
    fn every_line_fits_the_font_and_the_screen() {
        for kind in KINDS {
            for (_, line) in lines(kind.family()) {
                assert!(line.chars().all(crate::ui::font::has_glyph), "{line}");
                // The view is 480 px wide; a glyph with its gap is at most 6 px.
                assert!(line.len() * 6 <= 460, "{line} is too long");
            }
        }
    }

    #[test]
    fn the_line_changes_by_day_and_holds_all_day() {
        let kind = QuestKind::Secret;
        assert_eq!(quip(kind, 20_000), quip(kind, 20_000));
        assert_ne!(quip(kind, 20_000), quip(kind, 20_001));
        // Days before 1970 still pick a line instead of panicking.
        let _ = quip(kind, -5);
    }

    #[test]
    fn both_speakers_get_lines() {
        let speakers: Vec<Speaker> = KINDS
            .iter()
            .flat_map(|k| lines(k.family()).iter().map(|(s, _)| *s))
            .collect();
        assert!(speakers.contains(&Speaker::Wolf));
        assert!(speakers.contains(&Speaker::Sheep));
    }
}

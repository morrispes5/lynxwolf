//! Every scrapbook page of the act: from the open side of its soft wall, walk in.

use bevy::prelude::*;

use lynxwolf::flow::PlayPhase;
use lynxwolf::level::LEVEL_FILES;

use crate::{at, hold};

/// The page's spot and the soft wall on its row, columns and row from the top.
fn page_and_wall(stage: u32) -> ((usize, usize), usize) {
    let file = format!("stage_{stage}.ron");
    let (_, text) = LEVEL_FILES.iter().find(|(f, _)| *f == file).expect("stage");
    let level = lynxwolf::level::data::parse_level(text).expect("a valid stage");
    let page = level.data.secret.expect("a page").at;
    let row = level
        .data
        .tiles_ascii
        .trim_matches('\n')
        .lines()
        .nth(page.1);
    let wall = row.and_then(|r| r.find('%')).expect("a soft wall");
    (page, wall)
}

macro_rules! pages {
    ($($name:ident: $stage:literal;)*) => {$(
        #[test]
        fn $name() {
            let (page, wall) = page_and_wall($stage);
            let (from, code) = if page.0 > wall {
                (wall - 2, KeyCode::ArrowRight)
            } else {
                (wall + 2, KeyCode::ArrowLeft)
            };
            let mut run = at($stage, (from, page.1));
            let found = hold(&mut run, code, 240, |run| {
                *run.app.world().resource::<State<PlayPhase>>().get() == PlayPhase::Cutscene
            });
            assert!(found, "no scene from {from}, wolf at {:?}", run.at() / 16.0);
            assert_eq!(run.deaths(), 0);
        }
    )*};
}

pages! {
    stage_21_page_is_in_the_hay: 21;
    stage_22_page_is_left_of_the_left_hole: 22;
    stage_23_page_is_behind_lever_2: 23;
    stage_24_page_is_past_the_coin_room: 24;
    stage_25_page_is_in_the_chimney_wall: 25;
    stage_26_page_is_across_the_wheel_hall: 26;
    stage_27_page_is_in_the_cellar_corner: 27;
    stage_28_page_is_in_the_clock_case: 28;
    stage_29_page_is_over_the_bog: 29;
    stage_30_page_is_at_the_foot_of_the_well: 30;
}

//! Every stage from the spawn to the catch.

use lynxwolf::config::TILE_SIZE;
use lynxwolf::sheep::CatchMethod;

use crate::keylog::{Run, read_keys};

/// Plays the keys back and checks the stage is really done, and really has floors: the way
/// through climbs or drops at least `floors` floors (six rows each) and turns around.
fn play(stage: u32, keys: &str, how: CatchMethod, floors: f32) {
    let mut run = Run::new(&format!("stage_{stage}.ron"), stage);
    let (mut low, mut high) = (f32::INFINITY, f32::NEG_INFINITY);
    let (mut left, mut right) = (0.0_f32, 0.0_f32);
    let mut last = run.at();
    for held in read_keys(keys) {
        run.press(held);
        assert_eq!(run.deaths(), 0, "died at tick {}", run.keys.len());
        if run.caught().is_some() {
            break;
        }
        let at = run.at();
        (low, high) = (low.min(at.y), high.max(at.y));
        let step = at.x - last.x;
        if step < 0.0 {
            left -= step;
        } else {
            right += step;
        }
        last = at;
    }
    assert_eq!(run.caught(), Some(how));
    // Stage 26: a victorious wolf could die while CAUGHT was up.
    // The full delay must pass without adding a death to the save.
    run.press(crate::keylog::Held::default());
    crate::tick(&mut run.app, 149);
    assert_eq!(run.deaths(), 0, "died after catching the sheep");
    let climbed = (high - low) / (6.0 * TILE_SIZE);
    assert!(climbed >= floors - 0.1, "only {climbed:.1} floors");
    let least = 15.0 * TILE_SIZE;
    assert!(
        left > least && right > least,
        "one way only: {left} {right}"
    );
}

macro_rules! runs {
    ($($name:ident: $stage:literal, $how:ident, $floors:literal;)*) => {$(
        #[test]
        fn $name() {
            let keys = include_str!(concat!("keys/stage_", $stage, ".txt"));
            play($stage, keys, CatchMethod::$how, $floors);
        }
    )*};
}

runs! {
    stage_21_up_the_hayloft: 21, Lured, 2.0;
    stage_22_down_the_cellar_stairs: 22, Stomped, 3.0;
    stage_23_through_the_lever_house: 23, Cornered, 2.0;
    stage_24_through_burrow_town: 24, Cornered, 2.0;
    stage_25_up_the_chimney: 25, Lured, 5.0;
    stage_26_cellar_attic_cellar: 26, Lured, 2.0;
    stage_27_over_the_twin_towers: 27, Stomped, 3.0;
    stage_28_on_the_clock_barns_beat: 28, Lured, 2.0;
    stage_29_under_the_hill: 29, Stomped, 3.0;
    stage_30_to_the_roof_of_the_keep: 30, Lured, 4.0;
}

//! Where the pilot has to go in each stage, in order.

use crate::search::Goal;

pub fn of(stage: u32) -> &'static [Goal] {
    match stage {
        21 => &[Goal::Catch(46, 11)],
        22 => &[Goal::Stomp(7, 23)],
        23 => &[
            Goal::Lever(1, 22, 17),
            Goal::Lever(2, 29, 17),
            Goal::Catch(1, 11),
        ],
        24 => &[Goal::Catch(22, 11)],
        25 => &[Goal::Catch(1, 8)],
        26 => &[Goal::Lever(1, 9, 11), Goal::Catch(1, 23)],
        27 => &[Goal::Stomp(23, 29)],
        28 => &[Goal::Catch(54, 11)],
        29 => &[
            Goal::Lever(1, 25, 11),
            Goal::Lever(2, 51, 17),
            Goal::Stomp(49, 23),
        ],
        30 => &[Goal::Lever(2, 20, 29), Goal::Catch(15, 5)],
        _ => &[],
    }
}

//! How early and how late a decision may be taken, and, when that is very little, whether
//! doing the same hop a little differently gives more room.

use crate::actions::{Action, Kind, shifted, shifted_hop};
use crate::judge::{Fail, Goal, play};
use crate::keylog::Held;

/// The furthest a decision is moved, in ticks.
pub const REACH: isize = 12;
/// Coarse step; the edge of the window is then found tick by tick.
const STEP: isize = 4;
/// Windows narrower than this (ticks, 0.25 s) get the alternatives tried.
const TIGHT: isize = 15;

/// The ticks, around the recorded one, in which the decision still works.
#[derive(Clone, Copy)]
pub struct Window {
    pub early: isize,
    pub late: isize,
    /// What went wrong just outside, on each side that has a limit.
    pub before: Option<Fail>,
    pub after: Option<Fail>,
}

impl Window {
    pub fn ticks(&self) -> isize {
        self.late - self.early + 1
    }

    /// The failure to report: a death before a mere miss, the closer side before the other.
    pub fn kill(&self) -> Option<Fail> {
        let near = [(self.late, self.after), (-self.early, self.before)];
        near.into_iter()
            .filter_map(|(room, f)| f.map(|f| (f.cause.is_none(), room, f)))
            .min_by_key(|(miss, room, _)| (*miss, *room))
            .map(|(.., f)| f)
    }
}

/// Walks outward from 0 in one direction until `run` fails or the reach ends.
fn side(sign: isize, run: &dyn Fn(isize) -> Option<Result<(), Fail>>) -> (isize, Option<Fail>) {
    let mut good = 0;
    let mut d = STEP;
    while d <= REACH {
        match run(sign * d) {
            // The key cannot move that far (its own other edge is there): no limit found.
            None => return (REACH * sign, None),
            Some(Ok(())) => good = d,
            Some(Err(mut fail)) => {
                for one in good + 1..d {
                    match run(sign * one) {
                        Some(Ok(())) => good = one,
                        Some(Err(closer)) => {
                            fail = closer;
                            break;
                        }
                        None => break,
                    }
                }
                return (good * sign, Some(fail));
            }
        }
        d += STEP;
    }
    (REACH * sign, None)
}

/// The window of one decision as recorded. `None` when the unchanged run already fails the
/// goal (the judge cannot tell anything then).
pub fn window(stage: u32, keys: &[Held], a: Action, goal: Goal) -> Option<Window> {
    play(stage, keys, goal, 0).ok()?;
    let run = |d: isize| {
        let (changed, late) = shifted(keys, a, d, 0)?;
        Some(play(stage, &changed, goal, late))
    };
    let (early, before) = side(-1, &run);
    let (late, after) = side(1, &run);
    Some(Window {
        early,
        late,
        before,
        after,
    })
}

/// The longest run of working offsets in -16..=16 (step 4), as a width in ticks and its
/// middle.
fn longest(run: &dyn Fn(isize) -> bool) -> (isize, isize) {
    let (mut best, mut mid) = (0, 0);
    let mut start = None;
    for c in (-16..=16).step_by(STEP as usize) {
        if !run(c) {
            start = None;
            continue;
        }
        let from = *start.get_or_insert(c);
        if c - from + 1 > best {
            (best, mid) = (c - from + 1, (c + from) / 2);
        }
    }
    (best, mid)
}

/// A wider way through the same spot, if there is one.
#[derive(Clone, Copy)]
pub struct Other {
    pub ticks: isize,
    pub how: &'static str,
    pub middle: isize,
}

/// Tries other hold lengths, moving the whole hop with its air steering, and going at
/// another moment. Only for tight spots.
pub fn alternatives(
    stage: u32,
    keys: &[Held],
    a: Action,
    goal: Goal,
    have: isize,
) -> Option<Other> {
    if have >= TIGHT {
        return None;
    }
    let mut best: Option<Other> = None;
    let mut consider = |how: &'static str, run: &dyn Fn(isize) -> bool| {
        // Once a way is wide enough the spot is not tight: stop looking.
        if best.is_some_and(|b| b.ticks >= TIGHT) {
            return;
        }
        let (ticks, middle) = longest(run);
        if ticks > best.map_or(have, |b| b.ticks) {
            best = Some(Other { ticks, how, middle });
        }
    };
    let holds: &[(isize, &'static str)] = match a.kind {
        Kind::Move => &[(0, "another moment")],
        _ => &[
            (0, "another moment"),
            (-8, "held shorter"),
            (8, "held longer"),
        ],
    };
    for &(hold, how) in holds {
        consider(how, &|d| {
            shifted(keys, a, d, hold).is_some_and(|(k, late)| play(stage, &k, goal, late).is_ok())
        });
    }
    if a.kind != Kind::Move {
        consider("with the steering moved too", &|d| {
            shifted_hop(keys, a.from, goal.tick.min(keys.len() - 1), d)
                .is_some_and(|k| play(stage, &k, goal, 0).is_ok())
        });
    }
    best
}

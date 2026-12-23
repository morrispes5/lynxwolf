//! What a person does in a run, one decision at a time, and the run with one of those
//! decisions taken early or late.

use crate::keylog::Held;
use crate::sim::Tick;

/// Direction edges closer than this belong to one decision (a stop is a release and a short
/// tap the other way).
const SAME_MOVE: usize = 10;
/// Idle ticks before a decision that make it a "go" from standing still.
const RESTED: usize = 6;
/// A release after this many ticks changes nothing: the wolf is past the top of its jump.
const APEX: usize = 34;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// The whole jump (press and release) moves, so it keeps its height.
    Jump,
    /// Only the release moves: how long the button is held.
    Hold,
    /// Start, stop or turn.
    Move,
}

/// One decision. `keys` says which buttons move, from tick `from` to tick `to`.
#[derive(Clone, Copy)]
pub struct Action {
    pub kind: Kind,
    pub from: usize,
    pub to: usize,
    /// The wolf stood still before it: taken late, everything after is late with it, which
    /// keeps every position and changes only the time (what traps on a clock care about).
    pub rest: bool,
}

fn dirs(k: Held) -> (bool, bool) {
    (k.left, k.right)
}

/// Every decision in the run.
pub fn actions(keys: &[Held], base: &[Tick]) -> Vec<Action> {
    let rested = |at: usize| {
        at >= RESTED
            && (at - RESTED..at).all(|i| {
                let k = keys[i];
                !k.left && !k.right && !k.jump && base[i].floor && base[i].vel.x.abs() < 1.0
            })
    };
    let mut out = Vec::new();
    let mut moves: Vec<usize> = Vec::new();
    let mut was = Held::default();
    for (i, k) in keys.iter().enumerate() {
        if k.jump && !was.jump {
            let up = keys[i..]
                .iter()
                .position(|k| !k.jump)
                .map_or(keys.len(), |n| i + n);
            out.push(Action {
                kind: Kind::Jump,
                from: i,
                to: up,
                rest: rested(i),
            });
            if up - i < APEX {
                out.push(Action {
                    kind: Kind::Hold,
                    from: i,
                    to: up,
                    rest: false,
                });
            }
        }
        if dirs(*k) != dirs(was) {
            moves.push(i);
        }
        was = *k;
    }
    let mut group = 0;
    while group < moves.len() {
        let mut last = group;
        while last + 1 < moves.len() && moves[last + 1] - moves[last] <= SAME_MOVE {
            last += 1;
        }
        let (from, to) = (moves[group], moves[last]);
        out.push(Action {
            kind: Kind::Move,
            from,
            to,
            rest: rested(from),
        });
        group = last + 1;
    }
    out.sort_by_key(|a| (a.from, a.kind == Kind::Hold));
    out
}

/// A button's on/off per tick, with its changes between `from` and `to` moved by `d`.
/// `None` when the move would run into the button's own earlier or later change.
fn slide(track: &[bool], from: usize, to: usize, d: isize) -> Option<Vec<bool>> {
    let edge = |i: usize| track[i] != i.checked_sub(1).is_some_and(|p| track[p]);
    let edges: Vec<usize> = (0..track.len()).filter(|&i| edge(i)).collect();
    let moved: Vec<isize> = edges
        .iter()
        .map(|&e| e as isize + if (from..=to).contains(&e) { d } else { 0 })
        .collect();
    if moved.windows(2).any(|w| w[0] >= w[1]) || moved.first().is_some_and(|&m| m < 0) {
        return None;
    }
    let mut on = false;
    let mut next = 0;
    Some(
        (0..track.len())
            .map(|i| {
                while next < moved.len() && moved[next] == i as isize {
                    on = !on;
                    next += 1;
                }
                on
            })
            .collect(),
    )
}

/// The run with `a` taken `d` ticks late (early when negative). `hold` lengthens or shortens
/// a jump; `whole` takes the air steering of a hop along (`to` is then its landing).
/// Returns the keys and how much later everything after happens.
pub fn shifted(keys: &[Held], a: Action, d: isize, hold: isize) -> Option<(Vec<Held>, isize)> {
    let mut keys = keys.to_vec();
    if hold != 0 {
        let j: Vec<bool> = keys.iter().map(|k| k.jump).collect();
        for (k, v) in keys.iter_mut().zip(slide(&j, a.to, a.to, hold)?) {
            k.jump = v;
        }
    }
    let to = (a.to as isize + hold) as usize;
    if a.rest {
        let at = a.from;
        if d >= 0 {
            let idle = keys[at - 1];
            keys.splice(at..at, std::iter::repeat_n(idle, d as usize));
        } else {
            let cut = at.checked_sub((-d) as usize)?;
            if keys[cut..at].iter().any(|k| k.left || k.right || k.jump) {
                return None;
            }
            keys.drain(cut..at);
        }
        return Some((keys, d));
    }
    if d == 0 {
        return Some((keys, 0));
    }
    // Which tracks move, and between which ticks.
    let tracks: [(bool, usize, usize); 3] = match a.kind {
        Kind::Move => [(true, a.from, a.to), (true, a.from, a.to), (false, 0, 0)],
        Kind::Jump => [(false, 0, 0), (false, 0, 0), (true, a.from, to)],
        Kind::Hold => [(false, 0, 0), (false, 0, 0), (true, to, to)],
    };
    for (n, (on, from, to)) in tracks.into_iter().enumerate() {
        if !on {
            continue;
        }
        let track: Vec<bool> = keys.iter().map(|k| [k.left, k.right, k.jump][n]).collect();
        for (k, v) in keys.iter_mut().zip(slide(&track, from, to, d)?) {
            *[&mut k.left, &mut k.right, &mut k.jump][n] = v;
        }
    }
    Some((keys, 0))
}

/// The jump with every key from its press to its landing moved together by `d`.
pub fn shifted_hop(keys: &[Held], from: usize, land: usize, d: isize) -> Option<Vec<Held>> {
    let mut out = keys.to_vec();
    for n in 0..3 {
        let track: Vec<bool> = keys.iter().map(|k| [k.left, k.right, k.jump][n]).collect();
        for (k, v) in out.iter_mut().zip(slide(&track, from, land, d)?) {
            *[&mut k.left, &mut k.right, &mut k.jump][n] = v;
        }
    }
    Some(out)
}

//! Rolling a day's quests: seeded by the day number, so a day's quests stay the same
//! after a reload, and limited to what the player can do with the stages they have open.

use std::collections::{BTreeMap, BTreeSet};

use super::data::{QUESTS_PER_DAY, Quest, act_of};
use super::kind::{Family, QuestKind};
use crate::settings::WolfSkin;
use crate::sheep::CatchMethod;

/// What the player can do today, as the roll sees it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuestContext {
    /// Stage ids the player may start, in order.
    pub open_stages: Vec<u32>,
    /// Open stages whose secret page is not found yet.
    pub unfound_secrets: Vec<u32>,
    /// Ways to catch the sheep on the open stages, besides cornering a Runner.
    pub catches: BTreeSet<CatchMethod>,
    /// Best clear time per stage, in ms.
    pub best_ms: BTreeMap<u32, u32>,
    /// The best times of runs with a death in them.
    pub beatable_ms: BTreeMap<u32, u32>,
    /// How many of the open stages are cleared.
    pub cleared: u32,
    /// Coins of the open stages not taken yet.
    pub coins_left: u32,
    /// Owned coats with a skill.
    pub coats: BTreeSet<WolfSkin>,
}

/// A small, fast, seedable generator (SplitMix64). Quests need no stronger randomness,
/// and a hand-rolled one keeps a dependency out of the WASM.
#[derive(Clone, Copy, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number in `0..n` (0 when `n` is 0).
    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            return 0;
        }
        (self.next_u64() % n as u64) as usize
    }

    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T> {
        items.get(self.below(items.len()))
    }
}

/// Cleared stages before the quests ask for more than the easy goals.
const CHAIN_AFTER: u32 = 3;
/// How many new coins a quest may ask for.
const COIN_GOALS: [u32; 3] = [3, 5, 8];

/// The seed for `day`. Mixed so neighbouring days do not start alike.
fn seed(day: i64) -> u64 {
    (day as u64).wrapping_mul(0xA24B_AED4_963E_E407) ^ 0x4C59_4E58_574F_4C46
}

/// A speed target from the best clear: 15% slower, rounded up to 5 s, at least 5 s more.
/// Beatable on a good run, not on a lazy one.
pub fn speed_target(best_ms: u32) -> u32 {
    let loose = best_ms
        .saturating_add(best_ms / 100 * 15)
        .max(best_ms + 5_000);
    loose.div_ceil(5_000).saturating_mul(5_000)
}

/// One candidate quest per family the player can do today.
fn candidates(ctx: &QuestContext, rng: &mut Rng) -> Vec<QuestKind> {
    let mut out = Vec::new();
    if ctx.open_stages.is_empty() {
        return out;
    }
    // Clearing: a named stage (often the newest one open, the one to push) or any few.
    let newest = ctx.open_stages.last().copied().unwrap_or(1);
    let acts: BTreeSet<u32> = ctx.open_stages.iter().map(|s| act_of(*s)).collect();
    let acts: Vec<u32> = acts.into_iter().collect();
    // With one act open, "a stage of act I" asks nothing.
    let clear = match rng.below(if acts.len() > 1 { 4 } else { 3 }) {
        0 => QuestKind::ClearStage { stage: newest },
        3 => QuestKind::ClearAct {
            act: rng.pick(&acts).copied().unwrap_or(1),
        },
        1 => QuestKind::ClearStage {
            stage: rng.pick(&ctx.open_stages).copied().unwrap_or(newest),
        },
        _ => QuestKind::ClearAny {
            count: if ctx.open_stages.len() > 3 { 3 } else { 2 },
        },
    };
    out.push(clear);
    // Two in a row is for a player who knows the traps a little.
    out.push(if ctx.cleared >= CHAIN_AFTER && rng.below(2) == 0 {
        QuestKind::Chain { count: 2 }
    } else {
        QuestKind::Flawless
    });
    let timed: Vec<(u32, u32)> = ctx.best_ms.iter().map(|(s, ms)| (*s, *ms)).collect();
    let beatable: Vec<(u32, u32)> = ctx.beatable_ms.iter().map(|(s, ms)| (*s, *ms)).collect();
    if let Some(&(stage, best)) = rng.pick(&timed) {
        let beat = rng.pick(&beatable).copied().filter(|_| rng.below(2) == 0);
        out.push(match beat {
            Some((stage, ms)) => QuestKind::BeatBest { stage, ms },
            None => QuestKind::Speed {
                stage,
                ms: speed_target(best),
            },
        });
    }
    let ways: Vec<CatchMethod> = ctx.catches.iter().copied().collect();
    if let Some(&method) = rng.pick(&ways) {
        out.push(QuestKind::Catch { method });
    }
    if !ctx.unfound_secrets.is_empty() {
        out.push(QuestKind::Secret);
    }
    out.push(QuestKind::Trolled {
        count: [10, 15, 20][rng.below(3)],
    });
    // A new player is asked for the fewest.
    let most = if ctx.cleared >= CHAIN_AFTER { 3 } else { 1 };
    let counts: Vec<u32> = COIN_GOALS
        .into_iter()
        .take(most)
        .filter(|n| *n <= ctx.coins_left)
        .collect();
    if let Some(&count) = rng.pick(&counts) {
        out.push(QuestKind::Coins { count });
    }
    let coats: Vec<WolfSkin> = ctx.coats.iter().copied().collect();
    if let Some(&coat) = rng.pick(&coats) {
        out.push(QuestKind::Coat { coat });
    }
    out
}

/// The quests for `day`: up to [`QUESTS_PER_DAY`], each from a different family.
pub fn roll(day: i64, ctx: &QuestContext) -> Vec<Quest> {
    let mut rng = Rng::new(seed(day));
    let mut pool = candidates(ctx, &mut rng);
    let mut picked: Vec<Quest> = Vec::new();
    let mut families: BTreeSet<Family> = BTreeSet::new();
    while picked.len() < QUESTS_PER_DAY && !pool.is_empty() {
        let kind = pool.swap_remove(rng.below(pool.len()));
        if families.insert(kind.family()) {
            picked.push(Quest::new(kind));
        }
    }
    picked
}

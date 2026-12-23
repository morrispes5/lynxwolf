//! Coins for keeping a streak going: the one table of lengths and pay.

/// (days in a row, coins). After the last one, the same coins come again every
/// [`REPEAT_EVERY`] days.
pub const STREAK_REWARDS: [(u32, u32); 4] = [(3, 15), (7, 30), (14, 60), (30, 100)];
/// Days between two rewards past the last length in the table.
pub const REPEAT_EVERY: u32 = 30;

/// The coins a streak of exactly `days` pays, if it is a length that pays.
pub fn reward_at(days: u32) -> Option<u32> {
    let next = next_reward(days.checked_sub(1)?);
    (next.days == days).then_some(next.coins)
}

/// The reward a streak is heading for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NextReward {
    /// The length the count starts from: the reward before, or 0.
    pub from: u32,
    /// The length that pays.
    pub days: u32,
    pub coins: u32,
}

/// The first reward longer than a streak of `streak` days.
pub fn next_reward(streak: u32) -> NextReward {
    let mut from = 0;
    for (days, coins) in STREAK_REWARDS {
        if streak < days {
            return NextReward { from, days, coins };
        }
        from = days;
    }
    let coins = STREAK_REWARDS[STREAK_REWARDS.len() - 1].1;
    let from = from + (streak - from) / REPEAT_EVERY * REPEAT_EVERY;
    NextReward {
        from,
        days: from.saturating_add(REPEAT_EVERY),
        coins,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lengths_that_pay() {
        let paid: Vec<(u32, u32)> = (0..=121)
            .filter_map(|d| reward_at(d).map(|c| (d, c)))
            .collect();
        assert_eq!(
            paid,
            [
                (3, 15),
                (7, 30),
                (14, 60),
                (30, 100),
                (60, 100),
                (90, 100),
                (120, 100)
            ]
        );
    }

    #[test]
    fn the_next_reward_counts_from_the_one_before() {
        let next = |streak| {
            let n = next_reward(streak);
            (n.from, n.days, n.coins)
        };
        assert_eq!(next(0), (0, 3, 15));
        assert_eq!(next(2), (0, 3, 15));
        assert_eq!(next(3), (3, 7, 30));
        assert_eq!(next(29), (14, 30, 100));
        assert_eq!(next(30), (30, 60, 100));
        assert_eq!(next(61), (60, 90, 100));
        assert_eq!(next(u32::MAX).1, u32::MAX);
    }
}

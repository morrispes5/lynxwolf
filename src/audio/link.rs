//! When the Android app holds the phone's sound hardware and its audio focus: the decisions
//! of `android.rs`, apart from it so that they can be tested on any machine.

use std::time::Duration;

/// The wait before the first new try after the output is gone: a change of route (headphones,
/// a Bluetooth speaker) needs a moment before the new one opens.
pub const SOON: Duration = Duration::from_millis(250);
/// Waits double with each trouble, up to this.
pub const LONGEST: Duration = Duration::from_secs(30);
/// An output that lived this long was a good one: its loss starts the waits afresh. One that
/// dies sooner counts as one more trouble, so that opening can never become a tight loop.
pub const SETTLED: Duration = Duration::from_secs(10);
/// An open output that has asked for no sample for this long is dead, error or not.
pub const STALLED: Duration = Duration::from_secs(2);
/// An output must have played this long for its loss to mean the player's headphones went.
/// One that dies as it opens took nothing away from them.
pub const PLAYED: Duration = Duration::from_secs(1);

/// What to do with the output now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Stay,
    /// Start opening one, and report back with [`Link::opened`] or [`Link::failed`].
    Open,
    /// Let go of the open one.
    Close,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Closed,
    Opening,
    Open {
        since: Duration,
    },
}

/// The state of the output. All times are since the app started.
#[derive(Clone, Copy, Debug, Default)]
pub struct Link {
    phase: Phase,
    troubles: u32,
    not_before: Duration,
}

impl Link {
    /// Call once a frame. `wanted` is false while the player is away.
    pub fn step(&mut self, now: Duration, wanted: bool) -> Step {
        if !wanted {
            // Coming back is a fresh start: no waiting.
            self.troubles = 0;
            self.not_before = Duration::ZERO;
            // One still on its way is closed once it has arrived.
            if matches!(self.phase, Phase::Open { .. }) {
                self.phase = Phase::Closed;
                return Step::Close;
            }
        } else if self.phase == Phase::Closed && now >= self.not_before {
            self.phase = Phase::Opening;
            return Step::Open;
        }
        Step::Stay
    }

    /// The output asked for is here.
    pub fn opened(&mut self, now: Duration) {
        self.phase = Phase::Open { since: now };
    }

    /// The output asked for could not be had.
    pub fn failed(&mut self, now: Duration) {
        self.wait(now);
    }

    /// The open output is gone (its device was taken away).
    pub fn lost(&mut self, now: Duration) {
        if let Phase::Open { since } = self.phase
            && now.saturating_sub(since) >= SETTLED
        {
            self.troubles = 0;
        }
        self.wait(now);
    }

    fn wait(&mut self, now: Duration) {
        self.phase = Phase::Closed;
        let doubled = SOON.saturating_mul(1u32 << self.troubles.min(16));
        self.not_before = now + doubled.min(LONGEST);
        self.troubles = self.troubles.saturating_add(1);
    }
}

/// Watches the count of samples an open output has asked for.
#[derive(Clone, Copy, Debug)]
pub struct Pulse {
    opened: Duration,
    count: usize,
    moved: Duration,
}

impl Pulse {
    /// For an output that opened at `now`.
    pub fn new(now: Duration) -> Self {
        Self {
            opened: now,
            count: 0,
            moved: now,
        }
    }

    /// Call once a frame with the count. True once it has stood still for [`STALLED`].
    pub fn stalled(&mut self, now: Duration, count: usize) -> bool {
        if count != self.count {
            self.count = count;
            self.moved = now;
        }
        now.saturating_sub(self.moved) >= STALLED
    }

    /// Whether losing this output should pause a running stage: it played for [`PLAYED`].
    /// The time it then stood still does not count, or an output that dies at once, again
    /// and again, would pause the game each time.
    pub fn was_playing(&self) -> bool {
        self.moved.saturating_sub(self.opened) >= PLAYED
    }
}

/// Whether the game asks Android for audio focus, which stops the player's own music: only
/// on screen, and only when the game has music of its own to play instead.
pub fn wants_focus(away: bool, music_volume: u8) -> bool {
    !away && music_volume > 0
}

#[cfg(test)]
mod tests {
    use super::*;

    const fn ms(ms: u64) -> Duration {
        Duration::from_millis(ms)
    }

    #[test]
    fn it_opens_at_once_and_closes_when_the_player_leaves() {
        let mut link = Link::default();
        assert_eq!(link.step(ms(0), true), Step::Open);
        assert_eq!(link.step(ms(16), true), Step::Stay, "one at a time");
        link.opened(ms(100));
        assert_eq!(link.step(ms(116), true), Step::Stay);
        assert_eq!(link.step(ms(132), false), Step::Close);
        assert_eq!(link.step(ms(148), false), Step::Stay);
        assert_eq!(link.step(ms(164), true), Step::Open);
    }

    #[test]
    fn one_that_arrives_after_the_player_left_is_closed() {
        let mut link = Link::default();
        link.step(ms(0), true);
        assert_eq!(link.step(ms(16), false), Step::Stay);
        link.opened(ms(100));
        assert_eq!(link.step(ms(116), false), Step::Close);
    }

    #[test]
    fn a_lost_output_is_reopened_soon_then_ever_more_slowly() {
        let mut link = Link::default();
        link.step(ms(0), true);
        link.opened(ms(0));
        let mut now = Duration::from_secs(60);
        link.lost(now);
        let mut waits = Vec::new();
        for _ in 0..10 {
            let lost = now;
            while link.step(now, true) != Step::Open {
                now += ms(50);
            }
            waits.push((now - lost).as_millis());
            link.failed(now);
        }
        assert_eq!(
            waits,
            [250, 500, 1000, 2000, 4000, 8000, 16000, 30000, 30000, 30000]
        );
    }

    #[test]
    fn an_output_that_dies_at_once_does_not_loop() {
        let mut link = Link::default();
        link.step(ms(0), true);
        link.opened(ms(0));
        link.lost(ms(10));
        assert_eq!(link.step(ms(260), true), Step::Open);
        link.opened(ms(300));
        link.lost(ms(310));
        assert_eq!(link.step(ms(560), true), Step::Stay, "longer this time");
        assert_eq!(link.step(ms(810), true), Step::Open);
        // One that lasted starts the waits afresh.
        link.opened(ms(900));
        link.lost(ms(900) + SETTLED);
        assert_eq!(link.step(ms(900) + SETTLED + SOON, true), Step::Open);
    }

    #[test]
    fn coming_back_does_not_wait() {
        let mut link = Link::default();
        link.step(ms(0), true);
        for _ in 0..8 {
            link.failed(ms(0));
        }
        link.step(ms(10), false);
        assert_eq!(link.step(ms(20), true), Step::Open);
    }

    #[test]
    fn a_count_that_stands_still_is_a_dead_output() {
        let mut pulse = Pulse::new(ms(1000));
        assert!(!pulse.stalled(ms(1016), 0), "it may take a moment to start");
        assert!(!pulse.stalled(ms(2999), 0));
        assert!(pulse.stalled(ms(3000), 0), "it never started");

        let mut pulse = Pulse::new(ms(0));
        for frame in 1..600 {
            assert!(!pulse.stalled(ms(frame * 16), frame as usize * 700));
        }
        let last = 599 * 16;
        assert!(!pulse.stalled(ms(last + 1999), 599 * 700));
        assert!(pulse.stalled(ms(last + 2000), 599 * 700));
    }

    #[test]
    fn only_an_output_that_played_pauses_the_game_when_it_goes() {
        let mut pulse = Pulse::new(ms(0));
        assert!(pulse.stalled(ms(5000), 0));
        assert!(!pulse.was_playing(), "it never made a sound");

        let mut pulse = Pulse::new(ms(0));
        pulse.stalled(ms(32), 700);
        assert!(pulse.stalled(ms(2032), 700));
        assert!(!pulse.was_playing(), "it died as it opened");

        pulse.stalled(PLAYED + ms(2032), 1400);
        assert!(pulse.was_playing());
    }

    #[test]
    fn focus_is_held_only_on_screen_with_music_on() {
        assert!(wants_focus(false, 1));
        assert!(!wants_focus(false, 0), "their own music may play");
        assert!(!wants_focus(true, 10));
    }
}

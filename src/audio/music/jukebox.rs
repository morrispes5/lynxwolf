//! Which song is on, and which are rendered. The players (`web.rs`, `android.rs`) ask it
//! once a frame and only have to load, fade and drop what it says.

use std::sync::Arc;

use super::render::Renderer;
use super::song;
use super::voices::Bank;
use crate::level::data::Music;

/// Songs kept rendered: the one that is on and the last ones before it. A song is about
/// 5 to 8 MB of samples, too much to keep all twelve on a phone.
pub const KEEP: usize = 3;

/// What changed this frame.
#[derive(Debug, Default)]
pub struct Change {
    /// A finished song to load and loop.
    pub load: Option<(Music, Vec<f32>)>,
    /// A song to forget.
    pub drop: Option<Music>,
}

#[derive(Debug, Default)]
pub struct Jukebox {
    bank: Arc<Bank>,
    job: Option<(Music, Renderer)>,
    /// Rendered songs, the latest used last.
    ready: Vec<Music>,
    /// Songs that failed to render (a mistake in the notes, which the tests catch): not
    /// tried again.
    broken: Vec<Music>,
}

impl Jukebox {
    /// Works toward `wanted` being ready. Call it once a frame.
    pub fn step(&mut self, wanted: Music) -> Change {
        let mut change = Change::default();
        if let Some(at) = self.ready.iter().position(|m| *m == wanted) {
            let music = self.ready.remove(at);
            self.ready.push(music);
            self.job = None;
            return change;
        }
        if self.broken.contains(&wanted) {
            return change;
        }
        // A song asked for while another is being made goes first.
        if self.job.as_ref().is_none_or(|(music, _)| *music != wanted) {
            match Renderer::new(song(wanted), self.bank.clone()) {
                Ok(renderer) => self.job = Some((wanted, renderer)),
                Err(err) => {
                    bevy::log::warn!("song {wanted:?}: {err}");
                    self.broken.push(wanted);
                    self.job = None;
                    return change;
                }
            }
        }
        if let Some((_, renderer)) = &mut self.job
            && let Some(samples) = renderer.step()
        {
            self.job = None;
            self.ready.push(wanted);
            change.load = Some((wanted, samples));
            if self.ready.len() > KEEP {
                change.drop = Some(self.ready.remove(0));
            }
        }
        change
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Frames until `music` is loaded, and what was dropped then.
    fn wait_for(jukebox: &mut Jukebox, music: Music) -> (usize, Option<Music>) {
        for frame in 0..200 {
            let change = jukebox.step(music);
            if let Some((loaded, samples)) = change.load {
                assert_eq!(loaded, music);
                assert!(!samples.is_empty());
                return (frame, change.drop);
            }
        }
        panic!("{music:?} was never ready");
    }

    #[test]
    fn a_song_is_made_over_many_frames_and_then_kept() {
        let mut jukebox = Jukebox::default();
        let (frames, dropped) = wait_for(&mut jukebox, Music::Frost);
        assert!(frames > 10, "one bar a frame, not all at once");
        assert_eq!(dropped, None);
        let again = jukebox.step(Music::Frost);
        assert!(again.load.is_none() && again.drop.is_none());
    }

    #[test]
    fn the_song_not_heard_for_longest_goes_first() {
        let mut jukebox = Jukebox::default();
        for music in [Music::Frost, Music::Hollow, Music::Den] {
            assert_eq!(wait_for(&mut jukebox, music).1, None);
        }
        // Frost is heard again, so Hollow is now the oldest.
        jukebox.step(Music::Frost);
        assert_eq!(wait_for(&mut jukebox, Music::Mire).1, Some(Music::Hollow));
    }

    #[test]
    fn a_change_of_mind_starts_the_new_song_at_once() {
        let mut jukebox = Jukebox::default();
        for _ in 0..5 {
            jukebox.step(Music::Hunt);
        }
        let (frames, _) = wait_for(&mut jukebox, Music::Frost);
        assert!(frames < 40);
    }
}

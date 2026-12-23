//! The open AAudio output (rodio over cpal). Opening and closing run on threads of their own,
//! so a frame never waits for the phone.

use std::thread::{self, JoinHandle};
use std::time::Duration;

use bevy::log::{info, warn};

use super::stream::Stream;
use crate::audio::link::{Link, Pulse, Step};
use crate::audio::voice::Voice;

/// What [`Output::drive`] saw in this frame.
#[derive(Default)]
pub(super) struct Driven {
    /// A new stream has just opened, with none of the game's sounds on it yet.
    pub(super) fresh: bool,
    /// A stream that was playing is gone.
    pub(super) lost: bool,
}

/// The output, open or not.
#[derive(Default)]
pub(super) struct Output {
    link: Link,
    open: Option<(Stream, Pulse)>,
    opening: Option<JoinHandle<Result<Stream, String>>>,
    /// Set after a failed open was logged, until one succeeds.
    complained: bool,
}

impl Output {
    /// Call once a frame.
    pub(super) fn drive(&mut self, now: Duration, wanted: bool) -> Driven {
        let mut seen = Driven::default();
        if let Some(thread) = self.opening.take_if(|t| t.is_finished()) {
            match thread.join() {
                Ok(Ok(stream)) => {
                    self.open = Some((stream, Pulse::new(now)));
                    self.link.opened(now);
                    self.complained = false;
                    seen.fresh = true;
                }
                Ok(Err(err)) => self.fail(now, &err),
                Err(_) => self.fail(now, "the opening thread failed"),
            }
        }
        // Some phones end a stream without saying so: it just stops asking for samples.
        let gone = self.open.as_mut().and_then(|(stream, pulse)| {
            let silent = pulse.stalled(now, stream.beats());
            (silent || stream.is_gone()).then(|| pulse.was_playing())
        });
        if let Some(was_playing) = gone {
            info!("the audio output is gone, opening another");
            self.close();
            self.link.lost(now);
            seen.fresh = false;
            seen.lost = was_playing;
        }
        match self.link.step(now, wanted) {
            Step::Stay => {}
            Step::Open => self.start(now),
            Step::Close => {
                self.close();
                seen.fresh = false;
            }
        }
        seen
    }

    /// Plays `voice`, or drops it when there is no output now.
    pub(super) fn add(&self, voice: Voice) {
        if let Some((stream, _)) = &self.open {
            stream.add(voice);
        }
    }

    fn start(&mut self, now: Duration) {
        match thread::Builder::new()
            .name("audio".to_owned())
            .spawn(Stream::open)
        {
            Ok(thread) => self.opening = Some(thread),
            Err(err) => self.fail(now, &err.to_string()),
        }
    }

    fn fail(&mut self, now: Duration, err: &str) {
        if !self.complained {
            warn!("no audio output, will try again: {err}");
            self.complained = true;
        }
        self.link.failed(now);
    }

    fn close(&mut self) {
        if let Some((stream, _)) = self.open.take() {
            // A spawn that fails drops the stream here, which closes it all the same.
            let _ = thread::Builder::new()
                .name("audio-close".to_owned())
                .spawn(move || drop(stream));
        }
    }
}

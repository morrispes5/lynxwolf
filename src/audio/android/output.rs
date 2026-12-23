//! The open AAudio output (rodio over cpal). Opening and closing run on threads of their own,
//! so a frame never waits for the phone.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use bevy::log::{info, warn};
use rodio::cpal::StreamError;
use rodio::{ChannelCount, DeviceSinkBuilder, MixerDeviceSink, SampleRate, Source};

use crate::audio::link::{Link, Pulse, Step};
use crate::audio::synth::SAMPLE_RATE;
use crate::audio::voice::{Heartbeat, Voice};

/// An open stream, and the flag its error callback raises.
struct Stream {
    sink: MixerDeviceSink,
    /// The stream must not be closed from its own callback, so the callback only says so.
    gone: Arc<AtomicBool>,
    /// Counted up by the stream as it plays ([`Heartbeat`]).
    beats: Arc<AtomicUsize>,
    pulse: Pulse,
}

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
    open: Option<Stream>,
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
                Ok(Ok(mut stream)) => {
                    // Measured from the frame that first sees it, not from the thread.
                    stream.pulse = Pulse::new(now);
                    self.open = Some(stream);
                    self.link.opened(now);
                    self.complained = false;
                    seen.fresh = true;
                }
                Ok(Err(err)) => self.fail(now, &err),
                Err(_) => self.fail(now, "the opening thread failed"),
            }
        }
        // Some phones end a stream without saying so: it just stops asking for samples.
        let gone = self.open.as_mut().and_then(|s| {
            let silent = s.pulse.stalled(now, s.beats.load(Ordering::Relaxed));
            (silent || s.gone.load(Ordering::Relaxed)).then(|| s.pulse.was_playing(now))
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
        if let Some(stream) = &self.open {
            stream.sink.mixer().add(Mono(voice));
        }
    }

    fn start(&mut self, now: Duration) {
        match thread::Builder::new().name("audio".to_owned()).spawn(open) {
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
        if let Some(stream) = self.open.take() {
            // A spawn that fails drops the stream here, which closes it all the same.
            let _ = thread::Builder::new()
                .name("audio-close".to_owned())
                .spawn(move || drop(stream));
        }
    }
}

fn open() -> Result<Stream, String> {
    let gone = Arc::new(AtomicBool::new(false));
    let flag = gone.clone();
    let mut sink = DeviceSinkBuilder::from_default_device()
        .and_then(|builder| {
            builder
                .with_error_callback(move |err| {
                    // Everything else AAudio reports here ends the stream.
                    if err != StreamError::BufferUnderrun {
                        flag.store(true, Ordering::Relaxed);
                    }
                })
                .open_sink_or_fallback()
        })
        .map_err(|e| e.to_string())?;
    sink.log_on_drop(false);
    let beats = Arc::new(AtomicUsize::new(0));
    sink.mixer().add(Mono(Heartbeat(beats.clone())));
    Ok(Stream {
        sink,
        gone,
        beats,
        pulse: Pulse::new(Duration::ZERO),
    })
}

/// Mono samples at [`SAMPLE_RATE`] as rodio wants them: a [`Voice`] or the [`Heartbeat`].
struct Mono<I>(I);

impl<I: Iterator<Item = f32>> Iterator for Mono<I> {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        self.0.next()
    }
}

impl<I: Iterator<Item = f32>> Source for Mono<I> {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        ChannelCount::MIN
    }

    fn sample_rate(&self) -> SampleRate {
        SampleRate::MIN.saturating_add(SAMPLE_RATE - 1)
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

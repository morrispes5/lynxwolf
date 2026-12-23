//! The open AAudio output (rodio over cpal). Opening and closing run on threads of their own,
//! so a frame never waits for the phone.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use bevy::log::{info, warn};
use rodio::cpal::StreamError;
use rodio::{ChannelCount, DeviceSinkBuilder, MixerDeviceSink, SampleRate, Source};

use crate::audio::link::{Link, Step};
use crate::audio::synth::SAMPLE_RATE;
use crate::audio::voice::Voice;

/// An open stream, and the flag its error callback raises.
struct Stream {
    sink: MixerDeviceSink,
    /// The stream must not be closed from its own callback, so the callback only says so.
    gone: Arc<AtomicBool>,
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
    /// Call once a frame. True when a new stream has just opened, with nothing on it yet.
    pub(super) fn drive(&mut self, now: Duration, wanted: bool) -> bool {
        let mut fresh = false;
        if let Some(thread) = self.opening.take_if(|t| t.is_finished()) {
            match thread.join() {
                Ok(Ok(stream)) => {
                    self.open = Some(stream);
                    self.link.opened(now);
                    self.complained = false;
                    fresh = true;
                }
                Ok(Err(err)) => self.fail(now, &err),
                Err(_) => self.fail(now, "the opening thread failed"),
            }
        }
        let gone = self
            .open
            .as_ref()
            .is_some_and(|s| s.gone.load(Ordering::Relaxed));
        if gone {
            info!("the audio output is gone, opening another");
            self.close();
            self.link.lost(now);
            fresh = false;
        }
        match self.link.step(now, wanted) {
            Step::Stay => {}
            Step::Open => self.start(now),
            Step::Close => {
                self.close();
                fresh = false;
            }
        }
        fresh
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
    Ok(Stream { sink, gone })
}

/// A [`Voice`] as rodio wants it.
struct Mono(Voice);

impl Iterator for Mono {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        self.0.next()
    }
}

impl Source for Mono {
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

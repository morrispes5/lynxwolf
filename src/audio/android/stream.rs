//! One AAudio stream with a mixer on it: how it is opened and, above all, how it is closed.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

use rodio::cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use rodio::cpal::{self, BufferSize, FromSample, SizedSample, StreamConfig, StreamError};
use rodio::mixer::{Mixer, mixer};
use rodio::{ChannelCount, SampleRate, Source};

use crate::audio::synth::SAMPLE_RATE;
use crate::audio::voice::{Heartbeat, Voice};

/// What every phone's shared output takes; Android brings it to the speaker's own rate.
const RATE: u32 = 44_100;
const CHANNELS: u16 = 2;
/// Frames asked for at a time, about 46 ms: what rodio picks at this rate.
const FRAMES: u32 = 2048;
/// How long a paused stream needs until it is surely quiet: more than one callback.
const QUIET: Duration = Duration::from_millis(60);

/// An open stream, and the flag its error callback raises.
pub(super) struct Stream {
    stream: cpal::Stream,
    mixer: Mixer,
    /// The stream must not be closed from its own callback, so the callback only says so.
    gone: Arc<AtomicBool>,
    /// Counted up by the stream as it plays ([`Heartbeat`]).
    beats: Arc<AtomicUsize>,
}

impl Stream {
    /// Opens the phone's current output and starts it. May take a moment.
    pub(super) fn open() -> Result<Self, String> {
        // Floating point is right from Android 8 on; whole numbers are the older way.
        Self::open_as::<f32>().or_else(|_| Self::open_as::<i16>())
    }

    fn open_as<S: SizedSample + FromSample<f32>>() -> Result<Self, String> {
        let device = cpal::default_host()
            .default_output_device()
            .ok_or("no output device")?;
        let config = StreamConfig {
            channels: CHANNELS,
            sample_rate: RATE,
            buffer_size: BufferSize::Fixed(FRAMES),
        };
        let (mixer, mut samples) = mixer(
            ChannelCount::MIN.saturating_add(CHANNELS - 1),
            SampleRate::MIN.saturating_add(RATE - 1),
        );
        // Added before the stream starts: a mixer with nothing on it ends.
        let beats = Arc::new(AtomicUsize::new(0));
        mixer.add(Mono(Heartbeat(beats.clone())));
        let gone = Arc::new(AtomicBool::new(false));
        let flag = gone.clone();
        let stream = device
            .build_output_stream(
                &config,
                move |out: &mut [S], _| {
                    for sample in out {
                        *sample = S::from_sample(samples.next().unwrap_or(0.0));
                    }
                },
                move |err| {
                    // Everything else AAudio reports here ends the stream.
                    if err != StreamError::BufferUnderrun {
                        flag.store(true, Ordering::Relaxed);
                    }
                },
                None,
            )
            .map_err(|e| e.to_string())?;
        stream.play().map_err(|e| e.to_string())?;
        Ok(Self {
            stream,
            mixer,
            gone,
            beats,
        })
    }

    pub(super) fn add(&self, voice: Voice) {
        self.mixer.add(Mono(voice));
    }

    /// Whether the phone has said that this output is no more.
    pub(super) fn is_gone(&self) -> bool {
        self.gone.load(Ordering::Relaxed)
    }

    /// Samples asked for so far.
    pub(super) fn beats(&self) -> usize {
        self.beats.load(Ordering::Relaxed)
    }
}

impl Drop for Stream {
    // Closing a stream that still plays can crash a phone before Android 11: it may ask for
    // samples once more after the memory behind it is gone. Paused first, it is quiet.
    fn drop(&mut self) {
        // One that is gone already cannot be paused, and has nothing left to say.
        if self.stream.pause().is_ok() {
            thread::sleep(QUIET);
        }
    }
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

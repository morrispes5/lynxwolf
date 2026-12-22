//! WebAudio playback for the browser build.

use bevy::prelude::*;
use web_sys::js_sys::Reflect;
use web_sys::wasm_bindgen::JsValue;
use web_sys::{
    AudioBuffer, AudioBufferSourceNode, AudioContext, AudioContextState, AudioScheduledSourceNode,
    GainNode,
};

use super::Cue;
use super::synth::{SAMPLE_RATE, render, voice};
use crate::level::data::Music;

/// The browser's audio context, one master volume, and every cue rendered into a buffer.
/// WebAudio objects are not `Send`, so this is a non-send resource.
pub struct WebAudio {
    ctx: AudioContext,
    master: GainNode,
    /// The songs that are loaded. They all loop all the time; switching fades one in and
    /// the others out, so going back to a song never restarts it.
    music: Vec<LoadedSong>,
    /// Indexed by `Cue as usize` (the order of [`Cue::ALL`]).
    buffers: Vec<AudioBuffer>,
}

/// A looping song and its own volume.
struct LoadedSong {
    music: Music,
    gain: GainNode,
    source: AudioBufferSourceNode,
}

/// Creates the audio context and renders every cue. Without audio (an old browser, or a
/// policy that blocks it) the game runs silent.
pub fn setup(world: &mut World) {
    match WebAudio::new() {
        Ok(audio) => world.insert_non_send(audio),
        Err(err) => warn!("no audio: {err:?}"),
    }
}

impl WebAudio {
    fn new() -> Result<Self, JsValue> {
        let ctx = AudioContext::new()?;
        let master = ctx.create_gain()?;
        master.connect_with_audio_node(&ctx.destination())?;
        let mut buffers = Vec::with_capacity(Cue::ALL.len());
        for cue in Cue::ALL {
            let samples = render(&voice(cue));
            let buffer = ctx.create_buffer(1, samples.len() as u32, SAMPLE_RATE as f32)?;
            buffer.copy_to_channel(&samples, 0)?;
            buffers.push(buffer);
        }
        // index.html resumes this context from inside the first key or pointer handler,
        // which is when browsers allow sound to start.
        if let Some(window) = web_sys::window() {
            Reflect::set(&window, &JsValue::from_str("lynxwolfAudio"), &ctx)?;
        }
        Ok(Self {
            ctx,
            master,
            music: Vec::new(),
            buffers,
        })
    }

    /// Fades `music` to `gain` (0.0 to 1.0) and the other songs out.
    pub fn set_music(&self, music: Music, gain: f32) {
        let now = self.ctx.current_time();
        for song in &self.music {
            let target = if song.music == music { gain } else { 0.0 };
            // About a second to settle: a crossfade, not a cut.
            if let Err(err) = song.gain.gain().set_target_at_time(target, now, FADE_S) {
                warn!("music fade: {err:?}");
                song.gain.gain().set_value(target);
            }
        }
    }

    /// Starts a rendered song looping, silent until [`WebAudio::set_music`]. The context
    /// starts suspended, so nothing is heard before the first key or click resumes it.
    pub fn load_music(&mut self, music: Music, samples: &[f32]) {
        match self.start_music(music, samples) {
            Ok(song) => self.music.push(song),
            Err(err) => warn!("song {music:?}: {err:?}"),
        }
    }

    fn start_music(&self, music: Music, samples: &[f32]) -> Result<LoadedSong, JsValue> {
        let gain = self.ctx.create_gain()?;
        gain.gain().set_value(0.0);
        gain.connect_with_audio_node(&self.ctx.destination())?;
        let buffer = self
            .ctx
            .create_buffer(1, samples.len() as u32, SAMPLE_RATE as f32)?;
        buffer.copy_to_channel(samples, 0)?;
        let source = self.ctx.create_buffer_source()?;
        source.set_buffer(Some(&buffer));
        source.set_loop(true);
        source.connect_with_audio_node(&gain)?;
        source.start()?;
        Ok(LoadedSong {
            music,
            gain,
            source,
        })
    }

    /// Stops a song and lets go of its samples.
    pub fn drop_music(&mut self, music: Music) {
        self.music.retain(|song| {
            if song.music != music {
                return true;
            }
            let node: &AudioScheduledSourceNode = &song.source;
            if let Err(err) = node.stop() {
                warn!("song {music:?} would not stop: {err:?}");
            }
            song.source.set_buffer(None);
            let _ = song.gain.disconnect();
            false
        });
    }

    /// Plays `cue` at `gain` (0.0 to 1.0).
    pub fn play(&self, cue: Cue, gain: f32) {
        if gain <= 0.0 {
            return;
        }
        if self.ctx.state() == AudioContextState::Suspended {
            // Harmless if the browser still says no; index.html retries on the next input.
            let _ = self.ctx.resume();
        }
        self.master.gain().set_value(gain);
        let Some(buffer) = self.buffers.get(cue as usize) else {
            return;
        };
        let start = || -> Result<(), JsValue> {
            let source = self.ctx.create_buffer_source()?;
            source.set_buffer(Some(buffer));
            source.connect_with_audio_node(&self.master)?;
            source.start()
        };
        if let Err(err) = start() {
            warn!("sfx {cue:?}: {err:?}");
        }
    }
}

/// Time constant of the crossfade between songs, in seconds.
const FADE_S: f64 = 0.3;

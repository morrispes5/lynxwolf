//! WebAudio playback for the browser build.

use bevy::prelude::*;
use web_sys::js_sys::Reflect;
use web_sys::wasm_bindgen::JsValue;
use web_sys::{AudioBuffer, AudioContext, AudioContextState, GainNode};

use super::Cue;
use super::synth::{SAMPLE_RATE, render, voice};

/// The browser's audio context, one master volume, and every cue rendered into a buffer.
/// WebAudio objects are not `Send`, so this is a non-send resource.
pub struct WebAudio {
    ctx: AudioContext,
    master: GainNode,
    /// Indexed by `Cue as usize` (the order of [`Cue::ALL`]).
    buffers: Vec<AudioBuffer>,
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
            buffers,
        })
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

/// Keeps the separately loaded title/level music at the same user volume setting.
pub fn set_music_gain(gain: f32) {
    let Some(window) = web_sys::window() else {
        return;
    };
    let Ok(music) = Reflect::get(&window, &JsValue::from_str("lynxwolfMusic")) else {
        return;
    };
    let _ = Reflect::set(
        &music,
        &JsValue::from_str("volume"),
        &JsValue::from_f64((gain.clamp(0.0, 1.0) * 0.22) as f64),
    );
}

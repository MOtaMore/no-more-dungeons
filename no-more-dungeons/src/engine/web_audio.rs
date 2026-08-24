use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;

use wasm_bindgen::JsValue;
use web_sys::{AudioBuffer, AudioBufferSourceNode, AudioContext, GainNode};

use super::audio::synth::*;
use super::audio::{CreatureSfx, MenuTheme, ZoneTheme};

pub type SharedVolume = Arc<AtomicU8>;

/// Web Audio API–based audio engine.
///
/// Pre-renders procedural audio into AudioBuffers and plays them
/// through the Web Audio API. Matches the native AudioEngine API.
pub struct AudioEngine {
    ctx: AudioContext,
    music_gain: GainNode,
    sfx_gain: GainNode,
    music_source: Option<AudioBufferSourceNode>,
    music_playing: Option<u8>, // 0 = menu, 1..=N = zone id
    music_volume: SharedVolume,
    sfx_volume: u8,
    ambient_volume: u8,
}

impl AudioEngine {
    pub fn new() -> Option<Self> {
        let ctx = AudioContext::new().ok()?;
        let music_gain = GainNode::new(&ctx).ok()?;
        music_gain.connect_with_audio_node(&ctx.destination()).ok()?;
        music_gain.gain().set_value(0.8);

        let sfx_gain = GainNode::new(&ctx).ok()?;
        sfx_gain.connect_with_audio_node(&ctx.destination()).ok()?;
        sfx_gain.gain().set_value(0.8);

        Some(Self {
            ctx,
            music_gain,
            sfx_gain,
            music_source: None,
            music_playing: None,
            music_volume: Arc::new(AtomicU8::new(80)),
            sfx_volume: 80,
            ambient_volume: 60,
        })
    }

    /// Resume the AudioContext after a user gesture. Browsers create audio
    /// contexts in a `suspended` state until a user interaction occurs; call
    /// this from a click/keydown handler or all audio stays silent.
    pub fn resume(&self) {
        let _ = self.ctx.resume();
    }

    pub fn play_menu_theme(&mut self) {
        if self.music_playing == Some(0) {
            return;
        }
        self.stop_music();
        let source = MenuTheme::new();
        self.play_looping_source(source);
        self.music_playing = Some(0);
    }

    pub fn play_zone_music(&mut self, zone: u8) {
        if self.music_playing == Some(zone + 1) {
            return;
        }
        self.stop_music();
        let source = ZoneTheme::new(zone);
        self.play_looping_source(source);
        self.music_playing = Some(zone + 1);
    }

    pub fn play_creature_sfx(&mut self, creature_id: u8) {
        if self.sfx_volume == 0 {
            return;
        }
        let source = CreatureSfx::new(creature_id);
        let samples: Vec<f32> = source.collect();
        if let Ok(buf) = self.make_stereo_buffer(&samples) {
            let _ = self.play_buffer(&buf, &self.sfx_gain, false);
        }
    }

    pub fn stop_music(&mut self) {
        if let Some(src) = self.music_source.take() {
            let _ = src.stop();
        }
        self.music_playing = None;
    }

    pub fn set_music_volume(&mut self, vol: u8) {
        let v = vol.min(100);
        self.music_volume.store(v, Ordering::Relaxed);
        self.music_gain.gain().set_value(v as f32 / 100.0);
    }

    pub fn set_sfx_volume(&mut self, vol: u8) {
        self.sfx_volume = vol.min(100);
        self.sfx_gain.gain().set_value(self.sfx_volume as f32 / 100.0);
    }

    pub fn set_ambient_volume(&mut self, vol: u8) {
        self.ambient_volume = vol.min(100);
    }

    // ── Internal ──

    /// Pre-render a stereo iterator source and loop it.
    fn play_looping_source(&mut self, source: impl Iterator<Item = f32>) {
        // Render a chunk of audio (enough for one loop cycle).
        // We take at most ~3 minutes of audio (44100 * 180 * 2 channels).
        let max_samples = SAMPLE_RATE as usize * 180 * 2;
        let samples: Vec<f32> = source.take(max_samples).collect();
        if let Ok(buf) = self.make_stereo_buffer(&samples) {
            if let Ok(src) = self.play_buffer(&buf, &self.music_gain, true) {
                self.music_source = Some(src);
            }
        }
    }

    /// Create a stereo AudioBuffer from interleaved L/R f32 samples.
    fn make_stereo_buffer(&self, interleaved: &[f32]) -> Result<AudioBuffer, JsValue> {
        let frame_count = interleaved.len() / 2;
        if frame_count == 0 {
            return Err(JsValue::from_str("empty buffer"));
        }
        let buf = self.ctx.create_buffer(2, frame_count as u32, SAMPLE_RATE as f32)?;
        let mut left = vec![0f32; frame_count];
        let mut right = vec![0f32; frame_count];
        for (i, chunk) in interleaved.chunks(2).enumerate() {
            left[i] = chunk[0];
            if chunk.len() > 1 {
                right[i] = chunk[1];
            }
        }
        buf.copy_to_channel(&left, 0)?;
        buf.copy_to_channel(&right, 1)?;
        Ok(buf)
    }

    /// Play an AudioBuffer through a gain node.
    fn play_buffer(
        &self,
        buf: &AudioBuffer,
        gain: &GainNode,
        looping: bool,
    ) -> Result<AudioBufferSourceNode, JsValue> {
        let src = self.ctx.create_buffer_source()?;
        src.set_buffer(Some(buf));
        src.set_loop(looping);
        src.connect_with_audio_node(gain)?;
        src.start()?;
        Ok(src)
    }
}

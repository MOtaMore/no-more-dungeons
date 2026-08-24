/// Audio engine: procedural music synthesis in 32-bit float PCM.
///
/// Provides a background music player that streams synthesized audio
/// through `rodio`. The menu theme is composed procedurally — no
/// external audio files needed.

mod music;
pub(crate) mod synth;

pub use music::MenuTheme;
pub use music::ZoneTheme;
pub use music::CreatureSfx;

#[cfg(not(target_arch = "wasm32"))]
use rodio::{OutputStream, OutputStreamHandle, Sink};
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::Arc;

/// Shared volume that can be adjusted from any thread.
pub type SharedVolume = Arc<AtomicU8>;

/// Top-level audio manager. Owns the output stream and active sinks.
#[cfg(not(target_arch = "wasm32"))]
pub struct AudioEngine {
    // Keep the stream alive for the lifetime of the engine.
    _stream: OutputStream,
    handle: OutputStreamHandle,
    music_sink: Option<Sink>,
    music_volume: SharedVolume,
    sfx_sink: Option<Sink>,
    sfx_volume: u8,
    ambient_sink: Option<Sink>,
    ambient_volume: u8,
}

#[cfg(not(target_arch = "wasm32"))]
impl AudioEngine {
    /// Create a new audio engine. Returns `None` if no audio device is
    /// available (the game should still run without sound).
    pub fn new() -> Option<Self> {
        let (stream, handle) = OutputStream::try_default().ok()?;
        Some(Self {
            _stream: stream,
            handle,
            music_sink: None,
            music_volume: Arc::new(AtomicU8::new(80)),
            sfx_sink: None,
            sfx_volume: 80,
            ambient_sink: None,
            ambient_volume: 60,
        })
    }

    /// Start playing the procedural menu theme on loop.
    pub fn play_menu_theme(&mut self) {
        // Stop any current music.
        self.stop_music();

        if let Ok(sink) = Sink::try_new(&self.handle) {
            let vol = self.music_volume.load(Ordering::Relaxed) as f32 / 100.0;
            sink.set_volume(vol);
            let source = MenuTheme::new();
            sink.append(source);
            self.music_sink = Some(sink);
        }
    }

    /// Start playing zone-specific dungeon music.
    pub fn play_zone_music(&mut self, zone: u8) {
        self.stop_music();

        if let Ok(sink) = Sink::try_new(&self.handle) {
            let vol = self.music_volume.load(Ordering::Relaxed) as f32 / 100.0;
            sink.set_volume(vol);
            let source = ZoneTheme::new(zone);
            sink.append(source);
            self.music_sink = Some(sink);
        }
    }

    /// Play a one-shot creature sound effect.
    pub fn play_creature_sfx(&mut self, creature_id: u8) {
        if self.sfx_volume == 0 { return; }

        if let Ok(sink) = Sink::try_new(&self.handle) {
            sink.set_volume(self.sfx_volume as f32 / 100.0);
            let source = CreatureSfx::new(creature_id);
            sink.append(source);
            // Replace the previous SFX sink (lets the old one finish naturally
            // if rodio keeps it alive, but we only track the latest).
            self.sfx_sink = Some(sink);
        }
    }

    /// Stop the current music track.
    pub fn stop_music(&mut self) {
        if let Some(sink) = self.music_sink.take() {
            sink.stop();
        }
    }

    /// Update the music volume (0–100).
    pub fn set_music_volume(&mut self, vol: u8) {
        let v = vol.min(100);
        self.music_volume.store(v, Ordering::Relaxed);
        if let Some(ref sink) = self.music_sink {
            sink.set_volume(v as f32 / 100.0);
        }
    }

    /// Update the SFX volume (0–100).
    pub fn set_sfx_volume(&mut self, vol: u8) {
        self.sfx_volume = vol.min(100);
        if let Some(ref sink) = self.sfx_sink {
            sink.set_volume(self.sfx_volume as f32 / 100.0);
        }
    }

    /// Update the ambient volume (0–100).
    pub fn set_ambient_volume(&mut self, vol: u8) {
        self.ambient_volume = vol.min(100);
        if let Some(ref sink) = self.ambient_sink {
            sink.set_volume(self.ambient_volume as f32 / 100.0);
        }
    }
}

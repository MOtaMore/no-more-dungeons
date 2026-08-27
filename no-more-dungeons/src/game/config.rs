use super::i18n::Language;
use serde::{Serialize, Deserialize};
#[cfg(not(target_arch = "wasm32"))]
use std::fs;
#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;

/// Persistent game configuration. Saved/loaded between sessions.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Config {
    // ── Graphics ──
    pub crt_enabled: bool,
    /// CRT type: 0 = Classic, 1 = Flat, 2 = Curved.
    #[serde(default = "default_crt_type")]
    pub crt_type: u8,
    /// Corner vignette strength (0..=100). 0 = no darkening, 100 = heavy.
    #[serde(default = "default_crt_vignette")]
    pub crt_vignette: u8,
    /// Scanline/effect intensity (0..=100). 0 = subtle, 100 = very pronounced.
    #[serde(default = "default_crt_intensity")]
    pub crt_intensity: u8,
    /// Corner curvature / barrel distortion strength (0..=100). 0 = flat edges, 100 = very curved.
    #[serde(default = "default_crt_curvature")]
    pub crt_curvature: u8,

    // ── Sound ──
    /// Volume levels (0..=100).
    pub music_volume: u8,
    pub sfx_volume: u8,
    pub ambient_volume: u8,

    // ── Language ──
    #[serde(default)]
    pub language: Language,

    // ── Textures ──
    /// Folder name of the active texture pack under `texturepacks/`, or
    /// `None` for the built-in ASCII look.
    #[serde(default)]
    pub texture_pack: Option<String>,
}

fn default_crt_type() -> u8 { 0 }
fn default_crt_vignette() -> u8 { 50 }
fn default_crt_intensity() -> u8 { 50 }
fn default_crt_curvature() -> u8 { 50 }

impl Default for Config {
    fn default() -> Self {
        Self {
            crt_enabled: false,
            crt_type: 0,
            crt_vignette: 50,
            crt_intensity: 50,
            crt_curvature: 50,
            music_volume: 80,
            sfx_volume: 80,
            ambient_volume: 60,
            language: Language::En,
            texture_pack: None,
        }
    }
}

impl Config {
    /// Clamp a volume value into the valid 0..=100 range.
    fn clamp_vol(v: u8) -> u8 {
        v.min(100)
    }

    pub fn set_music_volume(&mut self, v: u8) {
        self.music_volume = Self::clamp_vol(v);
    }

    pub fn set_sfx_volume(&mut self, v: u8) {
        self.sfx_volume = Self::clamp_vol(v);
    }

    pub fn set_ambient_volume(&mut self, v: u8) {
        self.ambient_volume = Self::clamp_vol(v);
    }

    // ── Persistence (native) ──

    #[cfg(not(target_arch = "wasm32"))]
    fn config_path() -> PathBuf {
        let mut dir = std::env::current_exe()
            .unwrap_or_default()
            .parent()
            .unwrap_or(std::path::Path::new("."))
            .to_path_buf();
        dir.push("saves");
        dir.push("config.json");
        dir
    }

    /// Save the current config to disk.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn save(&self) {
        let path = Self::config_path();
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = fs::write(&path, json);
        }
    }

    /// Load config from disk, falling back to defaults if not found or corrupt.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load() -> Self {
        let path = Self::config_path();
        if !path.exists() {
            return Self::default();
        }
        match fs::read_to_string(&path) {
            Ok(json) => serde_json::from_str(&json).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }

    // ── Persistence (web) ──

    #[cfg(target_arch = "wasm32")]
    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok()?
    }

    #[cfg(target_arch = "wasm32")]
    pub fn save(&self) {
        if let Some(storage) = Self::storage() {
            if let Ok(json) = serde_json::to_string(self) {
                let _ = storage.set_item("nmd_config", &json);
            }
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub fn load() -> Self {
        if let Some(storage) = Self::storage() {
            if let Ok(Some(json)) = storage.get_item("nmd_config") {
                if let Ok(config) = serde_json::from_str(&json) {
                    return config;
                }
            }
        }
        Self::default()
    }
}

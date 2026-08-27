use crate::game::config::Config;
use crate::game::i18n;
use crate::input::{Event, Key};

// ── Setting tabs ──

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    Graphics,
    Textures,
    Controls,
    Sound,
    Language,
}

impl SettingsTab {
    pub const ALL: &[SettingsTab] = &[
        SettingsTab::Graphics,
        SettingsTab::Textures,
        SettingsTab::Controls,
        SettingsTab::Sound,
        SettingsTab::Language,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SettingsTab::Graphics => "Graphics",
            SettingsTab::Textures => "Textures",
            SettingsTab::Controls => "Controls",
            SettingsTab::Sound => "Sound",
            SettingsTab::Language => "Language",
        }
    }

    fn index(self) -> usize {
        match self {
            SettingsTab::Graphics => 0,
            SettingsTab::Textures => 1,
            SettingsTab::Controls => 2,
            SettingsTab::Sound => 3,
            SettingsTab::Language => 4,
        }
    }

    fn from_index(i: usize) -> Self {
        SettingsTab::ALL[i % SettingsTab::ALL.len()]
    }
}

// ── Per-tab row cursors ──

/// Graphics tab rows:
///   0 = CRT Filter toggle
///   1 = CRT Type (Classic / Flat / Curved)
///   2 = CRT Curvature (0–100)
///   3 = CRT Vignette (0–100)
///   4 = CRT Intensity (0–100)
const GFX_ROWS: usize = 5;

/// Sound tab rows:
///   0 = Music volume
///   1 = SFX volume
///   2 = Ambient volume
const SND_ROWS: usize = 3;

/// Language tab rows:
///   0 = Language (English / Español / Português)
const LANG_ROWS: usize = 1;

/// Textures tab rows:
///   0 = Active texture pack (Off / each folder under `texturepacks/`)
const TEX_ROWS: usize = 1;

pub enum SettingsResult {
    Stay,
    Back,
}

pub struct SettingsScreen {
    pub tab: SettingsTab,
    /// Row cursor within the current tab.
    pub row: usize,
}

impl SettingsScreen {
    pub fn new() -> Self {
        Self {
            tab: SettingsTab::Graphics,
            row: 0,
        }
    }

    fn max_rows(&self) -> usize {
        match self.tab {
            SettingsTab::Graphics => GFX_ROWS,
            SettingsTab::Controls => 0, // Controls tab is informational, no editable rows
            SettingsTab::Sound => SND_ROWS,
            SettingsTab::Language => LANG_ROWS,
            SettingsTab::Textures => TEX_ROWS,
        }
    }

    /// Step the texture-pack selection. The available packs are re-scanned on
    /// every press so a pack dropped into the folder while the game is open
    /// shows up without a restart.
    fn cycle_texture_pack(config: &mut Config, dir: i8) {
        let packs = crate::game::texturepack::list_packs();
        let total = packs.len() + 1; // slot 0 is "off" (ASCII)
        let current = match &config.texture_pack {
            None => 0,
            Some(name) => packs
                .iter()
                .position(|p| p == name)
                .map(|i| i + 1)
                .unwrap_or(0),
        };
        let next = if dir > 0 {
            (current + 1) % total
        } else {
            (current + total - 1) % total
        };
        config.texture_pack = if next == 0 {
            None
        } else {
            Some(packs[next - 1].clone())
        };
    }

    pub fn handle_event(&mut self, event: &Event, config: &mut Config) -> SettingsResult {
        let Event::Key(ke) = event else {
            return SettingsResult::Stay;
        };

        match &ke.key {
            // Switch tabs with TAB / Shift+TAB
            Key::Tab => {
                let idx = self.tab.index();
                self.tab = if ke.shift {
                    SettingsTab::from_index((idx + SettingsTab::ALL.len() - 1) % SettingsTab::ALL.len())
                } else {
                    SettingsTab::from_index((idx + 1) % SettingsTab::ALL.len())
                };
                self.row = 0;
                SettingsResult::Stay
            }
            // Navigate rows
            Key::Char('w') | Key::Up => {
                let max = self.max_rows();
                if max > 0 {
                    if self.row > 0 {
                        self.row -= 1;
                    } else {
                        self.row = max - 1;
                    }
                }
                SettingsResult::Stay
            }
            Key::Char('s') | Key::Down => {
                let max = self.max_rows();
                if max > 0 {
                    self.row = (self.row + 1) % max;
                }
                SettingsResult::Stay
            }
            // Adjust values with left/right or Enter (toggle)
            Key::Char('a') | Key::Left => {
                self.adjust(config, -1);
                SettingsResult::Stay
            }
            Key::Char('d') | Key::Right => {
                self.adjust(config, 1);
                SettingsResult::Stay
            }
            Key::Enter => {
                self.toggle(config);
                SettingsResult::Stay
            }
            Key::Escape => SettingsResult::Back,
            _ => SettingsResult::Stay,
        }
    }

    fn adjust(&self, config: &mut Config, dir: i8) {
        let step: i16 = dir as i16 * 5; // ±5% per press
        match self.tab {
            SettingsTab::Graphics => {
                match self.row {
                    0 => {
                        // CRT toggle with left/right
                        config.crt_enabled = dir > 0;
                    }
                    1 => {
                        // CRT type: cycle 0,1,2
                        let v = config.crt_type as i8 + dir;
                        config.crt_type = v.clamp(0, 2) as u8;
                    }
                    2 => {
                        let v = (config.crt_curvature as i16 + step).clamp(0, 100) as u8;
                        config.crt_curvature = v;
                    }
                    3 => {
                        let v = (config.crt_vignette as i16 + step).clamp(0, 100) as u8;
                        config.crt_vignette = v;
                    }
                    4 => {
                        let v = (config.crt_intensity as i16 + step).clamp(0, 100) as u8;
                        config.crt_intensity = v;
                    }
                    _ => {}
                }
            }
            SettingsTab::Controls => {} // Informational only
            SettingsTab::Sound => {
                match self.row {
                    0 => {
                        let v = (config.music_volume as i16 + step).clamp(0, 100) as u8;
                        config.set_music_volume(v);
                    }
                    1 => {
                        let v = (config.sfx_volume as i16 + step).clamp(0, 100) as u8;
                        config.set_sfx_volume(v);
                    }
                    2 => {
                        let v = (config.ambient_volume as i16 + step).clamp(0, 100) as u8;
                        config.set_ambient_volume(v);
                    }
                    _ => {}
                }
            }
            SettingsTab::Language => {
                if self.row == 0 {
                    config.language = if dir > 0 {
                        config.language.next()
                    } else {
                        config.language.prev()
                    };
                    i18n::set_language(config.language);
                }
            }
            SettingsTab::Textures => {
                if self.row == 0 {
                    Self::cycle_texture_pack(config, dir);
                }
            }
        }
    }

    fn toggle(&self, config: &mut Config) {
        match self.tab {
            SettingsTab::Graphics => {
                match self.row {
                    0 => config.crt_enabled = !config.crt_enabled,
                    1 => config.crt_type = (config.crt_type + 1) % 3,
                    _ => {}
                }
            }
            SettingsTab::Controls => {}
            SettingsTab::Sound => {
                // Enter on a volume row: toggle mute (set to 0) or restore to 80
                match self.row {
                    0 => {
                        config.music_volume = if config.music_volume > 0 { 0 } else { 80 };
                    }
                    1 => {
                        config.sfx_volume = if config.sfx_volume > 0 { 0 } else { 80 };
                    }
                    2 => {
                        config.ambient_volume = if config.ambient_volume > 0 { 0 } else { 60 };
                    }
                    _ => {}
                }
            }
            SettingsTab::Language => {
                if self.row == 0 {
                    config.language = config.language.next();
                    i18n::set_language(config.language);
                }
            }
            SettingsTab::Textures => {
                if self.row == 0 {
                    Self::cycle_texture_pack(config, 1);
                }
            }
        }
    }
}

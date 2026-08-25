use crate::game::config::Config;
use crate::game::i18n;
use crate::input::{Event, Key};

// ── Setting tabs ──

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    Graphics,
    Controls,
    Sound,
    Language,
}

impl SettingsTab {
    pub const ALL: &[SettingsTab] = &[
        SettingsTab::Graphics,
        SettingsTab::Controls,
        SettingsTab::Sound,
        SettingsTab::Language,
    ];

    pub fn label(self) -> &'static str {
        match self {
            SettingsTab::Graphics => "Graphics",
            SettingsTab::Controls => "Controls",
            SettingsTab::Sound => "Sound",
            SettingsTab::Language => "Language",
        }
    }

    fn index(self) -> usize {
        match self {
            SettingsTab::Graphics => 0,
            SettingsTab::Controls => 1,
            SettingsTab::Sound => 2,
            SettingsTab::Language => 3,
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
        }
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
        }
    }
}

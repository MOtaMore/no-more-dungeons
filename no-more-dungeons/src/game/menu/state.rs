use super::settings::{SettingsScreen, SettingsResult};
use crate::game::config::Config;
use crate::game::save;
use crate::input::{Event, Key};

/// What the menu loop resolved to.
#[derive(Clone, Debug, PartialEq)]
pub enum MenuResult {
    /// Start a new game.
    Play,
    /// Load a saved game from the given slot (0-based).
    LoadGame(usize),
    /// Quit the application.
    Quit,
}

/// Which screen the menu is currently showing.
enum Screen {
    Main,
    Settings(SettingsScreen),
    LoadSelect,
}

/// Build the visible main-menu entries dynamically.
fn build_main_entries() -> Vec<&'static str> {
    let mut entries = Vec::new();
    if save::has_any_save() {
        entries.push("Continue");
    }
    entries.push("New Game");
    entries.push("Settings");
    entries.push("Quit");
    entries
}

pub struct MenuState {
    screen: Screen,
    cursor: usize,
    load_cursor: usize,
    entries: Vec<&'static str>,
}

impl MenuState {
    pub fn new() -> Self {
        Self {
            screen: Screen::Main,
            cursor: 0,
            load_cursor: 0,
            entries: build_main_entries(),
        }
    }

    /// Refresh the entry list (call when returning from game to menu).
    pub fn refresh(&mut self) {
        self.entries = build_main_entries();
        self.cursor = 0;
    }

    pub fn handle_event(&mut self, event: &Event, config: &mut Config) -> Option<MenuResult> {
        match &mut self.screen {
            Screen::Main => self.handle_main(event),
            Screen::Settings(settings) => {
                match settings.handle_event(event, config) {
                    SettingsResult::Stay => None,
                    SettingsResult::Back => {
                        self.screen = Screen::Main;
                        None
                    }
                }
            }
            Screen::LoadSelect => self.handle_load_select(event),
        }
    }

    fn handle_main(&mut self, event: &Event) -> Option<MenuResult> {
        let Event::Key(ke) = event else { return None };

        match &ke.key {
            Key::Char('w') | Key::Up => {
                if self.cursor > 0 {
                    self.cursor -= 1;
                } else {
                    self.cursor = self.entries.len() - 1;
                }
                None
            }
            Key::Char('s') | Key::Down => {
                self.cursor = (self.cursor + 1) % self.entries.len();
                None
            }
            Key::Enter => {
                let label = self.entries[self.cursor];
                match label {
                    "Continue" => {
                        self.screen = Screen::LoadSelect;
                        self.load_cursor = 0;
                        None
                    }
                    "New Game" => Some(MenuResult::Play),
                    "Settings" => {
                        self.screen = Screen::Settings(SettingsScreen::new());
                        None
                    }
                    "Quit" => Some(MenuResult::Quit),
                    _ => None,
                }
            }
            Key::Escape => Some(MenuResult::Quit),
            _ => None,
        }
    }

    fn handle_load_select(&mut self, event: &Event) -> Option<MenuResult> {
        let Event::Key(ke) = event else { return None };

        match &ke.key {
            Key::Char('w') | Key::Up => {
                if self.load_cursor > 0 {
                    self.load_cursor -= 1;
                } else {
                    self.load_cursor = save::MAX_SLOTS - 1;
                }
                None
            }
            Key::Char('s') | Key::Down => {
                self.load_cursor = (self.load_cursor + 1) % save::MAX_SLOTS;
                None
            }
            Key::Enter => {
                // Only load if the slot has data.
                let slots = save::list_slots();
                if slots[self.load_cursor].is_some() {
                    Some(MenuResult::LoadGame(self.load_cursor))
                } else {
                    None // Empty slot, ignore
                }
            }
            Key::Escape => {
                self.screen = Screen::Main;
                None
            }
            _ => None,
        }
    }

    // ── Accessors for rendering ──

    pub fn is_on_main(&self) -> bool {
        matches!(self.screen, Screen::Main)
    }

    pub fn is_on_load_select(&self) -> bool {
        matches!(self.screen, Screen::LoadSelect)
    }

    pub fn main_cursor(&self) -> usize {
        self.cursor
    }

    pub fn load_cursor(&self) -> usize {
        self.load_cursor
    }

    pub fn main_entries(&self) -> &[&'static str] {
        &self.entries
    }

    pub fn settings(&self) -> Option<&SettingsScreen> {
        match &self.screen {
            Screen::Settings(s) => Some(s),
            _ => None,
        }
    }
}

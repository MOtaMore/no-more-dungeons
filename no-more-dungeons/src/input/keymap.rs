use std::collections::HashMap;

use super::event::Key;

/// Action identifiers for rebindable keys. Games define their own action set
/// and map keys to actions via KeyMap.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Action {
    /// Movement in cardinal/diagonal directions.
    MoveNorth,
    MoveSouth,
    MoveEast,
    MoveWest,
    MoveNorthWest,
    MoveNorthEast,
    MoveSouthWest,
    MoveSouthEast,
    /// Common game actions.
    Confirm,
    Cancel,
    Wait,
    Interact,
    Inventory,
    /// UI navigation.
    MenuUp,
    MenuDown,
    MenuLeft,
    MenuRight,
    NextTab,
    PrevTab,
    ScrollUp,
    ScrollDown,
    /// System.
    Pause,
    Quit,
    /// Custom action by name (for game-specific extensions).
    Custom(String),
}

/// Rebindable key mapping. Maps (Key, modifier_state) to game Actions.
pub struct KeyMap {
    bindings: HashMap<Key, Action>,
}

impl KeyMap {
    pub fn new() -> Self {
        Self {
            bindings: HashMap::new(),
        }
    }

    /// Create a default keymap with roguelike bindings (WASD + arrows + vi keys).
    pub fn roguelike_default() -> Self {
        let mut km = Self::new();

        // WASD movement
        km.bind(Key::Char('w'), Action::MoveNorth);
        km.bind(Key::Char('s'), Action::MoveSouth);
        km.bind(Key::Char('d'), Action::MoveEast);
        km.bind(Key::Char('a'), Action::MoveWest);

        // Arrow keys movement
        km.bind(Key::Up, Action::MoveNorth);
        km.bind(Key::Down, Action::MoveSouth);
        km.bind(Key::Right, Action::MoveEast);
        km.bind(Key::Left, Action::MoveWest);

        // Diagonal (vi-style)
        km.bind(Key::Char('y'), Action::MoveNorthWest);
        km.bind(Key::Char('u'), Action::MoveNorthEast);
        km.bind(Key::Char('b'), Action::MoveSouthWest);
        km.bind(Key::Char('n'), Action::MoveSouthEast);

        // Actions
        km.bind(Key::Enter, Action::Confirm);
        km.bind(Key::Escape, Action::Cancel);
        km.bind(Key::Space, Action::Wait);
        km.bind(Key::Char('e'), Action::Interact);
        km.bind(Key::Char('i'), Action::Inventory);

        // UI
        km.bind(Key::Tab, Action::NextTab);
        km.bind(Key::PageUp, Action::ScrollUp);
        km.bind(Key::PageDown, Action::ScrollDown);

        km
    }

    /// Bind a key to an action.
    pub fn bind(&mut self, key: Key, action: Action) {
        self.bindings.insert(key, action);
    }

    /// Remove a binding.
    pub fn unbind(&mut self, key: &Key) {
        self.bindings.remove(key);
    }

    /// Look up the action for a key.
    pub fn resolve(&self, key: &Key) -> Option<&Action> {
        self.bindings.get(key)
    }
}

impl Default for KeyMap {
    fn default() -> Self {
        Self::roguelike_default()
    }
}

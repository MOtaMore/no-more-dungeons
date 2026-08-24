#[cfg(not(target_arch = "wasm32"))]
use winit::keyboard::ModifiersState;

/// High-level input event.
#[derive(Clone, Debug)]
pub enum Event {
    /// A key was pressed.
    Key(KeyEvent),
    /// The window was resized to new grid dimensions.
    Resize(u32, u32),
    /// No event within the poll timeout.
    None,
}

/// A keyboard event with modifier state.
#[derive(Clone, Debug)]
pub struct KeyEvent {
    pub key: Key,
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
}

impl KeyEvent {
    pub fn new(key: Key, shift: bool, ctrl: bool, alt: bool) -> Self {
        Self {
            key,
            shift,
            ctrl,
            alt,
        }
    }

    pub fn simple(key: Key) -> Self {
        Self::new(key, false, false, false)
    }
}

/// Logical key identifiers independent of physical keyboard layout.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Key {
    Char(char),
    Enter,
    Escape,
    Backspace,
    Delete,
    Tab,
    Space,
    Up,
    Down,
    Left,
    Right,
    Home,
    End,
    PageUp,
    PageDown,
    Insert,
    F(u8),
    Unknown,
}

/// Convert a winit KeyEvent + modifiers into our Event type.
#[cfg(not(target_arch = "wasm32"))]
pub fn convert_winit_key(
    event: &winit::event::KeyEvent,
    modifiers: ModifiersState,
) -> Option<Event> {
    use winit::keyboard::{Key as WKey, NamedKey};

    let key = match &event.logical_key {
        WKey::Named(named) => match named {
            NamedKey::Enter => Key::Enter,
            NamedKey::Escape => Key::Escape,
            NamedKey::Backspace => Key::Backspace,
            NamedKey::Delete => Key::Delete,
            NamedKey::Tab => Key::Tab,
            NamedKey::Space => Key::Space,
            NamedKey::ArrowUp => Key::Up,
            NamedKey::ArrowDown => Key::Down,
            NamedKey::ArrowLeft => Key::Left,
            NamedKey::ArrowRight => Key::Right,
            NamedKey::Home => Key::Home,
            NamedKey::End => Key::End,
            NamedKey::PageUp => Key::PageUp,
            NamedKey::PageDown => Key::PageDown,
            NamedKey::Insert => Key::Insert,
            NamedKey::F1 => Key::F(1),
            NamedKey::F2 => Key::F(2),
            NamedKey::F3 => Key::F(3),
            NamedKey::F4 => Key::F(4),
            NamedKey::F5 => Key::F(5),
            NamedKey::F6 => Key::F(6),
            NamedKey::F7 => Key::F(7),
            NamedKey::F8 => Key::F(8),
            NamedKey::F9 => Key::F(9),
            NamedKey::F10 => Key::F(10),
            NamedKey::F11 => Key::F(11),
            NamedKey::F12 => Key::F(12),
            _ => Key::Unknown,
        },
        WKey::Character(s) => {
            let ch = s.chars().next()?;
            // Normalize to lowercase so Shift/CapsLock don't break letter bindings.
            let ch = if ch.is_ascii_alphabetic() { ch.to_ascii_lowercase() } else { ch };
            Key::Char(ch)
        }
        _ => Key::Unknown,
    };

    if matches!(key, Key::Unknown) {
        return None;
    }

    Some(Event::Key(KeyEvent {
        key,
        shift: modifiers.shift_key(),
        ctrl: modifiers.control_key(),
        alt: modifiers.alt_key(),
    }))
}

/// Convert a browser KeyboardEvent into our Event type.
#[cfg(target_arch = "wasm32")]
pub fn convert_web_key(ke: &web_sys::KeyboardEvent) -> Option<Event> {
    let key_str = ke.key();
    let key = match key_str.as_str() {
        "Enter" => Key::Enter,
        "Escape" => Key::Escape,
        "Backspace" => Key::Backspace,
        "Delete" => Key::Delete,
        "Tab" => Key::Tab,
        " " => Key::Space,
        "ArrowUp" => Key::Up,
        "ArrowDown" => Key::Down,
        "ArrowLeft" => Key::Left,
        "ArrowRight" => Key::Right,
        "Home" => Key::Home,
        "End" => Key::End,
        "PageUp" => Key::PageUp,
        "PageDown" => Key::PageDown,
        "Insert" => Key::Insert,
        "F1" => Key::F(1),
        "F2" => Key::F(2),
        "F3" => Key::F(3),
        "F4" => Key::F(4),
        "F5" => Key::F(5),
        "F6" => Key::F(6),
        "F7" => Key::F(7),
        "F8" => Key::F(8),
        "F9" => Key::F(9),
        "F10" => Key::F(10),
        "F11" => Key::F(11),
        "F12" => Key::F(12),
        s if s.len() == 1 => {
            let ch = s.chars().next()?;
            let ch = if ch.is_ascii_alphabetic() { ch.to_ascii_lowercase() } else { ch };
            Key::Char(ch)
        }
        _ => return None,
    };

    Some(Event::Key(KeyEvent {
        key,
        shift: ke.shift_key(),
        ctrl: ke.ctrl_key(),
        alt: ke.alt_key(),
    }))
}

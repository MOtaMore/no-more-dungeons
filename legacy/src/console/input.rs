use winit::event::KeyEvent;
use winit::keyboard::{Key as WKey, ModifiersState, NamedKey};

/// Eventos de entrada que la consola puede recibir.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(dead_code)]
pub enum InputEvent {
    /// Tecla presionada.
    Key(KeyInput),
    /// La ventana cambió de tamaño.
    Resize(u16, u16),
    /// No hubo evento en el tiempo de espera.
    None,
}

/// Representa una tecla presionada con sus modificadores.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyInput {
    pub code: Key,
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
}

/// Teclas reconocidas por la consola.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Key {
    Char(char),
    Enter,
    Escape,
    Backspace,
    Delete,
    Tab,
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

/// Convierte un KeyEvent de winit a nuestro InputEvent.
pub fn convert_key_event(event: &KeyEvent, modifiers: ModifiersState) -> Option<InputEvent> {
    let code = match &event.logical_key {
        WKey::Named(named) => match named {
            NamedKey::Enter => Key::Enter,
            NamedKey::Escape => Key::Escape,
            NamedKey::Backspace => Key::Backspace,
            NamedKey::Delete => Key::Delete,
            NamedKey::Tab => Key::Tab,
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
            NamedKey::Space => Key::Char(' '),
            _ => return None,
        },
        WKey::Character(c) => {
            let ch = c.chars().next()?;
            Key::Char(ch)
        }
        _ => return None,
    };

    Some(InputEvent::Key(KeyInput {
        code,
        shift: modifiers.shift_key(),
        ctrl: modifiers.control_key(),
        alt: modifiers.alt_key(),
    }))
}

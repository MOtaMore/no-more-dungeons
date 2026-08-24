use std::fs;
use std::path::PathBuf;

use crate::game::infra::i18n::Language;
use crate::console::Key;

// ══════════════════════════════════════════════════════
//  ACCIONES DEL JUEGO (para key bindings)
// ══════════════════════════════════════════════════════

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameAction {
    MoveUp,
    MoveDown,
    MoveLeft,
    MoveRight,
    Wait,
    Inventory,
    Interact,
    Fire,
}

impl GameAction {
    pub const ALL: [GameAction; 8] = [
        GameAction::MoveUp,
        GameAction::MoveDown,
        GameAction::MoveLeft,
        GameAction::MoveRight,
        GameAction::Wait,
        GameAction::Inventory,
        GameAction::Interact,
        GameAction::Fire,
    ];

    pub fn index(self) -> usize {
        match self {
            GameAction::MoveUp => 0,
            GameAction::MoveDown => 1,
            GameAction::MoveLeft => 2,
            GameAction::MoveRight => 3,
            GameAction::Wait => 4,
            GameAction::Inventory => 5,
            GameAction::Interact => 6,
            GameAction::Fire => 7,
        }
    }
}

// ══════════════════════════════════════════════════════
//  KEY BINDINGS
// ══════════════════════════════════════════════════════

pub const NUM_ACTIONS: usize = 8;

/// Almacena las teclas asignadas a cada acción.
/// Cada acción tiene una tecla primaria y opcionalmente una secundaria.
#[derive(Debug, Clone)]
pub struct KeyBindings {
    pub primary: [Key; NUM_ACTIONS],
    pub secondary: [Option<Key>; NUM_ACTIONS],
}

impl Default for KeyBindings {
    fn default() -> Self {
        Self {
            primary: [
                Key::Char('w'),     // MoveUp
                Key::Char('s'),     // MoveDown
                Key::Char('a'),     // MoveLeft
                Key::Char('d'),     // MoveRight
                Key::Char(' '),     // Wait (Space)
                Key::Char('i'),     // Inventory
                Key::Enter,         // Interact
                Key::Char('f'),     // Fire
            ],
            secondary: [
                None,               // MoveUp
                None,               // MoveDown
                None,               // MoveLeft
                None,               // MoveRight
                None,               // Wait
                None,               // Inventory
                None,               // Interact
                None,               // Fire
            ],
        }
    }
}

impl KeyBindings {
    /// Verifica si una tecla corresponde a una acción determinada.
    pub fn matches(&self, key: &Key, action: GameAction) -> bool {
        let idx = action.index();
        self.primary[idx] == *key
            || self.secondary[idx].as_ref().map_or(false, |s| s == key)
    }

    /// Restablece todas las teclas a sus valores por defecto.
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Cambia la tecla primaria de una acción.
    pub fn set_primary(&mut self, action: GameAction, key: Key) {
        self.primary[action.index()] = key;
    }
}

/// Representación textual de una tecla para mostrar en la UI.
pub fn key_display_name(key: &Key) -> String {
    match key {
        Key::Char(c) => {
            match c {
                '>' => ">".to_string(),
                '.' => ".".to_string(),
                ' ' => "Space".to_string(),
                _ => c.to_uppercase().to_string(),
            }
        }
        Key::Enter => "Enter".to_string(),
        Key::Escape => "Esc".to_string(),
        Key::Backspace => "BkSp".to_string(),
        Key::Delete => "Del".to_string(),
        Key::Tab => "Tab".to_string(),
        Key::Up => "↑".to_string(),
        Key::Down => "↓".to_string(),
        Key::Left => "←".to_string(),
        Key::Right => "→".to_string(),
        Key::Home => "Home".to_string(),
        Key::End => "End".to_string(),
        Key::PageUp => "PgUp".to_string(),
        Key::PageDown => "PgDn".to_string(),
        Key::Insert => "Ins".to_string(),
        Key::F(n) => format!("F{}", n),
        Key::Unknown => "???".to_string(),
    }
}

/// Si el último input fue de gamepad, reemplaza las referencias de teclas
/// por los botones correspondientes del mando (layout Steam Deck).
/// Si el input fue de teclado, devuelve el texto original sin cambios.
pub fn gamepad_hint(text: &str) -> String {
    if !crate::console::gamepad::is_gamepad_active() {
        return text.to_string();
    }

    let mut s = text.to_string();

    // ── Compound patterns ──
    s = s.replace("WASD:mover", "Stick:mover")
         .replace("WASD:move", "Stick:move")
         .replace("WASD:bewegen", "Stick:bewegen")
         .replace("WASD", "Stick");

    s = s.replace("[I]nventário", "[Y] Inventário")
         .replace("[I]nventario", "[Y] Inventario")
         .replace("[I]nventory", "[Y] Inventory")
         .replace("[I]nventar", "[Y] Inventar")
         .replace("[I]nv", "[Y] Inv");

    // ── Simple bracket patterns ──
    s = s.replace("[Enter]", "[A]")
         .replace("[Esc]", "[B]")
         .replace("[Tab]", "[Select]")
         .replace("[Space]", "[X]")
         .replace("[I]", "[Y]")
         .replace("[R]", "[L1]")
         .replace("[M]", "[R1]")
         .replace("[B]", "[B]");

    // ── Bare key names (sin brackets) en hints de menú ──
    s = s.replace("Enter ", "A ")
         .replace("Esc ", "B ")
         .replace("Space ", "X ")
         .replace("↑↓", "D-Pad")
         .replace("←→", "D-Pad");

    s
}

// ══════════════════════════════════════════════════════
//  CONFIGURACIÓN GLOBAL
// ══════════════════════════════════════════════════════

/// Configuración global persistente entre partidas.
#[derive(Debug, Clone)]
pub struct Config {
    /// Volumen de la música [0, 100] en pasos de 10.
    pub volume: u8,
    /// Idioma seleccionado.
    pub language: Language,
    /// Teclas personalizadas.
    pub keys: KeyBindings,
    /// Efecto CRT activado.
    pub crt: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            volume: 50,
            language: Language::English,
            keys: KeyBindings::default(),
            crt: false,
        }
    }
}

impl Config {
    /// Volumen normalizado [0.0, 1.0] para el motor de audio.
    pub fn volume_f32(&self) -> f32 {
        self.volume as f32 / 100.0
    }

    pub fn volume_up(&mut self) {
        if self.volume <= 90 {
            self.volume += 10;
        }
    }

    pub fn volume_down(&mut self) {
        if self.volume >= 10 {
            self.volume -= 10;
        }
    }
}

// ══════════════════════════════════════════════════════
//  PERSISTENCIA DE CONFIGURACIÓN
// ══════════════════════════════════════════════════════

const CONFIG_MAGIC: &[u8; 4] = b"NMDC";
const CONFIG_VERSION: u8 = 5;

fn config_path() -> PathBuf {
    PathBuf::from("nmd_config.dat")
}

fn key_to_u8(k: &Key) -> u8 {
    match k {
        Key::Char(_) => 0,
        Key::Enter => 1,
        Key::Escape => 2,
        Key::Backspace => 3,
        Key::Delete => 4,
        Key::Tab => 5,
        Key::Up => 6,
        Key::Down => 7,
        Key::Left => 8,
        Key::Right => 9,
        Key::Home => 10,
        Key::End => 11,
        Key::PageUp => 12,
        Key::PageDown => 13,
        Key::Insert => 14,
        Key::F(_) => 15,
        Key::Unknown => 255,
    }
}

fn write_key(buf: &mut Vec<u8>, k: &Key) {
    buf.push(key_to_u8(k));
    match k {
        Key::Char(c) => {
            let mut tmp = [0u8; 4];
            let s = c.encode_utf8(&mut tmp);
            buf.push(s.len() as u8);
            buf.extend_from_slice(s.as_bytes());
        }
        Key::F(n) => { buf.push(*n); }
        _ => {}
    }
}

fn read_key(data: &[u8], pos: &mut usize) -> Option<Key> {
    if *pos >= data.len() { return None; }
    let tag = data[*pos]; *pos += 1;
    match tag {
        0 => {
            // Char
            if *pos >= data.len() { return None; }
            let len = data[*pos] as usize; *pos += 1;
            if *pos + len > data.len() { return None; }
            let s = std::str::from_utf8(&data[*pos..*pos + len]).ok()?;
            *pos += len;
            s.chars().next().map(Key::Char)
        }
        1 => Some(Key::Enter),
        2 => Some(Key::Escape),
        3 => Some(Key::Backspace),
        4 => Some(Key::Delete),
        5 => Some(Key::Tab),
        6 => Some(Key::Up),
        7 => Some(Key::Down),
        8 => Some(Key::Left),
        9 => Some(Key::Right),
        10 => Some(Key::Home),
        11 => Some(Key::End),
        12 => Some(Key::PageUp),
        13 => Some(Key::PageDown),
        14 => Some(Key::Insert),
        15 => {
            if *pos >= data.len() { return None; }
            let n = data[*pos]; *pos += 1;
            Some(Key::F(n))
        }
        _ => Some(Key::Unknown),
    }
}

/// Guarda la configuración a disco.
pub fn save_config(config: &Config) {
    let mut buf: Vec<u8> = Vec::with_capacity(256);
    buf.extend_from_slice(CONFIG_MAGIC);
    buf.push(CONFIG_VERSION);
    // Volume
    buf.push(config.volume);
    // Language
    buf.push(match config.language {
        Language::Spanish => 0,
        Language::English => 1,
        Language::Portuguese => 2,
        Language::German => 3,
    });
    // Key bindings: primary
    for k in &config.keys.primary {
        write_key(&mut buf, k);
    }
    // Key bindings: secondary
    for k in &config.keys.secondary {
        match k {
            Some(key) => {
                buf.push(1);
                write_key(&mut buf, key);
            }
            None => { buf.push(0); }
        }
    }
    // CRT
    buf.push(if config.crt { 1 } else { 0 });
    let _ = fs::write(config_path(), &buf);
}

/// Carga la configuración desde disco. Retorna default si no existe o es inválido.
pub fn load_config() -> Config {
    let data = match fs::read(config_path()) {
        Ok(d) => d,
        Err(_) => return Config::default(),
    };
    if data.len() < 7 { return Config::default(); }
    if &data[0..4] != CONFIG_MAGIC { return Config::default(); }
    if data[4] != CONFIG_VERSION { return Config::default(); }

    let mut pos = 5;
    let volume = data[pos].min(100); pos += 1;
    let language = match data[pos] {
        0 => Language::Spanish,
        1 => Language::English,
        2 => Language::Portuguese,
        3 => Language::German,
        _ => Language::English,
    };
    pos += 1;

    // Primary keys
    let mut primary = KeyBindings::default().primary;
    for slot in primary.iter_mut() {
        if let Some(k) = read_key(&data, &mut pos) {
            *slot = k;
        } else {
            return Config::default();
        }
    }
    // Secondary keys
    let mut secondary = KeyBindings::default().secondary;
    for slot in secondary.iter_mut() {
        if pos >= data.len() { return Config::default(); }
        let has = data[pos]; pos += 1;
        if has == 1 {
            if let Some(k) = read_key(&data, &mut pos) {
                *slot = Some(k);
            } else {
                return Config::default();
            }
        } else {
            *slot = None;
        }
    }

    Config {
        volume,
        language,
        keys: KeyBindings { primary, secondary },
        crt: if pos < data.len() { data[pos] != 0 } else { false },
    }
}

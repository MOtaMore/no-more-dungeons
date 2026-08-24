//! Pantalla de título y menú principal del juego.

use crate::console::{Buffer, Cell, Color, Rect};
use crate::console::{Console, InputEvent, Key};
use crate::game::entity::chargen::{ChargenPhase, ChargenState};
use crate::game::infra::config::{self, Config, GameAction, NUM_ACTIONS};
use crate::game::infra::i18n::{self, Locale};
use crate::game::audio::music::MusicEngine;
use crate::game::infra::save;
use crate::game::audio::sfx::SfxEngine;

// ══════════════════════════════════════════════════════
//  TIPOS
// ══════════════════════════════════════════════════════

/// Resultado del menú.
pub enum MenuResult {
    /// Iniciar partida nueva con semilla opcional y ficha de personaje.
    Play { seed: Option<u64>, sheet: crate::game::entity::chargen::CharSheet },
    /// Continuar partida guardada.
    Continue,
    /// Salir del programa.
    Exit,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Screen {
    Main,
    Seed,
    CharGen,
    Settings,
    KeyBindings,
}

// ══════════════════════════════════════════════════════
//  HASH DE SEMILLA
// ══════════════════════════════════════════════════════

/// FNV-1a hash para convertir una cadena en u64.
fn hash_seed(s: &str) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

// ══════════════════════════════════════════════════════
//  LOOP DEL MENÚ
// ══════════════════════════════════════════════════════

/// Ejecuta el menú principal. Bloquea hasta que el jugador
/// elige una opción.
pub fn run_menu(con: &mut Console, config: &mut Config, music: &Option<MusicEngine>, sfx: &mut Option<SfxEngine>) -> MenuResult {
    let mut screen = Screen::Main;
    let mut cursor: usize = 0;
    let mut seed_text = String::new();
    let mut settings_cursor: usize = 0;
    let mut kb_cursor: usize = 0;
    let mut kb_awaiting: bool = false; // Esperando una tecla para rebind
    let mut chargen = ChargenState::new();
    let mut saved_seed: Option<u64> = None;

    loop {
        if !con.is_running() {
            return MenuResult::Exit;
        }

        let loc = i18n::locale(config.language);
        let has_continue = save::has_save();

        // ── Dibujar ──
        con.clear();
        match screen {
            Screen::Main => draw_main_menu(con.buffer_mut(), loc, cursor, has_continue),
            Screen::Seed => draw_seed_screen(con.buffer_mut(), loc, &seed_text),
            Screen::CharGen => draw_chargen_screen(con.buffer_mut(), loc, &chargen),
            Screen::Settings => draw_settings_screen(con.buffer_mut(), config, loc, settings_cursor),
            Screen::KeyBindings => draw_keybindings_screen(con.buffer_mut(), config, loc, kb_cursor, kb_awaiting),
        }
        let _ = con.present_crt(config.crt);

        // ── Input ──
        match con.poll_event(50) {
            InputEvent::Key(key) => {
                match screen {
                    Screen::Main => {
                        let max_option = if has_continue { 3 } else { 2 };
                        match key.code {
                            Key::Up | Key::Char('w') => {
                                cursor = cursor.saturating_sub(1);
                            }
                            Key::Down | Key::Char('s') => {
                                if cursor < max_option { cursor += 1; }
                            }
                            Key::Enter => {
                                if has_continue {
                                    match cursor {
                                        0 => return MenuResult::Continue,
                                        1 => { screen = Screen::Seed; seed_text.clear(); }
                                        2 => { screen = Screen::Settings; settings_cursor = 0; }
                                        _ => return MenuResult::Exit,
                                    }
                                } else {
                                    match cursor {
                                        0 => { screen = Screen::Seed; seed_text.clear(); }
                                        1 => { screen = Screen::Settings; settings_cursor = 0; }
                                        _ => return MenuResult::Exit,
                                    }
                                }
                            }
                            Key::Escape | Key::Char('q') => {
                                return MenuResult::Exit;
                            }
                            _ => {}
                        }
                    }
                    Screen::Seed => {
                        match key.code {
                            Key::Escape => { screen = Screen::Main; }
                            Key::Enter => {
                                saved_seed = if seed_text.is_empty() {
                                    None
                                } else {
                                    Some(hash_seed(&seed_text))
                                };
                                chargen = ChargenState::new();
                                screen = Screen::CharGen;
                            }
                            Key::Char('r') if seed_text.is_empty() => {
                                saved_seed = None;
                                chargen = ChargenState::new();
                                screen = Screen::CharGen;
                            }
                            Key::Backspace => { seed_text.pop(); }
                            Key::Char(c) => {
                                if seed_text.len() < 12 && (c.is_alphanumeric() || c == '-' || c == '_') {
                                    seed_text.push(c);
                                }
                            }
                            _ => {}
                        }
                    }
                    Screen::CharGen => {
                        match chargen.phase {
                            ChargenPhase::ClassSelect => {
                                match key.code {
                                    Key::Escape => { screen = Screen::Seed; }
                                    Key::Up | Key::Char('w') => {
                                        chargen.cursor = chargen.cursor.saturating_sub(1);
                                    }
                                    Key::Down | Key::Char('s') => {
                                        if chargen.cursor < chargen.max_cursor() {
                                            chargen.cursor += 1;
                                        }
                                    }
                                    Key::Enter => {
                                        chargen.select_class(chargen.cursor);
                                    }
                                    _ => {}
                                }
                            }
                            ChargenPhase::Attributes => {
                                match key.code {
                                    Key::Escape => {
                                        chargen.phase = ChargenPhase::ClassSelect;
                                        chargen.cursor = 0;
                                    }
                                    Key::Up | Key::Char('w') => {
                                        chargen.cursor = chargen.cursor.saturating_sub(1);
                                    }
                                    Key::Down | Key::Char('s') => {
                                        if chargen.cursor < chargen.max_cursor() {
                                            chargen.cursor += 1;
                                        }
                                    }
                                    Key::Right | Key::Char('d') => {
                                        chargen.attr_inc();
                                    }
                                    Key::Left | Key::Char('a') => {
                                        chargen.attr_dec();
                                    }
                                    Key::Enter => {
                                        chargen.confirm_attrs();
                                    }
                                    _ => {}
                                }
                            }
                            ChargenPhase::Perk => {
                                match key.code {
                                    Key::Escape => {
                                        chargen.phase = ChargenPhase::Attributes;
                                        chargen.cursor = 0;
                                    }
                                    Key::Up | Key::Char('w') => {
                                        chargen.cursor = chargen.cursor.saturating_sub(1);
                                    }
                                    Key::Down | Key::Char('s') => {
                                        if chargen.cursor < chargen.max_cursor() {
                                            chargen.cursor += 1;
                                        }
                                    }
                                    Key::Enter => {
                                        chargen.select_perk(chargen.cursor);
                                    }
                                    _ => {}
                                }
                            }
                            ChargenPhase::TagSkills => {
                                match key.code {
                                    Key::Escape => {
                                        chargen.phase = ChargenPhase::Perk;
                                        chargen.cursor = 0;
                                    }
                                    Key::Up | Key::Char('w') => {
                                        chargen.cursor = chargen.cursor.saturating_sub(1);
                                    }
                                    Key::Down | Key::Char('s') => {
                                        if chargen.cursor < chargen.max_cursor() {
                                            chargen.cursor += 1;
                                        }
                                    }
                                    Key::Enter | Key::Char(' ') => {
                                        chargen.toggle_tag(chargen.cursor);
                                    }
                                    Key::Char('n') => {
                                        chargen.confirm_tags();
                                    }
                                    _ => {}
                                }
                            }
                            ChargenPhase::Summary => {
                                match key.code {
                                    Key::Escape => {
                                        chargen.phase = ChargenPhase::TagSkills;
                                        chargen.cursor = 0;
                                    }
                                    Key::Enter => {
                                        return MenuResult::Play {
                                            seed: saved_seed,
                                            sheet: chargen.sheet.clone(),
                                        };
                                    }
                                    _ => {}
                                }
                            }
                        }
                    }
                    Screen::Settings => {
                        match key.code {
                            Key::Escape => {
                                config::save_config(config);
                                screen = Screen::Main;
                            }
                            Key::Up | Key::Char('w') => {
                                settings_cursor = settings_cursor.saturating_sub(1);
                            }
                            Key::Down | Key::Char('s') => {
                                if settings_cursor < 3 { settings_cursor += 1; }
                            }
                            Key::Left | Key::Char('a') => {
                                match settings_cursor {
                                    0 => {
                                        config.volume_down();
                                        if let Some(m) = music {
                                            m.set_volume(config.volume_f32());
                                        }
                                        if let Some(s) = sfx {
                                            s.set_volume(config.volume_f32());
                                        }
                                    }
                                    1 => { config.language = config.language.prev(); }
                                    2 => { config.crt = !config.crt; }
                                    _ => {}
                                }
                            }
                            Key::Right | Key::Char('d') => {
                                match settings_cursor {
                                    0 => {
                                        config.volume_up();
                                        if let Some(m) = music {
                                            m.set_volume(config.volume_f32());
                                        }
                                        if let Some(s) = sfx {
                                            s.set_volume(config.volume_f32());
                                        }
                                    }
                                    1 => { config.language = config.language.next(); }
                                    2 => { config.crt = !config.crt; }
                                    _ => {}
                                }
                            }
                            Key::Enter => {
                                if settings_cursor == 3 {
                                    // Abrir key bindings.
                                    screen = Screen::KeyBindings;
                                    kb_cursor = 0;
                                    kb_awaiting = false;
                                }
                            }
                            _ => {}
                        }
                    }
                    Screen::KeyBindings => {
                        if kb_awaiting {
                            // Capturar la tecla presionada para rebind.
                            if key.code != Key::Escape {
                                config.keys.set_primary(GameAction::ALL[kb_cursor], key.code);
                            }
                            kb_awaiting = false;
                        } else {
                            match key.code {
                                Key::Escape => {
                                    config::save_config(config);
                                    screen = Screen::Settings;
                                }
                                Key::Up | Key::Char('w') => {
                                    kb_cursor = kb_cursor.saturating_sub(1);
                                }
                                Key::Down | Key::Char('s') => {
                                    if kb_cursor + 1 < NUM_ACTIONS { kb_cursor += 1; }
                                }
                                Key::Enter => {
                                    // Iniciar rebind de la acción seleccionada.
                                    kb_awaiting = true;
                                }
                                Key::Char('r') => {
                                    // Restablecer todas las teclas.
                                    config.keys.reset();
                                }
                                _ => {}
                            }
                        }
                    }
                }
            }
            InputEvent::Resize(_, _) => { con.invalidate(); }
            InputEvent::None => {}
        }
    }
}

// ══════════════════════════════════════════════════════
//  DIBUJO DEL MENÚ PRINCIPAL
// ══════════════════════════════════════════════════════

fn draw_main_menu(buf: &mut Buffer, loc: &Locale, cursor: usize, has_continue: bool) {
    let full = Rect::full(buf.width(), buf.height());
    buf.draw_double_box(full, Color::DarkCyan, Color::Black);

    let cy = buf.height() / 2;

    // Título ASCII estilizado.
    let title_y = cy.saturating_sub(7);
    buf.print_centered(title_y,     "═══════════════════════════════", Color::DarkCyan, Color::Black);
    buf.print_centered(title_y + 1, "",                               Color::Black,    Color::Black);
    buf.print_centered(title_y + 2, "N O   M O R E",                 Color::Yellow,   Color::Black);
    buf.print_centered(title_y + 3, "D U N G E O N S",               Color::Red,      Color::Black);
    buf.print_centered(title_y + 4, "",                               Color::Black,    Color::Black);
    buf.print_centered(title_y + 5, "═══════════════════════════════", Color::DarkCyan, Color::Black);

    // Opciones del menú (dinámicas según si hay guardado).
    let options: Vec<&str> = if has_continue {
        vec![loc.continue_saved, loc.play, loc.settings, loc.exit]
    } else {
        vec![loc.play, loc.settings, loc.exit]
    };

    let menu_y = cy + 1;

    for (i, opt) in options.iter().enumerate() {
        let y = menu_y + (i as u16) * 2;
        let (prefix, fg, bg) = if i == cursor {
            ("> ", Color::Yellow, Color::DarkGray)
        } else {
            ("  ", Color::Gray, Color::Black)
        };
        let text = format!("{}{}", prefix, opt);

        // Centrar manualmente.
        let len = text.chars().count() as u16;
        let x = if len >= buf.width() { 1 } else { (buf.width() - len) / 2 };

        // Si está seleccionado, pintar fondo de la fila.
        if i == cursor {
            let highlight_w = len + 4;
            let hx = x.saturating_sub(2);
            for dx in 0..highlight_w {
                if hx + dx < buf.width() {
                    buf.set(hx + dx, y, Cell::new(' ', Color::Black, bg));
                }
            }
        }
        buf.print(x, y, &text, fg, bg);
    }

    // Pista de controles.
    let hint_y = buf.height().saturating_sub(2);
    buf.print_centered(hint_y, &config::gamepad_hint(loc.menu_hint), Color::DarkGray, Color::Black);
}

// ══════════════════════════════════════════════════════
//  PANTALLA DE SEMILLA
// ══════════════════════════════════════════════════════

fn draw_seed_screen(buf: &mut Buffer, loc: &Locale, seed_text: &str) {
    let full = Rect::full(buf.width(), buf.height());
    buf.draw_double_box(full, Color::DarkCyan, Color::Black);
    buf.draw_box_title(full, loc.new_game, Color::Yellow, Color::Black);

    let cy = buf.height() / 2;

    // Campo de semilla.
    let label = loc.seed_label;
    let field_w: u16 = 14; // 12 chars + bordes.
    let total_w = label.len() as u16 + 1 + field_w;
    let x = if total_w >= buf.width() { 2 } else { (buf.width() - total_w) / 2 };

    buf.print(x, cy - 2, label, Color::Cyan, Color::Black);

    let field_x = x + label.len() as u16 + 1;

    // Dibujar campo de texto.
    buf.print(field_x, cy - 2, "[", Color::Gray, Color::Black);
    for i in 0..12u16 {
        let ch = seed_text.chars().nth(i as usize).unwrap_or('_');
        let fg = if (i as usize) < seed_text.len() { Color::Yellow } else { Color::DarkGray };
        buf.set(field_x + 1 + i, cy - 2, Cell::new(ch, fg, Color::Black));
    }
    buf.print(field_x + 13, cy - 2, "]", Color::Gray, Color::Black);

    // Pistas.
    buf.print_centered(cy, loc.seed_hint, Color::Gray, Color::Black);
    buf.print_centered(cy + 1, &config::gamepad_hint(loc.random_key), Color::Green, Color::Black);
    buf.print_centered(cy + 3, &config::gamepad_hint(loc.start_enter), Color::White, Color::Black);
    buf.print_centered(cy + 4, &config::gamepad_hint(loc.back_esc), Color::DarkGray, Color::Black);

    // Si hay texto, mostrar el hash.
    if !seed_text.is_empty() {
        let hash = hash_seed(seed_text);
        let hash_text = format!("#{:016X}", hash);
        buf.print_centered(cy + 6, &hash_text, Color::DarkGray, Color::Black);
    }
}

// ══════════════════════════════════════════════════════
//  PANTALLA DE CONFIGURACIÓN
// ══════════════════════════════════════════════════════

fn draw_settings_screen(buf: &mut Buffer, config: &Config, loc: &Locale, cursor: usize) {
    let full = Rect::full(buf.width(), buf.height());
    buf.draw_double_box(full, Color::DarkCyan, Color::Black);
    buf.draw_box_title(full, loc.settings, Color::Yellow, Color::Black);

    let cy = buf.height() / 2;
    let x = buf.width() / 4;

    // ── Volumen ──
    let vol_y = cy - 4;
    let vol_fg = if cursor == 0 { Color::Yellow } else { Color::Gray };
    let prefix = if cursor == 0 { "> " } else { "  " };
    buf.print(x, vol_y, &format!("{}{}", prefix, loc.music_volume), vol_fg, Color::Black);

    // Barra de volumen.
    let bar_x = x + 15;
    let bar_w: u16 = 12;
    let filled = (config.volume as u16 * bar_w) / 100;
    for i in 0..bar_w {
        let ch = if i < filled { '█' } else { '░' };
        let fg = if i < filled { Color::Green } else { Color::DarkGray };
        buf.set(bar_x + i, vol_y, Cell::new(ch, fg, Color::Black));
    }
    buf.print(bar_x + bar_w + 1, vol_y, &format!("{}%", config.volume), vol_fg, Color::Black);

    // Flechas.
    if cursor == 0 {
        buf.print(x + 2, vol_y + 1, "◄ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ►", Color::DarkGray, Color::Black);
    }

    // ── Idioma ──
    let lang_y = cy - 1;
    let lang_fg = if cursor == 1 { Color::Yellow } else { Color::Gray };
    let prefix = if cursor == 1 { "> " } else { "  " };
    buf.print(x, lang_y, &format!("{}{}", prefix, loc.language_label), lang_fg, Color::Black);

    let lang_x = x + 15;
    let lang_name = config.language.name();
    buf.print(lang_x, lang_y, &format!("< {} >", lang_name), Color::Cyan, Color::Black);

    // ── CRT ──
    let crt_y = cy + 2;
    let crt_fg = if cursor == 2 { Color::Yellow } else { Color::Gray };
    let prefix = if cursor == 2 { "> " } else { "  " };
    buf.print(x, crt_y, &format!("{}{}", prefix, loc.crt_label), crt_fg, Color::Black);

    let crt_x = x + 15;
    let (crt_text, crt_color) = if config.crt {
        ("< ON >", Color::Green)
    } else {
        ("< OFF >", Color::DarkGray)
    };
    buf.print(crt_x, crt_y, crt_text, crt_color, Color::Black);

    // ── Teclas ──
    let keys_y = cy + 5;
    let keys_fg = if cursor == 3 { Color::Yellow } else { Color::Gray };
    let prefix = if cursor == 3 { "> " } else { "  " };
    buf.print(x, keys_y, &format!("{}{} →", prefix, loc.keybindings_title), keys_fg, Color::Black);

    // Pista.
    buf.print_centered(cy + 8, &config::gamepad_hint(loc.settings_hint), Color::DarkGray, Color::Black);
    buf.print_centered(cy + 9, &config::gamepad_hint(loc.back_esc), Color::DarkGray, Color::Black);
}

// ══════════════════════════════════════════════════════
//  PANTALLA DE KEY BINDINGS
// ══════════════════════════════════════════════════════

fn draw_keybindings_screen(buf: &mut Buffer, config: &Config, loc: &Locale, cursor: usize, awaiting: bool) {
    let full = Rect::full(buf.width(), buf.height());
    buf.draw_double_box(full, Color::DarkCyan, Color::Black);
    buf.draw_box_title(full, loc.keybindings_title, Color::Yellow, Color::Black);

    let cy = buf.height() / 2;
    let start_y = cy.saturating_sub((NUM_ACTIONS as u16) / 2 + 1);
    let x = buf.width() / 5;

    for (i, action) in GameAction::ALL.iter().enumerate() {
        let y = start_y + i as u16;
        if y >= buf.height().saturating_sub(3) { break; }

        let is_sel = i == cursor;
        let bg = if is_sel { Color::DarkGray } else { Color::Black };
        let fg = if is_sel { Color::Yellow } else { Color::Gray };

        let action_label = i18n::action_name(action.index(), loc);
        let primary = config::key_display_name(&config.keys.primary[action.index()]);
        let secondary = config.keys.secondary[action.index()]
            .as_ref()
            .map(|k| config::key_display_name(k))
            .unwrap_or_default();

        let binding_text = if secondary.is_empty() {
            format!("[{}]", primary)
        } else {
            format!("[{}] / [{}]", primary, secondary)
        };

        if is_sel {
            for dx in 0..buf.width().saturating_sub(4) {
                buf.set(x.saturating_sub(1) + dx, y, Cell::new(' ', Color::Black, bg));
            }
        }

        // Action name on left, key binding on right.
        buf.print(x, y, action_label, fg, bg);
        let key_x = x + 22;
        if is_sel && awaiting {
            buf.print(key_x, y, loc.press_key_hint, Color::Red, bg);
        } else {
            buf.print(key_x, y, &binding_text, Color::Cyan, bg);
        }
    }

    // Controles.
    let hint_y = buf.height().saturating_sub(3);
    buf.print_centered(hint_y, &config::gamepad_hint(loc.keybind_hint), Color::DarkGray, Color::Black);
    buf.print_centered(hint_y + 1, &config::gamepad_hint(&format!("{}  |  {}", loc.reset_keys, loc.back_esc)), Color::DarkGray, Color::Black);
}

// ══════════════════════════════════════════════════════
//  PANTALLA DE CREACIÓN DE PERSONAJE (estilo Fallout 1)
// ══════════════════════════════════════════════════════

/// Calificación textual de un atributo al estilo Fallout 1.
fn attr_rating<'a>(val: i32, loc: &'a Locale) -> (&'a str, Color) {
    match val {
        1      => (loc.rating_terrible, Color::Red),
        2      => (loc.rating_bad,      Color::Red),
        3      => (loc.rating_normal,   Color::Gray),
        4      => (loc.rating_normal,   Color::Gray),
        5      => (loc.rating_good,     Color::Green),
        6      => (loc.rating_great,    Color::Green),
        7..=8  => (loc.rating_grand,    Color::Cyan),
        9      => (loc.rating_heroic,   Color::Yellow),
        _      => (loc.rating_heroic,   Color::Yellow),
    }
}

/// Dibuja una línea horizontal con caracteres de caja simple.
fn draw_hline(buf: &mut Buffer, x: u16, y: u16, w: u16, fg: Color, bg: Color) {
    for dx in 0..w {
        buf.set(x + dx, y, Cell::new('─', fg, bg));
    }
}

fn draw_chargen_screen(buf: &mut Buffer, loc: &Locale, cg: &ChargenState) {
    let w = buf.width();
    let h = buf.height();

    // ── Marco exterior (doble línea) ──
    let full = Rect::full(w, h);
    buf.draw_double_box(full, Color::DarkCyan, Color::Black);
    buf.draw_box_title(full, loc.chargen_title, Color::Yellow, Color::Black);

    // ── Distribución de columnas ──
    // Col izquierda: atributos.  Col centro: info / don.  Col derecha: destrezas.
    let col_l_x: u16 = 2;                        // Inicio col izquierda
    let col_l_w: u16 = (w / 3).min(22);          // Ancho col izquierda
    let col_r_x: u16 = w - col_l_w - 2;          // Inicio col derecha
    let col_r_w: u16 = col_l_w;                   // Ancho col derecha
    let col_c_x: u16 = col_l_x + col_l_w + 1;   // Inicio col centro
    let col_c_w: u16 = col_r_x.saturating_sub(col_c_x).saturating_sub(1);

    let panel_y: u16 = 2;  // Y del inicio de paneles
    let panel_h: u16 = h.saturating_sub(7);  // Altura hasta la barra de hints

    // ── Panel izquierdo: ATRIBUTOS ──
    let attr_rect = Rect::new(col_l_x, panel_y, col_l_w, panel_h);
    draw_attr_panel(buf, loc, cg, attr_rect);

    // ── Panel central: INFO + DON ──
    let center_rect = Rect::new(col_c_x, panel_y, col_c_w, panel_h);
    draw_center_panel(buf, loc, cg, center_rect);

    // ── Panel derecho: DESTREZAS ──
    let skill_rect = Rect::new(col_r_x, panel_y, col_r_w, panel_h);
    draw_skill_panel(buf, loc, cg, skill_rect);

    // ── Barra inferior de acciones ──
    let bar_y = h.saturating_sub(3);
    // Separador
    buf.set(0, bar_y, Cell::new('╠', Color::DarkCyan, Color::Black));
    for dx in 1..w - 1 { buf.set(dx, bar_y, Cell::new('═', Color::DarkCyan, Color::Black)); }
    buf.set(w - 1, bar_y, Cell::new('╣', Color::DarkCyan, Color::Black));

    let hint_y = bar_y + 1;
    let hints = match cg.phase {
        ChargenPhase::ClassSelect => loc.cg_nav_select,
        ChargenPhase::Attributes => if cg.free_points == 0 {
            loc.cg_nav_attrs_done
        } else {
            loc.cg_nav_attrs
        },
        ChargenPhase::Perk => loc.cg_nav_perk,
        ChargenPhase::TagSkills => if cg.sheet.tag_count() == 3 {
            loc.cg_nav_tags_done
        } else {
            loc.cg_nav_tags
        },
        ChargenPhase::Summary => loc.cg_nav_summary,
    };
    buf.print_centered(hint_y, &config::gamepad_hint(hints), Color::DarkGray, Color::Black);
}

// ── Panel izquierdo: Atributos ──

fn draw_attr_panel(buf: &mut Buffer, loc: &Locale, cg: &ChargenState, r: Rect) {
    let active = matches!(cg.phase, ChargenPhase::Attributes | ChargenPhase::ClassSelect);
    let border_fg = if active { Color::Green } else { Color::DarkGray };
    buf.draw_box(r, border_fg, Color::Black);

    // Título del panel
    let title = if matches!(cg.phase, ChargenPhase::ClassSelect) { loc.chargen_class } else { loc.chargen_attrs };
    let title_fg = if active { Color::Yellow } else { Color::Gray };
    let tlen = title.chars().count() as u16;
    let tx = r.x + (r.width.saturating_sub(tlen + 2)) / 2;
    buf.print(tx, r.y, &format!(" {} ", title), title_fg, Color::Black);

    let inner = r.inner();
    let x = inner.x;
    let mut y = inner.y;

    if matches!(cg.phase, ChargenPhase::ClassSelect) {
        // Mostrar selector de clase
        let options = [
            loc.class_soldier,
            loc.class_archer,
            loc.class_mage,
            loc.chargen_custom,
            loc.chargen_random,
        ];
        for (i, opt) in options.iter().enumerate() {
            let is_sel = i == cg.cursor;
            let bg = if is_sel { Color::DarkGray } else { Color::Black };
            let fg = if is_sel { Color::Yellow } else { Color::Gray };
            let prefix = if is_sel { "►" } else { " " };

            // Highlight row
            if is_sel {
                for dx in 0..inner.width { buf.set(x + dx, y, Cell::new(' ', Color::Black, bg)); }
            }
            buf.print(x, y, &format!("{} {}", prefix, opt), fg, bg);
            y += 1;
        }

        // Previsualizar atributos si es clase predefinida
        y += 1;
        if cg.cursor < 3 {
            let a = crate::game::entity::chargen::CharClass::PRESETS[cg.cursor].base_attrs();
            draw_attr_list_mini(buf, loc, x, y, inner.width, &a);
        }
    } else {
        // Mostrar los 6 atributos con barras/calificación
        let attrs = [
            (loc.str_label, cg.sheet.attrs.strength),
            (loc.dex_label, cg.sheet.attrs.dexterity),
            (loc.int_label, cg.sheet.attrs.intelligence),
            (loc.lck_label, cg.sheet.attrs.luck),
            (loc.cha_label, cg.sheet.attrs.charisma),
            (loc.mnd_label, cg.sheet.attrs.mind),
        ];
        let editing = matches!(cg.phase, ChargenPhase::Attributes);

        for (i, (label, val)) in attrs.iter().enumerate() {
            let is_sel = editing && i == cg.cursor;
            let bg = if is_sel { Color::DarkGray } else { Color::Black };

            if is_sel {
                for dx in 0..inner.width { buf.set(x + dx, y, Cell::new(' ', Color::Black, bg)); }
            }

            // Abreviatura + valor (ej: "FUE-06")
            let abbr = format!("{}-{:02}", label, val);
            let abbr_fg = if is_sel { Color::Yellow } else { Color::White };
            buf.print(x, y, &abbr, abbr_fg, bg);

            // Calificación (ej: "Bueno")
            let (rating, rating_fg) = attr_rating(*val, loc);
            buf.print(x + 7, y, rating, rating_fg, bg);

            // Flechas si está editando
            if is_sel {
                let arrow_x = x + inner.width.saturating_sub(4);
                buf.print(arrow_x, y, "◄ ►", Color::DarkCyan, bg);
            }

            y += 1;
        }

        // Puntos libres
        y += 1;
        if cg.free_points > 0 {
            let pts = i18n::fmt1(loc.chargen_free_pts, &cg.free_points.to_string());
            buf.print(x, y, &pts, Color::Cyan, Color::Black);
        } else if editing {
            buf.print(x, y, loc.chargen_done, Color::Green, Color::Black);
        }
    }
}

/// Dibuja atributos en miniatura (previsualización de clase).
fn draw_attr_list_mini(buf: &mut Buffer, loc: &Locale, x: u16, mut y: u16, _w: u16, a: &crate::game::entity::entity::Attributes) {
    let attrs = [
        (loc.str_label, a.strength),
        (loc.dex_label, a.dexterity),
        (loc.int_label, a.intelligence),
        (loc.lck_label, a.luck),
        (loc.cha_label, a.charisma),
        (loc.mnd_label, a.mind),
    ];
    for (label, val) in &attrs {
        let (rating, fg) = attr_rating(*val, loc);
        buf.print(x, y, &format!("{}-{:02} {}", label, val, rating), fg, Color::Black);
        y += 1;
    }
}

// ── Panel central: Info + Don ──

fn draw_center_panel(buf: &mut Buffer, loc: &Locale, cg: &ChargenState, r: Rect) {
    let active_perk = matches!(cg.phase, ChargenPhase::Perk);
    let border_fg = if active_perk { Color::Green } else { Color::DarkGray };
    buf.draw_box(r, border_fg, Color::Black);

    // Título
    let title = loc.chargen_perk;
    let title_fg = if active_perk { Color::Yellow } else { Color::Gray };
    let tlen = title.chars().count() as u16;
    let tx = r.x + (r.width.saturating_sub(tlen + 2)) / 2;
    buf.print(tx, r.y, &format!(" {} ", title), title_fg, Color::Black);

    let inner = r.inner();
    let x = inner.x;
    let mut y = inner.y;

    // Clase
    let class_name = match cg.sheet.class {
        crate::game::entity::chargen::CharClass::Soldier => loc.class_soldier,
        crate::game::entity::chargen::CharClass::Archer => loc.class_archer,
        crate::game::entity::chargen::CharClass::Mage => loc.class_mage,
        crate::game::entity::chargen::CharClass::Custom => loc.chargen_custom,
    };
    buf.print(x, y, &format!("{}: {}", loc.chargen_class, class_name), Color::White, Color::Black);
    y += 2;

    // Separador
    draw_hline(buf, r.x + 1, y, r.width.saturating_sub(2), Color::DarkGray, Color::Black);
    y += 1;

    // Listado de perks
    if active_perk {
        for i in 0..5 {
            let is_sel = i == cg.cursor;
            let bg = if is_sel { Color::DarkGray } else { Color::Black };
            let fg = if is_sel { Color::Yellow } else { Color::Gray };
            let prefix = if is_sel { "►" } else { " " };

            if is_sel {
                for dx in 0..inner.width { buf.set(x + dx, y, Cell::new(' ', Color::Black, bg)); }
            }
            buf.print(x, y, &format!("{} {}", prefix, i18n::perk_name(i, loc)), fg, bg);
            y += 1;
        }

        // Descripción del seleccionado
        y += 1;
        draw_hline(buf, r.x + 1, y, r.width.saturating_sub(2), Color::DarkGray, Color::Black);
        y += 1;
        let desc = i18n::perk_desc(cg.cursor, loc);
        let desc_rect = Rect::new(x, y, inner.width, inner.height.saturating_sub(y - inner.y));
        buf.print_wrap(desc_rect, desc, Color::Cyan, Color::Black);
    } else {
        // Mostrar don seleccionado (o "---")
        buf.print(x, y, loc.perk_label, Color::DarkGray, Color::Black);
        let perk_off = loc.perk_label.len() as u16 + 1;
        if let Some(perk) = cg.sheet.perk {
            let pname = i18n::perk_name(perk.index(), loc);
            buf.print(x + perk_off, y, pname, Color::Green, Color::Black);
            y += 2;
            let desc = i18n::perk_desc(perk.index(), loc);
            let desc_rect = Rect::new(x, y, inner.width, inner.height.saturating_sub(y - inner.y));
            buf.print_wrap(desc_rect, desc, Color::DarkGray, Color::Black);
        } else {
            buf.print(x + perk_off, y, "---", Color::DarkGray, Color::Black);
        }
    }
}

// ── Panel derecho: Destrezas ──

fn draw_skill_panel(buf: &mut Buffer, loc: &Locale, cg: &ChargenState, r: Rect) {
    let active = matches!(cg.phase, ChargenPhase::TagSkills);
    let border_fg = if active { Color::Green } else { Color::DarkGray };
    buf.draw_box(r, border_fg, Color::Black);

    // Título
    let tagged = cg.sheet.tag_count();
    let title = if active {
        format!(" {} ({}/3) ", loc.chargen_tags, tagged)
    } else {
        format!(" {} ", loc.chargen_tags)
    };
    let title_fg = if active { Color::Yellow } else { Color::Gray };
    let tlen = title.chars().count() as u16;
    let tx = r.x + (r.width.saturating_sub(tlen)) / 2;
    buf.print(tx, r.y, &title, title_fg, Color::Black);

    let inner = r.inner();
    let x = inner.x;
    let mut y = inner.y;

    // Listar las 6 destrezas
    for i in 0..6 {
        let is_sel = active && i == cg.cursor;
        let is_tagged = cg.sheet.tag_skills[i];
        let bg = if is_sel { Color::DarkGray } else { Color::Black };

        let fg = if is_tagged { Color::Green }
                 else if is_sel { Color::Yellow }
                 else { Color::Gray };

        if is_sel {
            for dx in 0..inner.width { buf.set(x + dx, y, Cell::new(' ', Color::Black, bg)); }
        }

        let prefix = if is_sel { "►" } else { " " };
        let name = i18n::skill_name(i, loc);
        let val = cg.sheet.skills[i];
        let tag_mark = if is_tagged { "★" } else { " " };

        // Formato: "► Cuerpo a cuerpo  10 ★" truncado al ancho
        let line = format!("{} {:<14} {:>2} {}", prefix, name, val, tag_mark);
        buf.print(x, y, &line, fg, bg);

        y += 1;
    }

    // Si está en modo resumen, añadir separador y título TAG SKILLS
    if matches!(cg.phase, ChargenPhase::Summary) && tagged > 0 {
        y += 1;
        draw_hline(buf, r.x + 1, y, r.width.saturating_sub(2), Color::DarkGray, Color::Black);
        y += 1;
        buf.print(x, y, &format!("{}: {}", loc.chargen_tag, tagged), Color::Green, Color::Black);
    }
}

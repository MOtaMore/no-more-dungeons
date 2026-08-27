use super::settings::{SettingsScreen, SettingsTab};
use super::state::MenuState;
use crate::engine::{Color, Glyph, Terminal, STYLE_BOLD};
use crate::game::config::Config;
use crate::game::i18n::{self, t, tf, Language};
use crate::game::save;

// ── Color palette for menu ──
const BG: Color = Color::Black;
const BORDER: Color = Color::DarkCyan;
const TITLE_FG: Color = Color::White;
const NORMAL_FG: Color = Color::Gray;
const SELECTED_FG: Color = Color::White;
const SELECTED_BG: Color = Color::DarkBlue;
const DIM_FG: Color = Color::DarkGray;
const ACCENT: Color = Color::DarkCyan;
const VALUE_FG: Color = Color::Yellow;
const ON_FG: Color = Color::Green;
const OFF_FG: Color = Color::Red;
const BAR_FULL: Color = Color::DarkGreen;
const BAR_EMPTY: Color = Color::DarkGray;
const KEY_FG: Color = Color::DarkYellow;

/// Main entry point: draws whichever menu screen is active.
pub fn draw_menu(terminal: &mut Terminal, menu: &MenuState, config: &Config) {
    terminal.clear();

    if let Some(settings) = menu.settings() {
        draw_settings(terminal, settings, config);
    } else if menu.is_on_load_select() {
        draw_load_select(terminal, menu);
    } else {
        draw_main_menu(terminal, menu);
    }

    // Footer hint
    let w = terminal.width();
    let h = terminal.height();
    let hint = t(if menu.is_on_main() {
        "[W/S] Navigate  [Enter] Select  [Esc] Quit"
    } else if menu.is_on_load_select() {
        "[W/S] Navigate  [Enter] Load  [Esc] Back"
    } else {
        "[TAB] Tab  [W/S] Navigate  [A/D] Adjust  [Enter] Toggle  [Esc] Back"
    });
    let hint_x = w.saturating_sub(hint.chars().count() as u32) / 2;
    terminal.print(hint_x, h - 2, &hint, DIM_FG, BG);
}

// ═══════════════════════════════════════════════════════════════════
//  Main menu
// ═══════════════════════════════════════════════════════════════════

fn draw_main_menu(terminal: &mut Terminal, menu: &MenuState) {
    let w = terminal.width();
    let h = terminal.height();

    // ── Decorative border around the whole screen ──
    terminal.draw_double_box(0, 0, w, h, BORDER, BG);

    // ── Title art (drawn AFTER border so the fill doesn't erase it) ──
    draw_title(terminal, w, 4);

    let entries = menu.main_entries();

    // ── Menu entries (centered) ──
    let menu_y_start = h / 2 - 1;
    let box_w = 30u32;
    let box_h = entries.len() as u32 + 4;
    let box_x = (w - box_w) / 2;
    let box_y = menu_y_start - 1;

    terminal.draw_box(box_x, box_y, box_w, box_h, BORDER, BG);

    for (i, label) in entries.iter().enumerate() {
        let y = menu_y_start + 1 + i as u32;
        let is_selected = menu.main_cursor() == i;
        let label = t(label);

        let fg;
        let bg;
        if is_selected {
            fg = SELECTED_FG;
            bg = SELECTED_BG;
            terminal.fill(box_x + 1, y, box_w - 2, 1, ' ', fg, bg);
            terminal.set(
                box_x + 2,
                y,
                Glyph::styled('>', fg, bg, STYLE_BOLD),
            );
            terminal.print(box_x + 4, y, &label, fg, bg);
        } else {
            fg = NORMAL_FG;
            bg = BG;
            terminal.print(box_x + 4, y, &label, fg, bg);
        }
    }

    // ── Version ──
    terminal.print(2, h - 2, "v0.4.3", DIM_FG, BG);
}

// ═══════════════════════════════════════════════════════════════════
//  Load-select screen (save slots)
// ═══════════════════════════════════════════════════════════════════

fn draw_load_select(terminal: &mut Terminal, menu: &MenuState) {
    let w = terminal.width();
    let h = terminal.height();

    terminal.draw_double_box(0, 0, w, h, BORDER, BG);

    let title = t("Load Game");
    terminal.print_centered(2, &title, TITLE_FG, BG);
    terminal.draw_hsep(1, 3, w - 2, BORDER, BG);

    let slots = save::list_slots();
    let box_w = 50u32.min(w - 4);
    let slot_h = 4u32;
    let total_h = slots.len() as u32 * slot_h + 2;
    let box_x = (w - box_w) / 2;
    let box_y = (h - total_h) / 2;

    for (i, slot) in slots.iter().enumerate() {
        let y = box_y + i as u32 * slot_h;
        let is_selected = menu.load_cursor() == i;

        let fg = if is_selected { SELECTED_FG } else { NORMAL_FG };
        let bg_color = if is_selected { SELECTED_BG } else { BG };

        // Slot box
        terminal.draw_box(box_x, y, box_w, slot_h, if is_selected { ACCENT } else { BORDER }, BG);

        if is_selected {
            terminal.fill(box_x + 1, y + 1, box_w - 2, slot_h - 2, ' ', fg, bg_color);
        }

        match slot {
            Some(info) => {
                let line1 = tf("Slot {n} - {name}", &[("n", &(i + 1).to_string()), ("name", &info.name)]);
                let line2 = tf(
                    "Floor {floor} | {zone} | Turn {turn}",
                    &[
                        ("floor", &info.floor.to_string()),
                        ("zone", &info.zone),
                        ("turn", &info.turn.to_string()),
                    ],
                );
                terminal.print(box_x + 2, y + 1, &line1, fg, bg_color);
                terminal.print(box_x + 2, y + 2, &line2, if is_selected { VALUE_FG } else { DIM_FG }, bg_color);
            }
            None => {
                let line = tf("Slot {n} - Empty", &[("n", &(i + 1).to_string())]);
                terminal.print(box_x + 2, y + 1, &line, DIM_FG, bg_color);
            }
        }
    }
}

fn draw_title(terminal: &mut Terminal, screen_w: u32, y_start: u32) {
    // Stylized title — matching the original legacy look
    let lines: &[(&str, Color)] = &[
        ("===============================", Color::DarkCyan),
        ("",                               Color::Black),
        ("N O   M O R E",                 Color::Yellow),
        ("D U N G E O N S",               Color::Red),
        ("",                               Color::Black),
        ("===============================", Color::DarkCyan),
    ];

    for (i, &(text, fg)) in lines.iter().enumerate() {
        let y = y_start + i as u32;
        if text.is_empty() { continue; }
        let line_len = text.chars().count() as u32;
        let x = screen_w.saturating_sub(line_len) / 2;
        for (j, ch) in text.chars().enumerate() {
            terminal.set(
                x + j as u32,
                y,
                Glyph::styled(ch, fg, BG, if fg == Color::Yellow || fg == Color::Red { STYLE_BOLD } else { STYLE_NONE }),
            );
        }
    }
}

// We need STYLE_NONE for the title drawing
use crate::engine::STYLE_NONE;

// ═══════════════════════════════════════════════════════════════════
//  Settings screen
// ═══════════════════════════════════════════════════════════════════

fn draw_settings(terminal: &mut Terminal, settings: &SettingsScreen, config: &Config) {
    let w = terminal.width();
    let h = terminal.height();

    // Outer border
    terminal.draw_double_box(0, 0, w, h, BORDER, BG);

    // Title
    let title = t("Settings");
    terminal.print_centered(2, &title, TITLE_FG, BG);
    terminal.draw_hsep(1, 3, w - 2, BORDER, BG);

    // ── Tab bar ──
    draw_tab_bar(terminal, settings.tab, 5);

    // ── Content area ──
    let content_y = 8u32;
    let content_x = 6u32;
    let content_w = w - 12;

    // Box around content
    terminal.draw_box(4, 7, content_w + 4, h - 12, BORDER, BG);

    match settings.tab {
        SettingsTab::Graphics => draw_graphics_tab(terminal, settings, config, content_x, content_y, content_w),
        SettingsTab::Controls => draw_controls_tab(terminal, content_x, content_y, content_w),
        SettingsTab::Sound => draw_sound_tab(terminal, settings, config, content_x, content_y, content_w),
        SettingsTab::Language => draw_language_tab(terminal, settings, config, content_x, content_y, content_w),
        SettingsTab::Textures => draw_textures_tab(terminal, settings, config, content_x, content_y, content_w),
    }
}

// ── Textures tab ──

fn draw_textures_tab(
    terminal: &mut Terminal,
    settings: &SettingsScreen,
    config: &Config,
    x: u32,
    y: u32,
    _w: u32,
) {
    let mut cy = y + 1;

    let hdr = t("Textures");
    terminal.print(x, cy, &hdr, ACCENT, BG);
    cy += 2;

    let packs = crate::game::texturepack::list_packs();

    // Row 0: the active pack.
    let selected = settings.row == 0;
    let row_fg = if selected { SELECTED_FG } else { NORMAL_FG };
    let row_bg = if selected { SELECTED_BG } else { BG };
    if selected {
        terminal.fill(x - 1, cy, 56, 1, ' ', row_fg, row_bg);
        terminal.set(x - 1, cy, Glyph::styled('>', row_fg, row_bg, STYLE_BOLD));
    }

    let label = t("Texture Pack");
    terminal.print(x + 1, cy, &label, row_fg, row_bg);

    let current = match &config.texture_pack {
        None => t("Off (ASCII)"),
        Some(name) => name.clone(),
    };
    let shown = i18n::fit(&current, 20);
    terminal.print(x + 22, cy, "<", DIM_FG, row_bg);
    terminal.print(x + 24, cy, &format!("{:^20}", shown), VALUE_FG, row_bg);
    terminal.print(x + 45, cy, ">", DIM_FG, row_bg);
    cy += 2;

    // The list of what's installed, with the active entry marked.
    let off_marker = if config.texture_pack.is_none() { '>' } else { ' ' };
    let off_fg = if config.texture_pack.is_none() { VALUE_FG } else { DIM_FG };
    terminal.print(x + 1, cy, &format!("{} {}", off_marker, t("Off (ASCII)")), off_fg, BG);
    cy += 1;

    for name in packs.iter().take(8) {
        let is_current = config.texture_pack.as_deref() == Some(name.as_str());
        let marker = if is_current { '>' } else { ' ' };
        let fg = if is_current { VALUE_FG } else { DIM_FG };
        terminal.print(x + 1, cy, &format!("{} {}", marker, i18n::fit(name, 34)), fg, BG);
        cy += 1;
    }
    cy += 1;

    if packs.is_empty() {
        let empty = t("No packs installed.");
        terminal.print(x + 1, cy, &empty, DIM_FG, BG);
        cy += 1;
        let hint = t("Drop a pack folder into `texturepacks/`");
        terminal.print(x + 1, cy, &hint, DIM_FG, BG);
        cy += 1;
        let hint2 = t("next to the game executable.");
        terminal.print(x + 1, cy, &hint2, DIM_FG, BG);
        cy += 2;
    }

    let note = t("Each pack folder needs a pack.txt describing its");
    terminal.print(x + 1, cy, &note, DIM_FG, BG);
    cy += 1;
    let note2 = t("tile size and sprite order. See TEXTURE_PACKS.md.");
    terminal.print(x + 1, cy, &note2, DIM_FG, BG);
}

fn draw_tab_bar(terminal: &mut Terminal, active: SettingsTab, y: u32) {
    let w = terminal.width();
    let tabs = SettingsTab::ALL;
    // Fit the bar to the terminal rather than assuming it: at five tabs a
    // fixed 20-cell width overflows an 80-column window and the centring
    // subtraction below would underflow.
    let tab_w = (w.saturating_sub(2) / tabs.len() as u32).clamp(8, 20);
    let total_w = tab_w * tabs.len() as u32;
    let start_x = w.saturating_sub(total_w) / 2;

    for (i, tab) in tabs.iter().enumerate() {
        let x = start_x + i as u32 * tab_w;
        let is_active = *tab == active;

        let label = t(tab.label());
        if is_active {
            // Active tab: bright background
            terminal.fill(x, y, tab_w, 1, ' ', SELECTED_FG, SELECTED_BG);
            let lx = x + (tab_w - label.chars().count() as u32) / 2;
            terminal.print(lx, y, &label, SELECTED_FG, SELECTED_BG);
        } else {
            // Inactive tab
            terminal.fill(x, y, tab_w, 1, ' ', DIM_FG, BG);
            let lx = x + (tab_w - label.chars().count() as u32) / 2;
            terminal.print(lx, y, &label, DIM_FG, BG);
        }

        // Separator between tabs
        if i < tabs.len() - 1 {
            terminal.put_char(x + tab_w - 1, y, '│', BORDER, BG);
        }
    }

    // Tab indicator line
    terminal.draw_hsep(start_x, y + 1, total_w, BORDER, BG);
}

// ── Graphics tab ──

fn draw_graphics_tab(
    terminal: &mut Terminal,
    settings: &SettingsScreen,
    config: &Config,
    x: u32,
    y: u32,
    _w: u32,
) {
    let mut cy = y + 1;

    // Section header
    let hdr = t("Graphics");
    terminal.print(x, cy, &hdr, ACCENT, BG);
    cy += 2;

    // Row 0: CRT Filter toggle
    {
        let selected = settings.row == 0;
        let row_fg = if selected { SELECTED_FG } else { NORMAL_FG };
        let row_bg = if selected { SELECTED_BG } else { BG };

        if selected {
            terminal.fill(x - 1, cy, 50, 1, ' ', row_fg, row_bg);
            terminal.set(x - 1, cy, Glyph::styled('>', row_fg, row_bg, STYLE_BOLD));
        }

        let label = t("CRT Filter");
        terminal.print(x + 1, cy, &label, row_fg, row_bg);

        let (state_word, state_fg) = if config.crt_enabled {
            (t("ON"), ON_FG)
        } else {
            (t("OFF"), OFF_FG)
        };
        let state_str = format!("{:^4}", state_word);
        terminal.print(x + 22, cy, "<", DIM_FG, row_bg);
        terminal.print(x + 24, cy, &state_str, state_fg, row_bg);
        terminal.print(x + 28, cy, ">", DIM_FG, row_bg);
    }
    cy += 2;

    // Row 1: CRT Type
    {
        let selected = settings.row == 1;
        let row_fg = if selected { SELECTED_FG } else { NORMAL_FG };
        let row_bg = if selected { SELECTED_BG } else { BG };

        if selected {
            terminal.fill(x - 1, cy, 50, 1, ' ', row_fg, row_bg);
            terminal.set(x - 1, cy, Glyph::styled('>', row_fg, row_bg, STYLE_BOLD));
        }

        let label = t("CRT Type");
        terminal.print(x + 1, cy, &label, row_fg, row_bg);

        let type_name = t(match config.crt_type {
            0 => "Classic",
            1 => "Flat",
            2 => "Curved",
            _ => "Classic",
        });
        terminal.print(x + 22, cy, "<", DIM_FG, row_bg);
        let padded = format!("{:^7}", type_name);
        terminal.print(x + 24, cy, &padded, VALUE_FG, row_bg);
        terminal.print(x + 31, cy, ">", DIM_FG, row_bg);
    }
    cy += 2;

    // Row 2: Curvature slider
    {
        let selected = settings.row == 2;
        let row_fg = if selected { SELECTED_FG } else { NORMAL_FG };
        let row_bg = if selected { SELECTED_BG } else { BG };
        let bar_w = 20u32;

        if selected {
            terminal.fill(x - 1, cy, 60, 1, ' ', row_fg, row_bg);
            terminal.set(x - 1, cy, Glyph::styled('>', row_fg, row_bg, STYLE_BOLD));
        }

        let label = t("Curvature");
        terminal.print(x + 1, cy, &label, row_fg, row_bg);

        let bar_x = x + 25;
        terminal.print(bar_x - 2, cy, "<", DIM_FG, row_bg);
        draw_volume_bar(terminal, bar_x, cy, bar_w, config.crt_curvature, row_bg);
        terminal.print(bar_x + bar_w, cy, ">", DIM_FG, row_bg);

        let val_str = format!("{:3}%", config.crt_curvature);
        terminal.print(bar_x + bar_w + 2, cy, &val_str, VALUE_FG, row_bg);
    }
    cy += 2;

    // Row 3: Vignette slider
    {
        let selected = settings.row == 3;
        let row_fg = if selected { SELECTED_FG } else { NORMAL_FG };
        let row_bg = if selected { SELECTED_BG } else { BG };
        let bar_w = 20u32;

        if selected {
            terminal.fill(x - 1, cy, 60, 1, ' ', row_fg, row_bg);
            terminal.set(x - 1, cy, Glyph::styled('>', row_fg, row_bg, STYLE_BOLD));
        }

        let label = t("Vignette");
        terminal.print(x + 1, cy, &label, row_fg, row_bg);

        let bar_x = x + 25;
        terminal.print(bar_x - 2, cy, "<", DIM_FG, row_bg);
        draw_volume_bar(terminal, bar_x, cy, bar_w, config.crt_vignette, row_bg);
        terminal.print(bar_x + bar_w, cy, ">", DIM_FG, row_bg);

        let val_str = format!("{:3}%", config.crt_vignette);
        terminal.print(bar_x + bar_w + 2, cy, &val_str, VALUE_FG, row_bg);
    }
    cy += 2;

    // Row 4: Intensity slider
    {
        let selected = settings.row == 4;
        let row_fg = if selected { SELECTED_FG } else { NORMAL_FG };
        let row_bg = if selected { SELECTED_BG } else { BG };
        let bar_w = 20u32;

        if selected {
            terminal.fill(x - 1, cy, 60, 1, ' ', row_fg, row_bg);
            terminal.set(x - 1, cy, Glyph::styled('>', row_fg, row_bg, STYLE_BOLD));
        }

        let label = t("Intensity");
        terminal.print(x + 1, cy, &label, row_fg, row_bg);

        let bar_x = x + 25;
        terminal.print(bar_x - 2, cy, "<", DIM_FG, row_bg);
        draw_volume_bar(terminal, bar_x, cy, bar_w, config.crt_intensity, row_bg);
        terminal.print(bar_x + bar_w, cy, ">", DIM_FG, row_bg);

        let val_str = format!("{:3}%", config.crt_intensity);
        terminal.print(bar_x + bar_w + 2, cy, &val_str, VALUE_FG, row_bg);
    }
    cy += 3;

    let line1 = t("Simulates the curvature and scanlines");
    terminal.print(x + 1, cy, &line1, DIM_FG, BG);
    cy += 1;
    let line2 = t("of a classic CRT monitor.");
    terminal.print(x + 1, cy, &line2, DIM_FG, BG);
}

// ── Controls tab ──

fn draw_controls_tab(terminal: &mut Terminal, x: u32, y: u32, _w: u32) {
    let mut cy = y + 1;

    let hdr = t("Controls");
    terminal.print(x, cy, &hdr, ACCENT, BG);
    cy += 2;

    // Keyboard and gamepad share one table — a generic gamepad (4 face
    // buttons, 2 bumpers, 2 triggers, Select/Start, D-pad, both sticks) maps
    // onto every one of these bindings, so there's no separate "gamepad
    // isn't supported here" case to call out anymore.
    let kx = x + 36;
    let gx = x + 56;
    terminal.print(kx, cy, &t("Keyboard"), ACCENT, BG);
    terminal.print(gx, cy, &t("Gamepad"), ACCENT, BG);
    cy += 2;

    // (label, keyboard keys, gamepad button) — kept in lockstep with
    // `draw::draw_controls_guide` and `input::gamepad::button_to_key`.
    let bindings: &[(&str, &str, &str)] = &[
        ("Move", "W A S D / Arrows", "D-Pad / Sticks"),
        ("Wait turn", ". / Space", "-"),
        ("Interact / Descend stairs", "E", "X"),
        ("Attack (melee or ranged)", "F", "A"),
        ("Weapon special ability", "Q", "LB"),
        ("Inventory", "I", "RB"),
        ("Character sheet", "C", "RT"),
        ("Visible Enemies", "V", "Select/Back"),
        ("Controls guide", "G", "Start"),
        ("Save game", "Ctrl+S", "-"),
        ("Cycle target / switch panel", "TAB", "LT"),
        ("Confirm", "Enter", "Y"),
        ("Cancel / back", "Escape", "B"),
        ("Scroll messages", "PgUp / PgDn", "-"),
    ];

    for (label, keys, pad) in bindings {
        let label = i18n::fit(&t(label), 34);
        terminal.print(x + 1, cy, &label, NORMAL_FG, BG);
        terminal.print(kx, cy, keys, KEY_FG, BG);
        terminal.print(gx, cy, pad, KEY_FG, BG);
        cy += 1;
    }

    cy += 2;
    let note = t("Controls are not configurable in this version.");
    terminal.print(x + 1, cy, &note, DIM_FG, BG);
    cy += 1;
    let gp_note = t("Gamepad face buttons shown by position (A=South/B=East/X=West/Y=North).");
    terminal.print(x + 1, cy, &gp_note, DIM_FG, BG);
}

// ── Sound tab ──

fn draw_sound_tab(
    terminal: &mut Terminal,
    settings: &SettingsScreen,
    config: &Config,
    x: u32,
    y: u32,
    _w: u32,
) {
    let mut cy = y + 1;

    let hdr = t("Sound");
    terminal.print(x, cy, &hdr, ACCENT, BG);
    cy += 2;

    let rows: &[(&str, u8)] = &[
        ("Music", config.music_volume),
        ("Sound Effects", config.sfx_volume),
        ("Ambient", config.ambient_volume),
    ];

    for (i, (label, volume)) in rows.iter().enumerate() {
        let selected = settings.row == i;
        let row_fg = if selected { SELECTED_FG } else { NORMAL_FG };
        let row_bg = if selected { SELECTED_BG } else { BG };
        let bar_w = 20u32;

        if selected {
            terminal.fill(x - 1, cy, 60, 1, ' ', row_fg, row_bg);
            terminal.set(x - 1, cy, Glyph::styled('>', row_fg, row_bg, STYLE_BOLD));
        }

        let label = t(label);
        terminal.print(x + 1, cy, &label, row_fg, row_bg);

        // Volume bar
        let bar_x = x + 25;
        terminal.print(bar_x - 2, cy, "<", DIM_FG, row_bg);
        draw_volume_bar(terminal, bar_x, cy, bar_w, *volume, row_bg);
        terminal.print(bar_x + bar_w, cy, ">", DIM_FG, row_bg);

        // Numeric value
        let vol_str = format!("{:3}%", volume);
        let vol_fg = if *volume == 0 { OFF_FG } else { VALUE_FG };
        terminal.print(bar_x + bar_w + 2, cy, &vol_str, vol_fg, row_bg);

        cy += 2;
    }

    cy += 1;
    let hint = t("[A/D] Adjust volume   [Enter] Mute/Restore");
    terminal.print(x + 1, cy, &hint, DIM_FG, BG);
}

// ── Language tab ──

fn draw_language_tab(
    terminal: &mut Terminal,
    settings: &SettingsScreen,
    config: &Config,
    x: u32,
    y: u32,
    _w: u32,
) {
    let mut cy = y + 1;

    let hdr = t("Language");
    terminal.print(x, cy, &hdr, ACCENT, BG);
    cy += 2;

    let selected = settings.row == 0;
    let row_fg = if selected { SELECTED_FG } else { NORMAL_FG };
    let row_bg = if selected { SELECTED_BG } else { BG };

    if selected {
        terminal.fill(x - 1, cy, 50, 1, ' ', row_fg, row_bg);
        terminal.set(x - 1, cy, Glyph::styled('>', row_fg, row_bg, STYLE_BOLD));
    }

    let label = t("Language");
    terminal.print(x + 1, cy, &label, row_fg, row_bg);

    let name = config.language.label();
    let padded = format!("{:^11}", name);
    terminal.print(x + 22, cy, "<", DIM_FG, row_bg);
    terminal.print(x + 24, cy, &padded, VALUE_FG, row_bg);
    terminal.print(x + 36, cy, ">", DIM_FG, row_bg);
    cy += 2;

    for (i, lang) in Language::ALL.iter().enumerate() {
        let is_current = *lang == config.language;
        let marker = if is_current { '>' } else { ' ' };
        let fg = if is_current { VALUE_FG } else { DIM_FG };
        let line = format!("{} {}", marker, lang.label());
        terminal.print(x + 1, cy + i as u32, &line, fg, BG);
    }
    cy += Language::ALL.len() as u32 + 2;

    let note = t("Changes apply immediately across the whole game.");
    terminal.print(x + 1, cy, &note, DIM_FG, BG);
}

fn draw_volume_bar(terminal: &mut Terminal, x: u32, y: u32, w: u32, volume: u8, bg: Color) {
    let filled = (w as u16 * volume as u16 / 100) as u32;
    for col in 0..w {
        let (ch, fg) = if col < filled {
            ('█', BAR_FULL)
        } else {
            ('░', BAR_EMPTY)
        };
        terminal.put_char(x + col, y, ch, fg, bg);
    }
}

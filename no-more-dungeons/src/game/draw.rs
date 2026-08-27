use crate::engine::{box_chars, Color, Glyph, Terminal, Viewport};
use crate::game::chargen::data::{Character, Subclass, STAT_NAMES, STAT_SHORT};
use crate::game::dungeon::DungeonZone;
use crate::game::entity::{Entity, EntityKind, MonsterKind};
use crate::game::inventory::Inventory;
use crate::game::item;
use crate::game::map;
use crate::game::npc;
use crate::game::potion::PotionDisguise;
use crate::game::save;
use crate::game::state::{GameLayout, GameState};
use crate::game::i18n::{self, t, tf};

pub(crate) fn apply_fov_overlay(terminal: &mut Terminal, viewport: &Viewport, game_map: &map::GameMap, px: i32, py: i32, fov_radius: i32) {
    let radius = fov_radius;
    let (min_x, min_y, max_x, max_y) = viewport.visible_bounds();
    for wy in min_y..max_y {
        for wx in min_x..max_x {
            if let Some((sx, sy)) = viewport.world_to_screen(wx, wy) {
                // `shade` mirrors each `darken` so texture-pack sprites, which
                // don't read fg/bg, dim with the rest of the scene.
                if game_map.is_visible(wx, wy) {
                    let dist_sq = (wx - px) * (wx - px) + (wy - py) * (wy - py);
                    if dist_sq > (radius - 3) * (radius - 3) {
                        let factor = 0.3 + 0.55 * (dist_sq as f32 / (radius * radius) as f32);
                        if let Some(g) = terminal.get_mut(sx, sy) {
                            g.fg = g.fg.darken(factor);
                            g.bg = g.bg.darken(factor);
                            g.shade = (factor.clamp(0.0, 1.0) * 255.0) as u8;
                        }
                    }
                } else if game_map.is_explored(wx, wy) {
                    if let Some(g) = terminal.get_mut(sx, sy) {
                        g.fg = g.fg.darken(0.75);
                        g.bg = g.bg.darken(0.75);
                        g.shade = 191;
                    }
                } else {
                    if let Some(g) = terminal.get_mut(sx, sy) {
                        g.ch = ' ';
                        g.fg = Color::Black;
                        g.bg = Color::Black;
                        g.shade = 255;
                    }
                }
            }
        }
    }
}

pub(crate) fn draw_frame(terminal: &mut Terminal, layout: &GameLayout) {
    let border_fg = Color::DarkCyan;
    let border_bg = Color::Black;

    let mw = layout.map_w + 1;
    let mh = layout.map_h + 1;
    terminal.put_char(0, 0, box_chars::TL, border_fg, border_bg);
    terminal.put_char(mw - 1, 0, box_chars::TR, border_fg, border_bg);
    terminal.put_char(0, mh - 1, box_chars::BL, border_fg, border_bg);
    terminal.put_char(mw - 1, mh - 1, box_chars::BR, border_fg, border_bg);
    for col in 1..mw - 1 {
        terminal.put_char(col, 0, box_chars::H, border_fg, border_bg);
        terminal.put_char(col, mh - 1, box_chars::H, border_fg, border_bg);
    }
    for row in 1..mh - 1 {
        terminal.put_char(0, row, box_chars::V, border_fg, border_bg);
        terminal.put_char(mw - 1, row, box_chars::V, border_fg, border_bg);
    }

    let status_title = format!(" {} ", t("Status"));
    terminal.draw_box_title(
        layout.stats_x - 1, 0,
        layout.stats_w + 1, layout.map_h + 1,
        &status_title,
        border_fg, border_bg,
    );

    let log_title = format!(" {} ", t("Log"));
    terminal.draw_box_title(
        0, layout.log_y - 1,
        layout.grid_w, layout.log_h + 2,
        &log_title,
        border_fg, border_bg,
    );
}

pub(crate) fn draw_stats_panel(
    terminal: &mut Terminal, layout: &GameLayout, character: &Character,
    inventory: &Inventory,
    hp: i32, max_hp: i32, floor: u32, gold: u32,
    bounty_target: Option<MonsterKind>, bounty_kills: u32, bounty_required: u32, bounty_reward: u32,
    level: u32, xp: u32, xp_next: u32,
) {
    let x = layout.stats_x;
    let fg = Color::Gray;
    let bg = Color::Black;
    let val = Color::White;
    let mut y = 2u32;

    terminal.print(x, y, &character.name, Color::Yellow, bg);
    y += 1;
    let zone = DungeonZone::from_floor(floor);
    let avail = layout.stats_w.saturating_sub(1) as usize;
    let floor_line = i18n::fit(&tf("F{floor} {zone}", &[("floor", &floor.to_string()), ("zone", &t(zone.name()))]), avail);
    terminal.print(x, y, &floor_line, Color::DarkYellow, bg);
    y += 1;
    let level_line = i18n::fit(&tf("Lv.{level}", &[("level", &level.to_string())]), avail);
    terminal.print(x, y, &level_line, Color::DarkYellow, bg);
    y += 1;
    terminal.draw_hsep(x, y, layout.stats_w.saturating_sub(2), Color::DarkCyan, bg);
    y += 1;

    let bar_w = layout.stats_w.saturating_sub(13).max(4);
    let hp_ratio = (hp as f32 / max_hp as f32).clamp(0.0, 1.0);
    let hp_label = t("HP:");
    terminal.print(x, y, &hp_label, fg, bg);
    terminal.draw_hbar(x + 4, y, bar_w, hp_ratio, Color::Green, Color::DarkRed, Color::DarkGreen);
    terminal.print(x + 4 + bar_w + 1, y, &format!("{}/{}", hp, max_hp), val, bg);
    y += 1;

    let xp_ratio = if xp_next > 0 { (xp as f32 / xp_next as f32).clamp(0.0, 1.0) } else { 1.0 };
    let xp_label = t("XP:");
    terminal.print(x, y, &xp_label, fg, bg);
    terminal.draw_hbar(x + 4, y, bar_w, xp_ratio, Color::Rgb(180, 140, 255), Color::Rgb(40, 30, 60), Color::Rgb(100, 80, 160));
    terminal.print(x + 4 + bar_w + 1, y, &format!("{}/{}", xp, xp_next), val, bg);
    y += 1;

    terminal.print(x, y, &tf("Gold: {gold}", &[("gold", &gold.to_string())]), Color::DarkYellow, bg);
    y += 2;

    for i in 0..6 {
        let short = t(STAT_SHORT[i]);
        terminal.print(x, y, &short, Color::DarkYellow, bg);
        terminal.print(x + 5, y, &format!("{}", character.stats.get(i)), val, bg);
        y += 1;
    }

    terminal.draw_hsep(x, y, layout.stats_w.saturating_sub(2), Color::DarkCyan, bg);
    y += 1;

    if let Some(ref item) = inventory.main_hand {
        let wpn_label = t("Wpn:");
        terminal.print(x, y, &wpn_label, fg, bg);
        let name_color = item.weapon.as_ref().map(|w| w.status.color()).unwrap_or(Color::White);
        let star = item.weapon.as_ref().map_or(false, |w| w.is_specialty(character.subclass));
        let item_name_t = i18n::t_compound(&item.name);
        let wpn_name = if star { format!("*{}", item_name_t) } else { item_name_t };
        terminal.print(x + 5, y, &wpn_name, name_color, bg);
        y += 1;
        if let Some(ref w) = item.weapon {
            let dur_info = if w.is_broken() {
                format!(" [{}]", t("BROKEN"))
            } else {
                format!(" ({}/{})", w.current_durability, w.max_durability())
            };
            let stats = format!("  DMG:{} ${}{}", w.damage(), w.price(), dur_info);
            let dur_color = if w.is_broken() { Color::DarkRed } else { Color::DarkGray };
            terminal.print(x, y, &stats, dur_color, bg);
            y += 1;
        }
    } else {
        terminal.print(x, y, &t("Wpn: (none)"), Color::DarkGray, bg);
        y += 1;
    }

    let total_def = inventory.total_defense(character.subclass);
    terminal.print(x, y, &tf("DEF: {def}", &[("def", &total_def.to_string())]), if total_def > 0 { Color::Cyan } else { Color::DarkGray }, bg);
    y += 1;

    if let Some(target) = bounty_target {
        terminal.draw_hsep(x, y, layout.stats_w.saturating_sub(2), Color::DarkCyan, bg);
        y += 1;
        terminal.print(x, y, &tf("Hunt: {name}", &[("name", &t(target.name()))]), Color::DarkYellow, bg);
        y += 1;
        terminal.print(x, y, &format!("  {}/{} ({}g)", bounty_kills, bounty_required, bounty_reward), Color::Gray, bg);
        y += 1;
    }

    terminal.draw_hsep(x, y, layout.stats_w.saturating_sub(2), Color::DarkCyan, bg);
    y += 1;

    terminal.print(x, y, &tf("[G] {controls}", &[("controls", &t("Controls"))]), Color::DarkCyan, bg);
}

pub(crate) fn draw_controls_guide(terminal: &mut Terminal, layout: &GameLayout) {
    let w = layout.grid_w.min(74);
    let h = 36u32;
    let bx = (layout.grid_w.saturating_sub(w)) / 2;
    let by = 1u32;
    let bg = Color::Rgb(10, 10, 25);
    let title_fg = Color::Yellow;
    let key_fg = Color::Cyan;
    let desc_fg = Color::Gray;
    let section_fg = Color::DarkYellow;
    let pad_fg = Color::Green;

    terminal.fill(bx, by, w, h, ' ', Color::White, bg);
    terminal.draw_box(bx, by, w, h, Color::DarkCyan, bg);
    let controls_guide_title = format!(" {} ", t("Controls Guide"));
    terminal.print(bx + 2, by, &controls_guide_title, title_fg, bg);

    let x = bx + 2;
    let kx = x + 18;
    let gx = kx + 28;

    // Column headers, so it's clear the third column is the gamepad
    // equivalent and not another keyboard binding.
    let mut y = by + 1;
    terminal.print(kx, y, &t("Action"), Color::DarkGray, bg);
    terminal.print(gx, y, &t("Gamepad"), Color::DarkGray, bg);
    y += 1;

    // A row helper: prints "[key]" at x, the action label at kx, and the
    // gamepad glyph (if any — empty string for keyboard-only actions) at gx.
    let row = |terminal: &mut Terminal, y: &mut u32, key: &str, label: &str, pad: &str| {
        terminal.print(x, *y, key, key_fg, bg);
        terminal.print(kx, *y, label, desc_fg, bg);
        if !pad.is_empty() {
            terminal.print(gx, *y, pad, pad_fg, bg);
        }
        *y += 1;
    };

    let movement_hdr = format!("-- {} --", t("Movement"));
    terminal.print(x, y, &movement_hdr, section_fg, bg); y += 1;
    let move_s = t("Move");
    row(terminal, &mut y, "[WASD / Arrows]", &move_s, "[D-Pad / Sticks]");
    let wait_turn = t("Wait a turn");
    row(terminal, &mut y, "[. / Space]", &wait_turn, "");
    let scroll_log = t("Scroll messages");
    row(terminal, &mut y, "[PgUp / PgDn]", &scroll_log, "");
    y += 1;

    let combat_hdr = format!("-- {} --", t("Combat"));
    terminal.print(x, y, &combat_hdr, section_fg, bg); y += 1;
    let interact_s = t("Interact / Descend stairs");
    row(terminal, &mut y, "[E]", &interact_s, "[X]");
    let attack_s = t("Attack (melee or ranged)");
    row(terminal, &mut y, "[F]", &attack_s, "[A]");
    let move_aim = t("Move aim cursor");
    row(terminal, &mut y, "  [WASD / Arrows]", &move_aim, "[D-Pad / Sticks]");
    let cycle_target = t("Cycle next target");
    row(terminal, &mut y, "  [Tab]", &cycle_target, "[LT]");
    let fire_s = t("Attack");
    row(terminal, &mut y, "  [Enter]", &fire_s, "[Y]");
    let special_s = t("Weapon special ability");
    row(terminal, &mut y, "[Q]", &special_s, "[LB]");
    y += 1;

    let inventory_hdr = format!("-- {}  [I] / [RB] --", t("Inventory"));
    terminal.print(x, y, &inventory_hdr, section_fg, bg); y += 1;
    let nav_s = t("Navigate");
    row(terminal, &mut y, "[W/S / Arrows]", &nav_s, "[D-Pad / Sticks]");
    let use_equip = t("Use / equip / unequip");
    row(terminal, &mut y, "[Enter]", &use_equip, "[Y]");
    let switch_panel = t("Backpack / Equipped");
    row(terminal, &mut y, "[Tab]", &switch_panel, "[LT]");
    let drop_item = t("Drop item");
    row(terminal, &mut y, "[X]", &drop_item, "");
    y += 1;

    let system_hdr = format!("-- {} --", t("System"));
    terminal.print(x, y, &system_hdr, section_fg, bg); y += 1;
    let character_sheet = t("Character sheet");
    row(terminal, &mut y, "[C]", &character_sheet, "[RT]");
    let visible_enemies = t("Visible Enemies");
    row(terminal, &mut y, "[V]", &visible_enemies, "[Select / Back]");
    let this_guide = t("This guide");
    row(terminal, &mut y, "[G]", &this_guide, "[Start]");
    let save_game = t("Save game");
    row(terminal, &mut y, "[Ctrl+S]", &save_game, "");
    let toggle_crt = t("Toggle CRT effect");
    row(terminal, &mut y, "[F1]", &toggle_crt, "");
    let quit_back_cancel = t("Quit / Back / Cancel");
    row(terminal, &mut y, "[ESC]", &quit_back_cancel, "[B]");
    y += 1;

    let gamepad_note = t("Gamepad face buttons shown by position (A=South/B=East/X=West/Y=North) — matches Xbox and Steam Deck labels directly.");
    terminal.print_wrap(x, y, w.saturating_sub(4), 2, &gamepad_note, Color::DarkGray, bg);
    y += 2;

    let close_guide = t("[ESC / G / B] Close this guide");
    terminal.print(x, y, &close_guide, Color::DarkGray, bg);
}

pub(crate) fn draw_log_panel(
    terminal: &mut Terminal,
    layout: &GameLayout,
    messages: &[(String, Color)],
    scroll: usize,
) {
    let x = 1u32;
    let y_start = layout.log_y;
    let max_lines = layout.log_h as usize;
    let bg = Color::Black;

    // `scroll` counts lines back from the newest message. Clamp it so it can
    // never scroll past the top of the history.
    let max_scroll = messages.len().saturating_sub(max_lines);
    let scroll = scroll.min(max_scroll);
    let end = messages.len().saturating_sub(scroll);
    let start = end.saturating_sub(max_lines);

    for (i, (msg, color)) in messages[start..end].iter().enumerate() {
        let y = y_start + i as u32;
        terminal.print(x, y, msg, *color, bg);
    }

    // Only say so while actually scrolled back, so the hint never competes
    // with the newest message during normal play.
    if scroll > 0 {
        let marker = tf("[{n} more below - PgDn]", &[("n", &scroll.to_string())]);
        let mx = layout.grid_w.saturating_sub(marker.chars().count() as u32 + 2);
        terminal.print(mx, y_start + max_lines as u32 - 1, &marker, Color::DarkYellow, bg);
    }
}

pub(crate) fn draw_dialogue_box(terminal: &mut Terminal, layout: &GameLayout, npc: &Entity) {
    let w = layout.map_w.min(50);
    let h = 7u32;
    let bx = (layout.map_w.saturating_sub(w)) / 2;
    let by = (layout.map_h.saturating_sub(h)) / 2;
    let bg = Color::Rgb(15, 15, 30);

    terminal.fill(bx, by, w, h, ' ', Color::White, bg);
    terminal.draw_box(bx, by, w, h, Color::DarkCyan, bg);

    let name = t(npc.name());
    terminal.print(bx + 2, by, &format!(" {} ", name), Color::Yellow, bg);

    if let EntityKind::Npc(ref data) = npc.kind {
        let text = data.dialogue.get(data.dialogue_idx).map(|s| s.as_str()).unwrap_or("");
        terminal.print_wrap(bx + 2, by + 2, w - 4, h - 4, text, Color::White, bg);
    }

    let hint = format!(" {} ", t("ENTER: next  ESC: close"));
    terminal.print(bx + 2, by + h - 1, &hint, Color::DarkGray, bg);
}

pub(crate) fn draw_chest_box(terminal: &mut Terminal, layout: &GameLayout, chest: &Entity, cursor: usize, subclass: Option<Subclass>) {
    let w = layout.map_w.min(45);
    let h = 16u32;
    let bx = (layout.map_w.saturating_sub(w)) / 2;
    let by = (layout.map_h.saturating_sub(h)) / 2;
    let bg = Color::Rgb(15, 15, 30);

    terminal.fill(bx, by, w, h, ' ', Color::White, bg);
    terminal.draw_box(bx, by, w, h, Color::DarkYellow, bg);
    let chest_title = format!(" {} ", t("Chest"));
    terminal.print(bx + 2, by, &chest_title, Color::DarkYellow, bg);

    if let EntityKind::Chest(ref data) = chest.kind {
        let mut y = by + 2;
        if data.items.is_empty() {
            terminal.print(bx + 3, y, &t("(empty)"), Color::DarkGray, bg);
        } else {
            let selected = cursor.min(data.items.len().saturating_sub(1));
            draw_scrolled_rows(terminal, bx, by, h, &mut y, data.items.len(), selected, bg, |terminal, row_y, i, is_selected| {
                let prefix = if is_selected { "> " } else { "  " };
                draw_item_line(terminal, bx + 2, row_y, prefix, &data.items[i], is_selected, subclass, bg);
            });
        }
    }

    let hint = format!(" {} ", t("ENTER: take  D: store  ESC: close"));
    terminal.print(bx + 2, by + h - 1, &hint, Color::DarkGray, bg);
}

pub(crate) fn draw_chest_store_box(terminal: &mut Terminal, layout: &GameLayout, inventory: &Inventory, cursor: usize, subclass: Option<Subclass>) {
    let w = layout.map_w.min(45);
    let h = 16u32;
    let bx = (layout.map_w.saturating_sub(w)) / 2;
    let by = (layout.map_h.saturating_sub(h)) / 2;
    let bg = Color::Rgb(15, 15, 30);

    terminal.fill(bx, by, w, h, ' ', Color::White, bg);
    terminal.draw_box(bx, by, w, h, Color::Cyan, bg);
    let store_title = format!(" {} ", t("Store Items"));
    terminal.print(bx + 2, by, &store_title, Color::Cyan, bg);

    if inventory.backpack.is_empty() {
        terminal.print(bx + 3, by + 2, &t("(backpack empty)"), Color::DarkGray, bg);
    } else {
        let mut y = by + 2;
        let selected = cursor.min(inventory.backpack.len().saturating_sub(1));
        draw_scrolled_rows(terminal, bx, by, h, &mut y, inventory.backpack.len(), selected, bg, |terminal, row_y, i, is_selected| {
            let prefix = if is_selected { "> " } else { "  " };
            draw_item_line(terminal, bx + 2, row_y, prefix, &inventory.backpack[i], is_selected, subclass, bg);
        });
    }

    let hint = format!(" {} ", t("ENTER: store  D: loot  ESC: close"));
    terminal.print(bx + 2, by + h - 1, &hint, Color::DarkGray, bg);
}

pub(crate) fn draw_item_line(
    terminal: &mut Terminal, x: u32, y: u32,
    prefix: &str, item: &item::Item, selected: bool,
    subclass: Option<Subclass>, bg: Color,
) {
    if let Some(ref ws) = item.weapon {
        let star = if ws.is_specialty(subclass) { "*" } else { "" };
        let fg = if selected { Color::Yellow } else if ws.is_broken() { Color::DarkRed } else { ws.status.color() };
        let dur_info = if ws.is_broken() {
            format!(" [{}]", t("BROKEN"))
        } else {
            format!(" ({}/{})", ws.current_durability, ws.max_durability())
        };
        let label = format!("{}{} {}{} D:{}{}", prefix, item.glyph, star, i18n::t_compound(&item.name), ws.damage(), dur_info);
        terminal.print(x, y, &label, fg, bg);
    } else {
        let fg = if selected { Color::Yellow } else { Color::White };
        terminal.print(x, y, &format!("{}{} {}", prefix, item.glyph, i18n::t_compound(&item.name)), fg, bg);
    }
}

fn draw_scrolled_rows<F>(
    terminal: &mut Terminal,
    bx: u32,
    by: u32,
    h: u32,
    y: &mut u32,
    total: usize,
    selected: usize,
    bg: Color,
    mut draw_row: F,
)
where
    F: FnMut(&mut Terminal, u32, usize, bool),
{
    if total == 0 {
        return;
    }

    let visible = ((by + h - 2) as usize).saturating_sub(*y as usize);
    if visible == 0 {
        return;
    }
    let naive_scroll = selected.saturating_sub(visible.saturating_sub(1));
    // When the "above" indicator is shown, it consumes one row, pushing the selected
    // item into the last row where the "below" indicator may replace it. Account for both.
    let scroll = if naive_scroll > 0 {
        selected.saturating_sub(visible.saturating_sub(3))
    } else {
        naive_scroll
    };
    if scroll > 0 {
        terminal.print(bx + 2, *y, &format!("  {}", tf("(... {n} above)", &[("n", &scroll.to_string())])), Color::DarkGray, bg);
        *y += 1;
    }

    for i in scroll..total {
        if *y >= by + h - 2 {
            break;
        }

        let remaining_below = total.saturating_sub(i + 1);
        let is_last_row = *y + 1 >= by + h - 2;
        if is_last_row && remaining_below > 0 {
            terminal.print(bx + 2, *y, &format!("  {}", tf("(... {n} below)", &[("n", &remaining_below.to_string())])), Color::DarkGray, bg);
            *y += 1;
            break;
        }

        draw_row(terminal, *y, i, i == selected);
        *y += 1;
    }
}

pub(crate) fn draw_inventory_screen(
    terminal: &mut Terminal,
    layout: &GameLayout,
    inventory: &Inventory,
    cursor: usize,
    subclass: Option<Subclass>,
    disguise: &PotionDisguise,
    // `panel`: 0 = the backpack list has the cursor, 1 = the equipped slots do.
    // `equip_cursor`: row within the equipped panel — 0 = main hand, 1–4 = armor.
    panel: u8,
    equip_cursor: usize,
) {
    let w = layout.map_w.min(60);
    let h = layout.map_h.min(30);
    let bx = (layout.map_w.saturating_sub(w)) / 2;
    let by = (layout.map_h.saturating_sub(h)) / 2;
    let bg = Color::Rgb(15, 15, 30);

    terminal.fill(bx, by, w, h, ' ', Color::White, bg);
    terminal.draw_box(bx, by, w, h, Color::DarkCyan, bg);
    let inv_title = format!(" {} ", t("Inventory"));
    terminal.print(bx + 2, by, &inv_title, Color::Cyan, bg);

    let mut y = by + 2;

    let equipped_hdr = if panel == 1 { Color::Cyan } else { Color::DarkCyan };
    terminal.print(bx + 2, y, &t("Equipped:"), equipped_hdr, bg);
    y += 1;

    // Cursor marker for the equipped panel, drawn in the gutter so the slot
    // text below stays aligned whether or not this panel is active.
    let equip_top = y;
    if panel == 1 {
        terminal.set(bx + 2, equip_top + equip_cursor as u32,
            Glyph::styled('>', Color::Yellow, bg, crate::engine::STYLE_BOLD));
    }

    let main_label = t("Main");
    if let Some(ref item) = inventory.main_hand {
        let star = item.weapon.as_ref().map_or(false, |w| w.is_specialty(subclass));
        let item_name_t = i18n::t_compound(&item.name);
        let disp = if star { format!("*{}", item_name_t) } else { item_name_t };
        if let Some(ref w) = item.weapon {
            if w.is_broken() {
                terminal.print(bx + 3, y, &tf("{main}: {glyph} {name} [{broken}]", &[("main", &main_label), ("glyph", &item.glyph.to_string()), ("name", &disp), ("broken", &t("BROKEN"))]), Color::DarkRed, bg);
            } else {
                terminal.print(bx + 3, y, &format!("{}: {} {} ({}/{})", main_label, item.glyph, disp, w.current_durability, w.max_durability()), Color::Green, bg);
            }
        } else {
            terminal.print(bx + 3, y, &format!("{}: {} {}", main_label, item.glyph, disp), Color::Green, bg);
        }
    } else {
        terminal.print(bx + 3, y, &tf("{main}: (empty)", &[("main", &main_label)]), Color::DarkGray, bg);
    }
    y += 1;

    let slot_names = [t("Head"), t("Body"), t("Legs"), t("Feet")];
    for (si, sn) in slot_names.iter().enumerate() {
        if let Some(ref item) = inventory.armor[si] {
            let item_name_t = i18n::t_compound(&item.name);
            if let Some(ref a) = item.armor {
                if a.is_broken() {
                    terminal.print(bx + 3, y, &tf("{slot}: {glyph} {name} [{broken}]", &[("slot", sn), ("glyph", &item.glyph.to_string()), ("name", &item_name_t), ("broken", &t("BROKEN"))]), Color::DarkRed, bg);
                } else {
                    terminal.print(bx + 3, y, &format!("{}: {} {} ({}/{})", sn, item.glyph, item_name_t, a.current_durability, a.max_durability()), Color::Cyan, bg);
                }
            } else {
                terminal.print(bx + 3, y, &format!("{}: {} {}", sn, item.glyph, item_name_t), Color::Cyan, bg);
            }
        } else {
            terminal.print(bx + 3, y, &tf("{slot}: (empty)", &[("slot", sn)]), Color::DarkGray, bg);
        }
        y += 1;
    }
    y += 1;

    terminal.draw_hsep(bx + 1, y, w - 2, Color::DarkCyan, bg);
    y += 1;
    let backpack_hdr = if panel == 0 { Color::Cyan } else { Color::DarkCyan };
    terminal.print(bx + 2, y, &tf("Backpack ({cur}/{cap}):", &[("cur", &inventory.backpack.len().to_string()), ("cap", &inventory.backpack_cap.to_string())]), backpack_hdr, bg);
    y += 1;

    if inventory.backpack.is_empty() {
        terminal.print(bx + 3, y, &t("(empty)"), Color::DarkGray, bg);
    } else {
        let visible = ((by + h - 2) as usize).saturating_sub(y as usize);
        let total = inventory.backpack.len();
        let naive_scroll = cursor.saturating_sub(visible.saturating_sub(1));
        let scroll = if naive_scroll > 0 {
            cursor.saturating_sub(visible.saturating_sub(3))
        } else {
            naive_scroll
        };
        if scroll > 0 {
            terminal.print(bx + 2, y, &format!("  {}", tf("(... {n} above)", &[("n", &scroll.to_string())])), Color::DarkGray, bg);
            y += 1;
        }
        for (i, item) in inventory.backpack.iter().enumerate().skip(scroll) {
            if y >= by + h - 2 { break; }
            let remaining_below = total.saturating_sub(i + 1);
            let is_last_row = y + 1 >= by + h - 2;
            if is_last_row && remaining_below > 0 {
                terminal.print(bx + 2, y, &format!("  {}", tf("(... {n} below)", &[("n", &remaining_below.to_string())])), Color::DarkGray, bg);
                break;
            }
            let prefix = if i == cursor && panel == 0 { "> " } else { "  " };
            let item_name_t = i18n::t_compound(&item.name);
            if let Some(ref ws) = item.weapon {
                let star = if ws.is_specialty(subclass) { "*" } else { "" };
                let fg = if i == cursor && panel == 0 { Color::Yellow } else if ws.is_broken() { Color::DarkRed } else { ws.status.color() };
                let dur_info = if ws.is_broken() {
                    format!(" [{}]", t("BROKEN"))
                } else {
                    format!(" ({}/{})", ws.current_durability, ws.max_durability())
                };
                let label = format!("{}{} {}{} D:{}{}", prefix, item.glyph, star, item_name_t, ws.damage(), dur_info);
                terminal.print(bx + 2, y, &label, fg, bg);
            } else if let Some(ref a) = item.armor {
                let fg = if i == cursor && panel == 0 { Color::Yellow } else if a.is_broken() { Color::DarkRed } else { Color::Cyan };
                let dur_info = if a.is_broken() { format!(" [{}]", t("BROKEN")) } else { format!(" ({}/{})", a.current_durability, a.max_durability()) };
                terminal.print(bx + 2, y, &format!("{}{} {}{}", prefix, item.glyph, item_name_t, dur_info), fg, bg);
            } else if let Some(ref c) = item.consumable {
                let fg = if i == cursor && panel == 0 { Color::Yellow } else { c.display_color(disguise) };
                terminal.print(bx + 2, y, &format!("{}{} {}", prefix, item.glyph, item_name_t), fg, bg);
            } else {
                let fg = if i == cursor && panel == 0 { Color::Yellow } else { Color::White };
                terminal.print(bx + 2, y, &format!("{}{} {}", prefix, item.glyph, item_name_t), fg, bg);
            }
            y += 1;
        }
    }

    let hint_y = by + h - 1;
    let hint = format!(" {} ", t("ENTER:use/equip  TAB:equipped  X:drop  ESC:close"));
    terminal.print(bx + 2, hint_y, &hint, Color::DarkGray, bg);
}

pub(crate) fn draw_death_overlay(terminal: &mut Terminal, layout: &GameLayout, character: &Character, floor: u32, turn: u32) {
    let box_w = 40u32;
    let box_h = 10u32;
    let box_x = (layout.map_w.saturating_sub(box_w)) / 2;
    let box_y = (layout.map_h.saturating_sub(box_h)) / 2;
    let bg = Color::Black;

    terminal.fill(box_x, box_y, box_w, box_h, ' ', Color::White, bg);
    terminal.draw_box(box_x, box_y, box_w, box_h, Color::DarkRed, bg);

    terminal.print(box_x + 2, box_y + 1, &t("YOU HAVE PERISHED"), Color::Red, bg);
    terminal.print(box_x + 2, box_y + 3, &character.name, Color::Yellow, bg);
    let zone = DungeonZone::from_floor(floor);
    terminal.print(box_x + 2, box_y + 4, &tf("Floor {floor} - {zone}", &[("floor", &floor.to_string()), ("zone", &t(zone.name()))]), Color::DarkYellow, bg);
    terminal.print(box_x + 2, box_y + 5, &tf("Survived {turns} turns", &[("turns", &turn.to_string())]), Color::Gray, bg);
    terminal.print(box_x + 2, box_y + 7, &t("All saves erased."), Color::DarkRed, bg);
    terminal.print(box_x + 2, box_y + 8, &t("Press ESC to return to menu."), Color::DarkGray, bg);
}

pub(crate) fn draw_confirm_quit_overlay(terminal: &mut Terminal, layout: &GameLayout, cursor: usize) {
    let box_w = 36u32;
    let box_h = 10u32;
    let box_x = (layout.map_w.saturating_sub(box_w)) / 2;
    let box_y = (layout.map_h.saturating_sub(box_h)) / 2;
    let bg = Color::Black;

    terminal.fill(box_x, box_y, box_w, box_h, ' ', Color::White, bg);
    terminal.draw_box(box_x, box_y, box_w, box_h, Color::DarkYellow, bg);
    terminal.print(box_x + 2, box_y + 1, &t("Return to menu?"), Color::Yellow, bg);
    terminal.draw_hsep(box_x + 1, box_y + 2, box_w - 2, Color::DarkYellow, bg);

    let options = [t("Save & Quit"), t("Quit without saving"), t("Cancel")];
    for (i, label) in options.iter().enumerate() {
        let y = box_y + 4 + i as u32;
        let sel = cursor == i;
        let fg = if sel { Color::White } else { Color::Gray };
        let opt_bg = if sel { Color::DarkBlue } else { bg };
        terminal.fill(box_x + 1, y, box_w - 2, 1, ' ', fg, opt_bg);
        if sel {
            terminal.print(box_x + 2, y, "> ", fg, opt_bg);
        }
        terminal.print(box_x + 4, y, label, fg, opt_bg);
    }

    terminal.print(box_x + 2, box_y + box_h - 2, &t("W/S: select  Enter: confirm"), Color::DarkGray, bg);
}

pub(crate) fn draw_save_select_overlay(terminal: &mut Terminal, layout: &GameLayout, cursor: usize) {
    let box_w = 44u32;
    let slot_h = 3u32;
    let total_h = save::MAX_SLOTS as u32 * slot_h + 4;
    let box_x = (layout.map_w.saturating_sub(box_w)) / 2;
    let box_y = (layout.map_h.saturating_sub(total_h)) / 2;
    let bg = Color::Black;

    terminal.fill(box_x, box_y, box_w, total_h, ' ', Color::White, bg);
    terminal.draw_box(box_x, box_y, box_w, total_h, Color::DarkCyan, bg);
    terminal.print(box_x + 2, box_y + 1, &t("Save Game"), Color::White, bg);

    let slots = save::list_slots();
    for (i, slot) in slots.iter().enumerate() {
        let y = box_y + 3 + i as u32 * slot_h;
        let sel = cursor == i;
        let fg = if sel { Color::White } else { Color::Gray };
        let slot_bg = if sel { Color::DarkBlue } else { bg };

        terminal.fill(box_x + 1, y, box_w - 2, slot_h - 1, ' ', fg, slot_bg);

        match slot {
            Some(info) => {
                terminal.print(box_x + 2, y, &tf("Slot {n} - {name}", &[("n", &(i + 1).to_string()), ("name", &info.name)]), fg, slot_bg);
                terminal.print(box_x + 2, y + 1, &tf("Floor {floor} | {zone} | Turn {turn}", &[("floor", &info.floor.to_string()), ("zone", &t(&info.zone)), ("turn", &info.turn.to_string())]), Color::DarkYellow, slot_bg);
            }
            None => {
                terminal.print(box_x + 2, y, &tf("Slot {n} - Empty", &[("n", &(i + 1).to_string())]), Color::DarkGray, slot_bg);
            }
        }
    }

    let hint_y = box_y + total_h - 1;
    terminal.print(box_x + 2, hint_y, &t("W/S: select  Enter: save  Esc: cancel"), Color::DarkGray, bg);
}

pub(crate) fn draw_npc_shop_box(
    terminal: &mut Terminal, layout: &GameLayout, npc_entity: &Entity,
    cursor: usize, tab: u8, inventory: &Inventory, subclass: Option<Subclass>,
    gold: u32, _disguise: &PotionDisguise,
) {
    let w = layout.map_w.min(52);
    let h = 20u32;
    let bx = (layout.map_w.saturating_sub(w)) / 2;
    let by = (layout.map_h.saturating_sub(h)) / 2;
    let bg = Color::Rgb(15, 15, 30);

    terminal.fill(bx, by, w, h, ' ', Color::White, bg);
    terminal.draw_box(bx, by, w, h, Color::DarkYellow, bg);

    let name = t(npc_entity.name());
    terminal.print(bx + 2, by, &format!(" {} ", name), Color::DarkYellow, bg);
    terminal.print(bx + w - 12, by, &format!(" {}  ", tf("Gold:{gold}", &[("gold", &gold.to_string())])), Color::DarkYellow, bg);

    let EntityKind::Npc(ref npc_data) = npc_entity.kind else { return; };
    let Some(prof) = npc_data.profession else { return; };

    let mut y = by + 2;

    let tab0_label = match prof {
        npc::NpcProfession::Blacksmith | npc::NpcProfession::Seamstress => t("Services"),
        npc::NpcProfession::Merchant => t("Buy"),
        npc::NpcProfession::Hunter => t("Bounties"),
    };
    let tab1_label = match prof {
        npc::NpcProfession::Merchant => t("Sell"),
        _ => t("Inventory"),
    };
    let t0_color = if tab == 0 { Color::Yellow } else { Color::DarkGray };
    let t1_color = if tab == 1 { Color::Yellow } else { Color::DarkGray };
    terminal.print(bx + 2, y, &format!("[TAB] {} | {}", tab0_label, tab1_label), Color::Gray, bg);
    terminal.print(bx + 8, y, &tab0_label, t0_color, bg);
    terminal.print(bx + 11 + tab0_label.len() as u32, y, &tab1_label, t1_color, bg);
    y += 1;
    terminal.draw_hsep(bx + 1, y, w - 2, Color::DarkCyan, bg);
    y += 1;

    match prof {
        npc::NpcProfession::Blacksmith => {
            if tab == 0 {
                let total_repair = npc::repair_all_cost(inventory);
                let upgradeable: Vec<(usize, u32)> = inventory.backpack.iter().enumerate()
                    .filter_map(|(idx, item)| {
                        if npc::blacksmith_can_upgrade(item) {
                            Some((idx, npc::blacksmith_upgrade_cost(item).unwrap_or(0)))
                        } else {
                            None
                        }
                    })
                    .collect();
                let total_rows = 1 + upgradeable.len();
                let selected = cursor.min(total_rows.saturating_sub(1));

                draw_scrolled_rows(terminal, bx, by, h, &mut y, total_rows, selected, bg, |terminal, row_y, row, is_selected| {
                    if row == 0 {
                        let fg = if is_selected { Color::Yellow } else { Color::White };
                        terminal.print(
                            bx + 2,
                            row_y,
                            &format!("{}{}", if is_selected { "> " } else { "  " }, tf("Repair all gear ({cost}g)", &[("cost", &total_repair.to_string())])),
                            fg,
                            bg,
                        );
                    } else {
                        let (inv_idx, cost) = upgradeable[row - 1];
                        let fg = if is_selected { Color::Yellow } else { Color::White };
                        terminal.print(
                            bx + 2,
                            row_y,
                            &format!("{}{}", if is_selected { "> " } else { "  " }, tf("Upgrade: {name} ({cost}g)", &[("name", &i18n::t_compound(&inventory.backpack[inv_idx].name)), ("cost", &cost.to_string())])),
                            fg,
                            bg,
                        );
                    }
                });
            } else {
                draw_backpack_list(terminal, bx, by, w, h, &mut y, inventory, cursor, subclass, bg);
            }
        }
        npc::NpcProfession::Seamstress => {
            if tab == 0 {
                let total_repair = npc::repair_all_cost(inventory);
                let upgradeable: Vec<(usize, u32)> = inventory.backpack.iter().enumerate()
                    .filter_map(|(idx, item)| {
                        if npc::seamstress_can_upgrade(item) {
                            Some((idx, npc::seamstress_upgrade_cost(item).unwrap_or(0)))
                        } else {
                            None
                        }
                    })
                    .collect();
                let total_rows = 2 + upgradeable.len();
                let selected = cursor.min(total_rows.saturating_sub(1));

                draw_scrolled_rows(terminal, bx, by, h, &mut y, total_rows, selected, bg, |terminal, row_y, row, is_selected| {
                    let fg = if is_selected { Color::Yellow } else { Color::White };
                    match row {
                        0 => {
                            terminal.print(
                                bx + 2,
                                row_y,
                                &format!("{}{}", if is_selected { "> " } else { "  " }, tf("Repair all gear ({cost}g)", &[("cost", &total_repair.to_string())])),
                                fg,
                                bg,
                            );
                        }
                        1 => {
                            terminal.print(
                                bx + 2,
                                row_y,
                                &format!("{}{}", if is_selected { "> " } else { "  " }, tf("Backpack +5 slots ({cost}g)", &[("cost", &npc::BACKPACK_UPGRADE_COST.to_string())])),
                                fg,
                                bg,
                            );
                        }
                        _ => {
                            let (inv_idx, cost) = upgradeable[row - 2];
                            terminal.print(
                                bx + 2,
                                row_y,
                                &format!("{}{}", if is_selected { "> " } else { "  " }, tf("Upgrade: {name} ({cost}g)", &[("name", &i18n::t_compound(&inventory.backpack[inv_idx].name)), ("cost", &cost.to_string())])),
                                fg,
                                bg,
                            );
                        }
                    }
                });
            } else {
                draw_backpack_list(terminal, bx, by, w, h, &mut y, inventory, cursor, subclass, bg);
            }
        }
        npc::NpcProfession::Merchant => {
            if tab == 0 {
                let fg = if cursor == 0 { Color::Yellow } else { Color::White };
                terminal.print(bx + 2, y, &format!("{}{}", if cursor == 0 { "> " } else { "  " }, t("Buy random weapon")), fg, bg);
                y += 1;
                let fg = if cursor == 1 { Color::Yellow } else { Color::White };
                terminal.print(bx + 2, y, &format!("{}{}", if cursor == 1 { "> " } else { "  " }, t("Buy random armor")), fg, bg);
            } else {
                draw_backpack_list(terminal, bx, by, w, h, &mut y, inventory, cursor, subclass, bg);
            }
        }
        npc::NpcProfession::Hunter => {
            terminal.print(bx + 2, y, &t("Accept a bounty quest:"), Color::White, bg);
            y += 1;
            let fg = if cursor == 0 { Color::Yellow } else { Color::White };
            terminal.print(bx + 2, y, &format!("{}{}", if cursor == 0 { "> " } else { "  " }, t("Request bounty")), fg, bg);
        }
    }

    let hint = format!(" {} ", t("ENTER: select  TAB: switch  ESC: close"));
    terminal.print(bx + 2, by + h - 1, &hint, Color::DarkGray, bg);
}

pub(crate) fn draw_backpack_list(
    terminal: &mut Terminal, bx: u32, by: u32, _w: u32, h: u32,
    y: &mut u32, inventory: &Inventory, cursor: usize, subclass: Option<Subclass>, bg: Color,
) {
    if inventory.backpack.is_empty() {
        terminal.print(bx + 3, *y, &t("(empty)"), Color::DarkGray, bg);
    } else {
        let visible = ((by + h - 2) as usize).saturating_sub(*y as usize);
        let total = inventory.backpack.len();
        let naive_scroll = cursor.saturating_sub(visible.saturating_sub(1));
        let scroll = if naive_scroll > 0 {
            cursor.saturating_sub(visible.saturating_sub(3))
        } else {
            naive_scroll
        };
        if scroll > 0 {
            terminal.print(bx + 2, *y, &format!("  {}", tf("(... {n} above)", &[("n", &scroll.to_string())])), Color::DarkGray, bg);
            *y += 1;
        }
        for (i, item) in inventory.backpack.iter().enumerate().skip(scroll) {
            if *y >= by + h - 2 { break; }
            let remaining_below = total.saturating_sub(i + 1);
            let is_last_row = *y + 1 >= by + h - 2;
            if is_last_row && remaining_below > 0 {
                terminal.print(bx + 2, *y, &format!("  {}", tf("(... {n} below)", &[("n", &remaining_below.to_string())])), Color::DarkGray, bg);
                *y += 1;
                break;
            }
            let prefix = if i == cursor { "> " } else { "  " };
            let price = item.weapon.as_ref().map(|w| w.price())
                .or_else(|| item.armor.as_ref().map(|a| a.price()))
                .unwrap_or(5);
            let sell = (price / 3).max(1);
            let item_name_t = i18n::t_compound(&item.name);
            if let Some(ref ws) = item.weapon {
                let star = if ws.is_specialty(subclass) { "*" } else { "" };
                let fg = if i == cursor { Color::Yellow } else { ws.status.color() };
                terminal.print(bx + 2, *y, &format!("{}{}{} ({}g)", prefix, star, item_name_t, sell), fg, bg);
            } else {
                let fg = if i == cursor { Color::Yellow } else { Color::White };
                terminal.print(bx + 2, *y, &format!("{}{} ({}g)", prefix, item_name_t, sell), fg, bg);
            }
            *y += 1;
        }
    }
}

pub(crate) fn draw_character_sheet(
    terminal: &mut Terminal,
    layout: &GameLayout,
    character: &Character,
    gs: &GameState,
) {
    let box_w = 54u32.min(layout.map_w.saturating_sub(2));
    let box_h = 30u32.min(layout.map_h.saturating_sub(2));
    let bx = (layout.map_w.saturating_sub(box_w)) / 2;
    let by = (layout.map_h.saturating_sub(box_h)) / 2;
    let bg = Color::Rgb(15, 15, 30);

    terminal.fill(bx, by, box_w, box_h, ' ', Color::White, bg);
    terminal.draw_box(bx, by, box_w, box_h, Color::DarkCyan, bg);
    let sheet_title = format!(" {} ", t("Character Sheet"));
    terminal.print(bx + 2, by, &sheet_title, Color::Cyan, bg);

    let x = bx + 3;
    let mut y = by + 2;

    let none_label = t("None");

    // Name & Age
    terminal.print(x, y, &t("Name:"), Color::DarkCyan, bg);
    terminal.print(x + 9, y, &character.name, Color::White, bg);
    y += 1;
    terminal.print(x, y, &t("Age:"), Color::DarkCyan, bg);
    terminal.print(x + 9, y, &format!("{}", character.age), Color::White, bg);
    y += 1;

    // Class & Subclass
    terminal.print(x, y, &t("Class:"), Color::DarkCyan, bg);
    terminal.print(x + 9, y, &t(character.class.name()), Color::White, bg);
    y += 1;
    terminal.print(x, y, &t("Spec:"), Color::DarkCyan, bg);
    if let Some(sub) = character.subclass {
        terminal.print(x + 9, y, &t(sub.name()), Color::White, bg);
    } else {
        terminal.print(x + 9, y, &none_label, Color::DarkGray, bg);
    }
    y += 2;

    // Stats
    terminal.print(x, y, &t("Stats"), Color::Cyan, bg);
    // Game state on the right side
    let rx = x + 28;
    terminal.print(rx, y, &t("Status"), Color::Cyan, bg);
    y += 1;
    terminal.draw_hsep(x, y, box_w - 6, Color::DarkCyan, bg);
    y += 1;

    for i in 0..6 {
        let short = t(STAT_SHORT[i]);
        let long = t(STAT_NAMES[i]);
        terminal.print(x + 1, y, &short, Color::DarkYellow, bg);
        terminal.print(x + 6, y, &long, Color::DarkGray, bg);
        let val_str = format!("{:2}", character.stats.get(i));
        terminal.print(x + 22, y, &val_str, Color::White, bg);
        // Right column: game state info
        match i {
            0 => {
                let hp_color = if gs.hp <= gs.max_hp / 4 { Color::Red }
                    else if gs.hp <= gs.max_hp / 2 { Color::DarkYellow }
                    else { Color::Green };
                terminal.print(rx, y, &tf("{hp}:    {cur}/{max}", &[("hp", &t("HP")), ("cur", &gs.hp.to_string()), ("max", &gs.max_hp.to_string())]), hp_color, bg);
            }
            1 => {
                terminal.print(rx, y, &tf("{lvl}:   {n}", &[("lvl", &t("Lvl")), ("n", &gs.level.to_string())]), Color::White, bg);
            }
            2 => {
                terminal.print(rx, y, &tf("{xp}:    {cur}/{next}", &[("xp", &t("XP")), ("cur", &gs.xp.to_string()), ("next", &gs.xp_next.to_string())]), Color::Cyan, bg);
            }
            3 => {
                terminal.print(rx, y, &tf("{gold}:  {n}", &[("gold", &t("Gold")), ("n", &gs.gold.to_string())]), Color::DarkYellow, bg);
            }
            4 => {
                terminal.print(rx, y, &tf("{floor}: {n}", &[("floor", &t("Floor")), ("n", &gs.floor.to_string())]), Color::White, bg);
            }
            5 => {
                let zone = DungeonZone::from_floor(gs.floor);
                let line = tf("{zone_label}:  {name}", &[("zone_label", &t("Zone")), ("name", &t(zone.name()))]);
                let avail = (bx + box_w).saturating_sub(rx + 2) as usize;
                terminal.print(rx, y, &i18n::fit(&line, avail), Color::DarkGray, bg);
            }
            _ => {}
        }
        y += 1;
    }
    y += 1;

    // Talent
    terminal.print(x, y, &t("Talent:"), Color::DarkCyan, bg);
    if let Some(talent) = character.talent {
        terminal.print(x + 9, y, &t(talent.name()), Color::White, bg);
    } else {
        terminal.print(x + 9, y, &none_label, Color::DarkGray, bg);
    }
    y += 2;

    // Equipment
    terminal.print(x, y, &t("Equipment"), Color::Cyan, bg);
    y += 1;
    terminal.draw_hsep(x, y, box_w - 6, Color::DarkCyan, bg);
    y += 1;

    // Main hand
    let main_label = t("Main");
    if let Some(ref item) = gs.inventory.main_hand {
        let star = item.weapon.as_ref().map_or(false, |w| w.is_specialty(character.subclass));
        let item_name_t = i18n::t_compound(&item.name);
        let disp = if star { format!("*{}", item_name_t) } else { item_name_t };
        if let Some(ref w) = item.weapon {
            if w.is_broken() {
                terminal.print(x + 1, y, &tf("{main}: {glyph} {name} [{broken}]", &[("main", &main_label), ("glyph", &item.glyph.to_string()), ("name", &disp), ("broken", &t("BROKEN"))]), Color::DarkRed, bg);
            } else {
                terminal.print(x + 1, y, &format!("{}: {} {} ({}/{})", main_label, item.glyph, disp, w.current_durability, w.max_durability()), Color::Green, bg);
            }
        } else {
            terminal.print(x + 1, y, &format!("{}: {} {}", main_label, item.glyph, disp), Color::Green, bg);
        }
    } else {
        terminal.print(x + 1, y, &tf("{main}: (empty)", &[("main", &main_label)]), Color::DarkGray, bg);
    }
    y += 1;

    // Armor slots
    let slot_names = [t("Head"), t("Body"), t("Legs"), t("Feet")];
    for (si, sn) in slot_names.iter().enumerate() {
        if y >= by + box_h - 2 { break; }
        if let Some(ref item) = gs.inventory.armor[si] {
            let item_name_t = i18n::t_compound(&item.name);
            if let Some(ref a) = item.armor {
                if a.is_broken() {
                    terminal.print(x + 1, y, &tf("{slot}: {glyph} {name} [{broken}]", &[("slot", sn), ("glyph", &item.glyph.to_string()), ("name", &item_name_t), ("broken", &t("BROKEN"))]), Color::DarkRed, bg);
                } else {
                    terminal.print(x + 1, y, &format!("{}: {} {} ({}/{})", sn, item.glyph, item_name_t, a.current_durability, a.max_durability()), Color::Cyan, bg);
                }
            } else {
                terminal.print(x + 1, y, &format!("{}: {} {}", sn, item.glyph, item_name_t), Color::Cyan, bg);
            }
        } else {
            terminal.print(x + 1, y, &tf("{slot}: (empty)", &[("slot", sn)]), Color::DarkGray, bg);
        }
        y += 1;
    }

    // Defense total
    y += 1;
    if y < by + box_h - 1 {
        let total_def = gs.inventory.total_defense(character.subclass);
        terminal.print(x + 1, y, &tf("Total Defense: {def}", &[("def", &total_def.to_string())]), Color::DarkCyan, bg);
    }

    // Hint
    let hint = format!(" {} ", t("ESC/C: close"));
    terminal.print(bx + 2, by + box_h - 1, &hint, Color::DarkGray, bg);
}

// ═══════════════════════════════════════════════════════════════════
//  Vision list (V) — enemies currently in the field of view
// ═══════════════════════════════════════════════════════════════════

pub(crate) fn draw_vision_list(terminal: &mut Terminal, layout: &GameLayout, gs: &GameState) {
    let box_w = 44u32.min(layout.map_w.saturating_sub(2));
    let mut visible: Vec<(&Entity, i32)> = gs.entities.iter()
        .filter(|e| e.alive && matches!(e.kind, EntityKind::Enemy(_)) && gs.game_map.is_visible(e.x, e.y))
        .map(|e| {
            let dx = e.x - gs.player_x;
            let dy = e.y - gs.player_y;
            (e, dx.abs().max(dy.abs()))
        })
        .collect();
    visible.sort_by_key(|(_, dist)| *dist);

    let row_count = visible.len().max(1) as u32;
    let box_h = (row_count + 4).min(layout.map_h.saturating_sub(2));
    let bx = (layout.map_w.saturating_sub(box_w)) / 2;
    let by = (layout.map_h.saturating_sub(box_h)) / 2;
    let bg = Color::Rgb(10, 10, 25);

    terminal.fill(bx, by, box_w, box_h, ' ', Color::White, bg);
    terminal.draw_box(bx, by, box_w, box_h, Color::DarkCyan, bg);
    let title = format!(" {} ", t("Visible Enemies"));
    terminal.print(bx + 2, by, &title, Color::Yellow, bg);

    let x = bx + 2;
    let mut y = by + 2;
    let max_rows = box_h.saturating_sub(4);

    if visible.is_empty() {
        terminal.print(x, y, &t("No enemies in sight."), Color::DarkGray, bg);
    } else {
        for (entity, dist) in visible.iter().take(max_rows as usize) {
            let EntityKind::Enemy(ref data) = entity.kind else { continue };
            let name = i18n::fit(&t(&data.name), (box_w.saturating_sub(20)) as usize);
            terminal.put_char(x, y, entity.glyph, entity.color, bg);
            terminal.print(x + 2, y, &name, Color::White, bg);

            let hp_ratio = if data.max_hp > 0 { data.hp as f32 / data.max_hp as f32 } else { 0.0 };
            let hp_color = if hp_ratio <= 0.25 { Color::Red } else if hp_ratio <= 0.5 { Color::DarkYellow } else { Color::Green };
            let hp_str = format!("{}/{}", data.hp, data.max_hp);
            let dist_str = tf("{n}m", &[("n", &dist.to_string())]);
            let dist_x = bx + box_w - 1 - dist_str.chars().count() as u32;
            let hp_x = dist_x.saturating_sub(1 + hp_str.chars().count() as u32);
            terminal.print(hp_x, y, &hp_str, hp_color, bg);
            terminal.print(dist_x, y, &dist_str, Color::DarkGray, bg);
            y += 1;
        }
        if visible.len() as u32 > max_rows {
            let more = tf("...and {n} more", &[("n", &(visible.len() as u32 - max_rows).to_string())]);
            terminal.print(x, y, &more, Color::DarkGray, bg);
        }
    }

    let hint = format!(" {} ", t("ESC/V: close"));
    terminal.print(bx + 2, by + box_h - 1, &hint, Color::DarkGray, bg);
}

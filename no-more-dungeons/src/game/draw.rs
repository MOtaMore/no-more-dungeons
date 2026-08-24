use crate::engine::{box_chars, Color, Terminal, Viewport};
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

pub(crate) fn apply_fov_overlay(terminal: &mut Terminal, viewport: &Viewport, game_map: &map::GameMap, px: i32, py: i32, fov_radius: i32) {
    let radius = fov_radius;
    let (min_x, min_y, max_x, max_y) = viewport.visible_bounds();
    for wy in min_y..max_y {
        for wx in min_x..max_x {
            if let Some((sx, sy)) = viewport.world_to_screen(wx, wy) {
                if game_map.is_visible(wx, wy) {
                    let dist_sq = (wx - px) * (wx - px) + (wy - py) * (wy - py);
                    if dist_sq > (radius - 3) * (radius - 3) {
                        let factor = 0.3 + 0.55 * (dist_sq as f32 / (radius * radius) as f32);
                        if let Some(g) = terminal.get_mut(sx, sy) {
                            g.fg = g.fg.darken(factor);
                            g.bg = g.bg.darken(factor);
                        }
                    }
                } else if game_map.is_explored(wx, wy) {
                    if let Some(g) = terminal.get_mut(sx, sy) {
                        g.fg = g.fg.darken(0.75);
                        g.bg = g.bg.darken(0.75);
                    }
                } else {
                    if let Some(g) = terminal.get_mut(sx, sy) {
                        g.ch = ' ';
                        g.fg = Color::Black;
                        g.bg = Color::Black;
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

    terminal.draw_box_title(
        layout.stats_x - 1, 0,
        layout.stats_w + 1, layout.map_h + 1,
        " Status ",
        border_fg, border_bg,
    );

    terminal.draw_box_title(
        0, layout.log_y - 1,
        layout.grid_w, layout.log_h + 2,
        " Log ",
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
    terminal.print(x, y, &format!("F{} {} | Lv.{}", floor, zone.name(), level), Color::DarkYellow, bg);
    y += 1;
    terminal.draw_hsep(x, y, layout.stats_w.saturating_sub(2), Color::DarkCyan, bg);
    y += 1;

    let bar_w = layout.stats_w.saturating_sub(13).max(4);
    let hp_ratio = (hp as f32 / max_hp as f32).clamp(0.0, 1.0);
    terminal.print(x, y, "HP:", fg, bg);
    terminal.draw_hbar(x + 4, y, bar_w, hp_ratio, Color::Green, Color::DarkRed, Color::DarkGreen);
    terminal.print(x + 4 + bar_w + 1, y, &format!("{}/{}", hp, max_hp), val, bg);
    y += 1;

    let xp_ratio = if xp_next > 0 { (xp as f32 / xp_next as f32).clamp(0.0, 1.0) } else { 1.0 };
    terminal.print(x, y, "XP:", fg, bg);
    terminal.draw_hbar(x + 4, y, bar_w, xp_ratio, Color::Rgb(180, 140, 255), Color::Rgb(40, 30, 60), Color::Rgb(100, 80, 160));
    terminal.print(x + 4 + bar_w + 1, y, &format!("{}/{}", xp, xp_next), val, bg);
    y += 1;

    terminal.print(x, y, &format!("Gold: {}", gold), Color::DarkYellow, bg);
    y += 2;

    for i in 0..6 {
        terminal.print(x, y, STAT_SHORT[i], Color::DarkYellow, bg);
        terminal.print(x + 5, y, &format!("{}", character.stats.get(i)), val, bg);
        y += 1;
    }

    terminal.draw_hsep(x, y, layout.stats_w.saturating_sub(2), Color::DarkCyan, bg);
    y += 1;

    if let Some(ref item) = inventory.main_hand {
        terminal.print(x, y, "Wpn:", fg, bg);
        let name_color = item.weapon.as_ref().map(|w| w.status.color()).unwrap_or(Color::White);
        let star = item.weapon.as_ref().map_or(false, |w| w.is_specialty(character.subclass));
        let wpn_name = if star { format!("*{}", item.name) } else { item.name.clone() };
        terminal.print(x + 5, y, &wpn_name, name_color, bg);
        y += 1;
        if let Some(ref w) = item.weapon {
            let dur_info = if w.is_broken() {
                " [BROKEN]".to_string()
            } else {
                format!(" ({}/{})", w.current_durability, w.max_durability())
            };
            let stats = format!("  DMG:{} ${}{}", w.damage(), w.price(), dur_info);
            let dur_color = if w.is_broken() { Color::DarkRed } else { Color::DarkGray };
            terminal.print(x, y, &stats, dur_color, bg);
            y += 1;
        }
    } else {
        terminal.print(x, y, "Wpn: (none)", Color::DarkGray, bg);
        y += 1;
    }

    let total_def = inventory.total_defense(character.subclass);
    terminal.print(x, y, &format!("DEF: {}", total_def), if total_def > 0 { Color::Cyan } else { Color::DarkGray }, bg);
    y += 1;

    if let Some(target) = bounty_target {
        terminal.draw_hsep(x, y, layout.stats_w.saturating_sub(2), Color::DarkCyan, bg);
        y += 1;
        terminal.print(x, y, &format!("Hunt: {}", target.name()), Color::DarkYellow, bg);
        y += 1;
        terminal.print(x, y, &format!("  {}/{} ({}g)", bounty_kills, bounty_required, bounty_reward), Color::Gray, bg);
        y += 1;
    }

    terminal.draw_hsep(x, y, layout.stats_w.saturating_sub(2), Color::DarkCyan, bg);
    y += 1;

    terminal.print(x, y, "[Ctrl+G] Controls", Color::DarkCyan, bg);
}

pub(crate) fn draw_controls_guide(terminal: &mut Terminal, layout: &GameLayout) {
    let w = layout.grid_w.min(56);
    let h = 36u32;
    let bx = (layout.grid_w.saturating_sub(w)) / 2;
    let by = 1u32;
    let bg = Color::Rgb(10, 10, 25);
    let title_fg = Color::Yellow;
    let key_fg = Color::Cyan;
    let desc_fg = Color::Gray;
    let section_fg = Color::DarkYellow;

    terminal.fill(bx, by, w, h, ' ', Color::White, bg);
    terminal.draw_box(bx, by, w, h, Color::DarkCyan, bg);
    terminal.print(bx + 2, by, " Controls Guide ", title_fg, bg);

    let mut y = by + 2;
    let x = bx + 2;
    let kx = x + 20;

    terminal.print(x, y, "-- Movement --", section_fg, bg); y += 1;
    terminal.print(x, y, "[WASD / Arrows]", key_fg, bg);
    terminal.print(kx, y, "Move", desc_fg, bg); y += 1;
    terminal.print(x, y, "[. / Space]", key_fg, bg);
    terminal.print(kx, y, "Wait a turn", desc_fg, bg); y += 1;
    terminal.print(x, y, "[Shift + <]  (>)", key_fg, bg);
    terminal.print(kx + 2, y, "Descend stairs", desc_fg, bg); y += 2;

    terminal.print(x, y, "-- Combat --", section_fg, bg); y += 1;
    terminal.print(x, y, "[E]", key_fg, bg);
    terminal.print(kx, y, "Interact / Melee attack", desc_fg, bg); y += 1;
    terminal.print(x, y, "[Ctrl+E]", key_fg, bg);
    terminal.print(kx, y, "Melee grid attack", desc_fg, bg); y += 1;
    terminal.print(x, y, "[F]", key_fg, bg);
    terminal.print(kx, y, "Ranged targeting mode", desc_fg, bg); y += 1;
    terminal.print(x, y, "  [WASD / Arrows]", key_fg, bg);
    terminal.print(kx + 2, y, "Move aim cursor", desc_fg, bg); y += 1;
    terminal.print(x, y, "  [Tab]", key_fg, bg);
    terminal.print(kx + 2, y, "Cycle next target", desc_fg, bg); y += 1;
    terminal.print(x, y, "  [Enter]", key_fg, bg);
    terminal.print(kx + 2, y, "Fire", desc_fg, bg); y += 1;
    terminal.print(x, y, "  [ESC / F]", key_fg, bg);
    terminal.print(kx + 2, y, "Cancel targeting", desc_fg, bg); y += 2;

    terminal.print(x, y, "-- Inventory  [I] --", section_fg, bg); y += 1;
    terminal.print(x, y, "[Enter]", key_fg, bg);
    terminal.print(kx, y, "Equip weapon", desc_fg, bg); y += 1;
    terminal.print(x, y, "[A]", key_fg, bg);
    terminal.print(kx, y, "Equip armor", desc_fg, bg); y += 1;
    terminal.print(x, y, "[U]", key_fg, bg);
    terminal.print(kx, y, "Unequip weapon", desc_fg, bg); y += 1;
    terminal.print(x, y, "[1-4]", key_fg, bg);
    terminal.print(kx, y, "Unequip armor slot", desc_fg, bg); y += 1;
    terminal.print(x, y, "[D]", key_fg, bg);
    terminal.print(kx, y, "Use consumable", desc_fg, bg); y += 1;
    terminal.print(x, y, "[X]", key_fg, bg);
    terminal.print(kx, y, "Drop item", desc_fg, bg); y += 2;

    terminal.print(x, y, "-- System --", section_fg, bg); y += 1;
    terminal.print(x, y, "[Ctrl+I]", key_fg, bg);
    terminal.print(kx, y, "Character sheet", desc_fg, bg); y += 1;
    terminal.print(x, y, "[Ctrl+S]", key_fg, bg);
    terminal.print(kx, y, "Save game", desc_fg, bg); y += 1;
    terminal.print(x, y, "[Ctrl+G]", key_fg, bg);
    terminal.print(kx, y, "This guide", desc_fg, bg); y += 1;
    terminal.print(x, y, "[F1]", key_fg, bg);
    terminal.print(kx, y, "Toggle CRT effect", desc_fg, bg); y += 1;
    terminal.print(x, y, "[ESC]", key_fg, bg);
    terminal.print(kx, y, "Quit / Back / Cancel", desc_fg, bg); y += 2;

    terminal.print(x, y, "[ESC / G] Close this guide", Color::DarkGray, bg);
}

pub(crate) fn draw_log_panel(terminal: &mut Terminal, layout: &GameLayout, messages: &[(String, Color)]) {
    let x = 1u32;
    let y_start = layout.log_y;
    let max_lines = layout.log_h as usize;
    let bg = Color::Black;

    let start = messages.len().saturating_sub(max_lines);
    for (i, (msg, color)) in messages[start..].iter().enumerate() {
        let y = y_start + i as u32;
        terminal.print(x, y, msg, *color, bg);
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

    let name = npc.name();
    terminal.print(bx + 2, by, &format!(" {} ", name), Color::Yellow, bg);

    if let EntityKind::Npc(ref data) = npc.kind {
        let text = data.dialogue.get(data.dialogue_idx).map(|s| s.as_str()).unwrap_or("");
        terminal.print_wrap(bx + 2, by + 2, w - 4, h - 4, text, Color::White, bg);
    }

    terminal.print(bx + 2, by + h - 1, " ENTER: next  ESC: close ", Color::DarkGray, bg);
}

pub(crate) fn draw_chest_box(terminal: &mut Terminal, layout: &GameLayout, chest: &Entity, cursor: usize, subclass: Option<Subclass>) {
    let w = layout.map_w.min(45);
    let h = 16u32;
    let bx = (layout.map_w.saturating_sub(w)) / 2;
    let by = (layout.map_h.saturating_sub(h)) / 2;
    let bg = Color::Rgb(15, 15, 30);

    terminal.fill(bx, by, w, h, ' ', Color::White, bg);
    terminal.draw_box(bx, by, w, h, Color::DarkYellow, bg);
    terminal.print(bx + 2, by, " Chest ", Color::DarkYellow, bg);

    if let EntityKind::Chest(ref data) = chest.kind {
        let mut y = by + 2;
        if data.items.is_empty() {
            terminal.print(bx + 3, y, "(empty)", Color::DarkGray, bg);
        } else {
            let selected = cursor.min(data.items.len().saturating_sub(1));
            draw_scrolled_rows(terminal, bx, by, h, &mut y, data.items.len(), selected, bg, |terminal, row_y, i, is_selected| {
                let prefix = if is_selected { "> " } else { "  " };
                draw_item_line(terminal, bx + 2, row_y, prefix, &data.items[i], is_selected, subclass, bg);
            });
        }
    }

    terminal.print(bx + 2, by + h - 1, " ENTER: take  D: store  ESC: close ", Color::DarkGray, bg);
}

pub(crate) fn draw_chest_store_box(terminal: &mut Terminal, layout: &GameLayout, inventory: &Inventory, cursor: usize, subclass: Option<Subclass>) {
    let w = layout.map_w.min(45);
    let h = 16u32;
    let bx = (layout.map_w.saturating_sub(w)) / 2;
    let by = (layout.map_h.saturating_sub(h)) / 2;
    let bg = Color::Rgb(15, 15, 30);

    terminal.fill(bx, by, w, h, ' ', Color::White, bg);
    terminal.draw_box(bx, by, w, h, Color::Cyan, bg);
    terminal.print(bx + 2, by, " Store Items ", Color::Cyan, bg);

    if inventory.backpack.is_empty() {
        terminal.print(bx + 3, by + 2, "(backpack empty)", Color::DarkGray, bg);
    } else {
        let mut y = by + 2;
        let selected = cursor.min(inventory.backpack.len().saturating_sub(1));
        draw_scrolled_rows(terminal, bx, by, h, &mut y, inventory.backpack.len(), selected, bg, |terminal, row_y, i, is_selected| {
            let prefix = if is_selected { "> " } else { "  " };
            draw_item_line(terminal, bx + 2, row_y, prefix, &inventory.backpack[i], is_selected, subclass, bg);
        });
    }

    terminal.print(bx + 2, by + h - 1, " ENTER: store  D: loot  ESC: close ", Color::DarkGray, bg);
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
            " [BROKEN]".to_string()
        } else {
            format!(" ({}/{})", ws.current_durability, ws.max_durability())
        };
        let label = format!("{}{} {}{} D:{}{}", prefix, item.glyph, star, item.name, ws.damage(), dur_info);
        terminal.print(x, y, &label, fg, bg);
    } else {
        let fg = if selected { Color::Yellow } else { Color::White };
        terminal.print(x, y, &format!("{}{} {}", prefix, item.glyph, item.name), fg, bg);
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
        terminal.print(bx + 2, *y, &format!("  (... {} above)", scroll), Color::DarkGray, bg);
        *y += 1;
    }

    for i in scroll..total {
        if *y >= by + h - 2 {
            break;
        }

        let remaining_below = total.saturating_sub(i + 1);
        let is_last_row = *y + 1 >= by + h - 2;
        if is_last_row && remaining_below > 0 {
            terminal.print(bx + 2, *y, &format!("  (... {} below)", remaining_below), Color::DarkGray, bg);
            *y += 1;
            break;
        }

        draw_row(terminal, *y, i, i == selected);
        *y += 1;
    }
}

pub(crate) fn draw_inventory_screen(terminal: &mut Terminal, layout: &GameLayout, inventory: &Inventory, cursor: usize, subclass: Option<Subclass>, disguise: &PotionDisguise) {
    let w = layout.map_w.min(60);
    let h = layout.map_h.min(30);
    let bx = (layout.map_w.saturating_sub(w)) / 2;
    let by = (layout.map_h.saturating_sub(h)) / 2;
    let bg = Color::Rgb(15, 15, 30);

    terminal.fill(bx, by, w, h, ' ', Color::White, bg);
    terminal.draw_box(bx, by, w, h, Color::DarkCyan, bg);
    terminal.print(bx + 2, by, " Inventory ", Color::Cyan, bg);

    let mut y = by + 2;

    terminal.print(bx + 2, y, "Equipped:", Color::DarkCyan, bg);
    y += 1;
    if let Some(ref item) = inventory.main_hand {
        let star = item.weapon.as_ref().map_or(false, |w| w.is_specialty(subclass));
        let disp = if star { format!("*{}", item.name) } else { item.name.clone() };
        if let Some(ref w) = item.weapon {
            if w.is_broken() {
                terminal.print(bx + 3, y, &format!("Main: {} {} [BROKEN]", item.glyph, disp), Color::DarkRed, bg);
            } else {
                terminal.print(bx + 3, y, &format!("Main: {} {} ({}/{})", item.glyph, disp, w.current_durability, w.max_durability()), Color::Green, bg);
            }
        } else {
            terminal.print(bx + 3, y, &format!("Main: {} {}", item.glyph, disp), Color::Green, bg);
        }
    } else {
        terminal.print(bx + 3, y, "Main: (empty)", Color::DarkGray, bg);
    }
    y += 1;

    let slot_names = ["Head", "Body", "Legs", "Feet"];
    for (si, sn) in slot_names.iter().enumerate() {
        if let Some(ref item) = inventory.armor[si] {
            if let Some(ref a) = item.armor {
                if a.is_broken() {
                    terminal.print(bx + 3, y, &format!("{}: {} {} [BROKEN]", sn, item.glyph, item.name), Color::DarkRed, bg);
                } else {
                    terminal.print(bx + 3, y, &format!("{}: {} {} ({}/{})", sn, item.glyph, item.name, a.current_durability, a.max_durability()), Color::Cyan, bg);
                }
            } else {
                terminal.print(bx + 3, y, &format!("{}: {} {}", sn, item.glyph, item.name), Color::Cyan, bg);
            }
        } else {
            terminal.print(bx + 3, y, &format!("{}: (empty)", sn), Color::DarkGray, bg);
        }
        y += 1;
    }
    y += 1;

    terminal.draw_hsep(bx + 1, y, w - 2, Color::DarkCyan, bg);
    y += 1;
    terminal.print(bx + 2, y, &format!("Backpack ({}/{}):", inventory.backpack.len(), inventory.backpack_cap), Color::DarkCyan, bg);
    y += 1;

    if inventory.backpack.is_empty() {
        terminal.print(bx + 3, y, "(empty)", Color::DarkGray, bg);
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
            terminal.print(bx + 2, y, &format!("  (... {} above)", scroll), Color::DarkGray, bg);
            y += 1;
        }
        for (i, item) in inventory.backpack.iter().enumerate().skip(scroll) {
            if y >= by + h - 2 { break; }
            let remaining_below = total.saturating_sub(i + 1);
            let is_last_row = y + 1 >= by + h - 2;
            if is_last_row && remaining_below > 0 {
                terminal.print(bx + 2, y, &format!("  (... {} below)", remaining_below), Color::DarkGray, bg);
                break;
            }
            let prefix = if i == cursor { "> " } else { "  " };
            if let Some(ref ws) = item.weapon {
                let star = if ws.is_specialty(subclass) { "*" } else { "" };
                let fg = if i == cursor { Color::Yellow } else if ws.is_broken() { Color::DarkRed } else { ws.status.color() };
                let dur_info = if ws.is_broken() {
                    " [BROKEN]".to_string()
                } else {
                    format!(" ({}/{})", ws.current_durability, ws.max_durability())
                };
                let label = format!("{}{} {}{} D:{}{}", prefix, item.glyph, star, item.name, ws.damage(), dur_info);
                terminal.print(bx + 2, y, &label, fg, bg);
            } else if let Some(ref a) = item.armor {
                let fg = if i == cursor { Color::Yellow } else if a.is_broken() { Color::DarkRed } else { Color::Cyan };
                let dur_info = if a.is_broken() { " [BROKEN]".to_string() } else { format!(" ({}/{})", a.current_durability, a.max_durability()) };
                terminal.print(bx + 2, y, &format!("{}{} {}{}", prefix, item.glyph, item.name, dur_info), fg, bg);
            } else if let Some(ref c) = item.consumable {
                let fg = if i == cursor { Color::Yellow } else { c.display_color(disguise) };
                terminal.print(bx + 2, y, &format!("{}{} {}", prefix, item.glyph, item.name), fg, bg);
            } else {
                let fg = if i == cursor { Color::Yellow } else { Color::White };
                terminal.print(bx + 2, y, &format!("{}{} {}", prefix, item.glyph, item.name), fg, bg);
            }
            y += 1;
        }
    }

    let hint_y = by + h - 1;
    terminal.print(bx + 2, hint_y, " ENTER:equip U:unequip A:armor X:drop ESC ", Color::DarkGray, bg);
}

pub(crate) fn draw_death_overlay(terminal: &mut Terminal, layout: &GameLayout, character: &Character, floor: u32, turn: u32) {
    let box_w = 40u32;
    let box_h = 10u32;
    let box_x = (layout.map_w.saturating_sub(box_w)) / 2;
    let box_y = (layout.map_h.saturating_sub(box_h)) / 2;
    let bg = Color::Black;

    terminal.fill(box_x, box_y, box_w, box_h, ' ', Color::White, bg);
    terminal.draw_box(box_x, box_y, box_w, box_h, Color::DarkRed, bg);

    terminal.print(box_x + 2, box_y + 1, "YOU HAVE PERISHED", Color::Red, bg);
    terminal.print(box_x + 2, box_y + 3, &character.name, Color::Yellow, bg);
    let zone = DungeonZone::from_floor(floor);
    terminal.print(box_x + 2, box_y + 4, &format!("Floor {} - {}", floor, zone.name()), Color::DarkYellow, bg);
    terminal.print(box_x + 2, box_y + 5, &format!("Survived {} turns", turn), Color::Gray, bg);
    terminal.print(box_x + 2, box_y + 7, "All saves erased.", Color::DarkRed, bg);
    terminal.print(box_x + 2, box_y + 8, "Press ESC to return to menu.", Color::DarkGray, bg);
}

pub(crate) fn draw_confirm_quit_overlay(terminal: &mut Terminal, layout: &GameLayout, cursor: usize) {
    let box_w = 36u32;
    let box_h = 10u32;
    let box_x = (layout.map_w.saturating_sub(box_w)) / 2;
    let box_y = (layout.map_h.saturating_sub(box_h)) / 2;
    let bg = Color::Black;

    terminal.fill(box_x, box_y, box_w, box_h, ' ', Color::White, bg);
    terminal.draw_box(box_x, box_y, box_w, box_h, Color::DarkYellow, bg);
    terminal.print(box_x + 2, box_y + 1, "Return to menu?", Color::Yellow, bg);
    terminal.draw_hsep(box_x + 1, box_y + 2, box_w - 2, Color::DarkYellow, bg);

    let options = ["Save & Quit", "Quit without saving", "Cancel"];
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

    terminal.print(box_x + 2, box_y + box_h - 2, "W/S: select  Enter: confirm", Color::DarkGray, bg);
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
    terminal.print(box_x + 2, box_y + 1, "Save Game", Color::White, bg);

    let slots = save::list_slots();
    for (i, slot) in slots.iter().enumerate() {
        let y = box_y + 3 + i as u32 * slot_h;
        let sel = cursor == i;
        let fg = if sel { Color::White } else { Color::Gray };
        let slot_bg = if sel { Color::DarkBlue } else { bg };

        terminal.fill(box_x + 1, y, box_w - 2, slot_h - 1, ' ', fg, slot_bg);

        match slot {
            Some(info) => {
                terminal.print(box_x + 2, y, &format!("Slot {} - {}", i + 1, info.name), fg, slot_bg);
                terminal.print(box_x + 2, y + 1, &format!("Floor {} | {} | Turn {}", info.floor, info.zone, info.turn), Color::DarkYellow, slot_bg);
            }
            None => {
                terminal.print(box_x + 2, y, &format!("Slot {} - Empty", i + 1), Color::DarkGray, slot_bg);
            }
        }
    }

    let hint_y = box_y + total_h - 1;
    terminal.print(box_x + 2, hint_y, "W/S: select  Enter: save  Esc: cancel", Color::DarkGray, bg);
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

    let name = npc_entity.name();
    terminal.print(bx + 2, by, &format!(" {} ", name), Color::DarkYellow, bg);
    terminal.print(bx + w - 12, by, &format!(" Gold:{}  ", gold), Color::DarkYellow, bg);

    let EntityKind::Npc(ref npc_data) = npc_entity.kind else { return; };
    let Some(prof) = npc_data.profession else { return; };

    let mut y = by + 2;

    let tab0_label = match prof {
        npc::NpcProfession::Blacksmith | npc::NpcProfession::Seamstress => "Services",
        npc::NpcProfession::Merchant => "Buy",
        npc::NpcProfession::Hunter => "Bounties",
    };
    let tab1_label = match prof {
        npc::NpcProfession::Merchant => "Sell",
        _ => "Inventory",
    };
    let t0_color = if tab == 0 { Color::Yellow } else { Color::DarkGray };
    let t1_color = if tab == 1 { Color::Yellow } else { Color::DarkGray };
    terminal.print(bx + 2, y, &format!("[TAB] {} | {}", tab0_label, tab1_label), Color::Gray, bg);
    terminal.print(bx + 8, y, tab0_label, t0_color, bg);
    terminal.print(bx + 11 + tab0_label.len() as u32, y, tab1_label, t1_color, bg);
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
                            &format!("{}Repair all gear ({}g)", if is_selected { "> " } else { "  " }, total_repair),
                            fg,
                            bg,
                        );
                    } else {
                        let (inv_idx, cost) = upgradeable[row - 1];
                        let fg = if is_selected { Color::Yellow } else { Color::White };
                        terminal.print(
                            bx + 2,
                            row_y,
                            &format!("{}Upgrade: {} ({}g)", if is_selected { "> " } else { "  " }, inventory.backpack[inv_idx].name, cost),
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
                                &format!("{}Repair all gear ({}g)", if is_selected { "> " } else { "  " }, total_repair),
                                fg,
                                bg,
                            );
                        }
                        1 => {
                            terminal.print(
                                bx + 2,
                                row_y,
                                &format!("{}Backpack +5 slots ({}g)", if is_selected { "> " } else { "  " }, npc::BACKPACK_UPGRADE_COST),
                                fg,
                                bg,
                            );
                        }
                        _ => {
                            let (inv_idx, cost) = upgradeable[row - 2];
                            terminal.print(
                                bx + 2,
                                row_y,
                                &format!("{}Upgrade: {} ({}g)", if is_selected { "> " } else { "  " }, inventory.backpack[inv_idx].name, cost),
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
                terminal.print(bx + 2, y, &format!("{}Buy random weapon", if cursor == 0 { "> " } else { "  " }), fg, bg);
                y += 1;
                let fg = if cursor == 1 { Color::Yellow } else { Color::White };
                terminal.print(bx + 2, y, &format!("{}Buy random armor", if cursor == 1 { "> " } else { "  " }), fg, bg);
            } else {
                draw_backpack_list(terminal, bx, by, w, h, &mut y, inventory, cursor, subclass, bg);
            }
        }
        npc::NpcProfession::Hunter => {
            terminal.print(bx + 2, y, "Accept a bounty quest:", Color::White, bg);
            y += 1;
            let fg = if cursor == 0 { Color::Yellow } else { Color::White };
            terminal.print(bx + 2, y, &format!("{}Request bounty", if cursor == 0 { "> " } else { "  " }), fg, bg);
        }
    }

    terminal.print(bx + 2, by + h - 1, " ENTER: select  TAB: switch  ESC: close ", Color::DarkGray, bg);
}

pub(crate) fn draw_backpack_list(
    terminal: &mut Terminal, bx: u32, by: u32, _w: u32, h: u32,
    y: &mut u32, inventory: &Inventory, cursor: usize, subclass: Option<Subclass>, bg: Color,
) {
    if inventory.backpack.is_empty() {
        terminal.print(bx + 3, *y, "(empty)", Color::DarkGray, bg);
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
            terminal.print(bx + 2, *y, &format!("  (... {} above)", scroll), Color::DarkGray, bg);
            *y += 1;
        }
        for (i, item) in inventory.backpack.iter().enumerate().skip(scroll) {
            if *y >= by + h - 2 { break; }
            let remaining_below = total.saturating_sub(i + 1);
            let is_last_row = *y + 1 >= by + h - 2;
            if is_last_row && remaining_below > 0 {
                terminal.print(bx + 2, *y, &format!("  (... {} below)", remaining_below), Color::DarkGray, bg);
                *y += 1;
                break;
            }
            let prefix = if i == cursor { "> " } else { "  " };
            let price = item.weapon.as_ref().map(|w| w.price())
                .or_else(|| item.armor.as_ref().map(|a| a.price()))
                .unwrap_or(5);
            let sell = (price / 3).max(1);
            if let Some(ref ws) = item.weapon {
                let star = if ws.is_specialty(subclass) { "*" } else { "" };
                let fg = if i == cursor { Color::Yellow } else { ws.status.color() };
                terminal.print(bx + 2, *y, &format!("{}{}{} ({}g)", prefix, star, item.name, sell), fg, bg);
            } else {
                let fg = if i == cursor { Color::Yellow } else { Color::White };
                terminal.print(bx + 2, *y, &format!("{}{} ({}g)", prefix, item.name, sell), fg, bg);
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
    terminal.print(bx + 2, by, " Character Sheet ", Color::Cyan, bg);

    let x = bx + 3;
    let mut y = by + 2;

    // Name & Age
    terminal.print(x, y, "Name:", Color::DarkCyan, bg);
    terminal.print(x + 9, y, &character.name, Color::White, bg);
    y += 1;
    terminal.print(x, y, "Age:", Color::DarkCyan, bg);
    terminal.print(x + 9, y, &format!("{}", character.age), Color::White, bg);
    y += 1;

    // Class & Subclass
    terminal.print(x, y, "Class:", Color::DarkCyan, bg);
    terminal.print(x + 9, y, character.class.name(), Color::White, bg);
    y += 1;
    terminal.print(x, y, "Spec:", Color::DarkCyan, bg);
    if let Some(sub) = character.subclass {
        terminal.print(x + 9, y, sub.name(), Color::White, bg);
    } else {
        terminal.print(x + 9, y, "None", Color::DarkGray, bg);
    }
    y += 2;

    // Stats
    terminal.print(x, y, "Stats", Color::Cyan, bg);
    // Game state on the right side
    let rx = x + 28;
    terminal.print(rx, y, "Status", Color::Cyan, bg);
    y += 1;
    terminal.draw_hsep(x, y, box_w - 6, Color::DarkCyan, bg);
    y += 1;

    for i in 0..6 {
        terminal.print(x + 1, y, STAT_SHORT[i], Color::DarkYellow, bg);
        terminal.print(x + 6, y, STAT_NAMES[i], Color::DarkGray, bg);
        let val_str = format!("{:2}", character.stats.get(i));
        terminal.print(x + 22, y, &val_str, Color::White, bg);
        // Right column: game state info
        match i {
            0 => {
                let hp_color = if gs.hp <= gs.max_hp / 4 { Color::Red }
                    else if gs.hp <= gs.max_hp / 2 { Color::DarkYellow }
                    else { Color::Green };
                terminal.print(rx, y, &format!("HP:    {}/{}", gs.hp, gs.max_hp), hp_color, bg);
            }
            1 => {
                terminal.print(rx, y, &format!("Lvl:   {}", gs.level), Color::White, bg);
            }
            2 => {
                terminal.print(rx, y, &format!("XP:    {}/{}", gs.xp, gs.xp_next), Color::Cyan, bg);
            }
            3 => {
                terminal.print(rx, y, &format!("Gold:  {}", gs.gold), Color::DarkYellow, bg);
            }
            4 => {
                terminal.print(rx, y, &format!("Floor: {}", gs.floor), Color::White, bg);
            }
            5 => {
                let zone = DungeonZone::from_floor(gs.floor);
                terminal.print(rx, y, &format!("Zone:  {}", zone.name()), Color::DarkGray, bg);
            }
            _ => {}
        }
        y += 1;
    }
    y += 1;

    // Talent
    terminal.print(x, y, "Talent:", Color::DarkCyan, bg);
    if let Some(talent) = character.talent {
        terminal.print(x + 9, y, talent.name(), Color::White, bg);
    } else {
        terminal.print(x + 9, y, "None", Color::DarkGray, bg);
    }
    y += 2;

    // Equipment
    terminal.print(x, y, "Equipment", Color::Cyan, bg);
    y += 1;
    terminal.draw_hsep(x, y, box_w - 6, Color::DarkCyan, bg);
    y += 1;

    // Main hand
    if let Some(ref item) = gs.inventory.main_hand {
        let star = item.weapon.as_ref().map_or(false, |w| w.is_specialty(character.subclass));
        let disp = if star { format!("*{}", item.name) } else { item.name.clone() };
        if let Some(ref w) = item.weapon {
            if w.is_broken() {
                terminal.print(x + 1, y, &format!("Main: {} {} [BROKEN]", item.glyph, disp), Color::DarkRed, bg);
            } else {
                terminal.print(x + 1, y, &format!("Main: {} {} ({}/{})", item.glyph, disp, w.current_durability, w.max_durability()), Color::Green, bg);
            }
        } else {
            terminal.print(x + 1, y, &format!("Main: {} {}", item.glyph, disp), Color::Green, bg);
        }
    } else {
        terminal.print(x + 1, y, "Main: (empty)", Color::DarkGray, bg);
    }
    y += 1;

    // Armor slots
    let slot_names = ["Head", "Body", "Legs", "Feet"];
    for (si, sn) in slot_names.iter().enumerate() {
        if y >= by + box_h - 2 { break; }
        if let Some(ref item) = gs.inventory.armor[si] {
            if let Some(ref a) = item.armor {
                if a.is_broken() {
                    terminal.print(x + 1, y, &format!("{}: {} {} [BROKEN]", sn, item.glyph, item.name), Color::DarkRed, bg);
                } else {
                    terminal.print(x + 1, y, &format!("{}: {} {} ({}/{})", sn, item.glyph, item.name, a.current_durability, a.max_durability()), Color::Cyan, bg);
                }
            } else {
                terminal.print(x + 1, y, &format!("{}: {} {}", sn, item.glyph, item.name), Color::Cyan, bg);
            }
        } else {
            terminal.print(x + 1, y, &format!("{}: (empty)", sn), Color::DarkGray, bg);
        }
        y += 1;
    }

    // Defense total
    y += 1;
    if y < by + box_h - 1 {
        let total_def = gs.inventory.total_defense(character.subclass);
        terminal.print(x + 1, y, &format!("Total Defense: {}", total_def), Color::DarkCyan, bg);
    }

    // Hint
    terminal.print(bx + 2, by + box_h - 1, " ESC/Ctrl+I: close ", Color::DarkGray, bg);
}

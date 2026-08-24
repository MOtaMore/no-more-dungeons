use crate::console::{Buffer, Cell, Color, Rect};
use crate::game::entity::body::{BodyRegion, InjuryLevel};
use crate::game::infra::config;
use crate::game::entity::entity::{DungeonZone, Entity, EntityKind, MonsterKind};
use crate::game::infra::i18n;
use crate::game::item::item::{EquipSlot, ItemKind, Material};
use crate::game::infra::log::Severity;
use crate::game::world::map::Tile;
use crate::game::state::{GameState, ViewMode};

/// Colores para cada tipo de tile, dependiendo de la zona.
fn tile_colors(tile: Tile, visible: bool, zone: DungeonZone) -> (Color, Color) {
    if visible {
        match tile {
            Tile::Wall => match zone {
                DungeonZone::Sewer     => (Color::DarkGray, Color::Rgb(30, 40, 30)),
                DungeonZone::Necropolis => (Color::Rgb(140, 90, 90), Color::Rgb(50, 20, 20)),
                DungeonZone::Mines     => (Color::Rgb(120, 100, 60), Color::Rgb(40, 30, 15)),
            },
            Tile::Floor => match zone {
                DungeonZone::Sewer     => (Color::Rgb(80, 90, 80), Color::Black),
                DungeonZone::Necropolis => (Color::Rgb(130, 80, 80), Color::Rgb(25, 10, 10)),
                DungeonZone::Mines     => (Color::Rgb(100, 85, 50), Color::Black),
            },
            Tile::DoorClosed => (Color::DarkYellow, Color::Black),
            Tile::DoorOpen => (Color::Yellow, Color::Black),
            Tile::StairsDown => (Color::Cyan, Color::Black),
            Tile::StairsUp => (Color::Cyan, Color::Black),
            Tile::Chest => (Color::DarkYellow, Color::Black),
            Tile::ChestOpen => (Color::Yellow, Color::Black),
            Tile::Void => (Color::Black, Color::Black),
            Tile::Anvil => (Color::DarkRed, Color::Black),
            Tile::ShopCounter => (Color::Green, Color::Black),
            Tile::Loom => (Color::Magenta, Color::Black),
            Tile::HunterPost => (Color::DarkYellow, Color::Black),
            Tile::Water => (Color::Blue, Color::DarkBlue),
            Tile::ShallowWater => (Color::DarkCyan, Color::Rgb(0, 30, 50)),
            Tile::Blood => (Color::DarkRed, Color::Rgb(40, 0, 0)),
            Tile::Gravel => (Color::Rgb(110, 90, 60), Color::Black),
            Tile::Moss => (Color::Rgb(60, 100, 30), Color::Rgb(15, 25, 5)),
            Tile::Bone => (Color::Rgb(180, 170, 140), Color::Rgb(30, 15, 15)),
        }
    } else {
        // Explorado pero no visible: más oscuro.
        match tile {
            Tile::Wall => match zone {
                DungeonZone::Sewer     => (Color::Rgb(30, 35, 30), Color::Black),
                DungeonZone::Necropolis => (Color::Rgb(50, 30, 30), Color::Black),
                DungeonZone::Mines     => (Color::Rgb(45, 38, 20), Color::Black),
            },
            Tile::Floor | Tile::Blood | Tile::Gravel | Tile::Moss | Tile::Bone
                => (Color::DarkGray, Color::Black),
            Tile::DoorClosed => (Color::DarkGray, Color::Black),
            Tile::DoorOpen => (Color::DarkGray, Color::Black),
            Tile::StairsDown => (Color::DarkCyan, Color::Black),
            Tile::StairsUp => (Color::DarkCyan, Color::Black),
            Tile::Chest => (Color::DarkGray, Color::Black),
            Tile::ChestOpen => (Color::DarkGray, Color::Black),
            Tile::Void => (Color::Black, Color::Black),
            Tile::Anvil => (Color::DarkGray, Color::Black),
            Tile::ShopCounter => (Color::DarkGray, Color::Black),
            Tile::Loom => (Color::DarkGray, Color::Black),
            Tile::HunterPost => (Color::DarkGray, Color::Black),
            Tile::Water => (Color::DarkBlue, Color::Black),
            Tile::ShallowWater => (Color::Rgb(0, 40, 50), Color::Black),
        }
    }
}

/// Color de un monstruo según su tipo.
fn monster_color(kind: MonsterKind) -> Color {
    match kind {
        // Desagüe
        MonsterKind::Rat             => Color::DarkYellow,
        MonsterKind::Crocodile       => Color::DarkGreen,
        MonsterKind::GiantCentipede  => Color::DarkRed,
        MonsterKind::WildDog         => Color::DarkYellow,
        MonsterKind::Gremlin         => Color::Green,
        MonsterKind::RatKing         => Color::Yellow,
        MonsterKind::RatQueen        => Color::DarkYellow,
        // Necro Limbo
        MonsterKind::Zombie          => Color::DarkGreen,
        MonsterKind::SkeletonDog     => Color::White,
        MonsterKind::Homunculus      => Color::DarkMagenta,
        MonsterKind::Wraith          => Color::DarkMagenta,
        MonsterKind::Skeleton        => Color::White,
        MonsterKind::SoulInPain      => Color::Cyan,
        MonsterKind::CursedNecromancer => Color::Magenta,
        // Minas Pútridas
        MonsterKind::MoleRat         => Color::DarkYellow,
        MonsterKind::Goblin          => Color::Green,
        MonsterKind::Orc             => Color::DarkGreen,
        MonsterKind::Hobgoblin       => Color::DarkRed,
        MonsterKind::Golem           => Color::DarkGray,
        MonsterKind::HobgoblinKing   => Color::Red,
    }
}

/// Color según severidad del mensaje.
fn severity_color(severity: Severity) -> Color {
    match severity {
        Severity::Info => Color::Gray,
        Severity::Combat => Color::Yellow,
        Severity::Good => Color::Green,
        Severity::Danger => Color::Red,
        Severity::System => Color::Cyan,
    }
}

/// Dibuja toda la interfaz del juego.
pub fn draw_ui(buf: &mut Buffer, game: &GameState) {
    let full = Rect::full(buf.width(), buf.height());

    // Borde exterior doble.
    buf.draw_double_box(full, Color::DarkCyan, Color::Black);
    buf.draw_box_title(full, "No More Dungeons", Color::Yellow, Color::Black);

    let inner = full.inner();

    match game.view_mode {
        ViewMode::Game => draw_game_view(buf, inner, game),
        ViewMode::Inventory => draw_inventory_view(buf, inner, game),
        ViewMode::ChestView => draw_chest_view(buf, inner, game),
        ViewMode::Paused => {
            draw_game_view(buf, inner, game);
            draw_pause_overlay(buf, game);
        }
        ViewMode::Blacksmith => {
            draw_game_view(buf, inner, game);
            draw_blacksmith_overlay(buf, game);
        }
        ViewMode::Merchant => {
            draw_game_view(buf, inner, game);
            draw_merchant_overlay(buf, game);
        }
        ViewMode::Seamstress => {
            draw_game_view(buf, inner, game);
            draw_seamstress_overlay(buf, game);
        }
        ViewMode::Identifying => draw_identifying_view(buf, inner, game),
        ViewMode::Enchanting  => draw_enchanting_view(buf, inner, game),
        ViewMode::Targeting => {
            draw_game_view(buf, inner, game);
            draw_targeting_overlay(buf, inner, game);
        }
        ViewMode::DebugConsole => {
            draw_game_view(buf, inner, game);
            draw_debug_console_overlay(buf, game);
        }
        ViewMode::Dialogue => {
            draw_game_view(buf, inner, game);
            draw_dialogue_overlay(buf, game);
        }
        ViewMode::DemoEnd => {
            draw_demo_end_screen(buf, inner, game);
        }
    }
}

/// Trunca un string a `max_chars` caracteres visibles (unicode-safe), añadiendo "..." si se trunca.
fn truncate_display(s: &str, max_chars: usize) -> String {
    if max_chars < 4 {
        return s.chars().take(max_chars).collect();
    }
    let count = s.chars().count();
    if count <= max_chars {
        s.to_string()
    } else {
        let truncated: String = s.chars().take(max_chars - 3).collect();
        format!("{}...", truncated)
    }
}

fn draw_game_view(buf: &mut Buffer, inner: Rect, game: &GameState) {
    // Layout responsivo: stats_width y log_height escalan con el tamaño de ventana.
    let stats_width: u16 = (inner.width / 4).clamp(20, 30);
    let (left, right) = inner.split_vertical(inner.width.saturating_sub(stats_width));

    let log_height: u16 = (inner.height / 5).clamp(5, 12);
    let (map_area, log_area) = left.split_horizontal(left.height.saturating_sub(log_height));

    // --- MAPA ---
    draw_map_panel(buf, map_area, game);

    // --- STATS ---
    draw_stats_panel(buf, right, game);

    // --- LOG ---
    draw_log_panel(buf, log_area, game);
}

/// Dibuja el panel del mapa con scroll centrado en el jugador.
fn draw_map_panel(buf: &mut Buffer, area: Rect, game: &GameState) {
    buf.draw_box(area, Color::Gray, Color::Black);

    let inner = area.inner();
    if inner.width == 0 || inner.height == 0 {
        return;
    }

    // Scroll centrado en el jugador.
    let cam_x = game.player.x - (inner.width as i32) / 2;
    let cam_y = game.player.y - (inner.height as i32) / 2;

    // Dibujar tiles.
    for sy in 0..inner.height as i32 {
        for sx in 0..inner.width as i32 {
            let mx = cam_x + sx;
            let my = cam_y + sy;

            let bx = inner.x + sx as u16;
            let by = inner.y + sy as u16;

            if !game.map.in_bounds(mx, my) {
                buf.set(bx, by, Cell::new(' ', Color::Black, Color::Black));
                continue;
            }

            let tile = game.map.get(mx, my);
            let visible = game.map.is_visible(mx, my);
            let explored = game.map.is_explored(mx, my);

            if !explored {
                buf.set(bx, by, Cell::new(' ', Color::Black, Color::Black));
                continue;
            }

            let (fg, bg) = tile_colors(tile, visible, game.zone);
            buf.set(bx, by, Cell::new(tile.glyph(), fg, bg));
        }
    }

    // Dibujar cadáveres (solo en tiles explorados, sin cofre encima).
    for &(cx, cy, glyph) in &game.map.corpses {
        let sx = cx - cam_x;
        let sy = cy - cam_y;
        if sx < 0 || sx >= inner.width as i32 || sy < 0 || sy >= inner.height as i32 { continue; }
        if !game.map.is_explored(cx, cy) { continue; }
        let tile = game.map.get(cx, cy);
        if tile == Tile::Chest || tile == Tile::ChestOpen { continue; }
        let bx = inner.x + sx as u16;
        let by = inner.y + sy as u16;
        let fg = if game.map.is_visible(cx, cy) { Color::DarkGray } else { Color::Rgb(40, 40, 40) };
        buf.set(bx, by, Cell::new(glyph, fg, Color::Black));
    }

    // Dibujar monstruos (solo los visibles y vivos).
    for monster in &game.monsters {
        if monster.is_dead() {
            continue;
        }
        if !game.map.is_visible(monster.x, monster.y) {
            continue;
        }

        let sx = monster.x - cam_x;
        let sy = monster.y - cam_y;
        if sx >= 0 && sx < inner.width as i32 && sy >= 0 && sy < inner.height as i32 {
            let bx = inner.x + sx as u16;
            let by = inner.y + sy as u16;

            let color = match &monster.kind {
                EntityKind::Monster(k) => monster_color(*k),
                _ => Color::White,
            };
            // Almas en Pena dormidas se muestran en gris oscuro.
            let color = match &monster.kind {
                EntityKind::Monster(MonsterKind::SoulInPain) if monster.ai_state == 0 => Color::DarkGray,
                _ => color,
            };
            // Bounty target: fondo amarillo para destacar.
            let bg = match &monster.kind {
                EntityKind::Monster(k) if game.bounty.as_ref()
                    .is_some_and(|b| b.target == *k && b.status == crate::game::entity::npc::BountyStatus::Active)
                    => Color::DarkYellow,
                _ => Color::Black,
            };
            buf.set(bx, by, Cell::new(monster.glyph, color, bg));
        }
    }

    // Dibujar avisos de escombros del Rey Trasgo.
    for &(dx, dy, turns) in &game.debris_warnings {
        if !game.map.is_visible(dx, dy) { continue; }
        let sx = dx - cam_x;
        let sy = dy - cam_y;
        if sx >= 0 && sx < inner.width as i32 && sy >= 0 && sy < inner.height as i32 {
            let bx = inner.x + sx as u16;
            let by = inner.y + sy as u16;
            let fg = if turns <= 1 { Color::Red } else { Color::Yellow };
            buf.set(bx, by, Cell::new('!', fg, Color::Black));
        }
    }

    // Dibujar jugador.
    {
        let sx = game.player.x - cam_x;
        let sy = game.player.y - cam_y;
        if sx >= 0 && sx < inner.width as i32 && sy >= 0 && sy < inner.height as i32 {
            let bx = inner.x + sx as u16;
            let by = inner.y + sy as u16;

            let player_fg = if game.game_over {
                Color::DarkRed
            } else {
                Color::Yellow
            };
            buf.set(bx, by, Cell::new('@', player_fg, Color::Black));
        }
    }
}

/// Dibuja el panel de estadísticas.
fn draw_stats_panel(buf: &mut Buffer, area: Rect, game: &GameState) {
    let loc = game.locale();
    buf.draw_box(area, Color::Gray, Color::Black);
    buf.draw_box_title(area, loc.stats, Color::Cyan, Color::Black);

    let inner = area.inner();
    if inner.width < 10 || inner.height < 6 {
        return;
    }

    let s = &game.player.stats;
    let attrs = game.effective_attrs();
    let mut y = inner.y;
    let x = inner.x;
    let w = inner.width;

    // Nombre
    buf.print(x, y, loc.player_name, Color::Yellow, Color::Black);
    y += 2;

    // HP con barra.
    let hp_text = format!("{}: {}/{}", loc.hp_label, s.hp, s.max_hp);
    buf.print(x, y, &hp_text, Color::White, Color::Black);
    y += 1;
    if w >= 4 {
        let bar_w = (w - 1).min(18);
        let progress = s.hp as f32 / s.max_hp as f32;
        let bar_color = if progress > 0.6 {
            Color::Green
        } else if progress > 0.3 {
            Color::Yellow
        } else {
            Color::Red
        };
        let bar_bg = Color::DarkGray;
        buf.draw_progress_bar(x, y, bar_w, progress, bar_color, Color::Black, bar_bg);
    }
    y += 2;

    // Stats de combate (incluyendo bonus de equipo).
    let total_atk = s.attack + game.inventory.total_attack_bonus() + game.inventory.weapon_damage();
    let total_def = s.defense + game.inventory.total_defense_bonus();
    buf.print(x, y, &format!("{}: {}", loc.atk_label, total_atk), Color::Red, Color::Black);
    y += 1;
    buf.print(x, y, &format!("{}: {}", loc.def_label, total_def), Color::Blue, Color::Black);
    y += 2;

    // Atributos.
    buf.print(x, y, &format!("{}: {}", loc.str_label, attrs.strength), Color::Red, Color::Black);
    y += 1;
    buf.print(x, y, &format!("{}: {}", loc.dex_label, attrs.dexterity), Color::Green, Color::Black);
    y += 1;
    buf.print(x, y, &format!("{}: {}", loc.int_label, attrs.intelligence), Color::Cyan, Color::Black);
    y += 1;
    buf.print(x, y, &format!("{}: {}", loc.lck_label, attrs.luck), Color::Magenta, Color::Black);
    y += 1;
    buf.print(x, y, &format!("{}: {}", loc.cha_label, attrs.charisma), Color::Yellow, Color::Black);
    y += 1;
    buf.print(x, y, &format!("{}: {}", loc.mnd_label, attrs.mind), Color::Blue, Color::Black);
    y += 2;

    // Peso.
    let weight = game.inventory.total_weight();
    let max_w = game.inventory.max_weight;
    let weight_color = if weight > max_w * 0.8 { Color::Red } else { Color::Gray };
    buf.print(x, y, &format!("{:.1}/{:.0}kg", weight, max_w), weight_color, Color::Black);
    y += 1;

    // Oro.
    buf.print(x, y, &format!("{} {}", loc.gold_label, game.gold), Color::Yellow, Color::Black);
    y += 2;

    // Nivel y XP.
    buf.print(x, y, &format!("{} {}", loc.level_label, s.level), Color::White, Color::Black);
    y += 1;
    buf.print(
        x,
        y,
        &format!("{}: {}/{}", loc.xp_label, s.xp, s.xp_next),
        Color::DarkMagenta,
        Color::Black,
    );
    y += 1;
    if w >= 4 {
        let bar_w = (w - 1).min(18);
        let xp_progress = s.xp as f32 / s.xp_next.max(1) as f32;
        buf.draw_progress_bar(
            x,
            y,
            bar_w,
            xp_progress,
            Color::Magenta,
            Color::Black,
            Color::DarkMagenta,
        );
    }
    y += 2;

    // Estado corporal (solo si hay alguna herida).
    if game.player.body.has_any_injury() && y + 2 < inner.bottom() {
        for region in BodyRegion::ALL {
            let injury = game.player.body.injury(region);
            if injury == InjuryLevel::Healthy { continue; }
            if y >= inner.bottom() { break; }
            let color = match injury {
                InjuryLevel::Bruised => Color::Yellow,
                InjuryLevel::Wounded => Color::Red,
                InjuryLevel::Broken => Color::DarkRed,
                InjuryLevel::Healthy => unreachable!(),
            };
            let region_name = loc.body_region_name(region);
            let injury_name = loc.injury_name(injury);
            let text = format!("{}: {}", region_name, injury_name);
            let text = truncate_display(&text, w as usize);
            buf.print(x, y, &text, color, Color::Black);
            y += 1;
        }
        y += 1;
    }

    // Info del dungeon.
    buf.print(
        x,
        y,
        &format!("{} {}", loc.floor_label, game.depth),
        Color::Cyan,
        Color::Black,
    );
    y += 1;
    buf.print(
        x,
        y,
        &format!("{} {}", loc.turn_label, game.turn),
        Color::DarkGray,
        Color::Black,
    );

    // Monstruos visibles.
    y += 2;
    if y < inner.bottom() {
        buf.print(x, y, loc.visible_label, Color::Gray, Color::Black);
        y += 1;
    }

    let mut visible_monsters: Vec<&Entity> = game
        .monsters
        .iter()
        .filter(|m| !m.is_dead() && game.map.is_visible(m.x, m.y))
        .collect();
    visible_monsters.sort_by_key(|m| {
        let dx = m.x - game.player.x;
        let dy = m.y - game.player.y;
        dx * dx + dy * dy
    });

    for monster in visible_monsters.iter().take(6) {
        if y >= inner.bottom() {
            break;
        }
        let color = match &monster.kind {
            EntityKind::Monster(k) => monster_color(*k),
            _ => Color::White,
        };
        let mon_name = match &monster.kind {
            EntityKind::Monster(k) => game.monster_name(*k),
            _ => &monster.name,
        };
        let info = format!(
            "{} {} ({}/{})",
            monster.glyph, mon_name, monster.stats.hp, monster.stats.max_hp
        );
        let info = truncate_display(&info, w as usize);
        buf.print(x, y, &info, color, Color::Black);
        y += 1;
    }

    // Si game over, mostrar mensaje.
    if game.game_over {
        y = inner.bottom().saturating_sub(2);
        buf.print(x, y, loc.game_over_text, Color::Red, Color::Black);
        y += 1;
        buf.print(x, y, &config::gamepad_hint(loc.quit_hint), Color::DarkGray, Color::Black);
    } else {
        // Mostrar pista de interacción si estamos en un tile especial.
        let tile = game.map.get(game.player.x, game.player.y);
        if tile == Tile::Anvil || tile == Tile::ShopCounter || tile == Tile::Loom
            || tile == Tile::HunterPost
        {
            y = inner.bottom().saturating_sub(1);
            buf.print(x, y, &config::gamepad_hint(loc.interact_hint), Color::Yellow, Color::Black);
        }
    }
}

/// Dibuja el panel de mensajes.
fn draw_log_panel(buf: &mut Buffer, area: Rect, game: &GameState) {
    buf.draw_box(area, Color::Gray, Color::Black);
    buf.draw_box_title(area, game.locale().messages, Color::DarkCyan, Color::Black);

    let inner = area.inner();
    if inner.width == 0 || inner.height == 0 {
        return;
    }

    let max_lines = inner.height as usize;
    let entries = game.log.scrolled(max_lines, game.log_scroll);

    for (i, entry) in entries.iter().enumerate() {
        let y = inner.y + i as u16;
        if y >= inner.bottom() {
            break;
        }
        let color = severity_color(entry.severity);
        let text = truncate_display(&entry.text, inner.width as usize);
        buf.print(inner.x, y, &text, color, Color::Black);
    }

    // Indicador de scroll si no estamos al final.
    if game.log_scroll > 0 {
        let indicator = format!("▲ {}", game.log_scroll);
        let ix = inner.right().saturating_sub(indicator.len() as u16);
        buf.print(ix, inner.y, &indicator, Color::DarkGray, Color::Black);
    }
}

// ══════════════════════════════════════════════════════
//  PANTALLA DE INVENTARIO
// ══════════════════════════════════════════════════════

use crate::game::item::item::EquipmentData;
use crate::game::item::item::Item;

/// Construye una cadena de comparación como "DMG +3  DEF -1  STR +2".
/// Compara el item nuevo con el equipo actualmente en el slot correspondiente.
fn build_comparison(new_data: &EquipmentData, equipped: &[Option<Item>; 6], loc: &i18n::Locale) -> String {
    let slot_idx = match new_data.slot {
        EquipSlot::Head => 0,
        EquipSlot::Body => 1,
        EquipSlot::MainHand => 2,
        EquipSlot::OffHand => 3,
        EquipSlot::Legs => 4,
        EquipSlot::Feet => 5,
    };

    let old = equipped[slot_idx]
        .as_ref()
        .and_then(|item| item.equipment_data());

    let (old_dmg, old_def, old_atk, old_str, old_dex, old_int, old_lck) = match old {
        Some(d) => (d.base_damage, d.defense, d.attack_bonus,
                    d.str_bonus, d.dex_bonus, d.int_bonus, d.lck_bonus),
        None => (0, 0, 0, 0, 0, 0, 0),
    };

    let mut parts: Vec<(i32, &str)> = Vec::new();

    let d_dmg = new_data.base_damage - old_dmg;
    let d_def = new_data.defense - old_def;
    let d_atk = new_data.attack_bonus - old_atk;
    let d_str = new_data.str_bonus - old_str;
    let d_dex = new_data.dex_bonus - old_dex;
    let d_int = new_data.int_bonus - old_int;
    let d_lck = new_data.lck_bonus - old_lck;

    if d_dmg != 0 { parts.push((d_dmg, loc.dmg_label)); }
    if d_def != 0 { parts.push((d_def, loc.def_label)); }
    if d_atk != 0 { parts.push((d_atk, loc.atk_label)); }
    if d_str != 0 { parts.push((d_str, loc.str_label)); }
    if d_dex != 0 { parts.push((d_dex, loc.dex_label)); }
    if d_int != 0 { parts.push((d_int, loc.int_label)); }
    if d_lck != 0 { parts.push((d_lck, loc.lck_label)); }

    if parts.is_empty() {
        return String::new();
    }

    parts.iter()
        .map(|(val, label)| {
            if *val > 0 { format!("+{} {}", val, label) }
            else { format!("{} {}", val, label) }
        })
        .collect::<Vec<_>>()
        .join("  ")
}

/// Dibuja la línea de comparación con colores: verde para ganancias, rojo para pérdidas.
fn draw_comparison_line(buf: &mut Buffer, x: u16, y: u16, max_w: u16, text: &str) {
    let mut cx = x;
    for token in text.split("  ") {
        if cx >= x + max_w { break; }
        let color = if token.starts_with('+') {
            Color::Green
        } else {
            Color::Red
        };
        let remaining = (x + max_w - cx) as usize;
        let display = truncate_display(token, remaining);
        buf.print(cx, y, &display, color, Color::Black);
        cx += display.chars().count() as u16 + 2;
    }
}

/// Genera un tooltip compacto de stats de un equipo, mostrando efecto de durabilidad.
/// Ejemplo: "DMG 4(5) DEF +2 STR +1 ✦2"
fn build_equip_tooltip(data: &EquipmentData, loc: &i18n::Locale) -> String {
    let dur_ratio = if data.max_durability > 0 {
        data.durability as f32 / data.max_durability as f32
    } else {
        1.0
    };
    let worn = dur_ratio < 1.0;
    let scale = |base: i32| -> i32 { (base as f32 * dur_ratio).round() as i32 };

    let mut parts: Vec<String> = Vec::new();

    // Daño base (escalado por durabilidad).
    if data.base_damage > 0 {
        if worn {
            parts.push(format!("{} {}({})", loc.dmg_label, scale(data.base_damage), data.base_damage));
        } else {
            parts.push(format!("{} {}", loc.dmg_label, data.base_damage));
        }
    }
    // Defensa (escalado por durabilidad).
    if data.defense > 0 {
        if worn {
            parts.push(format!("{} +{}(+{})", loc.def_label, scale(data.defense), data.defense));
        } else {
            parts.push(format!("{} +{}", loc.def_label, data.defense));
        }
    }
    // Bonus de ataque para escudos (armas ya muestran DMG).
    if data.attack_bonus > 0 && data.base_damage == 0 {
        if worn {
            parts.push(format!("{} +{}(+{})", loc.atk_label, scale(data.attack_bonus), data.attack_bonus));
        } else {
            parts.push(format!("{} +{}", loc.atk_label, data.attack_bonus));
        }
    }
    // Bonus de atributos (no escalados por durabilidad).
    if data.str_bonus != 0 { parts.push(format!("{} {:+}", loc.str_label, data.str_bonus)); }
    if data.dex_bonus != 0 { parts.push(format!("{} {:+}", loc.dex_label, data.dex_bonus)); }
    if data.int_bonus != 0 { parts.push(format!("{} {:+}", loc.int_label, data.int_bonus)); }
    if data.lck_bonus != 0 { parts.push(format!("{} {:+}", loc.lck_label, data.lck_bonus)); }

    parts.join(" ")
}

fn draw_inventory_view(buf: &mut Buffer, inner: Rect, game: &GameState) {
    // Layout: arriba equipo+mochila, abajo log de mensajes.
    let log_height: u16 = (inner.height / 5).clamp(4, 8);
    let (top, log_area) = inner.split_horizontal(inner.height.saturating_sub(log_height));

    let equip_width = top.width / 3;
    let (left, right) = top.split_vertical(equip_width);

    draw_equipment_panel(buf, left, game);
    draw_bag_panel(buf, right, game);
    draw_log_panel(buf, log_area, game);
}

/// Color de una herida para el display.
fn injury_color(level: InjuryLevel) -> Color {
    match level {
        InjuryLevel::Healthy => Color::Green,
        InjuryLevel::Bruised => Color::Yellow,
        InjuryLevel::Wounded => Color::Red,
        InjuryLevel::Broken => Color::DarkRed,
    }
}

/// Dibuja una barra de salud corporal en línea.
/// Ancho adaptable: llena proporcionalmente según nivel de herida.
fn draw_limb_bar(buf: &mut Buffer, x: u16, y: u16, bar_w: u16, level: InjuryLevel) {
    if bar_w == 0 { return; }
    let ratio = match level {
        InjuryLevel::Healthy => 1.0f32,
        InjuryLevel::Bruised => 0.75,
        InjuryLevel::Wounded => 0.40,
        InjuryLevel::Broken  => 0.15,
    };
    let color = injury_color(level);
    let filled = ((bar_w as f32 * ratio).round() as u16).max(if level == InjuryLevel::Healthy { bar_w } else { 1 });
    let bg = Color::Black;
    for i in 0..bar_w {
        if i < filled {
            buf.print(x + i, y, "█", color, bg);
        } else {
            buf.print(x + i, y, "░", Color::DarkGray, bg);
        }
    }
}

fn draw_equipment_panel(buf: &mut Buffer, area: Rect, game: &GameState) {
    let loc = game.locale();
    buf.draw_box(area, Color::Gray, Color::Black);
    buf.draw_box_title(area, loc.equipment_title, Color::Yellow, Color::Black);

    let inner = area.inner();
    if inner.width < 4 || inner.height < 6 { return; }

    let int = game.effective_attrs().intelligence;
    let max_w = inner.width as usize;
    let mut y = inner.y;
    let x = inner.x;
    let body = &game.player.body;
    let show_bars = game.equip_show_bars;

    for (i, slot) in EquipSlot::ALL.iter().enumerate() {
        if y + 1 >= inner.bottom() { break; }

        let slot_name = i18n::slot_name(i, game.language);
        let equipped = game.inventory.get_equipped(*slot);
        let region = BodyRegion::from_index(i);
        let injury = body.injury(region);

        // Slot label.
        let label = format!("[{}] {}:", i + 1, slot_name);
        buf.print(x, y, &truncate_display(&label, max_w), Color::DarkCyan, Color::Black);
        y += 1;

        if show_bars {
            // Modo barras: barra de salud (4 chars) + nombre de herida.
            draw_limb_bar(buf, x + 1, y, 4, injury);
            let inj_text = loc.injury_name(injury);
            let inj_color = injury_color(injury);
            buf.print(x + 6, y, &truncate_display(inj_text, max_w.saturating_sub(6)), inj_color, Color::Black);
        } else {
            // Modo equipo: objeto equipado o estado vacío/herida.
            match equipped {
                Some(item) => {
                    let name = item.localized_visible_name(int, game.language);
                    let color = if item.cursed && int >= 5 {
                        Color::Red
                    } else {
                        Color::White
                    };
                    let dur_text = if let ItemKind::Equipment(ref data) = item.kind {
                        format!(" {}/{}", data.durability, data.max_durability)
                    } else {
                        String::new()
                    };
                    let name_budget = max_w.saturating_sub(1 + dur_text.chars().count());
                    let display = truncate_display(&name, name_budget);
                    buf.print(x + 1, y, &display, color, Color::Black);

                    if let ItemKind::Equipment(ref data) = item.kind {
                        let dur_color = if data.durability <= data.max_durability / 4 {
                            Color::Red
                        } else if data.durability <= data.max_durability / 2 {
                            Color::Yellow
                        } else {
                            Color::DarkGray
                        };
                        let dur_x = x + 1 + (inner.width - 1).saturating_sub(dur_text.chars().count() as u16);
                        buf.print(dur_x, y, &dur_text, dur_color, Color::Black);

                        if y + 1 < inner.bottom() {
                            let tip = build_equip_tooltip(data, loc);
                            let tip = truncate_display(&tip, max_w.saturating_sub(1));
                            buf.print(x + 1, y + 1, &tip, Color::DarkGray, Color::Black);
                        }
                    }
                }
                None => {
                    if injury != InjuryLevel::Healthy {
                        let inj_text = loc.injury_name(injury);
                        buf.print(x + 1, y, &truncate_display(inj_text, max_w.saturating_sub(1)), injury_color(injury), Color::Black);
                    } else {
                        buf.print(x + 1, y, &truncate_display(loc.empty_slot, max_w.saturating_sub(1)), Color::DarkGray, Color::Black);
                    }
                }
            }
        }
        y += 2;
    }

    // Totales de equipo.
    if y + 4 < inner.bottom() {
        y += 1;
        let inv = &game.inventory;
        buf.print(x, y, &truncate_display(&format!("{} eq: +{}", loc.def_label, inv.total_defense_bonus()), max_w), Color::Blue, Color::Black);
        y += 1;
        buf.print(x, y, &truncate_display(&format!("{} eq: +{}", loc.atk_label, inv.total_attack_bonus()), max_w), Color::Red, Color::Black);
    }

    // Controles.
    let cy = inner.bottom().saturating_sub(2);
    buf.print(x, cy, &truncate_display(&config::gamepad_hint(loc.unequip_hint), max_w), Color::DarkGray, Color::Black);
    buf.print(x, cy + 1, &truncate_display(&config::gamepad_hint(loc.close_hint), max_w), Color::DarkGray, Color::Black);
}

fn draw_bag_panel(buf: &mut Buffer, area: Rect, game: &GameState) {
    let loc = game.locale();
    buf.draw_box(area, Color::Gray, Color::Black);

    // Título con peso/espacio.
    let inv = &game.inventory;
    let title = format!(
        "{} {}/{} | {:.1}/{:.0}kg",
        loc.bag_title, inv.used_size(), inv.max_size,
        inv.bag_weight(), inv.max_weight,
    );
    buf.draw_box_title(area, &title, Color::Yellow, Color::Black);

    let inner = area.inner();
    if inner.width < 10 || inner.height < 4 { return; }

    let int = game.effective_attrs().intelligence;
    let cursor = game.inv_cursor;
    let items = &game.inventory.items;

    if items.is_empty() {
        buf.print(inner.x, inner.y + 1, loc.empty_bag, Color::DarkGray, Color::Black);
    }

    let max_visible = (inner.height as usize).saturating_sub(3);
    let scroll_start = if cursor >= max_visible {
        cursor - max_visible + 1
    } else {
        0
    };

    for (vi, idx) in (scroll_start..items.len()).enumerate() {
        if vi >= max_visible { break; }
        let y = inner.y + vi as u16;
        let item = &items[idx];

        let is_selected = idx == cursor;
        let bg = if is_selected { Color::DarkGray } else { Color::Black };

        // Prefix: letra del tipo de item.
        let prefix = match &item.kind {
            ItemKind::Equipment(_) => "E",
            ItemKind::Potion(_) => "P",
            ItemKind::Scroll(_) => "S",
        };

        let name = match &item.kind {
            ItemKind::Potion(kind) => game.potion_display_name(*kind),
            _ => item.localized_visible_name(int, game.language),
        };
        let weight_str = format!("{:.1}kg", item.weight);
        let line = format!("{} {} {}", prefix, name, weight_str);

        let fg = if item.cursed && int >= 5 {
            Color::Red
        } else {
            match &item.kind {
                ItemKind::Equipment(_) => Color::White,
                ItemKind::Potion(kind) => {
                    if game.identified_potions[kind.index()] {
                        Color::Green
                    } else {
                        Color::Magenta
                    }
                }
                ItemKind::Scroll(_) => Color::Cyan,
            }
        };

        let display = truncate_display(&line, inner.width as usize);

        if is_selected {
            // Highlight the full row.
            for dx in 0..inner.width {
                buf.set(inner.x + dx, y, Cell::new(' ', Color::Black, bg));
            }
        }
        buf.print(inner.x, y, &display, fg, bg);
    }

    // Detalle del item seleccionado.
    if !items.is_empty() && cursor < items.len() {
        let item = &items[cursor];
        let desc = match &item.kind {
            ItemKind::Potion(kind) => game.potion_display_desc(*kind),
            _ => if item.cursed && int < 5 { "???".into() } else { item.display_desc(game.language) },
        };

        // Comparación con el equipo actual (solo para Equipment).
        let comparison = if let ItemKind::Equipment(new_data) = &item.kind {
            build_comparison(new_data, &game.inventory.equipped, loc)
        } else {
            String::new()
        };

        // Si hay comparación, necesitamos una línea extra.
        let has_cmp = !comparison.is_empty();
        let detail_y = inner.bottom().saturating_sub(if has_cmp { 4 } else { 3 });

        // Línea de detalle.
        let desc = truncate_display(&desc, inner.width as usize);
        buf.print(inner.x, detail_y, &desc, Color::Gray, Color::Black);

        // Línea de comparación.
        if has_cmp {
            draw_comparison_line(buf, inner.x, detail_y + 1, inner.width, &comparison);
        }

        // Controles.
        let ctrl_y = inner.bottom().saturating_sub(1);
        let ctrl = match &item.kind {
            ItemKind::Equipment(_) => loc.equip_drop_hint,
            ItemKind::Potion(_) => loc.use_drop_hint,
            ItemKind::Scroll(_) => loc.use_drop_hint,
        };
        buf.print(inner.x, ctrl_y, &config::gamepad_hint(ctrl), Color::DarkGray, Color::Black);
    }
}

// ══════════════════════════════════════════════════════
//  PANTALLA DE PAUSA (overlay)
// ══════════════════════════════════════════════════════

/// Dibuja el overlay de selección de objetivo a distancia.
fn draw_targeting_overlay(buf: &mut Buffer, inner: Rect, game: &GameState) {
    let loc = game.locale();
    let stats_width: u16 = (inner.width / 4).clamp(20, 30);
    let (left, _) = inner.split_vertical(inner.width.saturating_sub(stats_width));
    let log_height: u16 = (inner.height / 5).clamp(5, 12);
    let (map_area, _) = left.split_horizontal(left.height.saturating_sub(log_height));
    let map_inner = map_area.inner();

    let cam_x = game.player.x - (map_inner.width as i32) / 2;
    let cam_y = game.player.y - (map_inner.height as i32) / 2;

    let targets = game.ranged_targets();

    // Resaltar todos los objetivos válidos con fondo oscuro.
    for &mi in &targets {
        let m = &game.monsters[mi];
        let sx = m.x - cam_x;
        let sy = m.y - cam_y;
        if sx >= 0 && sx < map_inner.width as i32 && sy >= 0 && sy < map_inner.height as i32 {
            let bx = map_inner.x + sx as u16;
            let by = map_inner.y + sy as u16;
            if let Some(cell) = buf.get_mut(bx, by) {
                cell.bg = Color::DarkGray;
            }
        }
    }

    // Resaltar el objetivo seleccionado con fondo rojo.
    if !targets.is_empty() {
        let idx = game.target_cursor.min(targets.len() - 1);
        let m = &game.monsters[targets[idx]];
        let sx = m.x - cam_x;
        let sy = m.y - cam_y;
        if sx >= 0 && sx < map_inner.width as i32 && sy >= 0 && sy < map_inner.height as i32 {
            let bx = map_inner.x + sx as u16;
            let by = map_inner.y + sy as u16;
            if let Some(cell) = buf.get_mut(bx, by) {
                cell.bg = Color::DarkRed;
                cell.fg = Color::White;
            }
        }
    }

    // Hint en la parte inferior del mapa.
    let hint_y = map_area.bottom().saturating_sub(1);
    let hint = truncate_display(loc.targeting_hint, map_area.width.saturating_sub(2) as usize);
    buf.print(map_area.x + 1, hint_y, &hint, Color::Yellow, Color::Black);
}

fn draw_pause_overlay(buf: &mut Buffer, game: &GameState) {
    let loc = game.locale();

    let box_w: u16 = 30;
    let box_h: u16 = 9;
    let bx = buf.width().saturating_sub(box_w) / 2;
    let by = buf.height().saturating_sub(box_h) / 2;
    let area = Rect::new(bx, by, box_w, box_h);

    // Fondo negro.
    buf.fill_rect(area, ' ', Color::White, Color::Black);
    buf.draw_double_box(area, Color::Yellow, Color::Black);
    buf.draw_box_title(area, loc.pause_title, Color::Yellow, Color::Black);

    let inner = area.inner();
    let options = [loc.continue_game, loc.save_and_quit];
    let cursor = game.pause_cursor;

    for (i, opt) in options.iter().enumerate() {
        let y = inner.y + 1 + (i as u16) * 2;
        let (prefix, fg, bg) = if i == cursor {
            ("> ", Color::Yellow, Color::DarkGray)
        } else {
            ("  ", Color::Gray, Color::Black)
        };
        let text = format!("{}{}", prefix, opt);
        let len = text.chars().count() as u16;
        let tx = inner.x + inner.width.saturating_sub(len) / 2;

        if i == cursor {
            for dx in 0..inner.width {
                buf.set(inner.x + dx, y, Cell::new(' ', Color::Black, bg));
            }
        }
        buf.print(tx, y, &text, fg, bg);
    }

    // Pista de controles.
    let hint_y = inner.bottom().saturating_sub(1);
    buf.print_centered(hint_y, &config::gamepad_hint(loc.back_esc), Color::DarkGray, Color::Black);
}

// ══════════════════════════════════════════════════════
//  DEBUG CONSOLE (Konami code)
// ══════════════════════════════════════════════════════

fn draw_dialogue_overlay(buf: &mut Buffer, game: &GameState) {
    let dlg = match &game.dialogue {
        Some(d) => d,
        None => return,
    };
    let node = dlg.current();
    let title = dlg.npc_id.full_title(game.language);

    // Calcular tamaño del cuadro.
    let text_lines = node.npc_lines.len() as u16;
    let choice_lines = node.choices.len() as u16;
    // 1 borde superior + 1 espacio + texto + 1 separator + opciones + 1 hint + 1 borde inferior
    let box_h: u16 = (2 + text_lines + 1 + choice_lines + 1 + 2).min(buf.height() - 4);
    let box_w: u16 = 46;
    let bx = buf.width().saturating_sub(box_w) / 2;
    let by = buf.height().saturating_sub(box_h) / 2;
    let area = Rect::new(bx, by, box_w, box_h);

    buf.fill_rect(area, ' ', Color::White, Color::Black);
    buf.draw_double_box(area, Color::DarkCyan, Color::Black);
    buf.draw_box_title(area, &title, Color::Cyan, Color::Black);

    let inner = area.inner();
    let x = inner.x + 1;
    let mut y = inner.y;

    // Líneas del NPC.
    for line in &node.npc_lines {
        let display_line: String = line.chars().take((inner.width as usize).saturating_sub(2)).collect();
        buf.print(x, y, &display_line, Color::White, Color::Black);
        y += 1;
    }

    // Separador.
    for dx in 0..inner.width {
        buf.set(inner.x + dx, y, Cell::new('\u{2500}', Color::DarkGray, Color::Black));
    }
    y += 1;

    // Opciones del jugador.
    for (i, ch) in node.choices.iter().enumerate() {
        let selected = i == dlg.choice_cursor;
        let prefix = if selected { "> " } else { "  " };
        let fg = if selected { Color::Yellow } else { Color::DarkGray };
        let bg = if selected { Color::Rgb(30, 30, 40) } else { Color::Black };
        if selected {
            for dx in 0..inner.width {
                buf.set(inner.x + dx, y, Cell::new(' ', Color::Black, bg));
            }
        }
        let label = format!("{}{}", prefix, ch.label);
        buf.print(x, y, &label, fg, bg);
        y += 1;
    }

    // Hint de navegación.
    y = area.y + box_h - 2;
    let hint = match game.language {
        crate::game::infra::i18n::Language::Spanish    => "[Esc] Salir",
        crate::game::infra::i18n::Language::English    => "[Esc] Leave",
        crate::game::infra::i18n::Language::Portuguese => "[Esc] Sair",
        crate::game::infra::i18n::Language::German     => "[Esc] Verlassen",
    };
    buf.print(x, y, &config::gamepad_hint(hint), Color::DarkGray, Color::Black);
}

fn draw_debug_console_overlay(buf: &mut Buffer, game: &GameState) {
    let box_w: u16 = 40;
    let box_h: u16 = 7;
    let bx = buf.width().saturating_sub(box_w) / 2;
    let by = buf.height().saturating_sub(box_h) / 2;
    let area = Rect::new(bx, by, box_w, box_h);

    buf.fill_rect(area, ' ', Color::Green, Color::Black);
    buf.draw_double_box(area, Color::Green, Color::Black);
    buf.draw_box_title(area, "Debug Console", Color::Green, Color::Black);

    let inner = area.inner();

    // Prompt con texto de entrada.
    let prompt = format!("> {}_", game.debug_input);
    buf.print(inner.x + 1, inner.y + 1, &prompt, Color::Green, Color::Black);

    // Comandos disponibles.
    buf.print(inner.x + 1, inner.y + 3, "goto boss", Color::DarkGray, Color::Black);
}

// ══════════════════════════════════════════════════════
//  PANTALLA DE FIN DE DEMO (victoria)
// ══════════════════════════════════════════════════════

fn draw_demo_end_screen(buf: &mut Buffer, inner: Rect, game: &GameState) {
    let loc = game.locale();

    buf.fill_rect(inner, ' ', Color::White, Color::Black);

    let mut y = inner.y + inner.height / 4;

    // Título grande.
    buf.print_centered(y, loc.demo_end_title, Color::Yellow, Color::Black);
    y += 2;

    // Subtítulo con nombre de zona.
    let zone_name = game.zone.name(game.language);
    let subtitle = format!("{}: {}", loc.demo_end_zone, zone_name);
    buf.print_centered(y, &subtitle, Color::Green, Color::Black);
    y += 2;

    // Estadísticas finales.
    let stats_lines = [
        format!("{}: {}", loc.demo_end_depth, game.depth),
        format!("{}: {}", loc.demo_end_level, game.player.stats.level),
        format!("{}: {}", loc.demo_end_turns, game.turn),
        format!("{}: {}", loc.demo_end_gold, game.gold),
    ];

    for line in &stats_lines {
        buf.print_centered(y, line, Color::Gray, Color::Black);
        y += 1;
    }

    y += 2;
    buf.print_centered(y, loc.demo_end_thanks, Color::Cyan, Color::Black);
    y += 2;
    buf.print_centered(y, loc.demo_end_press_key, Color::DarkGray, Color::Black);
}

// ══════════════════════════════════════════════════════
//  PANTALLA DE COFRE (transferencia bidireccional)
// ══════════════════════════════════════════════════════

fn draw_chest_view(buf: &mut Buffer, inner: Rect, game: &GameState) {
    // Layout: cofre a la izquierda, inventario a la derecha.
    let half = inner.width / 2;
    let (left, right) = inner.split_vertical(half);

    draw_chest_contents_panel(buf, left, game);
    draw_chest_inventory_panel(buf, right, game);
}

fn draw_chest_contents_panel(buf: &mut Buffer, area: Rect, game: &GameState) {
    let loc = game.locale();
    let is_focused = game.chest_focus == 0;
    let border_color = if is_focused { Color::Yellow } else { Color::Gray };

    buf.draw_box(area, border_color, Color::Black);
    buf.draw_box_title(area, loc.chest_title, Color::Yellow, Color::Black);

    let inner = area.inner();
    if inner.width < 10 || inner.height < 4 { return; }

    let int = game.effective_attrs().intelligence;

    let chest_items = match game.active_chest_idx {
        Some(ci) if ci < game.chests.len() => &game.chests[ci].items,
        _ => return,
    };

    if chest_items.is_empty() {
        buf.print(inner.x, inner.y + 1, loc.chest_empty, Color::DarkGray, Color::Black);
    }

    let cursor = if is_focused { game.chest_cursor } else { usize::MAX };
    let max_visible = (inner.height as usize).saturating_sub(3);
    let scroll_start = if cursor < usize::MAX && cursor >= max_visible {
        cursor - max_visible + 1
    } else {
        0
    };

    for (vi, idx) in (scroll_start..chest_items.len()).enumerate() {
        if vi >= max_visible { break; }
        let y = inner.y + vi as u16;
        let item = &chest_items[idx];

        let is_selected = idx == cursor;
        let bg = if is_selected { Color::DarkGray } else { Color::Black };

        let prefix = match &item.kind {
            ItemKind::Equipment(_) => "E",
            ItemKind::Potion(_) => "P",
            ItemKind::Scroll(_) => "S",
        };

        let name = match &item.kind {
            ItemKind::Potion(kind) => game.potion_display_name(*kind),
            _ => item.localized_visible_name(int, game.language),
        };
        let weight_str = format!("{:.1}kg", item.weight);
        let line = format!("{} {} {}", prefix, name, weight_str);

        let fg = if item.cursed && int >= 5 {
            Color::Red
        } else {
            match &item.kind {
                ItemKind::Equipment(_) => Color::White,
                ItemKind::Potion(kind) => {
                    if game.identified_potions[kind.index()] {
                        Color::Green
                    } else {
                        Color::Magenta
                    }
                }
                ItemKind::Scroll(_) => Color::Cyan,
            }
        };

        let display = truncate_display(&line, inner.width as usize);

        if is_selected {
            for dx in 0..inner.width {
                buf.set(inner.x + dx, y, Cell::new(' ', Color::Black, bg));
            }
        }
        buf.print(inner.x, y, &display, fg, bg);
    }

    // Detalle del item seleccionado.
    if is_focused && !chest_items.is_empty() && cursor < chest_items.len() {
        let detail_y = inner.bottom().saturating_sub(3);
        let item = &chest_items[cursor];
        let desc = match &item.kind {
            ItemKind::Potion(kind) => game.potion_display_desc(*kind),
            _ => item.localized_visible_desc(int, game.language),
        };
        buf.print(inner.x, detail_y, &desc, Color::Gray, Color::Black);
    }

    // Controles.
    let ctrl_y = inner.bottom().saturating_sub(1);
    if is_focused {
        buf.print(inner.x, ctrl_y, &config::gamepad_hint(loc.chest_take_hint), Color::DarkGray, Color::Black);
    } else {
        buf.print(inner.x, ctrl_y, &config::gamepad_hint(loc.chest_tab_hint), Color::DarkGray, Color::Black);
    }
}

fn draw_chest_inventory_panel(buf: &mut Buffer, area: Rect, game: &GameState) {
    let loc = game.locale();
    let is_focused = game.chest_focus == 1;
    let border_color = if is_focused { Color::Yellow } else { Color::Gray };

    buf.draw_box(area, border_color, Color::Black);

    // Título con peso/espacio.
    let inv = &game.inventory;
    let title = format!(
        "{} {}/{} | {:.1}/{:.0}kg",
        loc.chest_your_inv, inv.used_size(), inv.max_size,
        inv.bag_weight(), inv.max_weight,
    );
    buf.draw_box_title(area, &title, Color::Yellow, Color::Black);

    let inner = area.inner();
    if inner.width < 10 || inner.height < 4 { return; }

    let int = game.effective_attrs().intelligence;
    let items = &game.inventory.items;

    if items.is_empty() {
        buf.print(inner.x, inner.y + 1, loc.empty_bag, Color::DarkGray, Color::Black);
    }

    let cursor = if is_focused { game.chest_cursor } else { usize::MAX };
    let max_visible = (inner.height as usize).saturating_sub(3);
    let scroll_start = if cursor < usize::MAX && cursor >= max_visible {
        cursor - max_visible + 1
    } else {
        0
    };

    for (vi, idx) in (scroll_start..items.len()).enumerate() {
        if vi >= max_visible { break; }
        let y = inner.y + vi as u16;
        let item = &items[idx];

        let is_selected = idx == cursor;
        let bg = if is_selected { Color::DarkGray } else { Color::Black };

        let prefix = match &item.kind {
            ItemKind::Equipment(_) => "E",
            ItemKind::Potion(_) => "P",
            ItemKind::Scroll(_) => "S",
        };

        let name = match &item.kind {
            ItemKind::Potion(kind) => game.potion_display_name(*kind),
            _ => item.localized_visible_name(int, game.language),
        };
        let weight_str = format!("{:.1}kg", item.weight);
        let line = format!("{} {} {}", prefix, name, weight_str);

        let fg = if item.cursed && int >= 5 {
            Color::Red
        } else {
            match &item.kind {
                ItemKind::Equipment(_) => Color::White,
                ItemKind::Potion(kind) => {
                    if game.identified_potions[kind.index()] {
                        Color::Green
                    } else {
                        Color::Magenta
                    }
                }
                ItemKind::Scroll(_) => Color::Cyan,
            }
        };

        let display = truncate_display(&line, inner.width as usize);

        if is_selected {
            for dx in 0..inner.width {
                buf.set(inner.x + dx, y, Cell::new(' ', Color::Black, bg));
            }
        }
        buf.print(inner.x, y, &display, fg, bg);
    }

    // Detalle del item seleccionado.
    if is_focused && !items.is_empty() && cursor < items.len() {
        let detail_y = inner.bottom().saturating_sub(3);
        let item = &items[cursor];
        let desc = item.localized_visible_desc(int, game.language);
        buf.print(inner.x, detail_y, &desc, Color::Gray, Color::Black);
    }

    // Controles.
    let ctrl_y = inner.bottom().saturating_sub(1);
    if is_focused {
        let hints = config::gamepad_hint(&format!("{} | {}", loc.chest_store_hint, loc.chest_close_hint));
        buf.print(inner.x, ctrl_y, &hints, Color::DarkGray, Color::Black);
    } else {
        let hints = config::gamepad_hint(&format!("{} | {}", loc.chest_tab_hint, loc.chest_close_hint));
        buf.print(inner.x, ctrl_y, &hints, Color::DarkGray, Color::Black);
    }
}

// ══════════════════════════════════════════════════════
//  PANTALLA DEL HERRERO (overlay)
// ══════════════════════════════════════════════════════

fn draw_blacksmith_overlay(buf: &mut Buffer, game: &GameState) {
    let loc = game.locale();

    let box_w: u16 = 40;
    let box_h: u16 = 18;
    let bx = buf.width().saturating_sub(box_w) / 2;
    let by = buf.height().saturating_sub(box_h) / 2;
    let area = Rect::new(bx, by, box_w, box_h);

    buf.fill_rect(area, ' ', Color::White, Color::Black);
    buf.draw_double_box(area, Color::DarkRed, Color::Black);
    buf.draw_box_title(area, loc.blacksmith_title, Color::DarkRed, Color::Black);

    let inner = area.inner();
    let int = game.effective_attrs().intelligence;
    let mut y = inner.y;
    let x = inner.x;

    // Mostrar oro del jugador.
    buf.print(x, y, &format!("{} {}", loc.gold_label, game.gold), Color::Yellow, Color::Black);
    y += 2;

    // Listar piezas equipadas con durabilidad.
    let cursor = game.inv_cursor;
    let max_line_w = inner.width as usize - 1;
    for (i, slot) in EquipSlot::ALL.iter().enumerate() {
        if y >= inner.bottom().saturating_sub(3) { break; }

        let slot_name = i18n::slot_name(i, game.language);
        let equipped = game.inventory.get_equipped(*slot);

        let is_sel = i == cursor;
        let bg = if is_sel { Color::DarkGray } else { Color::Black };

        match equipped {
            Some(item) => {
                if let ItemKind::Equipment(ref data) = item.kind {
                    let name = item.localized_visible_name(int, game.language);
                    // Herrero solo trabaja con hierro y armas.
                    let workable = data.material == Material::Iron || data.weapon_kind.is_some();
                    let dur = format!("{}/{}", data.durability, data.max_durability);
                    let base_repair = (data.max_durability - data.durability) * 5;
                    let cost_repair = if base_repair == 0 { 0 } else { game.charisma_buy_cost(base_repair) };
                    let line = format!("{}: {} [{}] R:{}", slot_name, name, dur, cost_repair);
                    let fg = if !workable {
                        Color::DarkGray
                    } else if data.durability < data.max_durability {
                        Color::Yellow
                    } else {
                        Color::White
                    };
                    if is_sel {
                        for dx in 0..inner.width { buf.set(inner.x + dx, y, Cell::new(' ', Color::Black, bg)); }
                    }
                    // Texto con scroll horizontal si es largo y está seleccionado.
                    let display = if line.chars().count() > max_line_w && is_sel {
                        scroll_text(&line, max_line_w, game.scroll_tick)
                    } else {
                        truncate_display(&line, max_line_w)
                    };
                    buf.print(x, y, &display, fg, bg);
                } else {
                    buf.print(x, y, &format!("{}: --", slot_name), Color::DarkGray, bg);
                }
            }
            None => {
                buf.print(x, y, &format!("{}: --", slot_name), Color::DarkGray, bg);
            }
        }
        y += 1;
    }

    // Opciones.
    let cost_improve = game.charisma_buy_cost(crate::game::constants::BLACKSMITH_IMPROVE_COST);
    y = inner.bottom().saturating_sub(3);
    buf.print(x, y, &config::gamepad_hint(&format!("[R] {} | [M] {} ({}{}) | [Esc] {}",
        loc.blacksmith_repair, loc.blacksmith_improve, cost_improve, loc.gold_unit, loc.blacksmith_leave)),
        Color::DarkGray, Color::Black);
    buf.print(x, y + 1, &config::gamepad_hint(loc.nav_select_hint), Color::DarkGray, Color::Black);
}

// ══════════════════════════════════════════════════════
//  PANTALLA DEL COMERCIANTE (overlay)
// ══════════════════════════════════════════════════════

fn draw_merchant_overlay(buf: &mut Buffer, game: &GameState) {
    let loc = game.locale();

    let box_w: u16 = 40;
    let box_h: u16 = 22;
    let bx = buf.width().saturating_sub(box_w) / 2;
    let by = buf.height().saturating_sub(box_h) / 2;
    let area = Rect::new(bx, by, box_w, box_h);

    buf.fill_rect(area, ' ', Color::White, Color::Black);
    buf.draw_double_box(area, Color::Green, Color::Black);
    buf.draw_box_title(area, loc.merchant_title, Color::Green, Color::Black);

    let inner = area.inner();
    let int = game.effective_attrs().intelligence;
    let mut y = inner.y;
    let x = inner.x;

    let tab = game.merchant_tab;

    // Mostrar oro del jugador y del mercader.
    buf.print(x, y, &format!("{} {}", loc.gold_label, game.gold), Color::Yellow, Color::Black);
    let mg = format!("{} {}", loc.merchant_gold_label, game.merchant_gold);
    let mg_x = inner.right().saturating_sub(mg.len() as u16);
    buf.print(mg_x, y, &mg, Color::DarkYellow, Color::Black);
    y += 1;

    // Pestañas.
    let sell_label = if tab == 0 { format!("[\u{25B6} {} ]", loc.merchant_tab_sell) } else { format!("  {}  ", loc.merchant_tab_sell) };
    let buy_label = if tab == 1 { format!("[\u{25B6} {} ]", loc.merchant_tab_buy) } else { format!("  {}  ", loc.merchant_tab_buy) };
    let sell_fg = if tab == 0 { Color::Yellow } else { Color::DarkGray };
    let buy_fg = if tab == 1 { Color::Yellow } else { Color::DarkGray };
    buf.print(x, y, &sell_label, sell_fg, Color::Black);
    buf.print(x + sell_label.len() as u16 + 1, y, &buy_label, buy_fg, Color::Black);
    y += 1;

    // Línea separadora.
    for dx in 0..inner.width {
        buf.set(inner.x + dx, y, Cell::new('─', Color::DarkGray, Color::Black));
    }
    y += 1;

    let max_visible = (inner.height as usize).saturating_sub(7);

    if tab == 0 {
        // ── Pestaña Vender ──
        let items = &game.inventory.items;
        if items.is_empty() {
            buf.print(x, y, loc.merchant_empty, Color::DarkGray, Color::Black);
        }

        let cursor = game.inv_cursor;
        let scroll_start = if cursor >= max_visible { cursor - max_visible + 1 } else { 0 };

        for (vi, idx) in (scroll_start..items.len()).enumerate() {
            if vi >= max_visible { break; }
            if y >= inner.bottom().saturating_sub(3) { break; }
            let item = &items[idx];

            let is_sel = idx == cursor;
            let bg = if is_sel { Color::DarkGray } else { Color::Black };

            let name = item.localized_visible_name(int, game.language);
            let gold = game.charisma_sell_price(item.sell_value().max(1));
            let line = format!("{} ({} {})", name, gold, loc.gold_unit);

            let fg = match &item.kind {
                ItemKind::Equipment(_) => Color::White,
                ItemKind::Potion(_) => Color::Green,
                ItemKind::Scroll(_) => Color::Cyan,
            };

            if is_sel {
                for dx in 0..inner.width { buf.set(inner.x + dx, y, Cell::new(' ', Color::Black, bg)); }
            }
            let display = truncate_display(&line, inner.width as usize - 1);
            buf.print(x, y, &display, fg, bg);
            y += 1;
        }
    } else {
        // ── Pestaña Comprar ──
        let stock = &game.merchant_stock;
        if stock.is_empty() {
            buf.print(x, y, loc.merchant_stock_empty, Color::DarkGray, Color::Black);
        }

        let cursor = game.merchant_buy_cursor;
        let scroll_start = if cursor >= max_visible { cursor - max_visible + 1 } else { 0 };

        for (vi, idx) in (scroll_start..stock.len()).enumerate() {
            if vi >= max_visible { break; }
            if y >= inner.bottom().saturating_sub(3) { break; }
            let item = &stock[idx];

            let is_sel = idx == cursor;
            let bg = if is_sel { Color::DarkGray } else { Color::Black };

            let name = item.localized_visible_name(int, game.language);
            let gold = game.charisma_buy_cost(item.value.max(1));
            let line = format!("{} ({} {})", name, gold, loc.gold_unit);

            let fg = match &item.kind {
                ItemKind::Equipment(_) => Color::White,
                ItemKind::Potion(_) => Color::Green,
                ItemKind::Scroll(_) => Color::Cyan,
            };

            if is_sel {
                for dx in 0..inner.width { buf.set(inner.x + dx, y, Cell::new(' ', Color::Black, bg)); }
            }
            let display = truncate_display(&line, inner.width as usize - 1);
            buf.print(x, y, &display, fg, bg);
            y += 1;
        }
    }

    // Controles.
    y = inner.bottom().saturating_sub(1);
    buf.print(x, y, &config::gamepad_hint(loc.merchant_hint), Color::DarkGray, Color::Black);
}

// ══════════════════════════════════════════════════════
//  PANTALLA DE LA COSTURERA (overlay)
// ══════════════════════════════════════════════════════

fn draw_seamstress_overlay(buf: &mut Buffer, game: &GameState) {
    let loc = game.locale();

    let box_w: u16 = 42;
    let box_h: u16 = 20;
    let bx = buf.width().saturating_sub(box_w) / 2;
    let by = buf.height().saturating_sub(box_h) / 2;
    let area = Rect::new(bx, by, box_w, box_h);

    buf.fill_rect(area, ' ', Color::White, Color::Black);
    buf.draw_double_box(area, Color::Magenta, Color::Black);
    buf.draw_box_title(area, loc.seamstress_title, Color::Magenta, Color::Black);

    let inner = area.inner();
    let int = game.effective_attrs().intelligence;
    let mut y = inner.y;
    let x = inner.x;

    // Mostrar oro del jugador.
    buf.print(x, y, &format!("{} {}", loc.gold_label, game.gold), Color::Yellow, Color::Black);
    y += 2;

    let cursor = game.inv_cursor;
    let max_line_w = inner.width as usize - 1;

    // 7 filas: 6 equip slots + 1 bag upgrade
    for i in 0..7 {
        if y >= inner.bottom().saturating_sub(3) { break; }

        let is_sel = i == cursor;
        let bg = if is_sel { Color::DarkGray } else { Color::Black };

        if i < 6 {
            let slot = EquipSlot::ALL[i];
            let slot_name = i18n::slot_name(i, game.language);
            let equipped = game.inventory.get_equipped(slot);

            match equipped {
                Some(item) => {
                    if let ItemKind::Equipment(ref data) = item.kind {
                        let name = item.localized_visible_name(int, game.language);
                        let workable = data.material == Material::Leather || data.material == Material::Cloth;
                        let dur = format!("{}/{}", data.durability, data.max_durability);
                        let base_repair = (data.max_durability - data.durability) * 3;
                        let cost_repair = if base_repair == 0 { 0 } else { game.charisma_buy_cost(base_repair) };
                        let line = format!("{}: {} [{}] R:{}", slot_name, name, dur, cost_repair);
                        let fg = if !workable {
                            Color::DarkGray
                        } else if data.durability < data.max_durability {
                            Color::Yellow
                        } else {
                            Color::White
                        };
                        if is_sel {
                            for dx in 0..inner.width { buf.set(inner.x + dx, y, Cell::new(' ', Color::Black, bg)); }
                        }
                        let display = if line.len() > max_line_w && is_sel {
                            scroll_text(&line, max_line_w, game.scroll_tick)
                        } else if line.len() > max_line_w {
                            format!("{}...", &line[..max_line_w.saturating_sub(3)])
                        } else {
                            line
                        };
                        buf.print(x, y, &display, fg, bg);
                    } else {
                        buf.print(x, y, &format!("{}: --", slot_name), Color::DarkGray, bg);
                    }
                }
                None => {
                    buf.print(x, y, &format!("{}: --", slot_name), Color::DarkGray, bg);
                }
            }
        } else {
            // Fila 6: mejora de mochila.
            if is_sel {
                for dx in 0..inner.width { buf.set(inner.x + dx, y, Cell::new(' ', Color::Black, bg)); }
            }
            let cost = game.bag_upgrade_cost();
            let cap = game.inventory.max_size;
            let line = format!(
                "{} [{} -> {}] ({} {})",
                loc.seamstress_upgrade_bag, cap, cap + 5, cost, loc.gold_unit
            );
            let fg = if game.gold >= cost { Color::Cyan } else { Color::DarkGray };
            buf.print(x, y, &line, fg, bg);
        }
        y += 1;
    }

    // Opciones.
    let cost_improve = game.charisma_buy_cost(crate::game::constants::SEAMSTRESS_IMPROVE_COST);
    y = inner.bottom().saturating_sub(3);
    buf.print(x, y, &config::gamepad_hint(&format!("[R] {} | [M] {} ({}{}) | [B] {}",
        loc.seamstress_repair, loc.seamstress_improve, cost_improve, loc.gold_unit, loc.seamstress_upgrade_bag)),
        Color::DarkGray, Color::Black);
    buf.print(x, y + 1, &config::gamepad_hint(&format!("{} | [Esc] {}", loc.nav_select_hint, loc.seamstress_leave)),
        Color::DarkGray, Color::Black);
}

// ══════════════════════════════════════════════════════
//  UTILIDADES
// ══════════════════════════════════════════════════════

/// Produce un fragmento de texto desplazado horizontalmente para animación de scroll.
/// `tick` se incrementa cada frame; el texto se desplaza 1 carácter cada 4 ticks.
fn scroll_text(text: &str, max_width: usize, tick: u32) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max_width {
        return text.to_string();
    }
    // Añadir separador para ciclo fluido.
    let mut padded = chars;
    padded.extend_from_slice(&[' ', ' ', ' ']);
    let total = padded.len();
    let offset = ((tick / 4) as usize) % total;
    let mut result = String::with_capacity(max_width);
    for i in 0..max_width {
        let idx = (offset + i) % total;
        result.push(padded[idx]);
    }
    result
}

// ══════════════════════════════════════════════════════
//  PANTALLA DE IDENTIFICACIÓN (seleccionar item)
// ══════════════════════════════════════════════════════

fn draw_identifying_view(buf: &mut Buffer, inner: Rect, game: &GameState) {
    let loc = game.locale();
    let int = game.effective_attrs().intelligence;

    buf.draw_box(inner, Color::Yellow, Color::Black);
    buf.draw_box_title(inner, loc.identify_title, Color::Yellow, Color::Black);

    let area = inner.inner();
    if area.width < 10 || area.height < 4 { return; }

    // Prompt.
    buf.print(area.x, area.y, &config::gamepad_hint(loc.identify_select), Color::Cyan, Color::Black);

    let items = &game.inventory.items;
    let cursor = game.inv_cursor;

    if items.is_empty() {
        buf.print(area.x, area.y + 2, loc.empty_bag, Color::DarkGray, Color::Black);
        return;
    }

    let list_y = area.y + 2;
    let max_visible = (area.height as usize).saturating_sub(5);
    let scroll_start = if cursor >= max_visible {
        cursor - max_visible + 1
    } else {
        0
    };

    for (vi, idx) in (scroll_start..items.len()).enumerate() {
        if vi >= max_visible { break; }
        let y = list_y + vi as u16;
        let item = &items[idx];

        let is_selected = idx == cursor;
        let bg = if is_selected { Color::DarkGray } else { Color::Black };

        let prefix = match &item.kind {
            ItemKind::Equipment(_) => "E",
            ItemKind::Potion(_) => "P",
            ItemKind::Scroll(_) => "S",
        };
        let name = match &item.kind {
            ItemKind::Potion(kind) => game.potion_display_name(*kind),
            _ => item.localized_visible_name(int, game.language),
        };
        let line = format!("{} {}", prefix, name);
        let fg = match &item.kind {
            ItemKind::Potion(kind) => {
                if game.identified_potions[kind.index()] { Color::Green } else { Color::Magenta }
            }
            ItemKind::Scroll(_) => Color::Cyan,
            _ => Color::White,
        };

        if is_selected {
            for dx in 0..area.width {
                buf.set(area.x + dx, y, Cell::new(' ', Color::Black, bg));
            }
        }
        buf.print(area.x, y, &line, fg, bg);
    }

    // Hint.
    let hint_y = area.bottom().saturating_sub(1);
    buf.print(area.x, hint_y, &config::gamepad_hint(loc.identify_hint), Color::DarkGray, Color::Black);
}

// ══════════════════════════════════════════════════════
//  PANTALLA DE ENCANTAMIENTO (seleccionar equipo)
// ══════════════════════════════════════════════════════

fn draw_enchanting_view(buf: &mut Buffer, inner: Rect, game: &GameState) {
    let loc = game.locale();
    let int = game.effective_attrs().intelligence;

    buf.draw_box(inner, Color::Cyan, Color::Black);
    buf.draw_box_title(inner, loc.enchant_title, Color::Cyan, Color::Black);

    let area = inner.inner();
    if area.width < 10 || area.height < 4 { return; }

    // Prompt.
    buf.print(area.x, area.y, &config::gamepad_hint(loc.enchant_select), Color::Cyan, Color::Black);

    let cursor = game.inv_cursor;
    let mut y = area.y + 2;

    for (i, slot) in EquipSlot::ALL.iter().enumerate() {
        if y >= area.bottom().saturating_sub(2) { break; }

        let slot_name = i18n::slot_name(i, game.language);
        let equipped = game.inventory.get_equipped(*slot);

        let is_sel = i == cursor;
        let bg = if is_sel { Color::DarkGray } else { Color::Black };

        if is_sel {
            for dx in 0..area.width {
                buf.set(area.x + dx, y, Cell::new(' ', Color::Black, bg));
            }
        }

        match equipped {
            Some(item) => {
                let name = item.localized_visible_name(int, game.language);
                buf.print(area.x, y, &format!("{}: {}", slot_name, name), Color::White, bg);
            }
            None => {
                buf.print(area.x, y, &format!("{}: --", slot_name), Color::DarkGray, bg);
            }
        }
        y += 1;
    }

    // Hint.
    let hint_y = area.bottom().saturating_sub(1);
    buf.print(area.x, hint_y, &config::gamepad_hint(loc.enchant_hint), Color::DarkGray, Color::Black);
}

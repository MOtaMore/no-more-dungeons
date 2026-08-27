use crate::engine::{
    AudioEngine, Color, CrtParams, Glyph, Renderer, Terminal, Viewport, Window,
    STYLE_BOLD,
};
use crate::game::action::{descend_stairs, interact_adjacent, try_move};
use crate::game::ai::enemy_turn;
#[cfg(not(target_arch = "wasm32"))]
use crate::game::animation;
use crate::game::chargen::data::Character;
#[cfg(not(target_arch = "wasm32"))]
use crate::game::chargen::{draw_chargen, ChargenResult, ChargenState};
use crate::game::combat::{
    cycle_target, execute_melee_grid_attack, fire_projectile,
    execute_knight_line, execute_barbarian_sweep, execute_assassin_triple,
    execute_warlock_summon,
};
pub(crate) use crate::game::combat::tick_projectile;
use crate::game::config::Config;
use crate::game::consumable::{use_consumable, use_scroll_on_item, use_scroll_at_pos};
use crate::game::discord::GameDiscord;
use crate::game::draw::{
    apply_fov_overlay, draw_character_sheet, draw_chest_box, draw_chest_store_box,
    draw_confirm_quit_overlay, draw_controls_guide, draw_death_overlay, draw_dialogue_box,
    draw_frame, draw_inventory_screen, draw_log_panel, draw_npc_shop_box,
    draw_save_select_overlay, draw_stats_panel, draw_vision_list,
};
use crate::game::dungeon::DungeonZone;
use crate::game::entity::EntityKind;
use crate::game::i18n::{self, t, tf};
use crate::game::item::{WeaponKind, WeaponType};
#[cfg(not(target_arch = "wasm32"))]
use crate::game::menu::{draw_menu, MenuResult, MenuState};
use crate::game::npc::{self, handle_shop_action};
use crate::game::potion::ScrollKind;
#[cfg(not(target_arch = "wasm32"))]
use crate::game::rng::Rng;
use crate::game::save;
#[cfg(not(target_arch = "wasm32"))]
use crate::game::save::SaveData;
pub(crate) use crate::game::state::GameLayout;
use crate::game::state::{GameMode, GameState};
use crate::game::targeting::draw_targeting_overlay;
#[cfg(not(target_arch = "wasm32"))]
use crate::input::Event;
#[cfg(not(target_arch = "wasm32"))]
use crate::input::GamepadInput;
use crate::input::Key;

// ── Default window grid size ──
pub(crate) const DEFAULT_GRID_W: u32 = 90;
pub(crate) const DEFAULT_GRID_H: u32 = 36;
pub(crate) const SCALE: u32 = 2;


/// Rows in the inventory's "equipped" panel: main hand plus four armor slots.
const EQUIP_SLOTS: usize = 5;

/// Adjust cursor after removing an element from a Vec.
fn clamp_cursor(cursor: &mut usize, len: usize) {
    if *cursor > 0 && *cursor >= len {
        *cursor = len.saturating_sub(1);
    }
}

/// Unequip whatever the equipped-panel cursor is on. Row 0 is the main hand,
/// rows 1–4 are the armor slots — the same order they're drawn in.
fn unequip_selected(gs: &mut GameState) {
    if gs.inv_equip_cursor == 0 {
        if gs.inventory.main_hand.is_some() {
            if gs.inventory.unequip_main() {
                gs.messages.push((t("Unequipped main hand."), Color::Gray));
            } else {
                gs.messages.push((t("Backpack is full!"), Color::Red));
            }
        }
        return;
    }
    let slot = gs.inv_equip_cursor - 1;
    if gs.inventory.armor[slot].is_some() {
        let name = gs.inventory.armor[slot].as_ref().unwrap().name.clone();
        if gs.inventory.unequip_armor(slot) {
            gs.messages.push((tf("Removed {name}.", &[("name", &i18n::t_compound(&name))]), Color::Gray));
        } else {
            gs.messages.push((t("Backpack is full!"), Color::Red));
        }
    }
}

/// Drink / read the consumable under the backpack cursor.
///
/// Scrolls branch on Intelligence: below 4 they can't be read at all, at 4
/// they fire untargeted, and at 5+ they open the appropriate aiming mode.
fn use_selected_consumable(
    gs: &mut GameState,
    character: &mut Character,
    discord: &mut GameDiscord,
    audio: &mut Option<AudioEngine>,
) {
    if gs.inv_cursor >= gs.inventory.backpack.len() {
        return;
    }
    let Some(cons) = gs.inventory.backpack[gs.inv_cursor].consumable.clone() else { return };
    let item_name = gs.inventory.backpack[gs.inv_cursor].name.clone();
    let int = character.stats.intelligence;

    // Consume the item, apply it, and let the world take its turn.
    fn consume_now(
        gs: &mut GameState,
        idx: usize,
        cons: &crate::game::potion::Consumable,
        item_name: &str,
        character: &mut Character,
        discord: &mut GameDiscord,
        audio: &mut Option<AudioEngine>,
    ) {
        gs.inventory.backpack.remove(idx);
        clamp_cursor(&mut gs.inv_cursor, gs.inventory.backpack.len());
        use_consumable(cons, item_name, gs, character);
        gs.turn += 1;
        enemy_turn(gs, character, audio);
        if gs.hp <= 0 {
            gs.player_died();
            discord.set_game_over(gs.floor as i32);
        }
    }

    match &cons {
        crate::game::potion::Consumable::Scroll(kind) => {
            if int <= 3 {
                gs.messages.push((
                    t("Not enough intelligence to read scrolls! (Need INT 4+)"),
                    Color::Red,
                ));
                return;
            }
            if int < 5 {
                // INT = 4 — generic untargeted use.
                consume_now(gs, gs.inv_cursor, &cons, &item_name, character, discord, audio);
                return;
            }
            let kind = *kind;
            let inv_idx = gs.inv_cursor;
            match kind {
                ScrollKind::Identify | ScrollKind::Enchant => {
                    gs.pending_scroll = Some(kind);
                    gs.pending_scroll_inv_idx = inv_idx;
                    gs.scroll_item_cursor = if inv_idx == 0 && !gs.inventory.backpack.is_empty() { 1 } else { 0 };
                    gs.mode = GameMode::ScrollItemPick;
                    let verb = t(if kind == ScrollKind::Identify { "identify" } else { "enchant" });
                    gs.messages.push((tf("Choose an item to {verb}. W/S to pick, ENTER to apply, ESC to cancel.", &[("verb", &verb)]), Color::Cyan));
                }
                ScrollKind::Fireball | ScrollKind::Lightning | ScrollKind::Teleport => {
                    gs.pending_scroll = Some(kind);
                    gs.pending_scroll_inv_idx = inv_idx;
                    gs.targeting.cursor_x = gs.player_x;
                    gs.targeting.cursor_y = gs.player_y;
                    gs.mode = GameMode::ScrollAim;
                    gs.messages.push((t("Aim the scroll. WASD to move cursor, ENTER to cast, ESC to cancel."), Color::Cyan));
                }
                ScrollKind::MagicMap | ScrollKind::Stealth => {
                    // Both are immediate self-effects — no item/position to pick.
                    consume_now(gs, inv_idx, &cons, &item_name, character, discord, audio);
                }
            }
        }
        // Potions are not INT-gated.
        crate::game::potion::Consumable::Potion(_) => {
            consume_now(gs, gs.inv_cursor, &cons, &item_name, character, discord, audio);
        }
    }
}

fn npc_shop_option_count(gs: &GameState) -> usize {
    let Some(eidx) = gs.shop_entity else { return 0; };
    let EntityKind::Npc(ref npc_data) = gs.entities[eidx].kind else { return 0; };
    let Some(prof) = npc_data.profession else { return 0; };

    match prof {
        npc::NpcProfession::Blacksmith => {
            if gs.shop_tab == 0 {
                1 + gs.inventory.backpack.iter().filter(|item| npc::blacksmith_can_upgrade(item)).count()
            } else {
                gs.inventory.backpack.len()
            }
        }
        npc::NpcProfession::Seamstress => {
            if gs.shop_tab == 0 {
                2 + gs.inventory.backpack.iter().filter(|item| npc::seamstress_can_upgrade(item)).count()
            } else {
                gs.inventory.backpack.len()
            }
        }
        npc::NpcProfession::Merchant => {
            if gs.shop_tab == 0 { 2 } else { gs.inventory.backpack.len() }
        }
        npc::NpcProfession::Hunter => 1,
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn run_native() -> Result<(), Box<dyn std::error::Error>> {
    let mut config = Config::load();
    crate::game::i18n::set_language(config.language);

    // The texture pack has to be resolved before the window exists: its tile
    // size becomes the cell size, which is what the window is sized from. A
    // pack that fails to load (deleted folder, broken manifest) is dropped
    // from the config so the next launch starts clean in ASCII.
    let startup_pack = match config.texture_pack.as_deref() {
        Some(name) => match crate::game::texturepack::load_pack(name) {
            Ok(p) => {
                crate::engine::set_cell_size(p.tile_w, p.tile_h);
                Some(p)
            }
            Err(e) => {
                eprintln!("texture pack `{name}` could not be loaded: {e}");
                config.texture_pack = None;
                None
            }
        },
        None => None,
    };

    let scale = crate::engine::auto_scale(SCALE);
    let mut window = Window::new("No More Dungeons", DEFAULT_GRID_W, DEFAULT_GRID_H, scale)?;
    let (gw, gh) = window.grid_size();
    let mut terminal = Terminal::new(gw, gh);
    let mut renderer = Renderer::new(gw, gh, scale);
    if startup_pack.is_some() {
        renderer.set_pack(startup_pack);
    }
    let mut audio = AudioEngine::new();
    let mut discord = GameDiscord::new();
    // `None` only if the OS truly has no gamepad backend available (very
    // rare — some locked-down sandboxes). The game plays fine without it;
    // every poll site below just skips gamepad input in that case.
    let mut gamepad = GamepadInput::new();
    discord.set_menu();
    run_splash(&mut window, &mut terminal, &mut renderer, &config, &mut gamepad)?;

    while window.is_running() {
        if let Some(a) = audio.as_mut() {
            a.set_music_volume(config.music_volume);
            a.play_menu_theme();
        }
        discord.set_menu();
        let result = run_menu(&mut window, &mut terminal, &mut renderer, &mut config, &mut audio, &mut gamepad)?;

        if let Some(a) = audio.as_mut() {
            a.stop_music();
        }

        match result {
            MenuResult::Play => {
                if let Some(character) = run_chargen(&mut window, &mut terminal, &mut renderer, &mut config, &mut gamepad)? {
                    run_game(&mut window, &mut terminal, &mut renderer, &mut config, &character, &mut discord, &mut audio, None, &mut gamepad)?;
                }
            }
            MenuResult::LoadGame(slot) => {
                match save::load_game(slot) {
                    Ok(Some(save_data)) => {
                        let character = save_data.character.clone();
                        run_game(&mut window, &mut terminal, &mut renderer, &mut config, &character, &mut discord, &mut audio, Some((slot, save_data)), &mut gamepad)?;
                    }
                    Ok(None) | Err(_) => {}
                }
            }
            MenuResult::Quit => break,
        }
    }

    discord.close();
    Ok(())
}

/// Poll both the window's native events and the gamepad (if one is
/// available), merging them into one list. Gamepad input is translated into
/// synthetic `Event::Key`s upstream (see `input::gamepad`), so every caller
/// downstream of this function handles both input sources identically —
/// nothing else in `app.rs` needs to know a gamepad exists.
#[cfg(not(target_arch = "wasm32"))]
fn poll_all_events(window: &mut Window, gamepad: &mut Option<GamepadInput>, timeout_ms: u64) -> Vec<Event> {
    let mut events = window.poll_events(timeout_ms);
    if let Some(g) = gamepad {
        g.poll(&mut events);
    }
    events
}

// ═══════════════════════════════════════════════════════════════════
//  Splash screen
// ═══════════════════════════════════════════════════════════════════

#[cfg(not(target_arch = "wasm32"))]
fn run_splash(
    window: &mut Window,
    terminal: &mut Terminal,
    renderer: &mut Renderer,
    config: &Config,
    gamepad: &mut Option<GamepadInput>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut frame: u32 = 0;

    loop {
        if !window.is_running() { break; }

        terminal.clear();
        let cy = terminal.height() / 2;

        // ── Engine box (frames 10–29: DarkGray → final colors) ──
        if frame >= 10 {
            let (border_color, title_color) = if frame < 20 {
                (Color::DarkGray, Color::DarkGray)
            } else {
                (Color::DarkCyan, Color::White)
            };
            terminal.print_centered(cy.saturating_sub(2), "╔══════════════════════╗", border_color, Color::Black);
            terminal.print_centered(cy.saturating_sub(1), "║   'No More' Engine   ║", title_color,  Color::Black);
            terminal.print_centered(cy,                   "╚══════════════════════╝", border_color, Color::Black);
        }

        // ── Author credit (frames 35–54: DarkGray → Gray → Cyan) ──
        if frame >= 35 {
            let color = match frame {
                35..=44 => Color::DarkGray,
                45..=54 => Color::Gray,
                _       => Color::Cyan,
            };
            terminal.print_centered(cy + 2, "Written by MOtaMore", color, Color::Black);
        }

        // ── "Any key" hint blinks every 20 frames from frame 70 ──
        if frame >= 70 {
            let color = if (frame / 20) % 2 == 0 { Color::DarkGray } else { Color::Gray };
            terminal.print_centered(cy + 6, "[ Press any key ]", color, Color::Black);
        }

        render_present(terminal, renderer, window, config)?;

        let events = poll_all_events(window, gamepad, 30);
        for event in &events {
            match event {
                Event::Resize(w, h) => {
                    terminal.resize(*w, *h);
                    renderer.resize(*w, *h);
                }
                Event::Key(_) => return Ok(()),
                Event::None => {}
            }
        }

        frame += 1;
        if frame >= 140 { break; }
    }
    Ok(())
}

// ═══════════════════════════════════════════════════════════════════
//  Menu loop
// ═══════════════════════════════════════════════════════════════════

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn run_menu(
    window: &mut Window,
    terminal: &mut Terminal,
    renderer: &mut Renderer,
    config: &mut Config,
    audio: &mut Option<AudioEngine>,
    gamepad: &mut Option<GamepadInput>,
) -> Result<MenuResult, Box<dyn std::error::Error>> {
    let mut menu = MenuState::new();
    let mut applied_pack = config.texture_pack.clone();

    loop {
        draw_menu(terminal, &menu, config);
        render_present(terminal, renderer, window, config)?;

        if !window.is_running() {
            return Ok(MenuResult::Quit);
        }

        let events = poll_all_events(window, gamepad, 50);
        for event in events {
            if let Event::Resize(w, h) = &event {
                terminal.resize(*w, *h);
                renderer.resize(*w, *h);
                continue;
            }
            if let Some(result) = menu.handle_event(&event, config) {
                config.save();
                return Ok(result);
            }
        }

        // The settings screen only records which pack the player picked;
        // loading it (and re-sizing everything around its tile size) happens
        // here, where the window and renderer are in reach.
        if config.texture_pack != applied_pack {
            apply_texture_pack(window, terminal, renderer, config);
            applied_pack = config.texture_pack.clone();
            config.save();
        }

        if let Some(a) = audio {
            a.set_music_volume(config.music_volume);
            a.set_sfx_volume(config.sfx_volume);
            a.set_ambient_volume(config.ambient_volume);
        }
    }
}

/// Load and activate the pack named in `config`, falling back to ASCII if it
/// can't be read. Changing the pack changes the cell size, and therefore the
/// zoom and how many cells fit in the window, so both are refreshed here; the
/// window regrids itself on the next poll and the resulting `Resize` event
/// brings the terminal along.
#[cfg(not(target_arch = "wasm32"))]
fn apply_texture_pack(
    window: &mut Window,
    terminal: &mut Terminal,
    renderer: &mut Renderer,
    config: &mut Config,
) {
    let pack = match config.texture_pack.as_deref() {
        Some(name) => match crate::game::texturepack::load_pack(name) {
            Ok(p) => Some(p),
            Err(e) => {
                eprintln!("texture pack `{name}` could not be loaded: {e}");
                config.texture_pack = None;
                None
            }
        },
        None => None,
    };

    renderer.set_pack(pack);
    let scale = crate::engine::auto_scale(SCALE);
    renderer.set_scale(scale);
    window.set_scale(scale);
    window.request_grid_size(DEFAULT_GRID_W, DEFAULT_GRID_H);

    let (gw, gh) = window.grid_size();
    terminal.resize(gw, gh);
    renderer.resize(gw, gh);
}

// ═══════════════════════════════════════════════════════════════════
//  Character creation loop
// ═══════════════════════════════════════════════════════════════════

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn run_chargen(
    window: &mut Window,
    terminal: &mut Terminal,
    renderer: &mut Renderer,
    config: &mut Config,
    gamepad: &mut Option<GamepadInput>,
) -> Result<Option<Character>, Box<dyn std::error::Error>> {
    let mut chargen = ChargenState::new();

    loop {
        draw_chargen(terminal, &chargen);
        render_present(terminal, renderer, window, config)?;

        if !window.is_running() {
            return Ok(None);
        }

        let events = poll_all_events(window, gamepad, 50);
        for event in events {
            if let Event::Resize(w, h) = &event {
                terminal.resize(*w, *h);
                renderer.resize(*w, *h);
                continue;
            }
            if let Some(result) = chargen.handle_event(&event) {
                match result {
                    ChargenResult::Done(character) => return Ok(Some(character)),
                    ChargenResult::Cancel => return Ok(None),
                }
            }
        }
    }
}

// ═══════════════════════════════════════════════════════════════════
//  Game loop
// ═══════════════════════════════════════════════════════════════════

// Fixed-size panels re-exported from game::state.
// See crate::game::state for GameLayout definition.

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn run_game(
    window: &mut Window,
    terminal: &mut Terminal,
    renderer: &mut Renderer,
    config: &mut Config,
    character: &Character,
    discord: &mut GameDiscord,
    audio: &mut Option<AudioEngine>,
    loaded: Option<(usize, SaveData)>,
    gamepad: &mut Option<GamepadInput>,
) -> Result<(), Box<dyn std::error::Error>> {
    let (gw, gh) = window.grid_size();
    let mut layout = GameLayout::from_grid(gw, gh);
    let mut viewport = Viewport::new(layout.map_w, layout.map_h);

    // Mutable copy of character so potions can modify stats.
    let mut character = character.clone();

    // ── Game state ──
    let mut gs = if let Some((slot, save)) = loaded {
        let mut gs = GameState::from_save(save);
        gs.active_slot = slot;
        gs
    } else {
        GameState::new(&character, Rng::from_time())
    };

    // Zone entrance animation.
    let zone = DungeonZone::from_floor(gs.floor);
    gs.animations.push(animation::zone_transition(zone.name()));

    // Update Discord presence.
    discord.set_in_game(zone.name(), gs.floor as i32, gs.level as i32, gs.hp, gs.max_hp);

    // Start zone music.
    let mut current_zone = zone;
    if let Some(a) = audio.as_mut() {
        a.play_zone_music(gs.zone_music_id());
    }

    while window.is_running() {
        // ── Animation tick ──
        if gs.animations.is_playing() {
            gs.animations.tick();

            render_frame(terminal, renderer, window, config, &layout, &viewport, &gs, &character, None)?;

            let events = poll_all_events(window, gamepad, 30);
            for event in events {
                if let Event::Resize(w, h) = event {
                    handle_resize(&mut layout, &mut viewport, terminal, renderer, w, h);
                }
            }
            continue;
        }

        // ── Projectile animation tick ──
        if gs.projectile.animating {
            tick_projectile(&mut gs, &mut character, discord, audio);

            render_frame(terminal, renderer, window, config, &layout, &viewport, &gs, &character, None)?;

            let events = poll_all_events(window, gamepad, 40);
            for event in events {
                if let Event::Resize(w, h) = event {
                    handle_resize(&mut layout, &mut viewport, terminal, renderer, w, h);
                }
            }
            continue;
        }

        // ── Input ──
        let events = poll_all_events(window, gamepad, 50);
        for event in events {
            match event {
                Event::Resize(w, h) => {
                    handle_resize(&mut layout, &mut viewport, terminal, renderer, w, h);
                }
                Event::Key(ke) => {
                    if handle_game_key(&ke, &mut gs, &mut character, &mut current_zone, discord, audio, config) {
                        return Ok(());
                    }
                }
                Event::None => {}
            }
        }

        gs.game_map.compute_fov(gs.player_x, gs.player_y, 10 + character.stats.perception as i32);
        viewport.center_on_clamped(gs.player_x, gs.player_y, gs.game_map.width, gs.game_map.height);

        render_frame(terminal, renderer, window, config, &layout, &viewport, &gs, &character,
            if gs.mode == GameMode::MeleeGrid || gs.mode == GameMode::SpecialMeleeGrid {
                Some((gs.melee_cursor_x, gs.melee_cursor_y, gs.melee_range))
            } else { None })?;
    }

    Ok(())
}

/// Handle the Q special-attack key based on the currently equipped weapon.
fn handle_special_attack_q(
    gs: &mut GameState,
    character: &mut Character,
    audio: &mut Option<AudioEngine>,
) {
    let Some(w) = gs.inventory.equipped_weapon() else {
        gs.messages.push((t("No weapon equipped! (I to open inventory)"), Color::DarkYellow));
        return;
    };
    // Class guard: only the weapon's specialist subclass can trigger its special.
    let specialist = w.weapon_type.specialist();
    if character.subclass != Some(specialist) {
        gs.messages.push((
            tf("Only a {class} can use this weapon's special ability!", &[("class", &t(specialist.name()))]),
            Color::Red,
        ));
        return;
    }
    match w.weapon_type {
        // ── Knight: open line-strike direction picker ──
        WeaponType::Sword | WeaponType::Spear | WeaponType::Scimitar => {
            gs.melee_cursor_x = gs.player_x;
            gs.melee_cursor_y = gs.player_y - 1;
            gs.mode = GameMode::SpecialMeleeGrid;
            gs.messages.push((t("Line strike! WASD to choose direction, ENTER to attack."), Color::Yellow));
        }
        // ── Barbarian: instant area sweep ──
        WeaponType::WarHammer | WeaponType::DualAxe | WeaponType::Mace => {
            // execute_barbarian_sweep already advances gs.turn; the caller's
            // `if gs.turn > old_turn { enemy_turn(...) }` check resolves the
            // enemy turn once. Do not call enemy_turn here too.
            execute_barbarian_sweep(gs, character, audio);
        }
        // ── Assassin: open target picker for triple hit ──
        WeaponType::Dagger | WeaponType::Poniard | WeaponType::Estoc => {
            gs.melee_cursor_x = gs.player_x;
            gs.melee_cursor_y = gs.player_y - 1;
            gs.mode = GameMode::SpecialMeleeGrid;
            gs.messages.push((t("Triple strike! Aim with WASD, ENTER to attack."), Color::Yellow));
        }
        // ── Hunter bows: toggle dual-shot mode ──
        WeaponType::StealthBow | WeaponType::Bow | WeaponType::HuntingBow => {
            gs.hunter_dual_mode = !gs.hunter_dual_mode;
            let state = t(if gs.hunter_dual_mode { "ON (4x durability)" } else { "OFF" });
            gs.messages.push((tf("Dual shot mode: {state}. Press F to fire.", &[("state", &state)]), Color::DarkYellow));
        }
        // ── Crossbow variants: load one arrow ──
        WeaponType::LightCrossbow => {
            if gs.crossbow_arrows_loaded < 3 && gs.crossbow_turns_to_load == 0 {
                gs.crossbow_turns_to_load = 2;
                gs.messages.push((t("Loading arrow... (2 turns)"), Color::DarkYellow));
                gs.turn += 1;
            } else {
                gs.messages.push((tf("Already loading or at capacity ({n}/3).", &[("n", &gs.crossbow_arrows_loaded.to_string())]), Color::Gray));
            }
        }
        WeaponType::Crossbow => {
            if gs.crossbow_arrows_loaded < 3 && gs.crossbow_turns_to_load == 0 {
                gs.crossbow_turns_to_load = 3;
                gs.messages.push((t("Loading arrow... (3 turns)"), Color::DarkYellow));
                gs.turn += 1;
            } else {
                gs.messages.push((tf("Already loading or at capacity ({n}/3).", &[("n", &gs.crossbow_arrows_loaded.to_string())]), Color::Gray));
            }
        }
        WeaponType::MechCrossbow => {
            if gs.crossbow_arrows_loaded < 3 && gs.crossbow_turns_to_load == 0 {
                gs.crossbow_turns_to_load = 4;
                gs.messages.push((t("Loading arrow... (4 turns)"), Color::DarkYellow));
                gs.turn += 1;
            } else {
                gs.messages.push((tf("Already loading or at capacity ({n}/3).", &[("n", &gs.crossbow_arrows_loaded.to_string())]), Color::Gray));
            }
        }
        // ── Wand overcharge ──
        WeaponType::Wand => {
            if gs.wand_charge < 3 {
                gs.wand_charge += 1;
                gs.messages.push((tf("Wand charged: {n}/3. Fire with F!", &[("n", &gs.wand_charge.to_string())]), Color::Blue));
                gs.turn += 1;
            } else {
                gs.messages.push((t("Wand at max charge (3/3)! Fire with F."), Color::Blue));
            }
        }
        // ── Ranger bows: toggle double-shot mode (fires twice this turn) ──
        WeaponType::RoyalBow | WeaponType::Longbow | WeaponType::HeavyBow => {
            gs.ranger_double_shot = !gs.ranger_double_shot;
            let state = t(if gs.ranger_double_shot { "ON (fires twice)" } else { "OFF" });
            gs.messages.push((tf("Double shot mode: {state}. Press F to fire.", &[("state", &state)]), Color::DarkYellow));
        }
        // ── Warlock: summon a fighting Imp ──
        WeaponType::MagicBook => {
            execute_warlock_summon(gs);
        }
        // ── No special attack for Cleric (healing is a passive F-aim-self, not Q) ──
        _ => {
            gs.messages.push((t("This weapon has no Q special ability."), Color::Gray));
        }
    }
}

/// Handle a single key event during the game phase.
/// Returns `true` when the game loop should exit (quit / death-escape).
pub(crate) fn handle_game_key(
    ke: &crate::input::KeyEvent,
    gs: &mut GameState,
    character: &mut Character,
    current_zone: &mut DungeonZone,
    discord: &mut GameDiscord,
    audio: &mut Option<AudioEngine>,
    config: &mut Config,
) -> bool {
    match gs.mode {
        GameMode::Normal => {
            let old_turn = gs.turn;
            match &ke.key {
                Key::Char('s') if ke.ctrl => {
                    gs.mode = GameMode::SaveSelect;
                    gs.save_cursor = gs.active_slot;
                }
                Key::Char('w') | Key::Up => try_move(gs, 0, -1),
                Key::Char('s') | Key::Down => try_move(gs, 0, 1),
                Key::Char('a') | Key::Left => try_move(gs, -1, 0),
                Key::Char('d') | Key::Right => try_move(gs, 1, 0),
                Key::Char('.') | Key::Space => { gs.turn += 1; }
                Key::Char('>') => {
                    descend_stairs(gs, current_zone, discord, audio);
                }
                // One attack key. Which aiming mode opens is decided by the
                // equipped weapon, not by the player remembering which of two
                // keys matches what they're holding.
                Key::Char('f') => {
                    let kind = gs.inventory.equipped_weapon().map(|w| w.kind);
                    match kind {
                        Some(WeaponKind::Melee) | None => {
                            // Bare fists count as melee, so an unarmed player
                            // can still swing instead of being told off.
                            gs.melee_range = match gs.inventory.equipped_weapon().map(|w| w.weapon_type) {
                                Some(WeaponType::Spear) => 2,
                                _ => 1,
                            };
                            gs.melee_cursor_x = gs.player_x;
                            gs.melee_cursor_y = gs.player_y - 1;
                            gs.mode = GameMode::MeleeGrid;
                            gs.messages.push((t("Melee attack! WASD to aim, ENTER to strike."), Color::Yellow));
                        }
                        Some(_) => {
                            gs.targeting.activate(gs.player_x, gs.player_y);
                            gs.mode = GameMode::Targeting;
                            gs.messages.push((t("Targeting mode. WASD to aim, Enter to fire, ESC to cancel."), Color::Cyan));
                        }
                    }
                }
                Key::Char('i') => {
                    gs.mode = GameMode::InventoryScreen;
                    gs.inv_cursor = 0;
                    gs.inv_panel = 0;
                    gs.inv_equip_cursor = 0;
                }
                Key::Char('c') => {
                    gs.mode = GameMode::CharacterSheet;
                }
                Key::Char('q') => {
                    handle_special_attack_q(gs, character, audio);
                }
                Key::Char('e') => {
                    // Standing on the stairs, E descends. It's the same
                    // "act on what's here" gesture as talking to an NPC or
                    // opening a chest, so it shouldn't need its own key —
                    // `>` still works for anyone used to it.
                    let on_stairs = gs.player_x >= 0
                        && gs.player_y >= 0
                        && gs.game_map.get(gs.player_x as u32, gs.player_y as u32).kind
                            == crate::game::map::TileKind::StairsDown;
                    if on_stairs {
                        descend_stairs(gs, current_zone, discord, audio);
                    } else {
                        interact_adjacent(gs, character, audio);
                    }
                }
                Key::Char('g') => {
                    gs.mode = GameMode::ControlsGuide;
                }
                Key::Char('v') => {
                    gs.mode = GameMode::VisionList;
                }
                Key::PageUp => {
                    gs.log_scroll = (gs.log_scroll + 1).min(gs.messages.len().saturating_sub(1));
                }
                Key::PageDown => {
                    gs.log_scroll = gs.log_scroll.saturating_sub(1);
                }
                Key::F(1) => { config.crt_enabled = !config.crt_enabled; config.save(); }
                Key::Escape => {
                    gs.confirm_quit_cursor = 0;
                    gs.mode = GameMode::ConfirmQuit;
                }
                _ => {}
            }
            if gs.turn > old_turn {
                enemy_turn(gs, character, audio);
                if gs.hp <= 0 {
                    gs.player_died();
                    discord.set_game_over(gs.floor as i32);
                }
            }
        },
        GameMode::Targeting => match &ke.key {
            Key::Char('w') | Key::Up => gs.targeting.move_cursor(0, -1),
            Key::Char('s') | Key::Down => gs.targeting.move_cursor(0, 1),
            Key::Char('a') | Key::Left => gs.targeting.move_cursor(-1, 0),
            Key::Char('d') | Key::Right => gs.targeting.move_cursor(1, 0),
            Key::Tab => {
                cycle_target(gs);
            }
            Key::Enter => {
                fire_projectile(gs, character);
            }
            Key::Escape | Key::Char('f') => {
                gs.targeting.deactivate();
                gs.mode = GameMode::Normal;
                if gs.ranger_second_shot_pending {
                    // The first shot of the double-shot already happened —
                    // declining the second one still uses up the turn,
                    // otherwise firing once and cancelling the owed second
                    // shot would be a free, retaliation-free attack.
                    gs.ranger_second_shot_pending = false;
                    gs.messages.push((t("You hold your second shot."), Color::Gray));
                    gs.turn += 1;
                    enemy_turn(gs, character, audio);
                    if gs.hp <= 0 {
                        gs.player_died();
                        discord.set_game_over(gs.floor as i32);
                    }
                } else {
                    gs.messages.push((t("Targeting cancelled."), Color::Gray));
                }
            }
            _ => {}
        },
        GameMode::InventoryScreen => match &ke.key {
            // The equipped slots sit above the backpack on screen, so W/S
            // simply flow across the boundary between them rather than
            // stopping at the end of a list. Tab still jumps between the two
            // for anyone who prefers it. No movement key ever acts here —
            // that was the whole point of the rebind.
            Key::Char('w') | Key::Up => {
                if gs.inv_panel == 0 {
                    if gs.inv_cursor > 0 {
                        gs.inv_cursor -= 1;
                    } else {
                        gs.inv_panel = 1;
                        gs.inv_equip_cursor = EQUIP_SLOTS - 1;
                    }
                } else if gs.inv_equip_cursor > 0 {
                    gs.inv_equip_cursor -= 1;
                }
            }
            Key::Char('s') | Key::Down => {
                if gs.inv_panel == 1 {
                    if gs.inv_equip_cursor + 1 < EQUIP_SLOTS {
                        gs.inv_equip_cursor += 1;
                    } else {
                        gs.inv_panel = 0;
                        gs.inv_cursor = 0;
                    }
                } else {
                    let max = gs.inventory.backpack.len().saturating_sub(1);
                    if gs.inv_cursor < max { gs.inv_cursor += 1; }
                }
            }
            Key::Tab => {
                gs.inv_panel = 1 - gs.inv_panel;
            }
            Key::Enter => {
                if gs.inv_panel == 1 {
                    unequip_selected(gs);
                } else {
                    // One key, and the item decides what it means.
                    let kind = gs.inventory.backpack.get(gs.inv_cursor).map(|it| {
                        (it.weapon.is_some(), it.armor.is_some(), it.consumable.clone())
                    });
                    match kind {
                        Some((true, _, _)) => {
                            let name = gs.inventory.backpack[gs.inv_cursor].name.clone();
                            if gs.inventory.equip_main(gs.inv_cursor) {
                                clamp_cursor(&mut gs.inv_cursor, gs.inventory.backpack.len());
                                gs.messages.push((tf("Equipped {name}.", &[("name", &i18n::t_compound(&name))]), Color::Green));
                            } else {
                                gs.messages.push((t("Backpack is full!"), Color::Red));
                            }
                        }
                        Some((_, true, _)) => {
                            let name = gs.inventory.backpack[gs.inv_cursor].name.clone();
                            let mismatch = if let (Some(a), Some(sub)) =
                                (&gs.inventory.backpack[gs.inv_cursor].armor, character.subclass) {
                                !a.armor_class.matches_subclass(sub)
                            } else { false };
                            if gs.inventory.equip_armor(gs.inv_cursor).is_some() {
                                clamp_cursor(&mut gs.inv_cursor, gs.inventory.backpack.len());
                                if mismatch {
                                    gs.messages.push((tf("Equipped {name} (wrong class, -15% defense).", &[("name", &i18n::t_compound(&name))]), Color::DarkYellow));
                                } else {
                                    gs.messages.push((tf("Equipped {name}.", &[("name", &i18n::t_compound(&name))]), Color::Cyan));
                                }
                            }
                        }
                        Some((_, _, Some(_))) => {
                            use_selected_consumable(gs, character, discord, audio);
                        }
                        _ => {}
                    }
                }
            }
            Key::Char('x') => {
                if gs.inv_cursor < gs.inventory.backpack.len() {
                    let item = gs.inventory.backpack.remove(gs.inv_cursor);
                    gs.messages.push((tf("Dropped {name}.", &[("name", &i18n::t_compound(&item.name))]), Color::Gray));
                    clamp_cursor(&mut gs.inv_cursor, gs.inventory.backpack.len());
                }
            }
            Key::Escape | Key::Char('i') => {
                gs.mode = GameMode::Normal;
            }
            _ => {}
        },
        GameMode::Dialogue => match &ke.key {
            Key::Enter | Key::Space => {
                if let Some(eidx) = gs.dialogue_entity {
                    if let EntityKind::Npc(ref mut npc) = gs.entities[eidx].kind {
                        npc.dialogue_idx += 1;
                        if npc.dialogue_idx >= npc.dialogue.len() {
                            npc.dialogue_idx = 0;
                            gs.mode = GameMode::Normal;
                            gs.dialogue_entity = None;
                        }
                    }
                }
            }
            Key::Escape => {
                gs.mode = GameMode::Normal;
                gs.dialogue_entity = None;
            }
            _ => {}
        },
        GameMode::ChestLoot => match &ke.key {
            Key::Char('w') | Key::Up => {
                if gs.chest_cursor > 0 { gs.chest_cursor -= 1; }
            }
            Key::Char('s') | Key::Down => {
                if let Some(eidx) = gs.chest_entity {
                    if let EntityKind::Chest(ref c) = gs.entities[eidx].kind {
                        let max = c.items.len().saturating_sub(1);
                        if gs.chest_cursor < max { gs.chest_cursor += 1; }
                    }
                }
            }
            Key::Enter => {
                if let Some(eidx) = gs.chest_entity {
                    if let EntityKind::Chest(ref mut c) = gs.entities[eidx].kind {
                        if gs.chest_cursor < c.items.len() {
                            if gs.inventory.backpack.len() >= gs.inventory.backpack_cap {
                                gs.messages.push((t("Inventory full!"), Color::Red));
                            } else {
                                let taken = c.items.remove(gs.chest_cursor);
                                let name = taken.name.clone();
                                gs.inventory.add(taken);
                                gs.messages.push((tf("Took {name}.", &[("name", &i18n::t_compound(&name))]), Color::Green));
                                if gs.chest_cursor > 0 {
                                    clamp_cursor(&mut gs.chest_cursor, c.items.len());
                                }
                                if c.items.is_empty() {
                                    gs.chest_cursor = 0;
                                    gs.mode = GameMode::ChestStore;
                                    gs.messages.push((t("Chest empty. You can store items now."), Color::Gray));
                                }
                            }
                        }
                    }
                }
            }
            // Tab flips take ⇄ store, the same gesture the shop uses for its
            // tabs. It used to be D, which also means "move right" everywhere
            // else.
            Key::Tab => {
                gs.chest_cursor = 0;
                gs.mode = GameMode::ChestStore;
            }
            Key::Escape => {
                gs.mode = GameMode::Normal;
                gs.chest_entity = None;
            }
            _ => {}
        },
        GameMode::ChestStore => match &ke.key {
            Key::Char('w') | Key::Up => {
                if gs.chest_cursor > 0 { gs.chest_cursor -= 1; }
            }
            Key::Char('s') | Key::Down => {
                let max = gs.inventory.backpack.len().saturating_sub(1);
                if gs.chest_cursor < max { gs.chest_cursor += 1; }
            }
            Key::Enter => {
                if gs.chest_cursor < gs.inventory.backpack.len() {
                    if let Some(eidx) = gs.chest_entity {
                        let item = gs.inventory.backpack.remove(gs.chest_cursor);
                        let name = item.name.clone();
                        if let EntityKind::Chest(ref mut c) = gs.entities[eidx].kind {
                            c.items.push(item);
                            c.opened = false;
                        }
                        gs.messages.push((tf("Stored {name}.", &[("name", &i18n::t_compound(&name))]), Color::Cyan));
                        clamp_cursor(&mut gs.chest_cursor, gs.inventory.backpack.len());
                    }
                }
            }
            Key::Tab => {
                if let Some(eidx) = gs.chest_entity {
                    if let EntityKind::Chest(ref c) = gs.entities[eidx].kind {
                        if !c.items.is_empty() {
                            gs.chest_cursor = 0;
                            gs.mode = GameMode::ChestLoot;
                        }
                    }
                }
            }
            Key::Escape => {
                gs.mode = GameMode::Normal;
                gs.chest_entity = None;
            }
            _ => {}
        },
        GameMode::NpcShop => match &ke.key {
            Key::Char('w') | Key::Up => {
                let max = npc_shop_option_count(gs);
                if max > 0 && gs.shop_cursor > 0 {
                    gs.shop_cursor -= 1;
                }
            }
            Key::Char('s') | Key::Down => {
                let max = npc_shop_option_count(gs);
                if max > 0 && gs.shop_cursor + 1 < max {
                    gs.shop_cursor += 1;
                }
            }
            Key::Tab => {
                gs.shop_tab = (gs.shop_tab + 1) % 2;
                gs.shop_cursor = 0;
            }
            Key::Enter => {
                let max = npc_shop_option_count(gs);
                if max == 0 {
                    return false;
                }
                if gs.shop_cursor >= max {
                    gs.shop_cursor = max - 1;
                }
                if let Some(eidx) = gs.shop_entity {
                    if let EntityKind::Npc(ref npc_data) = gs.entities[eidx].kind {
                        if let Some(prof) = npc_data.profession {
                            handle_shop_action(prof, gs.shop_tab, gs.shop_cursor, gs, character);
                        }
                    }
                }
            }
            Key::Escape => {
                gs.mode = GameMode::Normal;
                gs.shop_entity = None;
            }
            _ => {}
        },
        GameMode::MeleeGrid => match &ke.key {
            Key::Char('w') | Key::Up => {
                let ny = gs.melee_cursor_y - 1;
                if ny >= gs.player_y - gs.melee_range && !(ny == gs.player_y && gs.melee_cursor_x == gs.player_x) {
                    gs.melee_cursor_y = ny;
                }
            }
            Key::Char('s') | Key::Down => {
                let ny = gs.melee_cursor_y + 1;
                if ny <= gs.player_y + gs.melee_range && !(ny == gs.player_y && gs.melee_cursor_x == gs.player_x) {
                    gs.melee_cursor_y = ny;
                }
            }
            Key::Char('a') | Key::Left => {
                let nx = gs.melee_cursor_x - 1;
                if nx >= gs.player_x - gs.melee_range && !(gs.melee_cursor_y == gs.player_y && nx == gs.player_x) {
                    gs.melee_cursor_x = nx;
                }
            }
            Key::Char('d') | Key::Right => {
                let nx = gs.melee_cursor_x + 1;
                if nx <= gs.player_x + gs.melee_range && !(gs.melee_cursor_y == gs.player_y && nx == gs.player_x) {
                    gs.melee_cursor_x = nx;
                }
            }
            Key::Enter => {
                execute_melee_grid_attack(gs, character, audio);
                gs.mode = GameMode::Normal;
                enemy_turn(gs, character, audio);
                if gs.hp <= 0 {
                    gs.player_died();
                    discord.set_game_over(gs.floor as i32);
                }
            }
            Key::Escape => {
                gs.mode = GameMode::Normal;
            }
            _ => {}
        },
        GameMode::SpecialMeleeGrid => match &ke.key {
            Key::Char('w') | Key::Up => {
                let ny = gs.melee_cursor_y - 1;
                if ny >= gs.player_y - 1 && !(ny == gs.player_y && gs.melee_cursor_x == gs.player_x) {
                    gs.melee_cursor_y = ny;
                }
            }
            Key::Char('s') | Key::Down => {
                let ny = gs.melee_cursor_y + 1;
                if ny <= gs.player_y + 1 && !(ny == gs.player_y && gs.melee_cursor_x == gs.player_x) {
                    gs.melee_cursor_y = ny;
                }
            }
            Key::Char('a') | Key::Left => {
                let nx = gs.melee_cursor_x - 1;
                if nx >= gs.player_x - 1 && !(gs.melee_cursor_y == gs.player_y && nx == gs.player_x) {
                    gs.melee_cursor_x = nx;
                }
            }
            Key::Char('d') | Key::Right => {
                let nx = gs.melee_cursor_x + 1;
                if nx <= gs.player_x + 1 && !(gs.melee_cursor_y == gs.player_y && nx == gs.player_x) {
                    gs.melee_cursor_x = nx;
                }
            }
            Key::Enter => {
                let wtype = gs.inventory.equipped_weapon().map(|w| w.weapon_type);
                match wtype {
                    Some(WeaponType::Dagger | WeaponType::Poniard | WeaponType::Estoc) => {
                        // Assassin triple: find enemy at cursor.
                        let mcx = gs.melee_cursor_x;
                        let mcy = gs.melee_cursor_y;
                        if let Some(eidx) = gs.entities.iter().position(|e| {
                            e.alive && e.x == mcx && e.y == mcy
                                && matches!(e.kind, EntityKind::Enemy(_))
                        }) {
                            execute_assassin_triple(gs, character, eidx, audio);
                        } else {
                            gs.animations.push(crate::game::animation::melee_slash(mcx, mcy));
                            gs.messages.push((t("Triple strike hits nothing!"), Color::Gray));
                            gs.turn += 1;
                        }
                    }
                    _ => {
                        // Knight line attack.
                        execute_knight_line(gs, character, audio);
                    }
                }
                gs.mode = GameMode::Normal;
                gs.tick_crossbow_loading();
                enemy_turn(gs, character, audio);
                if gs.hp <= 0 {
                    gs.player_died();
                    discord.set_game_over(gs.floor as i32);
                }
            }
            Key::Escape => {
                gs.mode = GameMode::Normal;
            }
            _ => {}
        },
        GameMode::ScrollItemPick => match &ke.key {
            Key::Char('w') | Key::Up => {
                if gs.scroll_item_cursor > 0 { gs.scroll_item_cursor -= 1; }
            }
            Key::Char('s') | Key::Down => {
                let max = gs.inventory.backpack.len().saturating_sub(1);
                if gs.scroll_item_cursor < max { gs.scroll_item_cursor += 1; }
            }
            Key::Enter => {
                let scroll_inv = gs.pending_scroll_inv_idx;
                let target_vis = gs.scroll_item_cursor;
                // Don't allow targeting the scroll itself.
                if target_vis == scroll_inv {
                    gs.messages.push((t("Choose a different item (not the scroll itself)."), Color::Gray));
                } else {
                    let kind = gs.pending_scroll.take();
                    if let Some(k) = kind {
                        // Remove the scroll; target index shifts if it was after the scroll.
                        gs.inventory.backpack.remove(scroll_inv);
                        clamp_cursor(&mut gs.inv_cursor, gs.inventory.backpack.len());
                        let adjusted = if target_vis > scroll_inv {
                            target_vis.saturating_sub(1)
                        } else {
                            target_vis
                        };
                        use_scroll_on_item(k, adjusted, gs, character);
                    }
                    gs.mode = GameMode::Normal;
                    gs.turn += 1;
                    enemy_turn(gs, character, audio);
                    if gs.hp <= 0 {
                        gs.player_died();
                        discord.set_game_over(gs.floor as i32);
                    }
                }
            }
            Key::Escape => {
                gs.pending_scroll = None;
                gs.mode = GameMode::Normal;
                gs.messages.push((t("Scroll reading cancelled."), Color::Gray));
            }
            _ => {}
        },
        GameMode::ScrollAim => match &ke.key {
            Key::Char('w') | Key::Up    => gs.targeting.move_cursor(0, -1),
            Key::Char('s') | Key::Down  => gs.targeting.move_cursor(0,  1),
            Key::Char('a') | Key::Left  => gs.targeting.move_cursor(-1, 0),
            Key::Char('d') | Key::Right => gs.targeting.move_cursor(1,  0),
            Key::Enter => {
                let scroll_inv = gs.pending_scroll_inv_idx;
                let kind = gs.pending_scroll.take();
                let tx = gs.targeting.cursor_x;
                let ty = gs.targeting.cursor_y;
                gs.targeting.deactivate();
                if let Some(k) = kind {
                    gs.inventory.backpack.remove(scroll_inv);
                    clamp_cursor(&mut gs.inv_cursor, gs.inventory.backpack.len());
                    use_scroll_at_pos(k, tx, ty, gs, character);
                }
                gs.mode = GameMode::Normal;
                gs.turn += 1;
                enemy_turn(gs, character, audio);
                if gs.hp <= 0 {
                    gs.player_died();
                    discord.set_game_over(gs.floor as i32);
                }
            }
            Key::Escape => {
                gs.targeting.deactivate();
                gs.pending_scroll = None;
                gs.mode = GameMode::Normal;
                gs.messages.push((t("Scroll reading cancelled."), Color::Gray));
            }
            _ => {}
        },
        GameMode::SaveSelect => match &ke.key {
            Key::Char('w') | Key::Up => {
                if gs.save_cursor > 0 { gs.save_cursor -= 1; } else { gs.save_cursor = save::MAX_SLOTS - 1; }
            }
            Key::Char('s') | Key::Down => {
                gs.save_cursor = (gs.save_cursor + 1) % save::MAX_SLOTS;
            }
            Key::Enter => {
                let data = gs.to_save_data(character);
                match save::save_game(gs.save_cursor, &data) {
                    Ok(()) => {
                        gs.active_slot = gs.save_cursor;
                        gs.messages.push((tf("Saved to slot {n}.", &[("n", &(gs.save_cursor + 1).to_string())]), Color::Green));
                    }
                    Err(e) => {
                        gs.messages.push((tf("Save failed: {err}", &[("err", &e)]), Color::Red));
                    }
                }
                gs.mode = GameMode::Normal;
            }
            Key::Escape => {
                gs.mode = GameMode::Normal;
            }
            _ => {}
        },
        GameMode::ConfirmQuit => match &ke.key {
            Key::Char('w') | Key::Up => {
                if gs.confirm_quit_cursor > 0 { gs.confirm_quit_cursor -= 1; } else { gs.confirm_quit_cursor = 2; }
            }
            Key::Char('s') | Key::Down => {
                gs.confirm_quit_cursor = (gs.confirm_quit_cursor + 1) % 3;
            }
            Key::Enter => {
                match gs.confirm_quit_cursor {
                    0 => {
                        let data = gs.to_save_data(character);
                        let _ = save::save_game(gs.active_slot, &data);
                        return true;
                    }
                    1 => {
                        return true;
                    }
                    _ => {
                        gs.mode = GameMode::Normal;
                    }
                }
            }
            Key::Escape => {
                gs.mode = GameMode::Normal;
            }
            _ => {}
        },
        GameMode::Dead => match &ke.key {
            Key::Escape => return true,
            _ => {}
        },
        GameMode::ControlsGuide => match &ke.key {
            Key::Escape | Key::Char('g') => {
                gs.mode = GameMode::Normal;
            }
            _ => {}
        },
        GameMode::CharacterSheet => match &ke.key {
            Key::Escape | Key::Char('c') => {
                gs.mode = GameMode::Normal;
            }
            _ => {}
        },
        GameMode::VisionList => match &ke.key {
            Key::Escape | Key::Char('v') => {
                gs.mode = GameMode::Normal;
            }
            _ => {}
        },
    }
    false
}

// ═══════════════════════════════════════════════════════════════════
//  Game logic helpers
// ═══════════════════════════════════════════════════════════════════

pub(crate) fn handle_resize(
    layout: &mut GameLayout,
    viewport: &mut Viewport,
    terminal: &mut Terminal,
    renderer: &mut Renderer,
    w: u32, h: u32,
) {
    terminal.resize(w, h);
    renderer.resize(w, h);
    *layout = GameLayout::from_grid(w, h);
    viewport.resize(layout.map_w, layout.map_h);
}

// ═══════════════════════════════════════════════════════════════════
//  Rendering
// ═══════════════════════════════════════════════════════════════════

/// Render + CRT + present in a single call.
pub(crate) fn render_present(
    terminal: &mut Terminal,
    renderer: &mut Renderer,
    window: &mut Window,
    config: &Config,
) -> Result<(), Box<dyn std::error::Error>> {
    renderer.render(terminal);
    if config.crt_enabled {
        renderer.update_crt_params(CrtParams {
            crt_type: config.crt_type,
            vignette: config.crt_vignette,
            intensity: config.crt_intensity,
            curvature: config.crt_curvature,
        });
        renderer.apply_crt();
    }
    window.present(renderer)?;
    Ok(())
}

pub(crate) fn render_frame(
    terminal: &mut Terminal,
    renderer: &mut Renderer,
    window: &mut Window,
    config: &Config,
    layout: &GameLayout,
    viewport: &Viewport,
    gs: &GameState,
    character: &Character,
    melee_grid: Option<(i32, i32, i32)>,
) -> Result<(), Box<dyn std::error::Error>> {
    terminal.clear();

    let shake = gs.animations.shake_offset;
    terminal.blit(
        &gs.glyphs, gs.game_map.width,
        (viewport.camera_x as i32 + shake.0).max(0) as u32,
        (viewport.camera_y as i32 + shake.1).max(0) as u32,
        0, 0, layout.map_w, layout.map_h,
    );

    apply_fov_overlay(terminal, viewport, &gs.game_map, gs.player_x, gs.player_y, 10 + character.stats.perception as i32);

    for e in gs.entities.iter().filter(|e| e.alive) {
        if !gs.game_map.is_visible(e.x, e.y) { continue; }
        if let Some((sx, sy)) = viewport.world_to_screen(e.x, e.y) {
            terminal.set(
                sx, sy,
                Glyph::styled(e.glyph, e.color, Color::Black, STYLE_BOLD).with_sprite(e.sprite()),
            );
        }
    }

    if let Some((sx, sy)) = viewport.world_to_screen(gs.player_x, gs.player_y) {
        terminal.set(
            sx, sy,
            Glyph::styled('@', Color::Yellow, Color::Black, STYLE_BOLD)
                .with_sprite(crate::game::texturepack::SpriteKind::Player.id()),
        );
    }

    for &(wx, wy, turns) in &gs.debris_warnings {
        if gs.game_map.is_visible(wx, wy) {
            if let Some((sx, sy)) = viewport.world_to_screen(wx, wy) {
                let ch = if turns <= 1 { '!' } else { '?' };
                let color = if turns <= 1 { Color::Red } else { Color::DarkYellow };
                terminal.set(sx, sy, Glyph::styled(ch, color, Color::Rgb(40, 20, 20), STYLE_BOLD));
            }
        }
    }

    if gs.targeting.active {
        if let Some(w) = gs.inventory.equipped_weapon() {
            let stat_val = character.stats.get(w.scaling_stat);
            draw_targeting_overlay(terminal, viewport, gs.player_x, gs.player_y, &gs.targeting, w, stat_val, &gs.entities);
        }
    }

    // Scroll aim cursor (simple ? marker, no weapon stats).
    if gs.mode == GameMode::ScrollAim {
        let cx = gs.targeting.cursor_x;
        let cy = gs.targeting.cursor_y;
        if let Some((sx, sy)) = viewport.world_to_screen(cx, cy) {
            if let Some(g) = terminal.get_mut(sx, sy) {
                g.bg = Color::Rgb(20, 60, 80);
                g.fg = Color::Cyan;
                g.ch = '?';
            }
        }
    }

    // Projectile animation frame.
    if let Some((wx, wy, ch, color)) = gs.projectile.render_info() {
        if let Some((sx, sy)) = viewport.world_to_screen(wx, wy) {
            terminal.set(sx, sy, Glyph::styled(ch, color, Color::Black, STYLE_BOLD));
        }
    }

    for (wx, wy, ch, color) in gs.animations.render_cells() {
        if wx < -50 { continue; }
        if let Some((sx, sy)) = viewport.world_to_screen(wx, wy) {
            terminal.set(sx, sy, Glyph::styled(ch, color, Color::Black, STYLE_BOLD));
        }
    }

    for (text, y_offset, color) in gs.animations.centered_texts() {
        let cx = (layout.map_w / 2).saturating_sub(text.len() as u32 / 2);
        let cy = (layout.map_h / 2) as i32 + y_offset;
        if cy >= 0 {
            terminal.print(cx, cy as u32, &text, color, Color::Black);
        }
    }

    if let Some((mcx, mcy, mrange)) = melee_grid {
        for dy in -mrange..=mrange {
            for dx in -mrange..=mrange {
                if dx == 0 && dy == 0 { continue; }
                let wx = gs.player_x + dx;
                let wy = gs.player_y + dy;
                if let Some((sx, sy)) = viewport.world_to_screen(wx, wy) {
                    if let Some(g) = terminal.get_mut(sx, sy) {
                        if wx == mcx && wy == mcy {
                            g.bg = Color::Rgb(120, 40, 40);
                            g.fg = Color::Yellow;
                        } else {
                            g.bg = Color::Rgb(40, 40, 60);
                        }
                    }
                }
            }
        }
    }

    draw_frame(terminal, layout);
    draw_stats_panel(terminal, layout, character, &gs.inventory, gs.hp, gs.max_hp, gs.floor, gs.gold,
        gs.bounty_target, gs.bounty_kills, gs.bounty_required, gs.bounty_reward, gs.level, gs.xp, gs.xp_next);
    draw_log_panel(terminal, layout, &gs.messages, gs.log_scroll);

    // Special attack charge HUD — drawn in stats area just above the log.
    let hud_x = layout.stats_x;
    let mut hud_y = layout.log_y.saturating_sub(5);
    if gs.hunter_dual_mode {
        terminal.print(hud_x, hud_y, &t("[DUAL SHOT READY]"), Color::DarkYellow, Color::Black);
        hud_y = hud_y.saturating_sub(1);
    }
    if gs.crossbow_arrows_loaded > 0 {
        terminal.print(hud_x, hud_y, &tf("[Arrows {n}/3]", &[("n", &gs.crossbow_arrows_loaded.to_string())]), Color::DarkYellow, Color::Black);
        hud_y = hud_y.saturating_sub(1);
    }
    if gs.crossbow_turns_to_load > 0 {
        terminal.print(hud_x, hud_y, &tf("[Loading {n}t]", &[("n", &gs.crossbow_turns_to_load.to_string())]), Color::Gray, Color::Black);
        hud_y = hud_y.saturating_sub(1);
    }
    if gs.wand_charge > 0 {
        terminal.print(hud_x, hud_y, &tf("[Wand {n}/3]", &[("n", &gs.wand_charge.to_string())]), Color::Blue, Color::Black);
    }

    match gs.mode {
        GameMode::Dialogue => {
            if let Some(n) = gs.dialogue_entity.and_then(|i| gs.entities.get(i)) {
                draw_dialogue_box(terminal, layout, n);
            }
        }
        GameMode::ChestLoot => {
            if let Some(chest) = gs.chest_entity.and_then(|i| gs.entities.get(i)) {
                draw_chest_box(terminal, layout, chest, gs.chest_cursor, character.subclass);
            }
        }
        GameMode::ChestStore => {
            draw_chest_store_box(terminal, layout, &gs.inventory, gs.chest_cursor, character.subclass);
        }
        GameMode::InventoryScreen => {
            draw_inventory_screen(terminal, layout, &gs.inventory, gs.inv_cursor, character.subclass, &gs.potion_disguise, gs.inv_panel, gs.inv_equip_cursor);
        }
        GameMode::Targeting => {
            let hint_y = layout.log_y.saturating_sub(2);
            terminal.print(layout.stats_x, hint_y, &t(" TAB: cycle  ENTER: fire "), Color::Cyan, Color::Rgb(20, 20, 40));
        }
        GameMode::MeleeGrid => {
            let hint_y = layout.log_y.saturating_sub(2);
            terminal.print(layout.stats_x, hint_y, &t(" WASD: aim  ENTER: strike  ESC: cancel "), Color::Yellow, Color::Rgb(20, 20, 40));
        }
        GameMode::SpecialMeleeGrid => {
            let hint_y = layout.log_y.saturating_sub(2);
            terminal.print(layout.stats_x, hint_y, &t(" Q: WASD dir  ENTER: special  ESC: cancel "), Color::Magenta, Color::Rgb(20, 20, 40));
        }
        GameMode::ScrollItemPick => {
            draw_inventory_screen(terminal, layout, &gs.inventory, gs.scroll_item_cursor, character.subclass, &gs.potion_disguise, 0, 0);
            let hint_y = layout.log_y.saturating_sub(2);
            let label = t(match gs.pending_scroll {
                Some(ScrollKind::Enchant) => " W/S: choose weapon  ENTER: enchant  ESC: cancel ",
                _                         => " W/S: choose item    ENTER: identify ESC: cancel ",
            });
            terminal.print(layout.stats_x, hint_y, &label, Color::Cyan, Color::Rgb(20, 20, 40));
        }
        GameMode::ScrollAim => {
            let hint_y = layout.log_y.saturating_sub(2);
            terminal.print(layout.stats_x, hint_y, &t(" WASD: aim  ENTER: cast  ESC: cancel "), Color::Cyan, Color::Rgb(20, 20, 40));
        }
        GameMode::NpcShop => {
            if let Some(n) = gs.shop_entity.and_then(|i| gs.entities.get(i)) {
                draw_npc_shop_box(terminal, layout, n, gs.shop_cursor, gs.shop_tab, &gs.inventory, character.subclass, gs.gold, &gs.potion_disguise);
            }
        }
        GameMode::SaveSelect => {
            draw_save_select_overlay(terminal, layout, gs.save_cursor);
        }
        GameMode::Dead => {
            draw_death_overlay(terminal, layout, character, gs.floor, gs.turn);
        }
        GameMode::ConfirmQuit => {
            draw_confirm_quit_overlay(terminal, layout, gs.confirm_quit_cursor);
        }
        GameMode::ControlsGuide => {
            draw_controls_guide(terminal, layout);
        }
        GameMode::CharacterSheet => {
            draw_character_sheet(terminal, layout, character, gs);
        }
        GameMode::VisionList => {
            draw_vision_list(terminal, layout, gs);
        }
        _ => {}
    }

    render_present(terminal, renderer, window, config)?;
    Ok(())
}

//! Centralized game state.
//!
//! Gathers the ~30 loose local variables that previously lived inside
//! `run_game` into a single struct, so helper functions can take
//! `&mut GameState` instead of dozens of individual references.

use crate::engine::Color;
use crate::game::animation::AnimationQueue;
use crate::game::chargen::data::{Character, Talent};
use crate::game::dungeon::{DungeonZone, Room};
use crate::game::entity::{Entity, EntityKind, MonsterKind};
use crate::game::inventory::Inventory;
use crate::game::item::WeaponKind;
use crate::game::map;
use crate::game::map::tile::GameMap;
use crate::game::potion::{PotionDisguise, ScrollKind};
use crate::game::rng::Rng;
use crate::game::save::{SaveData, SerColor};
use crate::game::targeting::TargetingState;
use crate::engine::Glyph;
use crate::game::i18n::{t, tf};

/// Which UI mode the game is currently in.
#[derive(Clone, Copy, PartialEq)]
pub enum GameMode {
    /// Normal movement/exploration.
    Normal,
    /// Ranged/magic targeting mode.
    Targeting,
    /// Melee attack grid selection (F, melee weapon).
    MeleeGrid,
    /// Special directional attack for Knight (line strike with Q).
    SpecialMeleeGrid,
    /// Picking an inventory item to apply a scroll to (Identify / Enchant with INT≥5).
    ScrollItemPick,
    /// Aiming a scroll at a map position (Fireball / Lightning / Teleport with INT≥5).
    ScrollAim,
    /// Inventory browsing.
    InventoryScreen,
    /// Dialogue with NPC.
    Dialogue,
    /// Chest looting (taking items).
    ChestLoot,
    /// Chest storing (depositing items from inventory).
    ChestStore,
    /// NPC profession shop (Blacksmith/Seamstress/Merchant/Hunter).
    NpcShop,
    /// Save-slot selection screen.
    SaveSelect,
    /// Player is dead (permadeath screen).
    Dead,
    /// "Are you sure you want to quit?" confirmation dialog.
    ConfirmQuit,
    /// Full-screen controls guide overlay (G).
    ControlsGuide,
    /// Character sheet overlay (C).
    CharacterSheet,
    /// List of enemies currently in the player's field of view (V).
    VisionList,
}

/// Projectile in-flight animation state.
pub struct ProjectileState {
    pub animating: bool,
    pub path: Vec<(i32, i32)>,
    pub step: usize,
    pub ch: char,
    pub color: Color,
    pub target: Option<usize>,
    pub damage: i32,
    pub is_ranged: bool,
}

impl ProjectileState {
    pub fn new() -> Self {
        Self {
            animating: false,
            path: Vec::new(),
            step: 0,
            ch: '*',
            color: Color::Yellow,
            target: None,
            damage: 0,
            is_ranged: false,
        }
    }

    pub fn reset(&mut self) {
        self.animating = false;
        self.target = None;
        self.damage = 0;
    }

    /// Returns the current render position, glyph, and color for the projectile.
    pub fn render_info(&self) -> Option<(i32, i32, char, Color)> {
        if !self.animating { return None; }
        let idx = self.step.min(self.path.len().saturating_sub(1));
        self.path.get(idx).map(|&(x, y)| (x, y, self.ch, self.color))
    }
}

/// All mutable game state bundled together.
pub struct GameState {
    // Core dungeon state
    pub rng: Rng,
    pub potion_disguise: PotionDisguise,
    pub floor: u32,
    pub game_map: GameMap,
    pub dungeon_rooms: Vec<Room>,
    pub player_x: i32,
    pub player_y: i32,
    pub entities: Vec<Entity>,

    // Player vitals
    pub hp: i32,
    pub max_hp: i32,
    pub gold: u32,
    pub level: u32,
    pub xp: u32,
    pub xp_next: u32,

    // Progression
    pub inventory: Inventory,
    pub turn: u32,

    // Bounty
    pub bounty_target: Option<MonsterKind>,
    pub bounty_reward: u32,
    pub bounty_kills: u32,
    pub bounty_required: u32,

    // Log
    pub messages: Vec<(String, Color)>,

    // Boss mechanics
    pub debris_warnings: Vec<(i32, i32, u8)>,

    /// Turns remaining of "Lesser Noise" (stealth): while > 0, regular
    /// enemies only notice/react to the player within a much shorter range
    /// (see `ai::AGGRO_RANGE`/`STEALTH_AGGRO_RANGE`). Bosses ignore this
    /// entirely, same as they already ignore the normal aggro range.
    pub stealth_turns: u32,

    // Rendering
    pub animations: AnimationQueue,
    pub glyphs: Vec<Glyph>,

    // UI mode
    pub mode: GameMode,

    // UI cursors / state
    pub targeting: TargetingState,
    pub inv_cursor: usize,
    /// Which half of the inventory screen has the cursor:
    /// 0 = backpack, 1 = equipped. Switched with Tab, or by W/S flowing
    /// past the end of either list.
    pub inv_panel: u8,
    /// Cursor within the equipped panel: 0 = main hand, 1–4 = armor slots.
    pub inv_equip_cursor: usize,
    /// How many lines the message log is scrolled back, 0 = newest.
    pub log_scroll: usize,
    pub dialogue_entity: Option<usize>,
    pub chest_entity: Option<usize>,
    pub chest_cursor: usize,
    pub shop_entity: Option<usize>,
    pub shop_cursor: usize,
    pub shop_tab: u8,
    pub melee_cursor_x: i32,
    pub melee_cursor_y: i32,
    pub melee_range: i32,
    pub save_cursor: usize,
    /// The slot this game was loaded from (or last saved to). Used by "Save & Quit".
    pub active_slot: usize,
    pub confirm_quit_cursor: usize,

    // Special attack state
    /// Hunter bow: next ranged attack fires 2 arrows (4× durability).
    pub hunter_dual_mode: bool,
    /// Crossbow: arrows currently loaded and ready to fire (0–3).
    pub crossbow_arrows_loaded: u8,
    /// Crossbow: turns still needed before the next arrow finishes loading.
    pub crossbow_turns_to_load: u8,
    /// Wand (Sorcerer): charges built up (0–3); Q adds 1 per turn, F fires all.
    pub wand_charge: u8,
    /// Ranger bow: next F triggers a two-shot volley (armed by Q, consumed on fire).
    pub ranger_double_shot: bool,
    /// Ranger: shots still owed before the turn actually ends (0 normally; set
    /// to 1 when the first shot of a double-shot volley resolves, so
    /// `tick_projectile` reopens targeting for a second shot instead of
    /// ending the turn).
    pub ranger_shots_left: u8,
    /// True while the player is aiming the second shot of a Ranger double-shot
    /// volley. Declining it (Escape/F) still costs the turn, since the first
    /// shot already happened — otherwise a player could fire once and cancel
    /// the owed second shot for a free, retaliation-free attack every turn.
    pub ranger_second_shot_pending: bool,

    // Scroll targeting state
    /// When INT≥5, the scroll kind currently being aimed (waiting for target selection).
    pub pending_scroll: Option<ScrollKind>,
    /// Backpack index of the pending scroll (not yet removed, removed on confirm).
    pub pending_scroll_inv_idx: usize,
    /// Cursor in the inventory item picker for Identify/Enchant targeting.
    pub scroll_item_cursor: usize,

    // Projectile
    pub projectile: ProjectileState,
}

impl GameState {
    /// Create a fresh game state for a new character.
    pub fn new(character: &Character, mut rng: Rng) -> Self {
        use crate::game::dungeon;

        let potion_disguise = PotionDisguise::new(&mut rng);
        let floor = 1;
        let result = dungeon::generate_floor(floor, &mut rng);
        let game_map_data = result.map;
        let dungeon_rooms = result.rooms;
        let (spawn_x, spawn_y) = result.player_pos;
        let player_x = spawn_x as i32;
        let player_y = spawn_y as i32;

        let mut game_map = game_map_data;
        game_map.set(spawn_x, spawn_y, map::Tile::floor());

        let entities = super::spawn::spawn_floor_entities(
            floor, &dungeon_rooms, &game_map, &mut rng,
            player_x, player_y, &potion_disguise,
        );

        let max_hp = 15 + character.stats.strength as i32 * 3;
        let glyphs = game_map.to_glyphs();

        Self {
            rng,
            potion_disguise,
            floor,
            game_map,
            dungeon_rooms,
            player_x,
            player_y,
            entities,
            hp: max_hp,
            max_hp,
            gold: 0,
            level: 1,
            xp: 0,
            xp_next: 20,
            inventory: Inventory::new(),
            turn: 0,
            bounty_target: None,
            bounty_reward: 0,
            bounty_kills: 0,
            bounty_required: 0,
            messages: vec![
                (tf("Welcome, {name}!", &[("name", &character.name)]), Color::Cyan),
                (tf("Floor {floor} \u{2014} {zone}", &[
                    ("floor", &floor.to_string()),
                    ("zone", &t(DungeonZone::from_floor(floor).name())),
                ]), Color::DarkYellow),
                (t("Press G for the controls guide."), Color::Gray),
            ],
            debris_warnings: Vec::new(),
            stealth_turns: 0,
            animations: AnimationQueue::new(),
            glyphs,
            mode: GameMode::Normal,
            targeting: TargetingState::new(player_x, player_y),
            inv_cursor: 0,
            inv_panel: 0,
            inv_equip_cursor: 0,
            log_scroll: 0,
            dialogue_entity: None,
            chest_entity: None,
            chest_cursor: 0,
            shop_entity: None,
            shop_cursor: 0,
            shop_tab: 0,
            melee_cursor_x: 0,
            melee_cursor_y: 0,
            melee_range: 1,
            save_cursor: 0,
            active_slot: 0,
            confirm_quit_cursor: 0,
            hunter_dual_mode: false,
            crossbow_arrows_loaded: 0,
            crossbow_turns_to_load: 0,
            wand_charge: 0,
            ranger_double_shot: false,
            ranger_shots_left: 0,
            ranger_second_shot_pending: false,
            pending_scroll: None,
            pending_scroll_inv_idx: 0,
            scroll_item_cursor: 0,
            projectile: ProjectileState::new(),
        }
    }

    /// Restore game state from a save.
    pub fn from_save(save: SaveData) -> Self {
        let messages: Vec<(String, Color)> = save.messages
            .into_iter()
            .map(|(s, c)| (s, Color::from(c)))
            .collect();

        let glyphs = save.game_map.to_glyphs();
        let px = save.player_x;
        let py = save.player_y;

        let mut gs = Self {
            rng: save.rng,
            potion_disguise: save.potion_disguise,
            floor: save.floor,
            game_map: save.game_map,
            dungeon_rooms: save.dungeon_rooms,
            player_x: px,
            player_y: py,
            entities: save.entities,
            hp: save.hp,
            max_hp: save.max_hp,
            gold: save.gold,
            level: save.level,
            xp: save.xp,
            xp_next: save.xp_next,
            inventory: save.inventory,
            turn: save.turn,
            bounty_target: save.bounty_target,
            bounty_reward: save.bounty_reward,
            bounty_kills: save.bounty_kills,
            bounty_required: save.bounty_required,
            messages,
            debris_warnings: save.debris_warnings,
            stealth_turns: save.stealth_turns,
            animations: AnimationQueue::new(),
            glyphs,
            mode: GameMode::Normal,
            targeting: TargetingState::new(px, py),
            inv_cursor: 0,
            inv_panel: 0,
            inv_equip_cursor: 0,
            log_scroll: 0,
            dialogue_entity: None,
            chest_entity: None,
            chest_cursor: 0,
            shop_entity: None,
            shop_cursor: 0,
            shop_tab: 0,
            melee_cursor_x: 0,
            melee_cursor_y: 0,
            melee_range: 1,
            save_cursor: 0,
            active_slot: 0,
            confirm_quit_cursor: 0,
            hunter_dual_mode: false,
            crossbow_arrows_loaded: 0,
            crossbow_turns_to_load: 0,
            wand_charge: 0,
            ranger_double_shot: false,
            ranger_shots_left: 0,
            ranger_second_shot_pending: false,
            pending_scroll: None,
            pending_scroll_inv_idx: 0,
            scroll_item_cursor: 0,
            projectile: ProjectileState::new(),
        };
        gs.messages.push((t("Game loaded."), Color::Cyan));
        gs
    }

    /// Build a `SaveData` snapshot from the current state.
    pub fn to_save_data(&self, character: &Character) -> SaveData {
        SaveData {
            character: character.clone(),
            floor: self.floor,
            rng: self.rng.clone(),
            potion_disguise: self.potion_disguise.clone(),
            game_map: self.game_map.clone(),
            dungeon_rooms: self.dungeon_rooms.clone(),
            player_x: self.player_x,
            player_y: self.player_y,
            hp: self.hp,
            max_hp: self.max_hp,
            gold: self.gold,
            inventory: self.inventory.clone(),
            turn: self.turn,
            entities: self.entities.clone(),
            bounty_target: self.bounty_target,
            bounty_reward: self.bounty_reward,
            bounty_kills: self.bounty_kills,
            bounty_required: self.bounty_required,
            messages: self.messages.iter().map(|(s, c)| (s.clone(), SerColor::from(*c))).collect(),
            level: self.level,
            xp: self.xp,
            xp_next: self.xp_next,
            debris_warnings: self.debris_warnings.clone(),
            stealth_turns: self.stealth_turns,
        }
    }

    /// Handle player death: push messages, animate, delete saves, switch to Dead mode.
    pub fn player_died(&mut self) {
        use crate::game::animation;
        use crate::game::save;

        self.messages.push((t("You have been slain!"), Color::Red));
        self.messages.push((t("Permadeath \u{2014} all saves erased."), Color::DarkRed));
        self.animations.push(animation::screen_shake(5));
        save::delete_all_saves();
        self.mode = GameMode::Dead;
    }

    /// Check if a killed entity satisfies an active bounty.
    pub fn check_bounty_kill(&mut self, entity: &Entity) {
        let Some(target_kind) = self.bounty_target else { return };
        let EntityKind::Enemy(ref ed) = entity.kind else { return };
        if ed.monster_kind != Some(target_kind) { return; }

        self.bounty_kills += 1;
        if self.bounty_kills >= self.bounty_required {
            self.gold += self.bounty_reward;
            self.messages.push((
                tf("Bounty complete! +{gold}g reward!", &[("gold", &self.bounty_reward.to_string())]),
                Color::DarkYellow,
            ));
            self.bounty_target = None;
            self.bounty_kills = 0;
        } else {
            self.messages.push((
                tf("Bounty progress: {kills}/{required}", &[
                    ("kills", &self.bounty_kills.to_string()),
                    ("required", &self.bounty_required.to_string()),
                ]),
                Color::Gray,
            ));
        }
    }

    /// Award XP for killing an enemy, handling level-ups.
    pub fn award_xp(&mut self, entity: &Entity, character: &mut Character) {
        use crate::game::animation;

        let reward = if let EntityKind::Enemy(ref e) = entity.kind {
            e.monster_kind.map(|mk| mk.xp_reward()).unwrap_or(5)
        } else {
            return;
        };
        self.xp += reward;
        self.messages.push((tf("+{xp} XP", &[("xp", &reward.to_string())]), Color::Rgb(180, 140, 255)));

        while self.xp >= self.xp_next {
            self.xp -= self.xp_next;
            self.level += 1;
            let hp_gain = 3;
            self.max_hp += hp_gain;
            self.hp = self.max_hp;
            // saturating_mul avoids an overflow panic/wrap after enough level-ups
            // in one very long run; the resulting xp_next is effectively unreachable.
            self.xp_next = self.xp_next.saturating_mul(3) / 2;

            let stat_idx = self.rng.range(0, 5) as usize;
            let stat_name = match stat_idx {
                0 => { character.stats.strength += 1; "STR" }
                1 => { character.stats.dexterity += 1; "DEX" }
                2 => { character.stats.intelligence += 1; "INT" }
                3 => { character.stats.perception += 1; "PER" }
                4 => { character.stats.charisma += 1; "CHA" }
                _ => { character.stats.luck += 1; "LCK" }
            };

            self.messages.push((
                tf("LEVEL UP! Lv.{level} | +{hp} Max HP | +1 {stat} | Full Heal!", &[
                    ("level", &self.level.to_string()),
                    ("hp", &hp_gain.to_string()),
                    ("stat", stat_name),
                ]),
                Color::Yellow,
            ));
            self.animations.push(animation::cell_flash(self.player_x, self.player_y, '+', Color::Yellow));
            self.animations.push(animation::screen_shake(1));
        }
    }

    /// Gold dropped by killing an enemy (scaled by floor + character bonuses).
    pub fn gold_drop(&mut self, character: &Character) -> u32 {
        let base = 3 + self.floor * 2;
        let mut amount = self.rng.range(base as i32, (base * 2) as i32) as u32;
        amount += (character.stats.perception.saturating_sub(2) / 2) as u32;
        amount += (character.stats.charisma.saturating_sub(2) / 3) as u32;
        if character.talent == Some(Talent::Materialist) {
            amount = amount + amount / 4;
        }
        amount
    }

    /// Calculate melee damage and crit for the player.
    /// Returns (final_damage, is_critical).
    pub fn calc_melee_damage(&mut self, character: &Character) -> (i32, bool) {
        let mut base_dmg = if let Some(w) = self.inventory.equipped_weapon() {
            if w.kind == WeaponKind::Melee {
                let stat_val = character.stats.get(w.scaling_stat);
                w.effective_damage(stat_val, character.subclass)
            } else {
                (w.damage() as i32 / 2).max(1)
            }
        } else {
            (character.stats.strength as i32 / 2).max(1)
        };

        if character.talent == Some(Talent::Reckless) {
            base_dmg = base_dmg + base_dmg / 5;
        }

        let effective_luck = character.stats.luck as u32
            + if character.talent == Some(Talent::SkilledGambler) { 5 } else { 0 };
        let crit_chance = (effective_luck * 4).min(40);
        let is_crit = (self.rng.range(0, 99) as u32) < crit_chance;
        let pre_def = if is_crit { (base_dmg * 3 + 1) / 2 } else { base_dmg };

        (pre_def, is_crit)
    }

    /// Process rewards for killing an enemy: gold drop, bounty check, XP, death burst.
    /// Returns the gold dropped.
    pub fn handle_enemy_kill(&mut self, eidx: usize, character: &mut Character) -> u32 {
        use crate::game::animation;

        let ex = self.entities[eidx].x;
        let ey = self.entities[eidx].y;
        let ec = self.entities[eidx].color;
        let drop = self.gold_drop(character);
        self.gold += drop;
        self.animations.push(animation::death_burst(ex, ey, ec, &mut self.rng));
        let entity_clone = self.entities[eidx].clone();
        self.check_bounty_kill(&entity_clone);
        self.award_xp(&entity_clone, character);
        drop
    }

    /// Apply wear to the equipped weapon. Handles break/shatter messages and animations.
    pub fn apply_weapon_wear(&mut self, wear: u16) {
        use crate::game::animation;

        if let Some(w) = self.inventory.equipped_weapon_mut() {
            if w.take_wear(wear) {
                let repairable = w.material.is_repairable();
                let name = self.inventory.main_hand.as_ref()
                    .map(|i| i.name.clone()).unwrap_or_default();
                if !repairable {
                    self.inventory.main_hand = None;
                    self.messages.push((tf("{name} shattered beyond repair!", &[("name", &name)]), Color::DarkRed));
                } else {
                    self.messages.push((tf("{name} has broken!", &[("name", &name)]), Color::DarkRed));
                }
                self.animations.push(animation::cell_flash(
                    self.player_x, self.player_y, '!', Color::DarkRed,
                ));
            }
        }
    }

    /// Zone music ID for the current floor's zone.
    pub fn zone_music_id(&self) -> u8 {
        match DungeonZone::from_floor(self.floor) {
            DungeonZone::Sewer => 0,
            DungeonZone::Mines => 1,
            DungeonZone::Necropolis => 2,
        }
    }

    /// Tick crossbow loading each turn. Call once per enemy turn.
    pub fn tick_crossbow_loading(&mut self) {
        if self.crossbow_turns_to_load > 0 {
            self.crossbow_turns_to_load -= 1;
            if self.crossbow_turns_to_load == 0 && self.crossbow_arrows_loaded < 3 {
                self.crossbow_arrows_loaded += 1;
                self.messages.push((
                    tf("Arrow loaded! ({loaded}/3 ready)", &[("loaded", &self.crossbow_arrows_loaded.to_string())]),
                    Color::DarkYellow,
                ));
            }
        }
    }

    /// Tick down the stealth ("Lesser Noise") status each turn. Call once
    /// per enemy turn, same as `tick_crossbow_loading`.
    pub fn tick_stealth(&mut self) {
        if self.stealth_turns > 0 {
            self.stealth_turns -= 1;
            if self.stealth_turns == 0 {
                self.messages.push((t("Your stealth fades. Enemies can sense you again."), Color::Gray));
            }
        }
    }
}

// ── Layout ──

/// Fixed-size panels.
pub(crate) const STATS_PANEL_W: u32 = 29;
pub(crate) const LOG_PANEL_H: u32 = 7;

/// Computed layout for the game UI, adapts to any grid size.
pub(crate) struct GameLayout {
    pub(crate) map_w: u32,
    pub(crate) map_h: u32,
    pub(crate) stats_x: u32,
    pub(crate) stats_w: u32,
    pub(crate) log_y: u32,
    pub(crate) log_h: u32,
    pub(crate) grid_w: u32,
}

impl GameLayout {
    pub(crate) fn from_grid(w: u32, h: u32) -> Self {
        let stats_w = STATS_PANEL_W.min(w / 3);
        let log_h = LOG_PANEL_H.min(h / 4);
        let map_w = w.saturating_sub(stats_w + 1).max(10);
        let map_h = h.saturating_sub(log_h + 1).max(5);
        let stats_x = map_w + 1;
        let log_y = map_h + 1;
        Self { map_w, map_h, stats_x, stats_w, log_y, log_h, grid_w: w }
    }
}

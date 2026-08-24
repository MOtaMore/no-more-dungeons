use crate::game::constants::*;
use crate::game::infra::config::{GameAction, KeyBindings};
use crate::game::item::item::ItemKind;
use crate::game::entity::npc::{
    Bounty, BountyStatus, DialogueNext, NpcProfession,
};
use crate::game::audio::sfx::Sfx;
use crate::game::world::dungeon;

use crate::console::Key;
use super::state::{GameState, InputResult, PlayerAction, ViewMode};

impl GameState {
    // ══════════════════════════════════════════════════
    //  ATAQUES A DISTANCIA — Targeting
    // ══════════════════════════════════════════════════

    /// Lista de índices de monstruos visibles y dentro del alcance.
    pub(crate) fn ranged_targets(&self) -> Vec<usize> {
        let range = RANGED_ATTACK_RANGE;
        self.monsters.iter().enumerate()
            .filter(|(_, m)| {
                if m.is_dead() { return false; }
                if !self.map.is_visible(m.x, m.y) { return false; }
                let dx = (m.x - self.player.x).abs();
                let dy = (m.y - self.player.y).abs();
                dx.max(dy) <= range
            })
            .map(|(i, _)| i)
            .collect()
    }

    /// Intenta entrar en modo targeting; requiere arma a distancia y objetivos disponibles.
    fn try_enter_targeting(&mut self) {
        let loc = self.locale();
        let is_ranged = self.inventory.equipped_weapon_kind()
            .is_some_and(|wk| wk.is_ranged());
        if !is_ranged {
            self.log.info(loc.no_ranged_weapon);
            return;
        }
        let targets = self.ranged_targets();
        if targets.is_empty() {
            self.log.info(loc.no_target_in_range);
            return;
        }
        self.target_cursor = 0;
        self.view_mode = ViewMode::Targeting;
    }

    /// Ejecuta el ataque a distancia contra el objetivo seleccionado.
    fn fire_at_target(&mut self) {
        let targets = self.ranged_targets();
        if targets.is_empty() {
            self.view_mode = ViewMode::Game;
            return;
        }
        let idx = self.target_cursor.min(targets.len() - 1);
        let monster_idx = targets[idx];
        self.view_mode = ViewMode::Game;
        // Reutiliza el sistema de combate (player_attack ya detecta Ranged).
        self.player_attack(monster_idx);
        // Cuesta un turno.
        self.monster_turns();
        self.update_fov();
        self.turn += 1;
    }

    // ══════════════════════════════════════════════════
    //  INPUT — Despacho centralizado de teclas
    // ══════════════════════════════════════════════════

    /// Procesa una tecla según el modo de vista actual.
    pub fn handle_key(&mut self, k: Key, keys: &KeyBindings) -> InputResult {
        match self.view_mode {
            ViewMode::DemoEnd     => {
                // Cualquier tecla vuelve al menú principal.
                InputResult::QuitGameOver
            }
            ViewMode::Paused      => self.handle_key_paused(k),
            ViewMode::Blacksmith  => { self.handle_key_blacksmith(k); InputResult::Continue }
            ViewMode::Seamstress  => { self.handle_key_seamstress(k); InputResult::Continue }
            ViewMode::Merchant    => { self.handle_key_merchant(k); InputResult::Continue }
            ViewMode::ChestView   => { self.handle_key_chest(k); InputResult::Continue }
            ViewMode::Identifying => { self.handle_key_identifying(k); InputResult::Continue }
            ViewMode::Enchanting  => { self.handle_key_enchanting(k); InputResult::Continue }
            ViewMode::Targeting   => { self.handle_key_targeting(k); InputResult::Continue }
            ViewMode::Inventory   => { self.handle_key_inventory(k, keys); InputResult::Continue }
            ViewMode::DebugConsole => { self.handle_key_debug_console(k); InputResult::Continue }
            ViewMode::Dialogue    => { self.handle_key_dialogue(k); InputResult::Continue }
            ViewMode::Game        => self.handle_key_game(k, keys),
        }
    }

    fn handle_key_paused(&mut self, k: Key) -> InputResult {
        match k {
            Key::Escape => { self.view_mode = ViewMode::Game; }
            Key::Up | Key::Char('w') => {
                if self.pause_cursor > 0 { self.pause_cursor -= 1; }
            }
            Key::Down | Key::Char('s') => {
                if self.pause_cursor < 1 { self.pause_cursor += 1; }
            }
            Key::Enter => {
                match self.pause_cursor {
                    0 => { self.view_mode = ViewMode::Game; }
                    _ => return InputResult::SaveAndQuit,
                }
            }
            _ => {}
        }
        InputResult::Continue
    }

    fn handle_key_blacksmith(&mut self, k: Key) {
        match k {
            Key::Escape => { self.view_mode = ViewMode::Game; }
            Key::Up | Key::Char('w') => {
                if self.inv_cursor > 0 { self.inv_cursor -= 1; self.scroll_tick = 0; }
            }
            Key::Down | Key::Char('s') => {
                if self.inv_cursor < 5 { self.inv_cursor += 1; self.scroll_tick = 0; }
            }
            Key::Char('r') => { self.blacksmith_repair(self.inv_cursor); }
            Key::Char('m') => { self.blacksmith_improve(self.inv_cursor); }
            _ => {}
        }
    }

    fn handle_key_seamstress(&mut self, k: Key) {
        match k {
            Key::Escape => { self.view_mode = ViewMode::Game; }
            Key::Up | Key::Char('w') => {
                if self.inv_cursor > 0 { self.inv_cursor -= 1; self.scroll_tick = 0; }
            }
            Key::Down | Key::Char('s') => {
                if self.inv_cursor < 6 { self.inv_cursor += 1; self.scroll_tick = 0; }
            }
            Key::Char('r') => { self.seamstress_repair(self.inv_cursor); }
            Key::Char('m') => { self.seamstress_improve(self.inv_cursor); }
            Key::Char('b') | Key::Enter => {
                if self.inv_cursor == 6 { self.seamstress_upgrade_bag(); }
            }
            _ => {}
        }
    }

    fn handle_key_merchant(&mut self, k: Key) {
        match k {
            Key::Escape => { self.view_mode = ViewMode::Game; self.merchant_tab = 0; }
            Key::Tab => {
                self.merchant_tab = 1 - self.merchant_tab;
                if self.merchant_tab == 0 {
                    self.inv_cursor = self.inv_cursor.min(self.inventory.items.len().saturating_sub(1));
                } else {
                    self.merchant_buy_cursor = self.merchant_buy_cursor.min(self.merchant_stock.len().saturating_sub(1));
                }
            }
            Key::Up | Key::Char('w') => {
                if self.merchant_tab == 0 {
                    if self.inv_cursor > 0 { self.inv_cursor -= 1; }
                } else {
                    if self.merchant_buy_cursor > 0 { self.merchant_buy_cursor -= 1; }
                }
            }
            Key::Down | Key::Char('s') => {
                if self.merchant_tab == 0 {
                    if self.inv_cursor + 1 < self.inventory.items.len() {
                        self.inv_cursor += 1;
                    }
                } else {
                    if self.merchant_buy_cursor + 1 < self.merchant_stock.len() {
                        self.merchant_buy_cursor += 1;
                    }
                }
            }
            Key::Enter => {
                if self.merchant_tab == 0 {
                    let idx = self.inv_cursor;
                    self.merchant_sell(idx);
                    if self.inv_cursor > 0
                        && self.inv_cursor >= self.inventory.items.len()
                    {
                        self.inv_cursor = self.inventory.items.len().saturating_sub(1);
                    }
                } else {
                    let idx = self.merchant_buy_cursor;
                    self.merchant_buy(idx);
                    if self.merchant_buy_cursor > 0
                        && self.merchant_buy_cursor >= self.merchant_stock.len()
                    {
                        self.merchant_buy_cursor = self.merchant_stock.len().saturating_sub(1);
                    }
                }
            }
            _ => {}
        }
    }

    fn handle_key_chest(&mut self, k: Key) {
        match k {
            Key::Escape => {
                self.active_chest_idx = None;
                self.view_mode = ViewMode::Game;
            }
            Key::Tab => {
                self.chest_focus = 1 - self.chest_focus;
                self.chest_cursor = 0;
            }
            Key::Up | Key::Char('w') => {
                if self.chest_cursor > 0 { self.chest_cursor -= 1; }
            }
            Key::Down | Key::Char('s') => {
                if let Some(ci) = self.active_chest_idx {
                    let max = if self.chest_focus == 0 {
                        self.chests.get(ci).map_or(0, |c| c.items.len())
                    } else {
                        self.inventory.items.len()
                    };
                    if self.chest_cursor + 1 < max {
                        self.chest_cursor += 1;
                    }
                }
            }
            Key::Enter => {
                if self.chest_focus == 0 {
                    let idx = self.chest_cursor;
                    self.chest_take_item(idx);
                    // Ajustar cursor si quedó fuera de rango.
                    if let Some(ci) = self.active_chest_idx {
                        let len = self.chests.get(ci).map_or(0, |c| c.items.len());
                        if self.chest_cursor >= len && self.chest_cursor > 0 {
                            self.chest_cursor = len.saturating_sub(1);
                        }
                    }
                } else {
                    let idx = self.chest_cursor;
                    self.chest_store_item(idx);
                    if self.chest_cursor >= self.inventory.items.len() && self.chest_cursor > 0 {
                        self.chest_cursor = self.inventory.items.len().saturating_sub(1);
                    }
                }
            }
            _ => {}
        }
    }

    fn handle_key_identifying(&mut self, k: Key) {
        match k {
            Key::Escape => { self.cancel_identify(); }
            Key::Up | Key::Char('w') => {
                if self.inv_cursor > 0 { self.inv_cursor -= 1; }
            }
            Key::Down | Key::Char('s') => {
                if self.inv_cursor + 1 < self.inventory.items.len() {
                    self.inv_cursor += 1;
                }
            }
            Key::Enter => { self.identify_target(self.inv_cursor); }
            _ => {}
        }
    }

    fn handle_key_enchanting(&mut self, k: Key) {
        match k {
            Key::Escape => { self.cancel_enchant(); }
            Key::Up | Key::Char('w') => {
                if self.inv_cursor > 0 { self.inv_cursor -= 1; }
            }
            Key::Down | Key::Char('s') => {
                if self.inv_cursor < 5 { self.inv_cursor += 1; }
            }
            Key::Enter => { self.enchant_target(self.inv_cursor); }
            _ => {}
        }
    }

    fn handle_key_targeting(&mut self, k: Key) {
        match k {
            Key::Escape => { self.view_mode = ViewMode::Game; }
            Key::Tab => {
                let count = self.ranged_targets().len();
                if count > 0 {
                    self.target_cursor = (self.target_cursor + 1) % count;
                }
            }
            Key::Enter => { self.fire_at_target(); }
            _ => {}
        }
    }

    fn handle_key_inventory(&mut self, k: Key, keys: &KeyBindings) {
        let action = if keys.matches(&k, GameAction::Inventory) || k == Key::Escape {
            Some(PlayerAction::ToggleInventory)
        } else if k == Key::Up || keys.matches(&k, GameAction::MoveUp) {
            if self.inv_cursor > 0 { self.inv_cursor -= 1; }
            None
        } else if k == Key::Down || keys.matches(&k, GameAction::MoveDown) {
            if self.inv_cursor + 1 < self.inventory.items.len() {
                self.inv_cursor += 1;
            }
            None
        } else if k == Key::Enter {
            let idx = self.inv_cursor;
            if idx < self.inventory.items.len() {
                match &self.inventory.items[idx].kind {
                    ItemKind::Equipment(_) => Some(PlayerAction::EquipItem(idx)),
                    ItemKind::Potion(_) | ItemKind::Scroll(_) => Some(PlayerAction::UseItem(idx)),
                }
            } else {
                None
            }
        } else if k == Key::Tab {
            self.equip_show_bars = !self.equip_show_bars;
            None
        } else {
            match k {
                Key::Char('d') => {
                    let idx = self.inv_cursor;
                    if idx < self.inventory.items.len() {
                        Some(PlayerAction::DropItem(idx))
                    } else {
                        None
                    }
                }
                Key::Char('a') => {
                    let idx = self.inv_cursor;
                    if idx < self.inventory.items.len() {
                        self.describe_item(idx);
                    }
                    None
                }
                Key::Char('1') => Some(PlayerAction::UnequipSlot(0)),
                Key::Char('2') => Some(PlayerAction::UnequipSlot(1)),
                Key::Char('3') => Some(PlayerAction::UnequipSlot(2)),
                Key::Char('4') => Some(PlayerAction::UnequipSlot(3)),
                Key::Char('5') => Some(PlayerAction::UnequipSlot(4)),
                Key::Char('6') => Some(PlayerAction::UnequipSlot(5)),
                _ => None,
            }
        };

        if let Some(action) = action {
            self.process_action(action);
        }
    }

    fn handle_key_debug_console(&mut self, k: Key) {
        match k {
            Key::Escape => {
                self.view_mode = ViewMode::Game;
            }
            Key::Backspace => {
                self.debug_input.pop();
            }
            Key::Enter => {
                let cmd: String = self.debug_input.drain(..).collect();
                self.exec_debug_command(&cmd);
            }
            Key::Char(c) => {
                if self.debug_input.len() < 40 {
                    self.debug_input.push(c);
                }
            }
            _ => {}
        }
    }

    fn exec_debug_command(&mut self, cmd: &str) {
        let parts: Vec<&str> = cmd.trim().split_whitespace().collect();
        match parts.as_slice() {
            ["goto", "boss"] => {
                self.debug_goto_boss();
            }
            _ => {
                self.log.system("Debug: unknown command");
            }
        }
        self.view_mode = ViewMode::Game;
    }

    fn debug_goto_boss(&mut self) {
        self.depth = 10;
        let (map, (px, py)) = dungeon::generate_boss_arena(&mut self.rng);
        self.map = map;
        self.player.x = px;
        self.player.y = py;
        self.monsters.clear();
        self.chests.clear();
        self.npcs.clear();
        self.spawn_monsters();
        self.update_fov();
        self.log.system("Debug: teleported to boss arena");
    }

    fn handle_key_dialogue(&mut self, k: Key) {
        let dlg = match self.dialogue.as_mut() {
            Some(d) => d,
            None => { self.view_mode = ViewMode::Game; return; }
        };
        let num_choices = dlg.current().choices.len();
        match k {
            Key::Up | Key::Char('w') => {
                if dlg.choice_cursor > 0 { dlg.choice_cursor -= 1; }
            }
            Key::Down | Key::Char('s') => {
                if dlg.choice_cursor + 1 < num_choices { dlg.choice_cursor += 1; }
            }
            Key::Enter => {
                let next = dlg.current().choices[dlg.choice_cursor].next.clone();
                match next {
                    DialogueNext::Node(idx) => {
                        dlg.current_node = idx;
                        dlg.choice_cursor = 0;
                    }
                    DialogueNext::Trade => {
                        let prof = dlg.npc_id.profession();
                        self.dialogue = None;
                        self.inv_cursor = 0;
                        self.view_mode = match prof {
                            NpcProfession::Blacksmith => ViewMode::Blacksmith,
                            NpcProfession::Seamstress => ViewMode::Seamstress,
                            NpcProfession::Merchant   => ViewMode::Merchant,
                            NpcProfession::Hunter     => ViewMode::Game,
                        };
                    }
                    DialogueNext::End => {
                        self.dialogue = None;
                        self.view_mode = ViewMode::Game;
                    }
                    DialogueNext::AcceptBounty(target, reward) => {
                        let hunter_id = dlg.npc_id;
                        let loc = crate::game::infra::i18n::locale(self.language);
                        let name = target.name(self.language);
                        self.bounty = Some(Bounty {
                            target,
                            reward,
                            hunter_id,
                            status: BountyStatus::Active,
                        });
                        self.log.info(&loc.bounty_accepted.replace("{0}", name));
                        self.dialogue = None;
                        self.view_mode = ViewMode::Game;
                    }
                    DialogueNext::CollectBounty => {
                        let loc = crate::game::infra::i18n::locale(self.language);
                        if let Some(b) = self.bounty.take() {
                            self.gold += b.reward;
                            self.log.info(&loc.bounty_reward.replace("{0}", &b.reward.to_string()));
                            self.sfx_queue.push(Sfx::Coins);
                        }
                        self.dialogue = None;
                        self.view_mode = ViewMode::Game;
                    }
                }
            }
            Key::Escape => {
                self.dialogue = None;
                self.view_mode = ViewMode::Game;
            }
            _ => {}
        }
    }

    fn handle_key_game(&mut self, k: Key, keys: &KeyBindings) -> InputResult {
        // ── Konami code ──
        const KONAMI: [Key; 10] = [
            Key::Up, Key::Up, Key::Down, Key::Down,
            Key::Left, Key::Right, Key::Left, Key::Right,
            Key::Char('b'), Key::Char('a'),
        ];
        if self.konami_progress < 10 && k == KONAMI[self.konami_progress] {
            self.konami_progress += 1;
            if self.konami_progress == 10 {
                self.view_mode = ViewMode::DebugConsole;
                self.debug_input.clear();
                return InputResult::Continue;
            }
        } else if k != KONAMI[0] {
            self.konami_progress = 0;
        } else {
            self.konami_progress = 1;
        }

        // ── Game-over: cualquier tecla vuelve al menú ──
        if self.game_over {
            return InputResult::QuitGameOver;
        }

        // ── Scroll del log ──
        if k == Key::PageUp {
            self.log_scroll = (self.log_scroll + 1).min(self.log.len().saturating_sub(1));
            return InputResult::Continue;
        }
        if k == Key::PageDown {
            self.log_scroll = self.log_scroll.saturating_sub(1);
            return InputResult::Continue;
        }

        let action = if keys.matches(&k, GameAction::MoveUp)    { Some(PlayerAction::Move(0, -1)) }
        else if keys.matches(&k, GameAction::MoveDown)  { Some(PlayerAction::Move(0, 1)) }
        else if keys.matches(&k, GameAction::MoveLeft)  { Some(PlayerAction::Move(-1, 0)) }
        else if keys.matches(&k, GameAction::MoveRight) { Some(PlayerAction::Move(1, 0)) }
        else if keys.matches(&k, GameAction::Wait)      { Some(PlayerAction::Wait) }
        else if keys.matches(&k, GameAction::Interact)  { Some(PlayerAction::Interact) }
        else if keys.matches(&k, GameAction::Inventory) { Some(PlayerAction::ToggleInventory) }
        else if keys.matches(&k, GameAction::Fire) {
            self.try_enter_targeting();
            None
        }
        else if k == Key::Escape {
            self.pause_cursor = 0;
            self.view_mode = ViewMode::Paused;
            None
        } else {
            None
        };

        if let Some(action) = action {
            self.process_action(action);
        }

        InputResult::Continue
    }
}

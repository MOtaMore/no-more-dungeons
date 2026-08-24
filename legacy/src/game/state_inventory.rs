use crate::game::constants::*;
use crate::game::entity::body;
use crate::game::entity::chargen::{Perk, Skill};
use crate::game::entity::entity::{EntityKind, MonsterKind};
use crate::game::infra::i18n::{self, fmt1, fmt2, fmt3};
use crate::game::item::item::{EquipSlot, ItemKind, PotionKind, ScrollKind};
use crate::game::world::dungeon::{self, DungeonParams};
use crate::game::audio::sfx::Sfx;
use crate::game::world::map::Tile;

use super::state::{GameState, ViewMode};

impl GameState {
    // ── Cofres ──

    pub(crate) fn try_open_chest(&mut self) -> bool {
        let px = self.player.x;
        let py = self.player.y;

        let chest_idx = self.chests.iter().position(|c| c.x == px && c.y == py);

        match chest_idx {
            Some(idx) => {
                self.active_chest_idx = Some(idx);
                self.chest_cursor = 0;
                self.chest_focus = 0;
                self.view_mode = ViewMode::ChestView;
                self.sfx_queue.push(Sfx::ChestOpen);
                false // No consume turno, solo abre el menú.
            }
            None => {
                self.log.info(self.locale().no_chest);
                false
            }
        }
    }

    /// Toma un item del cofre activo al inventario.
    pub fn chest_take_item(&mut self, chest_item_idx: usize) {
        let loc = self.locale();
        let int = self.effective_attrs().intelligence;
        if let Some(ci) = self.active_chest_idx {
            if ci < self.chests.len() && chest_item_idx < self.chests[ci].items.len() {
                let item = &self.chests[ci].items[chest_item_idx];
                let name = item.localized_visible_name(int, self.language);
                if self.inventory.can_add(item) {
                    let item = self.chests[ci].items.remove(chest_item_idx);
                    let name = item.localized_visible_name(int, self.language);
                    self.inventory.add(item);
                    self.log.good(i18n::fmt1(loc.chest_taken, &name));
                    self.sfx_queue.push(Sfx::ItemPickup);
                    // Actualizar tile del cofre.
                    self.update_chest_tile(ci);
                } else {
                    self.log.danger(i18n::fmt1(loc.item_no_space, &name));
                }
            }
        }
    }

    /// Guarda un item del inventario en el cofre activo.
    pub fn chest_store_item(&mut self, inv_item_idx: usize) {
        let loc = self.locale();
        let int = self.effective_attrs().intelligence;
        if let Some(ci) = self.active_chest_idx {
            if ci < self.chests.len() && inv_item_idx < self.inventory.items.len() {
                let item = self.inventory.remove(inv_item_idx).unwrap();
                let name = item.localized_visible_name(int, self.language);
                self.chests[ci].items.push(item);
                self.log.info(i18n::fmt1(loc.chest_stored, &name));
                self.sfx_queue.push(Sfx::ItemDrop);
                // Actualizar tile del cofre.
                self.update_chest_tile(ci);
            }
        }
    }

    /// Actualiza el tile del cofre según si tiene items o no.
    fn update_chest_tile(&mut self, chest_idx: usize) {
        if chest_idx < self.chests.len() {
            let c = &self.chests[chest_idx];
            let tile = if c.items.is_empty() { Tile::ChestOpen } else { Tile::Chest };
            self.map.set(c.x, c.y, tile);
        }
    }

    // ── Inventario ──

    pub(crate) fn equip_item(&mut self, bag_index: usize) {
        let int = self.effective_attrs().intelligence;
        if bag_index >= self.inventory.items.len() { return; }

        match self.inventory.equip_from_bag(bag_index, self.language) {
            Ok((slot, unequipped_name)) => {
                let loc = self.locale();
                if let Some(equipped) = self.inventory.get_equipped(slot) {
                    let name = equipped.localized_visible_name(int, self.language);
                    self.log.info(fmt1(loc.equip_msg, &name));
                    self.sfx_queue.push(Sfx::ItemEquip);
                }
                if let Some(old_name) = unequipped_name {
                    self.log.info(fmt1(loc.unequip_msg, &old_name));
                }
                self.inventory.update_capacity(self.effective_attrs().strength);
            }
            Err(msg) => { self.log.danger(msg); }
        }
    }

    pub(crate) fn unequip_slot(&mut self, slot_idx: usize) {
        if slot_idx >= 6 { return; }
        let slot = EquipSlot::ALL[slot_idx];
        match self.inventory.unequip(slot, self.language) {
            Ok(name) => {
                self.log.info(fmt1(self.locale().unequip_msg, &name));
                self.inventory.update_capacity(self.effective_attrs().strength);
            }
            Err(msg) => { self.log.danger(msg); }
        }
    }

    pub(crate) fn drop_item(&mut self, bag_index: usize) {
        if bag_index >= self.inventory.items.len() { return; }
        let name = self.inventory.items[bag_index].display_name(self.language);
        self.inventory.remove(bag_index);
        self.log.info(fmt1(self.locale().drop_msg, &name));
        // Ajustar cursor si quedó fuera de rango.
        if self.inv_cursor >= self.inventory.items.len() && self.inv_cursor > 0 {
            self.inv_cursor = self.inventory.items.len() - 1;
        }
    }

    pub(crate) fn use_item(&mut self, bag_index: usize) -> bool {
        if bag_index >= self.inventory.items.len() { return false; }

        let item = &self.inventory.items[bag_index];
        match &item.kind {
            ItemKind::Potion(potion_kind) => {
                let kind = *potion_kind;
                let display_name = self.potion_display_name(kind);
                self.inventory.remove(bag_index);
                let loc = self.locale();

                let was_unknown = !self.identified_potions[kind.index()];
                self.identify_potion(kind);

                match kind {
                    PotionKind::Healing => {
                        let bonus = self.char_sheet.skill_value(Skill::Survival) / SKILL_SURVIVAL_DIV;
                        self.player.stats.heal(POTION_HEAL_AMOUNT + bonus);
                        self.player.body.heal_worst();
                        let heal_amount = POTION_HEAL_AMOUNT + bonus;
                        self.log.good(fmt2(loc.drink_heal, &display_name, &heal_amount.to_string()));
                    }
                    PotionKind::Strength => {
                        self.player.attrs.strength += 1;
                        self.inventory.update_capacity(self.effective_attrs().strength);
                        self.log.good(fmt1(loc.drink_str, &display_name));
                    }
                    PotionKind::Speed => {
                        self.player.attrs.dexterity += 1;
                        self.log.good(fmt1(loc.drink_dex, &display_name));
                    }
                    PotionKind::Luck => {
                        self.player.attrs.luck += 1;
                        self.log.good(fmt1(loc.drink_lck, &display_name));
                    }
                    PotionKind::Poison => {
                        self.player.stats.hp -= POTION_POISON_DAMAGE;
                        self.player.stats.hp = self.player.stats.hp.max(0);
                        self.log.danger(fmt2(loc.drink_poison, &display_name, &POTION_POISON_DAMAGE.to_string()));
                        if self.player.stats.hp <= 0 {
                            self.game_over = true;
                            self.log.danger(fmt2(loc.death_msg,
                                &self.depth.to_string(),
                                &self.turn.to_string()));
                        }
                    }
                    PotionKind::Weakness => {
                        self.player.attrs.strength = (self.player.attrs.strength - 1).max(1);
                        self.inventory.update_capacity(self.effective_attrs().strength);
                        self.log.danger(fmt1(loc.drink_weakness, &display_name));
                    }
                    PotionKind::Blindness => {
                        self.player.attrs.dexterity = (self.player.attrs.dexterity - 2).max(1);
                        self.log.danger(fmt1(loc.drink_blind, &display_name));
                    }
                    PotionKind::Decay => {
                        self.player.attrs.dexterity = (self.player.attrs.dexterity - 1).max(1);
                        self.log.danger(fmt1(loc.drink_decay, &display_name));
                    }
                }
                if was_unknown {
                    let real_name = self.potion_display_name(kind);
                    self.log.system(fmt1(loc.potion_identified, &real_name));
                }
                self.sfx_queue.push(Sfx::DrinkPotion);
                true
            }
            ItemKind::Scroll(scroll_kind) => {
                let kind = *scroll_kind;
                let name = item.display_name(self.language);
                let int = self.effective_attrs().intelligence;
                let loc = self.locale();

                if int < SCROLL_MIN_INT {
                    self.log.danger(loc.not_enough_int);
                    return false;
                }

                // Identify scroll: entra en modo selección sin consumir aún.
                if kind == ScrollKind::Identify {
                    self.pending_identify_scroll = Some(bag_index);
                    self.view_mode = ViewMode::Identifying;
                    self.log.system(loc.identify_prompt);
                    return false;
                }

                // Enchant scroll con INT alta: el jugador elige el objetivo.
                if kind == ScrollKind::Enchant && int >= ENCHANT_CHOOSE_INT {
                    self.pending_enchant_scroll = Some(bag_index);
                    self.view_mode = ViewMode::Enchanting;
                    self.inv_cursor = 0;
                    self.log.system(loc.enchant_prompt);
                    return false;
                }

                // Perk ArcaneFlow: 50% chance de no consumir el pergamino.
                let preserve = self.char_sheet.perk == Some(Perk::ArcaneFlow)
                    && self.rng.range(0, 99) < ARCANE_FLOW_CHANCE;
                if !preserve {
                    self.inventory.remove(bag_index);
                }

                match kind {
                    ScrollKind::Identify => unreachable!(),
                    ScrollKind::Fireball => {
                        let arcane_bonus = self.char_sheet.skill_value(Skill::Arcane) / SKILL_ARCANE_DIV;
                        let damage = int * FIREBALL_INT_MULT + arcane_bonus;
                        let mut killed_kinds: Vec<MonsterKind> = Vec::new();
                        for monster in &mut self.monsters {
                            if !monster.is_dead() && self.map.is_visible(monster.x, monster.y) {
                                let mk = match &monster.kind {
                                    EntityKind::Monster(k) => *k,
                                    _ => continue,
                                };
                                monster.stats.hp -= damage;
                                if monster.is_dead() { killed_kinds.push(mk); }
                            }
                        }
                        let kills = killed_kinds.len();
                        self.log.combat(fmt3(
                            loc.scroll_fire, &name,
                            &damage.to_string(), &kills.to_string(),
                        ));
                        self.sfx_queue.push(Sfx::Fireball);
                        for mk in killed_kinds {
                            self.handle_monster_kill(mk);
                        }
                    }
                    ScrollKind::Teleport => {
                        let w = self.map.width;
                        let h = self.map.height;
                        let mut found = false;
                        for _ in 0..500 {
                            let nx = self.rng.range(1, w - 2);
                            let ny = self.rng.range(1, h - 2);
                            if self.map.is_walkable(nx, ny)
                                && !self.monsters.iter().any(|m| !m.is_dead() && m.x == nx && m.y == ny)
                            {
                                self.player.x = nx;
                                self.player.y = ny;
                                found = true;
                                break;
                            }
                        }
                        if found {
                            self.update_fov();
                            self.log.system(fmt1(loc.scroll_teleport, &name));
                        } else {
                            self.log.info(loc.scroll_teleport_fail);
                        }
                        self.sfx_queue.push(Sfx::ReadScroll);
                    }
                    ScrollKind::MagicMap => {
                        for y in 0..self.map.height {
                            for x in 0..self.map.width {
                                self.map.reveal(x, y);
                            }
                        }
                        self.log.system(fmt1(loc.scroll_map, &name));
                        self.sfx_queue.push(Sfx::ReadScroll);
                    }
                    ScrollKind::Lightning => {
                        let arcane_bonus = self.char_sheet.skill_value(Skill::Arcane) / SKILL_ARCANE_DIV;
                        let damage = int * LIGHTNING_INT_MULT + arcane_bonus;
                        let target_idx = self.monsters.iter()
                            .enumerate()
                            .filter(|(_, m)| !m.is_dead() && self.map.is_visible(m.x, m.y))
                            .max_by_key(|(_, m)| m.stats.hp)
                            .map(|(i, _)| i);
                        if let Some(idx) = target_idx {
                            let mk = match self.monsters[idx].kind {
                                EntityKind::Monster(k) => k,
                                _ => MonsterKind::Rat,
                            };
                            let mname = self.monster_name(mk);
                            self.monsters[idx].stats.hp -= damage;
                            let killed = self.monsters[idx].is_dead();
                            self.log.combat(fmt3(
                                loc.scroll_lightning, &name,
                                &damage.to_string(), mname,
                            ));
                            if killed {
                                let mk = self.monster_kind_at(idx);
                                self.handle_monster_kill(mk);
                            }
                        } else {
                            self.log.info(loc.no_visible_enemy);
                        }
                        self.sfx_queue.push(Sfx::Fireball);
                    }
                    ScrollKind::Enchant => {
                        let lang = self.language;
                        let mut enchanted = false;
                        let slots: Vec<usize> = (0..6)
                            .filter(|&i| self.inventory.equipped[i].is_some())
                            .collect();
                        if !slots.is_empty() {
                            let pick = slots[self.rng.range(0, slots.len() as i32 - 1) as usize];
                            if let Some(ref mut eq) = self.inventory.equipped[pick] {
                                if let ItemKind::Equipment(ref mut data) = eq.kind {
                                    data.apply_enchant();
                                    enchanted = true;
                                    let ename = eq.display_name(lang);
                                    self.log.good(fmt2(loc.scroll_enchant, &name, &ename));
                                }
                            }
                        }
                        if !enchanted {
                            self.log.info(loc.nothing_to_enchant);
                        }
                        self.sfx_queue.push(Sfx::ReadScroll);
                    }
                }
                true
            }
            ItemKind::Equipment(_) => {
                self.equip_item(bag_index);
                false
            }
        }
    }

    /// Ejecuta la identificación de un item seleccionado por el pergamino.
    pub fn identify_target(&mut self, target_index: usize) {
        let scroll_idx = match self.pending_identify_scroll.take() {
            Some(idx) => idx,
            None => return,
        };

        if target_index >= self.inventory.items.len() {
            self.view_mode = ViewMode::Inventory;
            return;
        }

        let target = &self.inventory.items[target_index];
        let loc = self.locale();
        let target_name = target.display_name(self.language);

        match &target.kind {
            ItemKind::Potion(kind) => {
                let kind = *kind;
                self.identify_potion(kind);
                let real_name = self.potion_display_name(kind);
                self.log.good(fmt1(loc.item_identified, &real_name));
            }
            ItemKind::Equipment(_) => {
                if target.cursed {
                    self.log.danger(fmt1(loc.item_is_cursed, &target_name));
                } else {
                    self.log.good(fmt1(loc.item_is_safe, &target_name));
                }
            }
            ItemKind::Scroll(_) => {
                self.log.info(loc.nothing_to_identify);
            }
        }

        // Consumir pergamino (con ArcaneFlow puede preservarse).
        let preserve = self.char_sheet.perk == Some(Perk::ArcaneFlow)
            && self.rng.range(0, 99) < ARCANE_FLOW_CHANCE;
        if !preserve {
            if scroll_idx < self.inventory.items.len() {
                self.inventory.remove(scroll_idx);
            }
        }
        self.sfx_queue.push(Sfx::ReadScroll);
        self.view_mode = ViewMode::Inventory;
    }

    /// Cancela la identificación pendiente.
    pub fn cancel_identify(&mut self) {
        self.pending_identify_scroll = None;
        self.view_mode = ViewMode::Inventory;
    }

    /// Ejecuta el encantamiento sobre el equipo seleccionado por el jugador.
    pub fn enchant_target(&mut self, slot_idx: usize) {
        let scroll_idx = match self.pending_enchant_scroll.take() {
            Some(idx) => idx,
            None => return,
        };

        if slot_idx >= 6 {
            self.view_mode = ViewMode::Inventory;
            return;
        }

        let loc = self.locale();
        let lang = self.language;
        let scroll_name = if scroll_idx < self.inventory.items.len() {
            self.inventory.items[scroll_idx].display_name(lang)
        } else {
            String::new()
        };

        let mut enchanted = false;
        if let Some(ref mut eq) = self.inventory.equipped[slot_idx] {
            if let ItemKind::Equipment(ref mut data) = eq.kind {
                data.apply_enchant();
                enchanted = true;
                let ename = eq.display_name(lang);
                self.log.good(fmt2(loc.scroll_enchant, &scroll_name, &ename));
            }
        }

        if !enchanted {
            self.log.info(loc.nothing_to_enchant);
        }

        // Consumir pergamino (ArcaneFlow puede preservarlo).
        let preserve = self.char_sheet.perk == Some(Perk::ArcaneFlow)
            && self.rng.range(0, 99) < ARCANE_FLOW_CHANCE;
        if !preserve {
            if scroll_idx < self.inventory.items.len() {
                self.inventory.remove(scroll_idx);
            }
        }
        self.sfx_queue.push(Sfx::ReadScroll);
        self.view_mode = ViewMode::Inventory;
    }

    /// Cancela el encantamiento pendiente.
    pub fn cancel_enchant(&mut self) {
        self.pending_enchant_scroll = None;
        self.view_mode = ViewMode::Inventory;
    }

    // ── Escaleras ──

    pub(crate) fn try_descend(&mut self) -> bool {
        if self.map.get(self.player.x, self.player.y) != Tile::StairsDown {
            self.log.info(self.locale().no_stairs);
            return false;
        }

        // No se puede bajar más allá del piso 10 (arena del jefe).
        if self.depth >= 10 {
            return false;
        }

        self.depth += 1;
        let loc = self.locale();
        self.log.system(fmt1(loc.descend, &self.depth.to_string()));
        self.sfx_queue.push(Sfx::Descend);

        let (map, (px, py)) = if self.depth == 10 {
            dungeon::generate_boss_arena(&mut self.rng)
        } else {
            let params = DungeonParams::for_zone(self.zone);
            dungeon::generate_dungeon(&params, self.zone, &mut self.rng)
        };
        self.map = map;
        self.player.x = px;
        self.player.y = py;
        self.monsters.clear();
        self.chests.clear();
        self.npcs.clear();
        // Resetear estado del mercader al cambiar de piso.
        self.merchant_gold = self.rng.range(MERCHANT_GOLD_MIN, MERCHANT_GOLD_MAX);
        self.merchant_stock.clear();
        self.merchant_tab = 0;
        self.merchant_buy_cursor = 0;
        // Bounty activo se pierde al cambiar de piso.
        if self.bounty.is_some() {
            self.bounty = None;
            let loc = self.locale();
            self.log.info(loc.bounty_lost);
        }
        self.spawn_monsters();
        if self.depth < 10 {
            self.spawn_chests();
            self.populate_npcs();
        }
        self.update_fov();

        let heal = self.player.stats.max_hp / DESCEND_HEAL_FRACTION;
        self.player.stats.heal(heal);
        // Bajar de piso cura heridas leves (Bruised → Healthy).
        for i in 0..6 {
            if self.player.body.regions[i] == body::InjuryLevel::Bruised {
                self.player.body.regions[i] = body::InjuryLevel::Healthy;
                self.player.body.heal_timers[i] = 0;
            }
        }
        self.log.good(fmt1(loc.heal_msg, &heal.to_string()));

        true
    }
}

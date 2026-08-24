use crate::game::constants::*;
use crate::game::entity::npc::{
    build_dialogue, bounty_targets, bounty_reward,
    DialogueState, NpcId, NpcProfession,
};
use crate::game::infra::i18n;
use crate::game::item::item::{self, ItemKind, Material};
use crate::game::audio::sfx::Sfx;
use crate::game::world::map::Tile;

use super::state::{GameState, ViewMode};

impl GameState {
    // ── Interacción con tiles especiales ──

    /// Intenta interactuar con el tile en la posición del jugador.
    pub fn try_interact(&mut self) -> bool {
        let tile = self.map.get(self.player.x, self.player.y);
        let prof = match tile {
            Tile::Anvil       => Some(NpcProfession::Blacksmith),
            Tile::ShopCounter => Some(NpcProfession::Merchant),
            Tile::Loom        => Some(NpcProfession::Seamstress),
            Tile::HunterPost  => Some(NpcProfession::Hunter),
            _ => None,
        };
        let prof = match prof {
            Some(p) => p,
            None => return false,
        };
        // Buscar el NPC en esta posición.
        let npc_id = self.npcs.iter()
            .find(|n| n.x == self.player.x && n.y == self.player.y)
            .map(|n| n.id)
            .unwrap_or_else(|| NpcId::for_zone(prof, self.zone));
        let attrs = self.effective_attrs();
        // Preparar oferta de bounty si no hay uno activo y es un cazador.
        let offer = if self.bounty.is_none() && prof == NpcProfession::Hunter {
            let targets = bounty_targets(self.zone);
            if targets.is_empty() {
                None
            } else {
                let pick = self.rng.range(0, targets.len() as i32 - 1) as usize;
                let target = targets[pick];
                let reward = bounty_reward(npc_id, target, &attrs);
                Some((target, reward))
            }
        } else {
            None
        };
        let tree = build_dialogue(npc_id, &attrs, self.language, self.bounty.as_ref(), offer);
        self.dialogue = Some(DialogueState::new(npc_id, tree));
        self.view_mode = ViewMode::Dialogue;
        false
    }

    /// Acción contextual unificada (Enter): intenta NPC → escaleras → cofre.
    pub(crate) fn try_interact_context(&mut self) -> bool {
        // 1) NPC (no cuesta turno, abre overlay)
        if self.try_interact() { return false; }
        // 2) Cofre (no cuesta turno, abre overlay)
        let on_chest = self.chests.iter().any(|c| c.x == self.player.x && c.y == self.player.y);
        if on_chest { return self.try_open_chest(); }
        // 3) Escaleras (cuesta turno)
        if self.map.get(self.player.x, self.player.y) == Tile::StairsDown {
            return self.try_descend();
        }
        false
    }

    /// Repara una pieza equipada. Helper unificado para herrero y costurera.
    fn npc_repair(
        &mut self,
        slot_idx: usize,
        material_ok: fn(&item::EquipmentData) -> bool,
        cost_per_point: i32,
        wrong_material_msg: &str,
        sfx: Sfx,
    ) {
        let loc = self.locale();
        if slot_idx >= 6 { return; }
        let cha_discount = self.charisma_discount();
        if let Some(item) = &mut self.inventory.equipped[slot_idx] {
            if let ItemKind::Equipment(ref mut data) = item.kind {
                if !material_ok(data) {
                    self.log.info(wrong_material_msg);
                    return;
                }
                let missing = data.max_durability - data.durability;
                if missing <= 0 {
                    self.log.info(loc.nothing_to_repair);
                    return;
                }
                let base_cost = missing * cost_per_point;
                let cost = (base_cost as f64 * (1.0 - cha_discount)).ceil() as i32;
                let cost = cost.max(1);
                if self.gold < cost {
                    self.log.danger(loc.not_enough_gold);
                    return;
                }
                self.gold -= cost;
                data.durability = data.max_durability;
                let name = item.display_name(self.language);
                self.log.good(i18n::fmt1(loc.item_repaired, &name));
                self.sfx_queue.push(sfx);
            }
        } else {
            self.log.info(loc.nothing_to_repair);
        }
    }

    /// Repara una pieza equipada (herrero). Solo hierro y armas.
    pub fn blacksmith_repair(&mut self, slot_idx: usize) {
        let msg = self.locale().blacksmith_wrong_material.to_string();
        self.npc_repair(
            slot_idx,
            |d| d.material == Material::Iron || d.weapon_kind.is_some(),
            BLACKSMITH_REPAIR_COST_PER_POINT,
            &msg,
            Sfx::AnvilHit,
        );
    }

    /// Mejora una pieza equipada (herrero). Solo hierro y armas. Cuesta 20 oro.
    pub fn blacksmith_improve(&mut self, slot_idx: usize) {
        let loc = self.locale();
        let cost = self.charisma_buy_cost(BLACKSMITH_IMPROVE_COST);
        if slot_idx >= 6 { return; }
        if self.gold < cost {
            self.log.danger(loc.not_enough_gold);
            return;
        }
        if let Some(item) = &mut self.inventory.equipped[slot_idx] {
            if let ItemKind::Equipment(ref mut data) = item.kind {
                if data.material != Material::Iron && data.weapon_kind.is_none() {
                    self.log.info(loc.blacksmith_wrong_material);
                    return;
                }
                self.gold -= cost;
                let is_weapon = data.weapon_kind.is_some();
                let roll = self.rng.range(0, 2);
                let stat_name = if is_weapon {
                    match roll {
                        0 => { data.attack_bonus += 1; format!("{} +1", loc.atk_label) }
                        1 => { data.str_bonus += 1; format!("{} +1", loc.str_label) }
                        _ => { data.defense += 1; format!("{} +1", loc.def_label) }
                    }
                } else {
                    match roll {
                        0 => { data.defense += 1; format!("{} +1", loc.def_label) }
                        1 => { data.str_bonus += 1; format!("{} +1", loc.str_label) }
                        _ => { data.attack_bonus += 1; format!("{} +1", loc.atk_label) }
                    }
                };
                let name = item.display_name(self.language);
                self.log.good(i18n::fmt2(loc.item_improved, &name, &stat_name));
                self.sfx_queue.push(Sfx::AnvilHit);
            }
        }
    }

    /// Vende un item de la mochila (comerciante).
    pub fn merchant_sell(&mut self, bag_index: usize) {
        let loc = self.locale();
        if bag_index >= self.inventory.items.len() { return; }
        let sell_price = self.charisma_sell_price(self.inventory.items[bag_index].sell_value().max(1));
        if self.merchant_gold < sell_price {
            self.log.info(loc.merchant_no_gold);
            return;
        }
        let item = self.inventory.remove(bag_index).unwrap();
        self.gold += sell_price;
        self.merchant_gold -= sell_price;
        self.log.good(i18n::fmt2(loc.item_sold, &item.display_name(self.language), &sell_price.to_string()));
        self.merchant_stock.push(item);
        self.sfx_queue.push(Sfx::Coins);
    }

    /// Compra un item del stock del mercader.
    pub fn merchant_buy(&mut self, stock_index: usize) {
        let loc = self.locale();
        if stock_index >= self.merchant_stock.len() { return; }
        let buy_price = self.charisma_buy_cost(self.merchant_stock[stock_index].value.max(1));
        if self.gold < buy_price {
            self.log.info(loc.not_enough_gold);
            return;
        }
        if !self.inventory.can_add(&self.merchant_stock[stock_index]) {
            let name = self.merchant_stock[stock_index].display_name(self.language);
            self.log.danger(i18n::fmt1(loc.item_no_space, &name));
            return;
        }
        let item = self.merchant_stock.remove(stock_index);
        let name = item.display_name(self.language);
        let _ = self.inventory.add(item);
        self.gold -= buy_price;
        self.merchant_gold += buy_price;
        self.log.good(i18n::fmt2(loc.item_bought, &name, &buy_price.to_string()));
        self.sfx_queue.push(Sfx::Coins);
    }

    // ── Costurera ──

    /// Repara una pieza equipada (costurera). Solo tela y cuero.
    pub fn seamstress_repair(&mut self, slot_idx: usize) {
        let msg = self.locale().seamstress_wrong_material.to_string();
        self.npc_repair(
            slot_idx,
            |d| d.material == Material::Leather || d.material == Material::Cloth,
            SEAMSTRESS_REPAIR_COST_PER_POINT,
            &msg,
            Sfx::ItemPickup,
        );
    }

    /// Mejora una pieza equipada (costurera). Solo tela y cuero. Cuesta 15 oro.
    pub fn seamstress_improve(&mut self, slot_idx: usize) {
        let loc = self.locale();
        let cost = self.charisma_buy_cost(SEAMSTRESS_IMPROVE_COST);
        if slot_idx >= 6 { return; }
        if self.gold < cost {
            self.log.danger(loc.not_enough_gold);
            return;
        }
        if let Some(item) = &mut self.inventory.equipped[slot_idx] {
            if let ItemKind::Equipment(ref mut data) = item.kind {
                if data.material != Material::Leather && data.material != Material::Cloth {
                    self.log.info(loc.seamstress_wrong_material);
                    return;
                }
                self.gold -= cost;
                let roll = self.rng.range(0, 3);
                let stat_name = match roll {
                    0 => { data.defense += 1; format!("{} +1", loc.def_label) }
                    1 => { data.dex_bonus += 1; format!("{} +1", loc.dex_label) }
                    2 => { data.int_bonus += 1; format!("{} +1", loc.int_label) }
                    _ => { data.lck_bonus += 1; format!("{} +1", loc.lck_label) }
                };
                let name = item.display_name(self.language);
                self.log.good(i18n::fmt2(loc.item_improved, &name, &stat_name));
                self.sfx_queue.push(Sfx::ItemPickup);
            }
        }
    }

    /// Costo de la próxima mejora de mochila (con descuento de Carisma).
    pub fn bag_upgrade_cost(&self) -> i32 {
        let shift = self.bag_upgrades.min(10) as u32;
        let base = BAG_UPGRADE_BASE_COST.saturating_mul(1i32.wrapping_shl(shift));
        self.charisma_buy_cost(base)
    }

    /// Mejora la capacidad de la mochila (costurera).
    pub fn seamstress_upgrade_bag(&mut self) {
        let loc = self.locale();
        let cost = self.bag_upgrade_cost();
        if self.gold < cost {
            self.log.danger(loc.not_enough_gold);
            return;
        }
        self.gold -= cost;
        self.bag_upgrades += 1;
        self.inventory.max_size += BAG_UPGRADE_SIZE_BONUS;
        self.inventory.max_weight += BAG_UPGRADE_WEIGHT_BONUS;
        let cap = self.inventory.max_size.to_string();
        self.log.good(i18n::fmt1(loc.bag_upgraded, &cap));
        self.sfx_queue.push(Sfx::ItemPickup);
    }
}

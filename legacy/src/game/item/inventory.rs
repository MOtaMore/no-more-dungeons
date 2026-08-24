use crate::game::constants::*;
use crate::game::item::item::{EquipSlot, Handedness, Item, ItemKind, WeaponKind};
use crate::game::infra::i18n::{self, Language};

// ══════════════════════════════════════════════════════
//  INVENTARIO
// ══════════════════════════════════════════════════════

/// El inventario del jugador con límites de peso y espacio.
pub struct Inventory {
    /// Items en la mochila (no equipados).
    pub items: Vec<Item>,
    /// Slots de equipamiento: Head, Body, MainHand, OffHand, Legs, Feet.
    pub equipped: [Option<Item>; 6],
    /// Capacidad máxima de espacio (slots).
    pub max_size: i32,
    /// Capacidad máxima de peso (afectada por FUE).
    pub max_weight: f32,
}

impl Inventory {
    pub fn new() -> Self {
        Self {
            items: Vec::new(),
            equipped: [None, None, None, None, None, None],
            max_size: BAG_BASE_SIZE,
            max_weight: BAG_BASE_WEIGHT + WEIGHT_PER_STR * 2.0, // Base, se recalcula con FUE.
        }
    }

    /// Recalcula el peso máximo según FUE.
    pub fn update_capacity(&mut self, strength: i32) {
        self.max_weight = BAG_BASE_WEIGHT + (strength as f32) * WEIGHT_PER_STR;
    }

    // ── Peso/Espacio actuales ──

    /// Peso total de items en la mochila (no incluye equipado).
    pub fn bag_weight(&self) -> f32 {
        self.items.iter().map(|i| i.weight).sum()
    }

    /// Peso total del equipo puesto.
    pub fn equipped_weight(&self) -> f32 {
        self.equipped
            .iter()
            .filter_map(|slot| slot.as_ref())
            .map(|i| i.weight)
            .sum()
    }

    /// Peso total (mochila + equipado).
    pub fn total_weight(&self) -> f32 {
        self.bag_weight() + self.equipped_weight()
    }

    /// Espacio usado en la mochila.
    pub fn used_size(&self) -> i32 {
        self.items.iter().map(|i| i.size).sum()
    }

    /// ¿Queda espacio y peso para este item?
    /// Solo cuenta peso de la mochila (no lo equipado).
    pub fn can_add(&self, item: &Item) -> bool {
        self.used_size() + item.size <= self.max_size
            && self.bag_weight() + item.weight <= self.max_weight
    }

    /// Intenta agregar un item a la mochila. Retorna false si no cabe.
    pub fn add(&mut self, item: Item) -> bool {
        if !self.can_add(&item) {
            return false;
        }
        self.items.push(item);
        true
    }

    /// Remueve un item por índice. Retorna el item.
    pub fn remove(&mut self, index: usize) -> Option<Item> {
        if index < self.items.len() {
            Some(self.items.remove(index))
        } else {
            None
        }
    }

    // ── Equipamiento ──

    fn slot_index(slot: EquipSlot) -> usize {
        match slot {
            EquipSlot::Head => 0,
            EquipSlot::Body => 1,
            EquipSlot::MainHand => 2,
            EquipSlot::OffHand => 3,
            EquipSlot::Legs => 4,
            EquipSlot::Feet => 5,
        }
    }

    /// Obtiene lo equipado en un slot.
    pub fn get_equipped(&self, slot: EquipSlot) -> Option<&Item> {
        self.equipped[Self::slot_index(slot)].as_ref()
    }

    /// ¿Hay un arma a dos manos equipada en MainHand?
    pub fn has_two_handed_weapon(&self) -> bool {
        if let Some(item) = &self.equipped[Self::slot_index(EquipSlot::MainHand)] {
            if let ItemKind::Equipment(data) = &item.kind {
                return data.handedness == Handedness::TwoHanded;
            }
        }
        false
    }

    /// Equipa un item del inventario (por índice).
    /// Si ya hay algo en ese slot, lo devuelve a la mochila.
    /// Maneja lógica de dos manos (bloquea OffHand).
    pub fn equip_from_bag(&mut self, bag_index: usize, lang: Language) -> Result<(EquipSlot, Option<String>), String> {
        let loc = i18n::locale(lang);
        if bag_index >= self.items.len() {
            return Err(loc.invalid_idx.to_string());
        }

        let (slot, is_two_handed) = match &self.items[bag_index].kind {
            ItemKind::Equipment(data) => (data.slot, data.handedness == Handedness::TwoHanded),
            _ => return Err(loc.cant_equip.to_string()),
        };

        let idx = Self::slot_index(slot);

        // Quitar item de la mochila.
        let item = self.items.remove(bag_index);

        // Si equipa un arma a dos manos, también liberar OffHand.
        let mut unequipped_name = None;
        if is_two_handed && slot == EquipSlot::MainHand {
            let off_idx = Self::slot_index(EquipSlot::OffHand);
            if let Some(old_off) = self.equipped[off_idx].take() {
                if old_off.cursed {
                    // No puede quitar offhand maldito → cancelar equip.
                    let off_name = old_off.display_name(lang);
                    self.equipped[off_idx] = Some(old_off);
                    self.items.push(item);
                    return Err(i18n::fmt1(loc.cursed_blocks_offhand, &off_name).to_string());
                }
                let name = old_off.display_name(lang);
                self.items.push(old_off);
                unequipped_name = Some(name);
            }
        }

        // Si equipa en OffHand pero hay arma a dos manos en MainHand, rechazar.
        if slot == EquipSlot::OffHand && self.has_two_handed_weapon() {
            self.items.push(item);
            return Err(loc.two_hand_block.to_string());
        }

        // Si hay algo equipado en el slot destino, ponerlo en la mochila.
        if let Some(old) = self.equipped[idx].take() {
            if unequipped_name.is_none() {
                unequipped_name = Some(old.display_name(lang));
            }
            self.items.push(old);
        }

        self.equipped[idx] = Some(item);

        Ok((slot, unequipped_name))
    }

    /// Desequipa un slot, poniendo el item en la mochila.
    pub fn unequip(&mut self, slot: EquipSlot, lang: Language) -> Result<String, String> {
        let loc = i18n::locale(lang);
        let idx = Self::slot_index(slot);
        match self.equipped[idx].take() {
            Some(item) => {
                // Verificar si el item maldito impide desequiparlo.
                if item.cursed {
                    let name = item.display_name(lang);
                    self.equipped[idx] = Some(item);
                    return Err(i18n::fmt1(loc.cursed_stuck, &name).to_string());
                }
                let name = item.display_name(lang);
                self.items.push(item);
                Ok(name)
            }
            None => Err(loc.nothing_equipped.to_string()),
        }
    }

    /// Daño total del arma en mano principal, escalado por durabilidad.
    pub fn weapon_damage(&self) -> i32 {
        if let Some(item) = &self.equipped[Self::slot_index(EquipSlot::MainHand)] {
            if let ItemKind::Equipment(data) = &item.kind {
                return Self::scale_by_durability(data.base_damage, data.durability, data.max_durability);
            }
        }
        0
    }

    /// Tipo de arma equipada en mano principal (si hay).
    pub fn equipped_weapon_kind(&self) -> Option<WeaponKind> {
        if let Some(item) = &self.equipped[Self::slot_index(EquipSlot::MainHand)] {
            if let ItemKind::Equipment(data) = &item.kind {
                return data.weapon_kind;
            }
        }
        None
    }

    /// Defensa de la pieza de armadura equipada en un slot específico.
    pub fn armor_defense_at(&self, slot_idx: usize) -> i32 {
        if slot_idx >= 6 { return 0; }
        if let Some(item) = &self.equipped[slot_idx] {
            if let ItemKind::Equipment(data) = &item.kind {
                return Self::scale_by_durability(data.defense, data.durability, data.max_durability);
            }
        }
        0
    }

    // ── Totales de bonificaciones del equipo ──

    pub fn total_defense_bonus(&self) -> i32 {
        self.equipped
            .iter()
            .filter_map(|slot| slot.as_ref())
            .filter_map(|item| item.equipment_data())
            .map(|d| Self::scale_by_durability(d.defense, d.durability, d.max_durability))
            .sum()
    }

    pub fn total_attack_bonus(&self) -> i32 {
        self.equipped
            .iter()
            .filter_map(|slot| slot.as_ref())
            .filter_map(|item| item.equipment_data())
            .map(|d| Self::scale_by_durability(d.attack_bonus, d.durability, d.max_durability))
            .sum()
    }

    pub fn total_str_bonus(&self) -> i32 {
        self.equipped
            .iter()
            .filter_map(|slot| slot.as_ref())
            .filter_map(|item| item.equipment_data())
            .map(|d| d.str_bonus)
            .sum()
    }

    pub fn total_dex_bonus(&self) -> i32 {
        self.equipped
            .iter()
            .filter_map(|slot| slot.as_ref())
            .filter_map(|item| item.equipment_data())
            .map(|d| d.dex_bonus)
            .sum()
    }

    pub fn total_int_bonus(&self) -> i32 {
        self.equipped
            .iter()
            .filter_map(|slot| slot.as_ref())
            .filter_map(|item| item.equipment_data())
            .map(|d| d.int_bonus)
            .sum()
    }

    pub fn total_lck_bonus(&self) -> i32 {
        self.equipped
            .iter()
            .filter_map(|slot| slot.as_ref())
            .filter_map(|item| item.equipment_data())
            .map(|d| d.lck_bonus)
            .sum()
    }

    /// Escala un valor de stat según la durabilidad actual del equipo.
    /// A plena durabilidad = 100%. A durabilidad 0 = 0%.
    fn scale_by_durability(base: i32, durability: i32, max_durability: i32) -> i32 {
        if max_durability <= 0 { return base; }
        (base as f32 * durability as f32 / max_durability as f32).round() as i32
    }

    /// Penalización de peso: si llevas más del 80%, pierdes movilidad.
    /// Retorna un multiplicador [0.0, 1.0]. 1.0 = sin penalización.
    pub fn weight_penalty(&self) -> f32 {
        let ratio = self.total_weight() / self.max_weight.max(1.0);
        if ratio <= WEIGHT_PENALTY_THRESHOLD {
            1.0
        } else {
            let over = (ratio - WEIGHT_PENALTY_THRESHOLD) / (1.0 - WEIGHT_PENALTY_THRESHOLD);
            (1.0 - over * (WEIGHT_FAIL_MAX_PCT / 100.0)).max(WEIGHT_PENALTY_MIN)
        }
    }
}

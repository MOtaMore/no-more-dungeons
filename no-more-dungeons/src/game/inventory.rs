use serde::{Serialize, Deserialize};

use super::chargen::data::Subclass;
use super::item::Item;

/// Default maximum number of items the player can carry.
pub const INVENTORY_CAP: usize = 20;

/// Which hand slot(s) an equipment piece occupies.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum EquipSlot {
    MainHand,
    OffHand,
    BothHands,
}

/// The player's inventory: a bag of items plus equipment slots.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Inventory {
    /// Unequipped items carried in the backpack.
    pub backpack: Vec<Item>,
    /// Current maximum backpack size (can be increased by Seamstress).
    pub backpack_cap: usize,
    /// Weapon held in the main hand (or both if two-handed).
    pub main_hand: Option<Item>,
    /// Item held in the off-hand (shield, second weapon, etc.).
    /// Locked to `None` when a two-handed weapon is equipped.
    pub off_hand: Option<Item>,
    /// Equipped armor per slot: [Head, Body, Legs, Feet].
    pub armor: [Option<Item>; 4],
}

impl Inventory {
    pub fn new() -> Self {
        Self {
            backpack: Vec::new(),
            backpack_cap: INVENTORY_CAP,
            main_hand: None,
            off_hand: None,
            armor: [None, None, None, None],
        }
    }

    /// Try to add an item to the backpack. Returns false if full.
    pub fn add(&mut self, item: Item) -> bool {
        if self.backpack.len() >= self.backpack_cap {
            return false;
        }
        self.backpack.push(item);
        true
    }

    /// Equip an item from the backpack (by index) into the main hand.
    /// If the weapon is two-handed, the off-hand is cleared and put back.
    /// The previously equipped main-hand item goes to the backpack.
    /// Returns false (no change made) if the backpack doesn't have room for
    /// the item(s) being displaced.
    pub fn equip_main(&mut self, index: usize) -> bool {
        if index >= self.backpack.len() {
            return false;
        }
        let is_two_handed = self.backpack[index]
            .weapon
            .as_ref()
            .map(|w| w.grip == super::item::Grip::TwoHands)
            .unwrap_or(false);

        // Items that will be displaced back into the backpack: the current
        // main-hand item, plus the off-hand item if a two-handed weapon
        // is about to clear it.
        let returning = self.main_hand.is_some() as usize
            + if is_two_handed { self.off_hand.is_some() as usize } else { 0 };

        // Removing `index` frees one slot; make sure what comes back still fits.
        if self.backpack.len() - 1 + returning > self.backpack_cap {
            return false;
        }

        let item = self.backpack.remove(index);
        // Return the current main-hand item to backpack.
        if let Some(old) = self.main_hand.take() {
            self.backpack.push(old);
        }
        // If two-handed, also clear the off-hand.
        if is_two_handed {
            if let Some(off) = self.off_hand.take() {
                self.backpack.push(off);
            }
        }
        self.main_hand = Some(item);
        true
    }

    /// Unequip main hand back to backpack. Returns false if backpack is full.
    pub fn unequip_main(&mut self) -> bool {
        if self.main_hand.is_some() && self.backpack.len() >= self.backpack_cap {
            return false;
        }
        if let Some(item) = self.main_hand.take() {
            self.backpack.push(item);
        }
        true
    }

    /// Get the currently equipped weapon stats (if any).
    pub fn equipped_weapon(&self) -> Option<&super::item::WeaponStats> {
        self.main_hand.as_ref().and_then(|i| i.weapon.as_ref())
    }

    /// Get a mutable reference to the equipped weapon stats.
    pub fn equipped_weapon_mut(&mut self) -> Option<&mut super::item::WeaponStats> {
        self.main_hand.as_mut().and_then(|i| i.weapon.as_mut())
    }

    /// Total number of items (backpack + equipped).
    pub fn total_items(&self) -> usize {
        self.backpack.len()
            + self.main_hand.as_ref().map(|_| 1).unwrap_or(0)
            + self.off_hand.as_ref().map(|_| 1).unwrap_or(0)
            + self.armor.iter().filter(|a| a.is_some()).count()
    }

    /// Increase backpack capacity by `amount` slots.
    pub fn upgrade_backpack(&mut self, amount: usize) {
        self.backpack_cap += amount;
    }

    /// Equip an armor piece from the backpack by index.
    /// Returns the slot index (0–3) on success.
    pub fn equip_armor(&mut self, index: usize) -> Option<usize> {
        if index >= self.backpack.len() {
            return None;
        }
        let item = &self.backpack[index];
        let slot_idx = item.armor.as_ref()?.slot as usize;
        let item = self.backpack.remove(index);
        if let Some(old) = self.armor[slot_idx].take() {
            self.backpack.push(old);
        }
        self.armor[slot_idx] = Some(item);
        Some(slot_idx)
    }

    /// Unequip armor from a slot back to backpack. Returns false if backpack is full.
    pub fn unequip_armor(&mut self, slot_idx: usize) -> bool {
        if slot_idx < 4 {
            if self.armor[slot_idx].is_some() && self.backpack.len() >= self.backpack_cap {
                return false;
            }
            if let Some(item) = self.armor[slot_idx].take() {
                self.backpack.push(item);
            }
        }
        true
    }

    /// Total defense from all equipped armor (accounts for broken pieces and class affinity).
    pub fn total_defense(&self, subclass: Option<Subclass>) -> u16 {
        self.armor
            .iter()
            .filter_map(|slot| slot.as_ref())
            .filter_map(|item| item.armor.as_ref())
            .map(|a| a.effective_defense(subclass).max(0) as u16)
            .sum()
    }
}

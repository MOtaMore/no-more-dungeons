/// NPC profession system.
///
/// Four professions that spawn in special rooms:
/// - **Blacksmith** (Anvil) — repairs all gear, upgrades Warrior weapons + Plate armor
///   along the metal sequence (Copper→Bronze→Iron→Steel).
/// - **Seamstress** (Loom) — repairs all gear, upgrades Ranged/Magic weapons and
///   Leather/Cloth armor along their material sequences; increases backpack capacity.
/// - **Merchant** (ShopCounter) — buys/sells items, prices scaled by CHA.
/// - **Hunter** (HunterPost) — offers bounty quests for bonus gold.

use serde::{Serialize, Deserialize};

use crate::engine::Color;
use crate::game::chargen::data::{Character, Talent};
use crate::game::entity::random_monster_for_floor;
use crate::game::i18n::{t, tf};
use crate::game::state::GameState;
use super::item::{Item, Material};

// ════════════════════════════════════════════════════
//  Profession
// ════════════════════════════════════════════════════

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NpcProfession {
    Blacksmith,
    Seamstress,
    Merchant,
    Hunter,
}

impl NpcProfession {
    pub fn name(&self) -> &'static str {
        match self {
            NpcProfession::Blacksmith => "Blacksmith",
            NpcProfession::Seamstress => "Seamstress",
            NpcProfession::Merchant => "Merchant",
            NpcProfession::Hunter => "Hunter",
        }
    }

    pub fn greeting(&self) -> &'static str {
        match self {
            NpcProfession::Blacksmith => "Need something forged? I work steel and plate.",
            NpcProfession::Seamstress => "Leather, cloth, bags… I can improve them all.",
            NpcProfession::Merchant => "Welcome! Browse my wares or sell me yours.",
            NpcProfession::Hunter => "Got a mark for you, if you've got the nerve.",
        }
    }

    pub fn glyph(&self) -> char {
        match self {
            NpcProfession::Blacksmith => '&',
            NpcProfession::Seamstress => '£',
            NpcProfession::Merchant => '€',
            NpcProfession::Hunter => '!',
        }
    }
}

// ══════════════════════════════════════════════════════
//  Material upgrade sequences
// ══════════════════════════════════════════════════════

/// Advance a material to the next tier in its group.
/// Returns `None` if already at T4.
fn next_material(m: Material) -> Option<Material> {
    match m {
        // Warrior (metals)
        Material::Copper  => Some(Material::Bronze),
        Material::Bronze  => Some(Material::Iron),
        Material::Iron    => Some(Material::Steel),
        Material::Steel   => None,
        // Archer weapons (wood)
        Material::Manzano => Some(Material::Roble),
        Material::Roble   => Some(Material::Pino),
        Material::Pino    => Some(Material::Abeto),
        Material::Abeto   => None,
        // Archer armor (leather)
        Material::CueroOveja => Some(Material::CueroCapra),
        Material::CueroCapra => Some(Material::CueroVaca),
        Material::CueroVaca  => Some(Material::CueroOso),
        Material::CueroOso   => None,
        // Mage weapons (paper/script)
        Material::PapelTrapos => Some(Material::Pergamino),
        Material::Pergamino   => Some(Material::Vitrela),
        Material::Vitrela     => Some(Material::Papiro),
        Material::Papiro      => None,
        // Mage armor (fabric)
        Material::Lana       => Some(Material::Lino),
        Material::Lino       => Some(Material::Seda),
        Material::Seda       => Some(Material::Terciopelo),
        Material::Terciopelo => None,
    }
}

/// Cost to upgrade `material` to the next tier.
///
/// Metal materials (Warrior weapons, Plate armor): 150g / 500g / 1500g
/// All other materials (wood, leather, fabric, paper): 50g / 120g / 280g
fn upgrade_cost(material: Material) -> Option<u32> {
    if next_material(material).is_none() {
        return None;
    }
    let tier = material.tier();
    let is_metal = matches!(material,
        Material::Copper | Material::Bronze | Material::Iron | Material::Steel
    );
    if is_metal {
        match tier {
            0 => Some(150),
            1 => Some(500),
            _ => Some(1500),
        }
    } else {
        match tier {
            0 => Some(50),
            1 => Some(120),
            _ => Some(280),
        }
    }
}

// ══════════════════════════════════════════════════════
//  Upgrade eligibility guards
// ══════════════════════════════════════════════════════

/// Whether the Blacksmith can upgrade a given item.
/// Blacksmith handles: ALL weapons + Plate armor.
pub fn blacksmith_can_upgrade(item: &Item) -> bool {
    if let Some(ref w) = item.weapon {
        next_material(w.material).is_some()
    } else if let Some(ref a) = item.armor {
        a.armor_class.upgradeable_by_blacksmith() && next_material(a.material).is_some()
    } else {
        false
    }
}

/// Whether the Seamstress can upgrade a given item.
/// Seamstress handles: Leather/Cloth armor only.
pub fn seamstress_can_upgrade(item: &Item) -> bool {
    if let Some(ref a) = item.armor {
        a.armor_class.upgradeable_by_seamstress() && next_material(a.material).is_some()
    } else {
        false
    }
}

/// Upgrade cost for the Blacksmith on a given item.
pub fn blacksmith_upgrade_cost(item: &Item) -> Option<u32> {
    if let Some(ref w) = item.weapon {
        upgrade_cost(w.material)
    } else if let Some(ref a) = item.armor {
        if a.armor_class.upgradeable_by_blacksmith() { upgrade_cost(a.material) } else { None }
    } else {
        None
    }
}

/// Upgrade cost for the Seamstress on a given item.
pub fn seamstress_upgrade_cost(item: &Item) -> Option<u32> {
    if let Some(ref a) = item.armor {
        if a.armor_class.upgradeable_by_seamstress() { upgrade_cost(a.material) } else { None }
    } else {
        None
    }
}

/// Apply a material upgrade to an item in place. Returns true on success.
pub fn apply_material_upgrade(item: &mut Item, is_blacksmith: bool) -> bool {
    if let Some(ref mut w) = item.weapon {
        // Only the Blacksmith handles weapons; the Seamstress handles armor only.
        if !is_blacksmith { return false; }
        if let Some(new_mat) = next_material(w.material) {
            w.material = new_mat;
            w.current_durability = w.max_durability();
            item.name = if w.status == super::item::Status::Common {
                format!("{} {}", new_mat.name(), w.weapon_type.base_name())
            } else {
                format!("{} {} ({})", new_mat.name(), w.weapon_type.base_name(), w.status.label())
            };
            return true;
        }
    }
    if let Some(ref mut a) = item.armor {
        let eligible = if is_blacksmith {
            a.armor_class.upgradeable_by_blacksmith()
        } else {
            a.armor_class.upgradeable_by_seamstress()
        };
        if !eligible { return false; }
        if let Some(new_mat) = next_material(a.material) {
            a.material = new_mat;
            a.current_durability = a.max_durability();
            let slot_name = a.slot.class_name(&a.armor_class);
            item.name = if a.status != super::item::Status::Common {
                format!("{} {} ({})", new_mat.name(), slot_name, a.status.label())
            } else {
                format!("{} {}", new_mat.name(), slot_name)
            };
            return true;
        }
    }
    false
}

// ══════════════════════════════════════════════════════
//  Repair helpers
// ══════════════════════════════════════════════════════

/// Repair cost: 30% of item price.
pub fn repair_cost(item: &Item) -> u32 {
    let base_price = if let Some(ref w) = item.weapon {
        w.price()
    } else if let Some(ref a) = item.armor {
        a.price()
    } else {
        return 0;
    };
    (base_price * 30 / 100).max(1)
}

/// Repair an item to full durability (mutates in place). Returns true if repaired.
pub fn repair_item(item: &mut Item) -> bool {
    if let Some(ref mut a) = item.armor {
        let max_dur = a.max_durability();
        if a.current_durability < max_dur {
            a.current_durability = max_dur;
            return true;
        }
    }
    if let Some(ref mut w) = item.weapon {
        let max_dur = w.max_durability();
        if w.current_durability < max_dur {
            w.current_durability = max_dur;
            return true;
        }
    }
    false
}

/// Cost for the Seamstress to increase backpack size by 5 slots.
pub const BACKPACK_UPGRADE_COST: u32 = 200;
/// Slots added per backpack upgrade.
pub const BACKPACK_UPGRADE_AMOUNT: usize = 5;

/// Compute total repair cost for all gear that needs it, without mutating anything.
pub fn repair_all_cost(inventory: &super::inventory::Inventory) -> u32 {
    let mut total = 0u32;
    for item in inventory.backpack.iter() {
        let needs = item.weapon.as_ref().map(|w| w.current_durability < w.max_durability())
            .or_else(|| item.armor.as_ref().map(|a| a.current_durability < a.max_durability()))
            .unwrap_or(false);
        if needs { total += repair_cost(item); }
    }
    for slot in inventory.armor.iter() {
        if let Some(item) = slot {
            let needs = item.weapon.as_ref().map(|w| w.current_durability < w.max_durability())
                .or_else(|| item.armor.as_ref().map(|a| a.current_durability < a.max_durability()))
                .unwrap_or(false);
            if needs { total += repair_cost(item); }
        }
    }
    total
}

/// Repair all gear in the inventory that needs it, spending from gold.
/// Returns (items_repaired, total_cost).
pub fn repair_all_gear(inventory: &mut super::inventory::Inventory, gold: &mut u32) -> (u32, u32) {
    let mut repaired = 0u32;
    let mut total_cost = 0u32;
    for item in inventory.backpack.iter_mut() {
        let cost = repair_cost(item);
        if cost > 0 && *gold >= total_cost + cost {
            if repair_item(item) {
                total_cost += cost;
                repaired += 1;
            }
        }
    }
    for slot in inventory.armor.iter_mut() {
        if let Some(item) = slot {
            let cost = repair_cost(item);
            if cost > 0 && *gold >= total_cost + cost {
                if repair_item(item) {
                    total_cost += cost;
                    repaired += 1;
                }
            }
        }
    }
    *gold -= total_cost;
    (repaired, total_cost)
}

// ══════════════════════════════════════════════════════
//  Shop action handling
// ══════════════════════════════════════════════════════

pub(crate) fn handle_shop_action(
    profession: NpcProfession,
    tab: u8,
    cursor: usize,
    gs: &mut GameState,
    character: &Character,
) {
    match profession {
        NpcProfession::Blacksmith => {
            if tab == 0 {
                if cursor == 0 {
                    let (repaired, total_cost) = repair_all_gear(&mut gs.inventory, &mut gs.gold);
                    if repaired > 0 {
                        gs.messages.push((tf("Repaired {count} items for {gold}g.", &[("count", &repaired.to_string()), ("gold", &total_cost.to_string())]), Color::Green));
                    } else {
                        gs.messages.push((t("Nothing to repair."), Color::Gray));
                    }
                } else {
                    let display_idx = cursor - 1;
                    let mut count = 0usize;
                    for (idx, item) in gs.inventory.backpack.iter().enumerate() {
                        if blacksmith_can_upgrade(item) {
                            if count == display_idx {
                                try_upgrade_item(gs, idx, true);
                                break;
                            }
                            count += 1;
                        }
                    }
                }
            }
        }
        NpcProfession::Seamstress => {
            if tab == 0 {
                if cursor == 0 {
                    let (repaired, total_cost) = repair_all_gear(&mut gs.inventory, &mut gs.gold);
                    if repaired > 0 {
                        gs.messages.push((tf("Repaired {count} items for {gold}g.", &[("count", &repaired.to_string()), ("gold", &total_cost.to_string())]), Color::Green));
                    } else {
                        gs.messages.push((t("Nothing to repair."), Color::Gray));
                    }
                } else if cursor == 1 {
                    if gs.gold >= BACKPACK_UPGRADE_COST {
                        gs.gold -= BACKPACK_UPGRADE_COST;
                        gs.inventory.upgrade_backpack(BACKPACK_UPGRADE_AMOUNT);
                        gs.messages.push((tf("Backpack expanded to {slots} slots! (-{gold}g)", &[("slots", &gs.inventory.backpack_cap.to_string()), ("gold", &BACKPACK_UPGRADE_COST.to_string())]), Color::Green));
                    } else {
                        gs.messages.push((tf("Need {gold}g for backpack upgrade.", &[("gold", &BACKPACK_UPGRADE_COST.to_string())]), Color::Red));
                    }
                } else {
                    let display_idx = cursor - 2;
                    let mut count = 0usize;
                    for (idx, item) in gs.inventory.backpack.iter().enumerate() {
                        if seamstress_can_upgrade(item) {
                            if count == display_idx {
                                try_upgrade_item(gs, idx, false);
                                break;
                            }
                            count += 1;
                        }
                    }
                }
            }
        }
        NpcProfession::Merchant => {
            let cha_bonus = character.stats.charisma.saturating_sub(4) as u32;
            if tab == 0 {
                if cursor == 0 {
                    let wpn = super::item::random_weapon(&mut gs.rng, gs.floor as i32);
                    let price = wpn.weapon.as_ref().map(|w| w.price()).unwrap_or(50);
                    let discounted = price.saturating_sub(cha_bonus * 3);
                    if gs.gold >= discounted {
                        gs.gold -= discounted;
                        let name = wpn.name.clone();
                        if gs.inventory.add(wpn) {
                            gs.messages.push((tf("Bought {item} for {gold}g.", &[("item", &name), ("gold", &discounted.to_string())]), Color::Green));
                        } else {
                            gs.messages.push((t("Inventory full!"), Color::Red));
                        }
                    } else {
                        gs.messages.push((tf("Need {gold}g.", &[("gold", &discounted.to_string())]), Color::Red));
                    }
                } else if cursor == 1 {
                    let arm = super::armor::random_armor(&mut gs.rng, gs.floor as i32);
                    let price = arm.armor.as_ref().map(|a| a.price()).unwrap_or(40);
                    let discounted = price.saturating_sub(cha_bonus * 3);
                    if gs.gold >= discounted {
                        gs.gold -= discounted;
                        let name = arm.name.clone();
                        if gs.inventory.add(arm) {
                            gs.messages.push((tf("Bought {item} for {gold}g.", &[("item", &name), ("gold", &discounted.to_string())]), Color::Green));
                        } else {
                            gs.messages.push((t("Inventory full!"), Color::Red));
                        }
                    } else {
                        gs.messages.push((tf("Need {gold}g.", &[("gold", &discounted.to_string())]), Color::Red));
                    }
                }
            } else {
                if cursor < gs.inventory.backpack.len() {
                    let item = gs.inventory.backpack.remove(cursor);
                    let base_price = item.weapon.as_ref().map(|w| w.price())
                        .or_else(|| item.armor.as_ref().map(|a| a.price()))
                        .unwrap_or(5);
                    let sell_price = (base_price / 3).max(1) + cha_bonus;
                    gs.gold += sell_price;
                    gs.messages.push((tf("Sold {item} for {gold}g.", &[("item", &item.name), ("gold", &sell_price.to_string())]), Color::Cyan));
                }
            }
        }
        NpcProfession::Hunter => {
            if gs.bounty_target.is_some() {
                gs.messages.push((t("Already have an active bounty!"), Color::DarkYellow));
            } else {
                let kind = random_monster_for_floor(gs.floor, &mut gs.rng);
                let count = gs.rng.range(2, 5) as u32;
                let mut reward = count * (10 + gs.floor * 3);
                let cha_bonus = character.stats.charisma.saturating_sub(2) as u32;
                reward += reward * cha_bonus * 5 / 100;
                if character.talent == Some(Talent::Materialist) {
                    reward = reward + reward / 4;
                }
                gs.bounty_target = Some(kind);
                gs.bounty_required = count;
                gs.bounty_kills = 0;
                gs.bounty_reward = reward;
                gs.messages.push((tf("Bounty: Kill {count} {monster} for {gold}g!", &[("count", &count.to_string()), ("monster", &t(kind.name())), ("gold", &reward.to_string())]), Color::DarkYellow));
            }
        }
    }
}

fn try_upgrade_item(gs: &mut GameState, idx: usize, is_blacksmith: bool) {
    let can_upgrade = if is_blacksmith {
        blacksmith_can_upgrade(&gs.inventory.backpack[idx])
    } else {
        seamstress_can_upgrade(&gs.inventory.backpack[idx])
    };
    if !can_upgrade {
        gs.messages.push((t("Cannot upgrade this item."), Color::Gray));
        return;
    }
    let cost = if is_blacksmith {
        blacksmith_upgrade_cost(&gs.inventory.backpack[idx])
    } else {
        seamstress_upgrade_cost(&gs.inventory.backpack[idx])
    };
    if let Some(cost) = cost {
        if gs.gold >= cost {
            gs.gold -= cost;
            apply_material_upgrade(&mut gs.inventory.backpack[idx], is_blacksmith);
            let name = gs.inventory.backpack[idx].name.clone();
            gs.messages.push((tf("Upgraded to {item}! (-{gold}g)", &[("item", &name), ("gold", &cost.to_string())]), Color::DarkYellow));
        } else {
            gs.messages.push((tf("Need {gold}g for upgrade.", &[("gold", &cost.to_string())]), Color::Red));
        }
    }
}

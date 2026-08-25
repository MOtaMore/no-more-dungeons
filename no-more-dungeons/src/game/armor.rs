/// Armor system for No More Dungeons.
///
/// Three armor classes corresponding to the three base classes:
/// - **Plate** (Warrior) — heavy, high DEF, STR bonus. Upgraded by Blacksmith.
/// - **Leather** (Archer) — balanced, DEX bonus. Upgraded by Seamstress.
/// - **Cloth** (Mage) — light, INT bonus. Upgraded by Seamstress.
///
/// Armor uses class-specific Materials (4 tiers per class) matching the
/// weapon material system. Tier enum is eliminated; quality is encoded
/// in the material itself.

use serde::{Serialize, Deserialize};
use crate::game::chargen::data::Subclass;
use crate::game::i18n::tf;
use super::item::{Material, Status};

// ════════════════════════════════════════════════════
//  Armor class
// ════════════════════════════════════════════════════

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArmorClass {
    Plate,    // Warriors (Knight, Barbarian, Assassin)
    Leather,  // Archers (Hunter, RoyalCrossbowman, Ranger)
    Cloth,    // Mages (Sorcerer, Warlock, Cleric)
}

impl ArmorClass {
    pub fn name(&self) -> &'static str {
        match self {
            ArmorClass::Plate   => "Plate",
            ArmorClass::Leather => "Leather",
            ArmorClass::Cloth   => "Cloth",
        }
    }

    /// Base defense value before multipliers.
    pub fn base_defense(&self) -> f32 {
        match self {
            ArmorClass::Plate   => 8.0,
            ArmorClass::Leather => 5.0,
            ArmorClass::Cloth   => 3.0,
        }
    }

    /// Weight class affects movement (higher = slower when injured).
    pub fn weight(&self) -> f32 {
        match self {
            ArmorClass::Plate   => 3.0,
            ArmorClass::Leather => 1.5,
            ArmorClass::Cloth   => 0.5,
        }
    }

    /// Stat bonus type: 0=STR, 1=DEX, 2=INT.
    pub fn bonus_stat(&self) -> usize {
        match self {
            ArmorClass::Plate   => 0, // STR
            ArmorClass::Leather => 1, // DEX
            ArmorClass::Cloth   => 2, // INT
        }
    }

    /// Bonus stat value (before material modifiers).
    pub fn base_stat_bonus(&self) -> i32 {
        match self {
            ArmorClass::Plate   => 1,
            ArmorClass::Leather => 1,
            ArmorClass::Cloth   => 2,
        }
    }

    /// Whether this armor class matches a subclass.
    pub fn matches_subclass(&self, sub: Subclass) -> bool {
        match self {
            ArmorClass::Plate => matches!(sub,
                Subclass::Knight | Subclass::Barbarian | Subclass::Assassin),
            ArmorClass::Leather => matches!(sub,
                Subclass::Hunter | Subclass::RoyalCrossbowman | Subclass::Ranger),
            ArmorClass::Cloth => matches!(sub,
                Subclass::Sorcerer | Subclass::Warlock | Subclass::Cleric),
        }
    }

    /// Whether the Blacksmith can upgrade this armor class.
    pub fn upgradeable_by_blacksmith(&self) -> bool {
        matches!(self, ArmorClass::Plate)
    }

    /// Whether the Seamstress can upgrade this armor class.
    pub fn upgradeable_by_seamstress(&self) -> bool {
        matches!(self, ArmorClass::Leather | ArmorClass::Cloth)
    }

    /// Display glyph.
    pub fn glyph(&self) -> char {
        match self {
            ArmorClass::Plate   => '[',
            ArmorClass::Leather => '(',
            ArmorClass::Cloth   => '{',
        }
    }
}

// ══════════════════════════════════════════════════════
//  Armor slot
// ══════════════════════════════════════════════════════

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArmorSlot {
    Head,
    Body,
    Legs,
    Feet,
}

impl ArmorSlot {
    pub const ALL: [ArmorSlot; 4] = [
        ArmorSlot::Head, ArmorSlot::Body, ArmorSlot::Legs, ArmorSlot::Feet,
    ];

    /// Generic English name (used internally / fallback).
    pub fn name(&self) -> &'static str {
        match self {
            ArmorSlot::Head => "Head",
            ArmorSlot::Body => "Body",
            ArmorSlot::Legs => "Legs",
            ArmorSlot::Feet => "Feet",
        }
    }

    /// Class-specific English slot name shown to the player.
    ///
    /// Plate:   Helmet / Breastplate / Greaves / Boots
    /// Leather: Hat / Jacket / Pants / Shoes
    /// Cloth:   Hood / Robe / Breeches / Sandals
    pub fn class_name(&self, armor_class: &ArmorClass) -> &'static str {
        match armor_class {
            ArmorClass::Plate => match self {
                ArmorSlot::Head => "Helmet",
                ArmorSlot::Body => "Breastplate",
                ArmorSlot::Legs => "Greaves",
                ArmorSlot::Feet => "Boots",
            },
            ArmorClass::Leather => match self {
                ArmorSlot::Head => "Hat",
                ArmorSlot::Body => "Jacket",
                ArmorSlot::Legs => "Pants",
                ArmorSlot::Feet => "Shoes",
            },
            ArmorClass::Cloth => match self {
                ArmorSlot::Head => "Hood",
                ArmorSlot::Body => "Robe",
                ArmorSlot::Legs => "Breeches",
                ArmorSlot::Feet => "Sandals",
            },
        }
    }

    /// Defense multiplier per slot (body is the main piece).
    pub fn defense_mult(&self) -> f32 {
        match self {
            ArmorSlot::Head => 0.6,
            ArmorSlot::Body => 1.0,
            ArmorSlot::Legs => 0.7,
            ArmorSlot::Feet => 0.4,
        }
    }
}

// ══════════════════════════════════════════════════════
//  Armor stats
// ══════════════════════════════════════════════════════

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ArmorStats {
    pub armor_class: ArmorClass,
    pub slot: ArmorSlot,
    pub material: Material,
    pub status: Status,
    /// Current durability (decreases when hit).
    pub current_durability: u16,
}

impl ArmorStats {
    /// Computed defense after all multipliers.
    pub fn defense(&self) -> u16 {
        let d = self.armor_class.base_defense()
            * self.slot.defense_mult()
            * self.material.damage_mult()
            * self.status.damage_mult();
        (d.round() as u16).max(1)
    }

    /// Max durability.
    pub fn max_durability(&self) -> u16 {
        let base = match self.armor_class {
            ArmorClass::Plate   => 50.0,
            ArmorClass::Leather => 30.0,
            ArmorClass::Cloth   => 18.0,
        };
        let d = base
            * self.slot.defense_mult()
            * self.material.durability_mult()
            * self.status.durability_mult();
        (d.round() as u16).max(1)
    }

    /// Gold price.
    pub fn price(&self) -> u32 {
        let base: f32 = match self.armor_class {
            ArmorClass::Plate   => 25.0,
            ArmorClass::Leather => 18.0,
            ArmorClass::Cloth   => 15.0,
        };
        let p = base
            * self.slot.defense_mult()
            * self.material.price_mult()
            * self.status.price_mult();
        (p.round() as u32).max(1)
    }

    /// Whether this armor is broken (0 durability).
    pub fn is_broken(&self) -> bool {
        self.current_durability == 0
    }

    /// Take durability damage (returns true if it just broke).
    pub fn take_wear(&mut self, amount: u16) -> bool {
        // Already broken: don't re-report "just broke" on every subsequent
        // hit (matches WeaponStats::take_wear's guard).
        if self.current_durability == 0 { return false; }
        if self.current_durability <= amount {
            self.current_durability = 0;
            true
        } else {
            self.current_durability -= amount;
            false
        }
    }

    /// Repair to full durability.
    pub fn repair(&mut self) {
        self.current_durability = self.max_durability();
    }

    /// Affinity multiplier: wearing matching armor gives a bonus.
    pub fn class_affinity(&self, subclass: Option<Subclass>) -> f32 {
        match subclass {
            Some(sub) if self.armor_class.matches_subclass(sub) => 1.2,
            Some(_) => 0.85,
            None => 1.0,
        }
    }

    /// Effective defense considering subclass affinity.
    pub fn effective_defense(&self, subclass: Option<Subclass>) -> i32 {
        if self.is_broken() { return 0; }
        let base = self.defense() as f32;
        (base * self.class_affinity(subclass)).round() as i32
    }
}

// ══════════════════════════════════════════════════════
//  Armor item (wraps into the Item system)
// ══════════════════════════════════════════════════════

use super::item::Item;

/// Build a named armor item using the class-specific Spanish slot name.
pub fn make_armor(
    armor_class: ArmorClass,
    slot: ArmorSlot,
    material: Material,
    status: Status,
) -> Item {
    let color = status.color();
    let slot_name = slot.class_name(&armor_class);
    let name = if status == Status::Common {
        format!("{} {}", material.name(), slot_name)
    } else {
        format!("{} {} ({})", material.name(), slot_name, status.label())
    };
    let description = tf(
        "{material} {slot} for a {class} class character.",
        &[("material", material.name()), ("slot", slot_name), ("class", armor_class.name())]
    );
    let stats = ArmorStats {
        armor_class,
        slot,
        material,
        status,
        current_durability: 0,
    };
    let max_dur = stats.max_durability();
    let mut stats = stats;
    stats.current_durability = max_dur;

    Item {
        name,
        description,
        glyph: armor_class.glyph(),
        color,
        weapon: None,
        armor: Some(stats),
        consumable: None,
    }
}

// ── Loot generation helpers ──

use super::rng::Rng;

/// Weighted material tier by floor, same thresholds as weapon loot.
fn floor_to_armor_material_tier(depth: i32, rng: &mut Rng) -> usize {
    let roll = rng.range(0, 99) as i32;
    match depth {
        d if d <= 2 => 0,
        3  => if roll < 30 { 1 } else { 0 },
        4  => if roll < 45 { 1 } else { 0 },
        5  => if roll < 70 { 1 } else { 0 },
        6 | 7 => if roll < 40 { 2 } else { 1 },
        8 | 9 => if roll < 75 { 2 } else { 1 },
        d if d <= 12 => if roll < 35 { 3 } else { 2 },
        _  => if roll < 80 { 3 } else { 2 },
    }
}

/// Pick the appropriate armor material for `class` at `tier` (0=T1..3=T4).
pub fn armor_material_for_class(class: ArmorClass, tier: usize) -> Material {
    match class {
        ArmorClass::Plate => match tier {
            0 => Material::Copper,
            1 => Material::Bronze,
            2 => Material::Iron,
            _ => Material::Steel,
        },
        ArmorClass::Leather => match tier {
            0 => Material::CueroOveja,
            1 => Material::CueroCapra,
            2 => Material::CueroVaca,
            _ => Material::CueroOso,
        },
        ArmorClass::Cloth => match tier {
            0 => Material::Lana,
            1 => Material::Lino,
            2 => Material::Seda,
            _ => Material::Terciopelo,
        },
    }
}

/// Generate a random armor piece for loot.
/// Uses class-specific materials and floor-weighted tier selection.
pub fn random_armor(rng: &mut Rng, depth: i32) -> Item {
    let armor_class = match rng.range(0, 2) {
        0 => ArmorClass::Plate,
        1 => ArmorClass::Leather,
        _ => ArmorClass::Cloth,
    };
    let slot = *rng.choose(&ArmorSlot::ALL);
    let tier = floor_to_armor_material_tier(depth, rng);
    let material = armor_material_for_class(armor_class, tier);
    let status = {
        let roll = rng.range(0, 99);
        if roll < 70 { Status::Common }
        else if roll < 90 { Status::Rare }
        else if roll < 98 { Status::Handcrafted }
        else { Status::Unique }
    };
    make_armor(armor_class, slot, material, status)
}

/// Item and weapon system for No More Dungeons.
///
/// Weapons are defined by 2 axes that modify their computed stats:
/// - **Material** — class-specific quality in 4 tiers (T1…T4); encodes
///   both the power bracket and the class affinity of the item.
/// - **Status** (Common / Rare / Handcrafted / Unique): rarity & quality.
///
/// Computed stats:
/// - **Price** — gold value.
/// - **Durability** — maximum uses before breaking.
/// - **Effective power** — modifier applied when a character wields the
///   weapon; depends on their subclass affinity with the weapon kind.

use serde::{Serialize, Deserialize};
use crate::engine::Color;
use crate::game::chargen::data::Subclass;
use super::armor::ArmorStats;
use super::potion::Consumable;

// ══════════════════════════════════════════════════════════════════
//  Enums
// ══════════════════════════════════════════════════════════════════

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Grip {
    OneHand,
    TwoHands,
}

impl Grip {
    pub fn label(&self) -> &'static str {
        match self {
            Grip::OneHand => "One Hand",
            Grip::TwoHands => "Two Hands",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum WeaponKind {
    Melee,
    Ranged,
    Magic,
}

/// 21 weapon archetypes — one or more per subclass (3 per non-mage subclass).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum WeaponType {
    // ── Knight ──
    Sword,
    Spear,
    Scimitar,
    // ── Barbarian ──
    WarHammer,
    DualAxe,
    Mace,
    // ── Assassin ──
    Dagger,
    Poniard,
    Estoc,
    // ── Hunter ──
    StealthBow,
    Bow,
    HuntingBow,
    // ── RoyalCrossbowman ──
    LightCrossbow,
    Crossbow,
    MechCrossbow,
    // ── Ranger ──
    RoyalBow,
    Longbow,
    HeavyBow,
    // ── Mages ──
    Wand,       // Sorcerer (Barita)
    MagicBook,  // Warlock
    Staff,      // Cleric
}

impl WeaponType {
    /// Weapon kind (melee / ranged / magic) for this type.
    pub fn kind(&self) -> WeaponKind {
        match self {
            WeaponType::Sword | WeaponType::Spear | WeaponType::Scimitar
            | WeaponType::WarHammer | WeaponType::DualAxe | WeaponType::Mace
            | WeaponType::Dagger | WeaponType::Poniard | WeaponType::Estoc
                => WeaponKind::Melee,

            WeaponType::StealthBow | WeaponType::Bow | WeaponType::HuntingBow
            | WeaponType::LightCrossbow | WeaponType::Crossbow | WeaponType::MechCrossbow
            | WeaponType::RoyalBow | WeaponType::Longbow | WeaponType::HeavyBow
                => WeaponKind::Ranged,

            WeaponType::Wand | WeaponType::MagicBook | WeaponType::Staff
                => WeaponKind::Magic,
        }
    }

    /// The subclass that specialises in this weapon type.
    pub fn specialist(&self) -> Subclass {
        match self {
            WeaponType::Sword | WeaponType::Spear | WeaponType::Scimitar
                => Subclass::Knight,
            WeaponType::WarHammer | WeaponType::DualAxe | WeaponType::Mace
                => Subclass::Barbarian,
            WeaponType::Dagger | WeaponType::Poniard | WeaponType::Estoc
                => Subclass::Assassin,
            WeaponType::StealthBow | WeaponType::Bow | WeaponType::HuntingBow
                => Subclass::Hunter,
            WeaponType::LightCrossbow | WeaponType::Crossbow | WeaponType::MechCrossbow
                => Subclass::RoyalCrossbowman,
            WeaponType::RoyalBow | WeaponType::Longbow | WeaponType::HeavyBow
                => Subclass::Ranger,
            WeaponType::Wand   => Subclass::Sorcerer,
            WeaponType::MagicBook => Subclass::Warlock,
            WeaponType::Staff  => Subclass::Cleric,
        }
    }

    /// Base display name (English).
    pub fn base_name(&self) -> &'static str {
        match self {
            WeaponType::Sword        => "Sword",
            WeaponType::Spear        => "Spear",
            WeaponType::Scimitar     => "Scimitar",
            WeaponType::WarHammer    => "War Hammer",
            WeaponType::DualAxe      => "Dual Axe",
            WeaponType::Mace         => "Mace",
            WeaponType::Dagger       => "Dagger",
            WeaponType::Poniard      => "Poniard",
            WeaponType::Estoc        => "Estoc",
            WeaponType::StealthBow   => "Stealth Bow",
            WeaponType::Bow          => "Bow",
            WeaponType::HuntingBow   => "Hunting Bow",
            WeaponType::LightCrossbow => "Light Crossbow",
            WeaponType::Crossbow     => "Crossbow",
            WeaponType::MechCrossbow => "Mech Crossbow",
            WeaponType::RoyalBow     => "Royal Bow",
            WeaponType::Longbow      => "Longbow",
            WeaponType::HeavyBow     => "Heavy Bow",
            WeaponType::Wand         => "Wand",
            WeaponType::MagicBook    => "Magic Book",
            WeaponType::Staff        => "Staff",
        }
    }
}

// ── Material ──

/// 20 class-specific materials in 4 tiers (T1–T4).
///
/// Warrior weapons + Plate armor  : Copper → Bronze → Iron → Steel
/// Archer weapons (wood)           : Manzano → Roble → Pino → Abeto
/// Archer armor (leather)          : CueroOveja → CueroCapra → CueroVaca → CueroOso
/// Mage weapons (paper/script)     : PapelTrapos → Pergamino → Vitrela → Papiro
/// Mage armor (fabric)             : Lana → Lino → Seda → Terciopelo
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Material {
    // Warrior (T1–T4)
    Copper,
    Bronze,
    Iron,
    Steel,
    // Archer weapons (T1–T4)
    Manzano,
    Roble,
    Pino,
    Abeto,
    // Archer armor (T1–T4)
    CueroOveja,
    CueroCapra,
    CueroVaca,
    CueroOso,
    // Mage weapons (T1–T4)
    PapelTrapos,
    Pergamino,
    Vitrela,
    Papiro,
    // Mage armor (T1–T4)
    Lana,
    Lino,
    Seda,
    Terciopelo,
}

impl Material {
    /// Implicit tier index (0=T1 … 3=T4) within this material's group.
    pub fn tier(&self) -> usize {
        match self {
            Material::Copper     | Material::Manzano  | Material::CueroOveja
            | Material::PapelTrapos | Material::Lana  => 0,

            Material::Bronze     | Material::Roble    | Material::CueroCapra
            | Material::Pergamino | Material::Lino    => 1,

            Material::Iron       | Material::Pino     | Material::CueroVaca
            | Material::Vitrela  | Material::Seda     => 2,

            Material::Steel      | Material::Abeto    | Material::CueroOso
            | Material::Papiro   | Material::Terciopelo => 3,
        }
    }

    /// Damage / defense multiplier: T1=1.0 … T4=2.7
    pub fn damage_mult(&self) -> f32 {
        match self.tier() {
            0 => 1.0,
            1 => 1.5,
            2 => 2.0,
            _ => 2.7,
        }
    }

    /// Durability multiplier: T1=1.0 … T4=3.2
    pub fn durability_mult(&self) -> f32 {
        match self.tier() {
            0 => 1.0,
            1 => 1.6,
            2 => 2.4,
            _ => 3.2,
        }
    }

    /// Price multiplier: T1=1.0 … T4=15.0
    pub fn price_mult(&self) -> f32 {
        match self.tier() {
            0 => 1.0,
            1 => 2.5,
            2 => 6.0,
            _ => 15.0,
        }
    }

    /// Spanish display name.
    pub fn name(&self) -> &'static str {
        match self {
            Material::Copper      => "Copper",
            Material::Bronze      => "Bronze",
            Material::Iron        => "Iron",
            Material::Steel       => "Steel",
            Material::Manzano     => "Apple Wood",
            Material::Roble       => "Oak",
            Material::Pino        => "Pine",
            Material::Abeto       => "Fir",
            Material::CueroOveja  => "Sheep Leather",
            Material::CueroCapra  => "Goat Leather",
            Material::CueroVaca   => "Cow Leather",
            Material::CueroOso    => "Bear Leather",
            Material::PapelTrapos => "Rag Paper",
            Material::Pergamino   => "Parchment",
            Material::Vitrela     => "Vellum",
            Material::Papiro      => "Papyrus",
            Material::Lana        => "Wool",
            Material::Lino        => "Linen",
            Material::Seda        => "Silk",
            Material::Terciopelo  => "Velvet",
        }
    }

    /// T3+ materials are repaired by smiths; T1-T2 are permanently destroyed.
    pub fn is_repairable(&self) -> bool {
        self.tier() >= 2
    }

    /// Warrior-group material (Melee weapons + Plate armor).
    pub fn is_warrior(&self) -> bool {
        matches!(self, Material::Copper | Material::Bronze | Material::Iron | Material::Steel)
    }

    /// Magical affinity — Mage weapon/armor materials.
    pub fn is_magical(&self) -> bool {
        matches!(self,
            Material::PapelTrapos | Material::Pergamino | Material::Vitrela | Material::Papiro
            | Material::Lana | Material::Lino | Material::Seda | Material::Terciopelo)
    }
}

// ── Status (rarity) ──

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Status {
    /// Mass-produced, nothing special.
    Common,
    /// Uncommon find with slight bonus.
    Rare,
    /// Expertly crafted by a skilled artisan.
    Handcrafted,
    /// One-of-a-kind legendary item.
    Unique,
}

impl Status {
    pub fn label(&self) -> &'static str {
        match self {
            Status::Common      => "Common",
            Status::Rare        => "Rare",
            Status::Handcrafted => "Handcrafted",
            Status::Unique      => "Unique",
        }
    }

    pub fn color(&self) -> Color {
        match self {
            Status::Common      => Color::Gray,
            Status::Rare        => Color::Cyan,
            Status::Handcrafted => Color::DarkYellow,
            Status::Unique      => Color::Magenta,
        }
    }

    pub fn damage_mult(&self) -> f32 {
        match self {
            Status::Common => 1.0, Status::Rare => 1.15,
            Status::Handcrafted => 1.25, Status::Unique => 1.5,
        }
    }

    pub fn durability_mult(&self) -> f32 {
        match self {
            Status::Common => 1.0, Status::Rare => 1.2,
            Status::Handcrafted => 1.6, Status::Unique => 2.0,
        }
    }

    pub fn price_mult(&self) -> f32 {
        match self {
            Status::Common => 1.0, Status::Rare => 2.0,
            Status::Handcrafted => 3.5, Status::Unique => 10.0,
        }
    }

    pub fn from_name(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "common"      => Some(Status::Common),
            "rare"        => Some(Status::Rare),
            "handcrafted" => Some(Status::Handcrafted),
            "unique"      => Some(Status::Unique),
            _ => None,
        }
    }
}

// ══════════════════════════════════════════════════════════════════
//  Item & WeaponStats
// ══════════════════════════════════════════════════════════════════

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Item {
    pub name: String,
    pub description: String,
    pub glyph: char,
    pub color: Color,
    pub weapon: Option<WeaponStats>,
    pub armor: Option<ArmorStats>,
    pub consumable: Option<Consumable>,
}

impl Item {
    /// Rebuild `name`/`color` from the current weapon/armor stats.
    ///
    /// `name` and `color` are computed once at construction (see `make_weapon`
    /// / `armor::make_armor`) and are not otherwise kept in sync with
    /// `status`/`material`. Call this after mutating either field on an
    /// already-equipped item (e.g. a Decay potion degrading its status), or
    /// the displayed name/color drifts from the stats it's actually granting.
    pub fn refresh_name(&mut self) {
        if let Some(ref ws) = self.weapon {
            self.color = ws.status.color();
            self.name = if ws.status == Status::Common {
                format!("{} {}", ws.material.name(), ws.weapon_type.base_name())
            } else {
                format!("{} {} ({})", ws.material.name(), ws.weapon_type.base_name(), ws.status.label())
            };
        } else if let Some(ref a) = self.armor {
            let slot_name = a.slot.class_name(&a.armor_class);
            self.color = a.status.color();
            self.name = if a.status == Status::Common {
                format!("{} {}", a.material.name(), slot_name)
            } else {
                format!("{} {} ({})", a.material.name(), slot_name, a.status.label())
            };
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct WeaponStats {
    pub kind: WeaponKind,
    pub weapon_type: WeaponType,
    pub grip: Grip,
    /// Base damage (before material/status multipliers).
    pub base_damage: u16,
    /// Maximum range in tiles (1 = melee only).
    pub range: u16,
    pub projectile_char: char,
    pub projectile_color: Color,
    /// Primary stat index that scales this weapon (0=STR…5=LCK).
    pub scaling_stat: usize,
    pub material: Material,
    pub status: Status,
    /// Current durability (decrements on each use; 0 = broken).
    pub current_durability: u16,
}

impl WeaponStats {
    // ── Computed stats ──

    /// Final damage after all multipliers.
    pub fn damage(&self) -> u16 {
        let d = self.base_damage as f32
            * self.material.damage_mult()
            * self.status.damage_mult();
        (d.round() as u16).max(1)
    }

    /// Maximum durability.
    pub fn durability(&self) -> u16 {
        let base = match self.kind {
            WeaponKind::Melee  => 80.0,
            WeaponKind::Ranged => 60.0,
            WeaponKind::Magic  => 50.0,
        };
        let d = base
            * self.material.durability_mult()
            * self.status.durability_mult();
        (d.round() as u16).max(1)
    }

    /// Gold price.
    pub fn price(&self) -> u32 {
        let base = match self.kind {
            WeaponKind::Melee  => 20.0,
            WeaponKind::Ranged => 30.0,
            WeaponKind::Magic  => 40.0,
        };
        let p = base
            * self.material.price_mult()
            * self.status.price_mult();
        (p.round() as u32).max(1)
    }

    pub fn grip_label(&self) -> &'static str {
        self.grip.label()
    }

    /// Returns `true` if the given subclass specialises in this exact weapon type.
    pub fn is_specialty(&self, subclass: Option<Subclass>) -> bool {
        let Some(sub) = subclass else { return false; };
        self.weapon_type.specialist() == sub
    }

    /// Any character can equip any weapon; affinity handles the balance penalty.
    pub fn can_equip(&self, _subclass: Option<Subclass>) -> bool {
        true
    }

    /// Effective power multiplier for a given subclass.
    pub fn class_affinity(&self, subclass: Option<Subclass>) -> f32 {
        let Some(sub) = subclass else { return 1.0; };

        let base = match sub {
            // ── Warriors ──
            Subclass::Knight => match self.kind {
                WeaponKind::Melee  => 1.15,
                WeaponKind::Ranged => 0.90,
                WeaponKind::Magic  => 0.75,
            },
            Subclass::Barbarian => match self.kind {
                WeaponKind::Melee  => 1.20,
                WeaponKind::Ranged => 0.85,
                WeaponKind::Magic  => 0.60,
            },
            Subclass::Assassin => match self.kind {
                WeaponKind::Melee => {
                    if self.grip == Grip::OneHand { 1.30 } else { 1.05 }
                }
                WeaponKind::Ranged => 1.10,
                WeaponKind::Magic  => 0.70,
            },
            // ── Archers ──
            Subclass::Hunter => match self.kind {
                WeaponKind::Ranged => 1.25,
                WeaponKind::Melee  => 0.85,
                WeaponKind::Magic  => 0.75,
            },
            Subclass::RoyalCrossbowman => match self.kind {
                WeaponKind::Ranged => 1.30,
                WeaponKind::Melee  => 0.80,
                WeaponKind::Magic  => 0.70,
            },
            Subclass::Ranger => match self.kind {
                WeaponKind::Ranged => 1.20,
                WeaponKind::Melee  => 1.00,
                WeaponKind::Magic  => 0.80,
            },
            // ── Mages ──
            Subclass::Sorcerer => match self.kind {
                WeaponKind::Magic  => 1.30,
                WeaponKind::Ranged => 0.70,
                WeaponKind::Melee  => 0.60,
            },
            Subclass::Warlock => match self.kind {
                WeaponKind::Magic  => 1.25,
                WeaponKind::Ranged => 0.75,
                WeaponKind::Melee  => 0.70,
            },
            Subclass::Cleric => match self.kind {
                WeaponKind::Magic => 1.35,
                WeaponKind::Melee | WeaponKind::Ranged => {
                    if self.material.is_magical() { 0.85 } else { 0.50 }
                }
            },
        };

        // Specialty bonus: +15% for the subclass's signature weapon.
        if self.is_specialty(Some(sub)) { base * 1.15 } else { base }
    }

    /// Effective damage considering subclass affinity + character stat.
    pub fn effective_damage(&self, stat_value: u8, subclass: Option<Subclass>) -> i32 {
        let base = self.damage() as f32;
        let stat_bonus = ((stat_value as f32 - 2.0) * 0.5).max(0.0);
        let affinity = self.class_affinity(subclass);
        ((base + stat_bonus) * affinity).round() as i32
    }

    pub fn is_broken(&self) -> bool {
        self.current_durability == 0
    }

    pub fn take_wear(&mut self, amount: u16) -> bool {
        if self.current_durability == 0 { return false; }
        self.current_durability = self.current_durability.saturating_sub(amount);
        self.current_durability == 0
    }

    pub fn max_durability(&self) -> u16 {
        self.durability()
    }

    pub fn repair(&mut self) {
        self.current_durability = self.max_durability();
    }
}

// ══════════════════════════════════════════════════════════════════
//  Weapon constructors
// ══════════════════════════════════════════════════════════════════

fn make_weapon(
    weapon_type: WeaponType,
    description: &str,
    glyph: char,
    grip: Grip,
    base_damage: u16,
    range: u16,
    projectile_char: char,
    projectile_color: Color,
    scaling_stat: usize,
    material: Material,
    status: Status,
) -> Item {
    let kind = weapon_type.kind();
    let color = status.color();
    let name = if status == Status::Common {
        format!("{} {}", material.name(), weapon_type.base_name())
    } else {
        format!("{} {} ({})", material.name(), weapon_type.base_name(), status.label())
    };
    Item {
        name,
        description: description.into(),
        glyph,
        color,
        weapon: Some({
            let mut ws = WeaponStats {
                kind, weapon_type, grip, base_damage, range,
                projectile_char, projectile_color,
                scaling_stat, material, status,
                current_durability: 0,
            };
            ws.current_durability = ws.durability();
            ws
        }),
        armor: None,
        consumable: None,
    }
}

// ── Knight ──
pub fn sword(material: Material, status: Status) -> Item {
    make_weapon(WeaponType::Sword,
        "Espada equilibrada. Fiable en combate cuerpo a cuerpo.",
        '/', Grip::OneHand, 3, 1, ' ', Color::White, 0, material, status)
}
pub fn spear(material: Material, status: Status) -> Item {
    make_weapon(WeaponType::Spear,
        "Lanza de alcance extendido. Ataca en línea hasta dos casillas.",
        '|', Grip::TwoHands, 3, 2, ' ', Color::White, 0, material, status)
}
pub fn scimitar(material: Material, status: Status) -> Item {
    make_weapon(WeaponType::Scimitar,
        "Cimitarra curvada. Ataques en arco sobre el área adyacente.",
        '/', Grip::OneHand, 3, 1, ' ', Color::White, 0, material, status)
}

// ── Barbarian ──
pub fn war_hammer(material: Material, status: Status) -> Item {
    make_weapon(WeaponType::WarHammer,
        "Martillo colosal. Barrido devastador sobre todos los enemigos adyacentes.",
        '!', Grip::TwoHands, 5, 1, ' ', Color::White, 0, material, status)
}
pub fn dual_axe(material: Material, status: Status) -> Item {
    make_weapon(WeaponType::DualAxe,
        "Hachas duales. Barrida furiosa que golpea en todas direcciones.",
        'Y', Grip::TwoHands, 4, 1, ' ', Color::White, 0, material, status)
}
pub fn mace(material: Material, status: Status) -> Item {
    make_weapon(WeaponType::Mace,
        "Maza contundente. Aplasta la armadura. Barrido al área adyacente.",
        '!', Grip::OneHand, 4, 1, ' ', Color::White, 0, material, status)
}

// ── Assassin ──
pub fn dagger(material: Material, status: Status) -> Item {
    make_weapon(WeaponType::Dagger,
        "Daga ágil. Un golpe seguro más dos intentos de ataque adicionales.",
        '-', Grip::OneHand, 2, 1, ' ', Color::White, 1, material, status)
}
pub fn poniard(material: Material, status: Status) -> Item {
    make_weapon(WeaponType::Poniard,
        "Puñal de precisión. Triple intento de golpe en el área adyacente.",
        '-', Grip::OneHand, 2, 1, ' ', Color::White, 1, material, status)
}
pub fn estoc(material: Material, status: Status) -> Item {
    make_weapon(WeaponType::Estoc,
        "Estoque fino. Penetra armaduras. Triple secuencia de golpes.",
        '/', Grip::OneHand, 3, 1, ' ', Color::White, 1, material, status)
}

// ── Hunter ──
pub fn stealth_bow(material: Material, status: Status) -> Item {
    make_weapon(WeaponType::StealthBow,
        "Arco furtivo. Puede disparar dos flechas por turno consumiendo más durabilidad.",
        ')', Grip::TwoHands, 3, 7, '*', Color::DarkYellow, 1, material, status)
}
pub fn bow(material: Material, status: Status) -> Item {
    make_weapon(WeaponType::Bow,
        "Arco estándar. Dos flechas por turno con mayor gasto de durabilidad.",
        ')', Grip::TwoHands, 3, 8, '*', Color::DarkYellow, 1, material, status)
}
pub fn hunting_bow(material: Material, status: Status) -> Item {
    make_weapon(WeaponType::HuntingBow,
        "Arco de caza. Ligero y preciso. Doble disparo disponible.",
        ')', Grip::TwoHands, 3, 9, '*', Color::DarkYellow, 1, material, status)
}

// ── Royal Crossbowman ──
pub fn light_crossbow(material: Material, status: Status) -> Item {
    make_weapon(WeaponType::LightCrossbow,
        "Ballesta ligera. Carga una flecha en 2 turnos; dispara hasta 3.",
        '}', Grip::TwoHands, 3, 6, '+', Color::Gray, 1, material, status)
}
pub fn crossbow(material: Material, status: Status) -> Item {
    make_weapon(WeaponType::Crossbow,
        "Ballesta estándar. Carga una flecha en 3 turnos; dispara hasta 3.",
        '}', Grip::TwoHands, 4, 7, '+', Color::Gray, 1, material, status)
}
pub fn mech_crossbow(material: Material, status: Status) -> Item {
    make_weapon(WeaponType::MechCrossbow,
        "Ballesta mecánica. Carga una flecha en 4 turnos; dispara hasta 3.",
        '}', Grip::TwoHands, 5, 8, '+', Color::Gray, 1, material, status)
}

// ── Ranger ──
pub fn royal_bow(material: Material, status: Status) -> Item {
    make_weapon(WeaponType::RoyalBow,
        "Arco Real. Gran alcance. Dispara una flecha por turno.",
        ')', Grip::TwoHands, 3, 10, '*', Color::Green, 1, material, status)
}
pub fn longbow(material: Material, status: Status) -> Item {
    make_weapon(WeaponType::Longbow,
        "Arco Largo. Alcance excepcional. Una flecha por turno.",
        ')', Grip::TwoHands, 3, 12, '*', Color::Green, 1, material, status)
}
pub fn heavy_bow(material: Material, status: Status) -> Item {
    make_weapon(WeaponType::HeavyBow,
        "Arco Pesado. Máximo alcance y daño. Una flecha por turno.",
        ')', Grip::TwoHands, 4, 14, '*', Color::Green, 1, material, status)
}

// ── Mages ──
pub fn wand(material: Material, status: Status) -> Item {
    make_weapon(WeaponType::Wand,
        "Barita mágica. Carga hasta 3 proyectiles (1-3 turnos) para un ataque múltiple.",
        '\\', Grip::OneHand, 2, 6, '*', Color::Blue, 2, material, status)
}
pub fn magic_book(material: Material, status: Status) -> Item {
    make_weapon(WeaponType::MagicBook,
        "Libro Mágico. Mayor alcance que otras armas mágicas.",
        '=', Grip::TwoHands, 4, 10, '~', Color::Magenta, 2, material, status)
}
pub fn staff(material: Material, status: Status) -> Item {
    make_weapon(WeaponType::Staff,
        "Báculo sagrado. Apunta hacia ti mismo para curar entre 2% y 15% de vida.",
        '|', Grip::TwoHands, 4, 9, 'o', Color::DarkMagenta, 2, material, status)
}

/// Showcase chest with one weapon per subclass using representative materials.
pub fn chest_weapons() -> Vec<Item> {
    vec![
        sword(Material::Iron, Status::Common),
        spear(Material::Bronze, Status::Rare),
        war_hammer(Material::Steel, Status::Handcrafted),
        dagger(Material::Copper, Status::Common),
        estoc(Material::Iron, Status::Rare),
        bow(Material::Manzano, Status::Common),
        stealth_bow(Material::Roble, Status::Rare),
        crossbow(Material::Pino, Status::Common),
        royal_bow(Material::Abeto, Status::Handcrafted),
        wand(Material::Roble, Status::Rare),
        magic_book(Material::PapelTrapos, Status::Common),
        staff(Material::Abeto, Status::Unique),
    ]
}

// ══════════════════════════════════════════════════════════════════
//  Loot generation
// ══════════════════════════════════════════════════════════════════

use super::rng::Rng;

/// Weighted material tier based on dungeon floor depth.
/// Returns 0 (T1) … 3 (T4).
fn floor_to_material_tier(depth: i32, rng: &mut Rng) -> usize {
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

/// Pick the appropriate material for a melee weapon at `tier` (0–3).
fn melee_material(tier: usize) -> Material {
    match tier {
        0 => Material::Copper,
        1 => Material::Bronze,
        2 => Material::Iron,
        _ => Material::Steel,
    }
}

/// Pick the appropriate material for a ranged weapon at `tier`.
fn ranged_material(tier: usize) -> Material {
    match tier {
        0 => Material::Manzano,
        1 => Material::Roble,
        2 => Material::Pino,
        _ => Material::Abeto,
    }
}

/// Pick the appropriate material for a magic weapon at `tier`.
fn magic_material(tier: usize) -> Material {
    match tier {
        0 => Material::PapelTrapos,
        1 => Material::Pergamino,
        2 => Material::Vitrela,
        _ => Material::Papiro,
    }
}

fn random_status(rng: &mut Rng) -> Status {
    let roll = rng.range(0, 99);
    if roll < 70 { Status::Common }
    else if roll < 90 { Status::Rare }
    else if roll < 98 { Status::Handcrafted }
    else { Status::Unique }
}

/// Generate a random weapon for loot, class-aware material selection by floor.
pub fn random_weapon(rng: &mut Rng, depth: i32) -> Item {
    let tier = floor_to_material_tier(depth, rng);
    let status = random_status(rng);

    // Pick weapon type (21 total, equal weight)
    match rng.range(0, 20) {
        0  => sword(melee_material(tier), status),
        1  => spear(melee_material(tier), status),
        2  => scimitar(melee_material(tier), status),
        3  => war_hammer(melee_material(tier), status),
        4  => dual_axe(melee_material(tier), status),
        5  => mace(melee_material(tier), status),
        6  => dagger(melee_material(tier), status),
        7  => poniard(melee_material(tier), status),
        8  => estoc(melee_material(tier), status),
        9  => stealth_bow(ranged_material(tier), status),
        10 => bow(ranged_material(tier), status),
        11 => hunting_bow(ranged_material(tier), status),
        12 => light_crossbow(ranged_material(tier), status),
        13 => crossbow(ranged_material(tier), status),
        14 => mech_crossbow(ranged_material(tier), status),
        15 => royal_bow(ranged_material(tier), status),
        16 => longbow(ranged_material(tier), status),
        17 => heavy_bow(ranged_material(tier), status),
        18 => wand(ranged_material(tier), status),
        19 => magic_book(magic_material(tier), status),
        _  => staff(ranged_material(tier), status),
    }
}

/// Create an Item wrapping a consumable.
pub fn consumable_item(consumable: Consumable, disguise: &super::potion::PotionDisguise) -> Item {
    let name = consumable.display_name(disguise);
    let glyph = consumable.glyph();
    let color = consumable.display_color(disguise);
    let description = match &consumable {
        Consumable::Potion(_) => "Una poción misteriosa.".to_string(),
        Consumable::Scroll(k) => format!("Pergamino con runas arcanas. {}", k.name()),
    };
    Item {
        name,
        description,
        glyph,
        color,
        weapon: None,
        armor: None,
        consumable: Some(consumable),
    }
}

use crate::game::constants::CURSED_DETECT_INT;
use crate::game::rng::Rng;
use crate::game::infra::i18n::Language;

// ══════════════════════════════════════════════════════
//  MATERIALES DE ARMADURA
// ══════════════════════════════════════════════════════

/// Material del equipo de armadura. Afecta peso, defensa y tipo de bonificación.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Material {
    Iron,    // Armadura pesada — más DEF, más peso
    Leather, // Ropa de cuero — equilibrio
    Cloth,   // Túnica mágica — ligera, bono INT
}

impl Material {
    pub fn name(self, lang: Language) -> &'static str {
        match (self, lang) {
            (Material::Iron, Language::Spanish)    => "Hierro",
            (Material::Iron, Language::English)    => "Iron",
            (Material::Iron, Language::Portuguese) => "Ferro",
            (Material::Iron, Language::German)     => "Eisen",
            (Material::Leather, Language::Spanish)    => "Cuero",
            (Material::Leather, Language::English)    => "Leather",
            (Material::Leather, Language::Portuguese) => "Couro",
            (Material::Leather, Language::German)     => "Leder",
            (Material::Cloth, Language::Spanish)    => "Tela",
            (Material::Cloth, Language::English)    => "Cloth",
            (Material::Cloth, Language::Portuguese) => "Tecido",
            (Material::Cloth, Language::German)     => "Stoff",
        }
    }

    /// Multiplicador de peso (1.0 = base).
    pub fn weight_mult(self) -> f32 {
        match self {
            Material::Iron => 1.5,
            Material::Leather => 1.0,
            Material::Cloth => 0.5,
        }
    }

    /// Multiplicador de defensa.
    pub fn def_mult(self) -> f32 {
        match self {
            Material::Iron => 1.3,
            Material::Leather => 1.0,
            Material::Cloth => 0.7,
        }
    }

    /// Bonus de INT que otorga (solo Tela).
    pub fn int_bonus(self) -> i32 {
        match self {
            Material::Cloth => 1,
            _ => 0,
        }
    }

    /// Bonus de DEX que otorga (Cuero es ágil).
    pub fn dex_bonus(self) -> i32 {
        match self {
            Material::Leather => 1,
            _ => 0,
        }
    }

    /// Durabilidad base por unidad.
    pub fn durability_base(self) -> i32 {
        match self {
            Material::Iron => 8,
            Material::Leather => 5,
            Material::Cloth => 3,
        }
    }
}

// ══════════════════════════════════════════════════════
//  MATERIALES DE ARMAS
// ══════════════════════════════════════════════════════

/// Material de arma. Va de Madera (peor) a Mitrilio (mejor).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponMaterial {
    Wood,
    Copper,
    Bronze,
    Iron,
    Silver,
    Gold,
    Mithril,
}

impl WeaponMaterial {
    pub fn name(self, lang: Language) -> &'static str {
        match (self, lang) {
            (WeaponMaterial::Wood, Language::Spanish)    => "Madera",
            (WeaponMaterial::Wood, Language::English)    => "Wood",
            (WeaponMaterial::Wood, Language::Portuguese) => "Madeira",
            (WeaponMaterial::Wood, Language::German)     => "Holz",
            (WeaponMaterial::Copper, Language::Spanish)    => "Cobre",
            (WeaponMaterial::Copper, Language::English)    => "Copper",
            (WeaponMaterial::Copper, Language::Portuguese) => "Cobre",
            (WeaponMaterial::Copper, Language::German)     => "Kupfer",
            (WeaponMaterial::Bronze, Language::Spanish)    => "Bronce",
            (WeaponMaterial::Bronze, Language::English)    => "Bronze",
            (WeaponMaterial::Bronze, Language::Portuguese) => "Bronze",
            (WeaponMaterial::Bronze, Language::German)     => "Bronze",
            (WeaponMaterial::Iron, Language::Spanish)    => "Hierro",
            (WeaponMaterial::Iron, Language::English)    => "Iron",
            (WeaponMaterial::Iron, Language::Portuguese) => "Ferro",
            (WeaponMaterial::Iron, Language::German)     => "Eisen",
            (WeaponMaterial::Silver, Language::Spanish)    => "Plata",
            (WeaponMaterial::Silver, Language::English)    => "Silver",
            (WeaponMaterial::Silver, Language::Portuguese) => "Prata",
            (WeaponMaterial::Silver, Language::German)     => "Silber",
            (WeaponMaterial::Gold, Language::Spanish)    => "Oro",
            (WeaponMaterial::Gold, Language::English)    => "Gold",
            (WeaponMaterial::Gold, Language::Portuguese) => "Ouro",
            (WeaponMaterial::Gold, Language::German)     => "Gold",
            (WeaponMaterial::Mithril, Language::Spanish)    => "Mitrilio",
            (WeaponMaterial::Mithril, Language::English)    => "Mithril",
            (WeaponMaterial::Mithril, Language::Portuguese) => "Mithril",
            (WeaponMaterial::Mithril, Language::German)     => "Mithril",
        }
    }

    /// Multiplicador de daño base del arma.
    pub fn atk_mult(self) -> f32 {
        match self {
            WeaponMaterial::Wood => 0.6,
            WeaponMaterial::Copper => 0.8,
            WeaponMaterial::Bronze => 1.0,
            WeaponMaterial::Iron => 1.2,
            WeaponMaterial::Silver => 1.3,
            WeaponMaterial::Gold => 1.4,
            WeaponMaterial::Mithril => 1.8,
        }
    }

    /// Multiplicador de defensa (para escudos).
    pub fn def_mult(self) -> f32 {
        match self {
            WeaponMaterial::Wood => 0.5,
            WeaponMaterial::Copper => 0.7,
            WeaponMaterial::Bronze => 1.0,
            WeaponMaterial::Iron => 1.2,
            WeaponMaterial::Silver => 1.1,
            WeaponMaterial::Gold => 1.0,
            WeaponMaterial::Mithril => 1.6,
        }
    }

    /// Multiplicador de peso.
    pub fn weight_mult(self) -> f32 {
        match self {
            WeaponMaterial::Wood => 0.6,
            WeaponMaterial::Copper => 0.9,
            WeaponMaterial::Bronze => 1.0,
            WeaponMaterial::Iron => 1.2,
            WeaponMaterial::Silver => 1.0,
            WeaponMaterial::Gold => 1.4,
            WeaponMaterial::Mithril => 0.7,
        }
    }

    /// Durabilidad base.
    pub fn durability_base(self) -> i32 {
        match self {
            WeaponMaterial::Wood => 4,
            WeaponMaterial::Copper => 6,
            WeaponMaterial::Bronze => 8,
            WeaponMaterial::Iron => 10,
            WeaponMaterial::Silver => 7,
            WeaponMaterial::Gold => 5,
            WeaponMaterial::Mithril => 15,
        }
    }

    /// Tier numérico (para rareza y valor).
    pub fn tier(self) -> i32 {
        match self {
            WeaponMaterial::Wood => 1,
            WeaponMaterial::Copper => 2,
            WeaponMaterial::Bronze => 3,
            WeaponMaterial::Iron => 4,
            WeaponMaterial::Silver => 5,
            WeaponMaterial::Gold => 6,
            WeaponMaterial::Mithril => 7,
        }
    }

    /// Selecciona un material según profundidad y suerte.
    pub fn for_depth(depth: i32, luck: i32, rng: &mut Rng) -> Self {
        let roll = rng.range(0, 99) + luck * 2 + depth * 5;
        if roll >= 110 { WeaponMaterial::Mithril }
        else if roll >= 95 { WeaponMaterial::Gold }
        else if roll >= 80 { WeaponMaterial::Silver }
        else if roll >= 60 { WeaponMaterial::Iron }
        else if roll >= 40 { WeaponMaterial::Bronze }
        else if roll >= 20 { WeaponMaterial::Copper }
        else { WeaponMaterial::Wood }
    }
}

// ══════════════════════════════════════════════════════
//  TIPO DE ARMA
// ══════════════════════════════════════════════════════

/// Tipos de arma disponibles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeaponKind {
    Dagger,
    Sword,
    Mace,
    MorningStar,
    Axe,
    Bow,
    Wand,
    Staff,
    Shield,
}

impl WeaponKind {
    pub const ALL: [WeaponKind; 9] = [
        WeaponKind::Dagger,
        WeaponKind::Sword,
        WeaponKind::Mace,
        WeaponKind::MorningStar,
        WeaponKind::Axe,
        WeaponKind::Bow,
        WeaponKind::Wand,
        WeaponKind::Staff,
        WeaponKind::Shield,
    ];

    /// Devuelve true si el arma es de tipo a distancia (arco, varita, bastón).
    pub fn is_ranged(self) -> bool {
        matches!(self, WeaponKind::Bow | WeaponKind::Wand | WeaponKind::Staff)
    }

    pub fn name(self, lang: Language) -> &'static str {
        match (self, lang) {
            (WeaponKind::Dagger, Language::Spanish)    => "Daga",
            (WeaponKind::Dagger, Language::English)    => "Dagger",
            (WeaponKind::Dagger, Language::Portuguese) => "Adaga",
            (WeaponKind::Dagger, Language::German)     => "Dolch",
            (WeaponKind::Sword, Language::Spanish)    => "Espada",
            (WeaponKind::Sword, Language::English)    => "Sword",
            (WeaponKind::Sword, Language::Portuguese) => "Espada",
            (WeaponKind::Sword, Language::German)     => "Schwert",
            (WeaponKind::Mace, Language::Spanish)    => "Maza",
            (WeaponKind::Mace, Language::English)    => "Mace",
            (WeaponKind::Mace, Language::Portuguese) => "Maça",
            (WeaponKind::Mace, Language::German)     => "Keule",
            (WeaponKind::MorningStar, Language::Spanish)    => "Estrella del Alba",
            (WeaponKind::MorningStar, Language::English)    => "Morning Star",
            (WeaponKind::MorningStar, Language::Portuguese) => "Estrela da Manhã",
            (WeaponKind::MorningStar, Language::German)     => "Morgenstern",
            (WeaponKind::Axe, Language::Spanish)    => "Hacha",
            (WeaponKind::Axe, Language::English)    => "Axe",
            (WeaponKind::Axe, Language::Portuguese) => "Machado",
            (WeaponKind::Axe, Language::German)     => "Axt",
            (WeaponKind::Bow, Language::Spanish)    => "Arco",
            (WeaponKind::Bow, Language::English)    => "Bow",
            (WeaponKind::Bow, Language::Portuguese) => "Arco",
            (WeaponKind::Bow, Language::German)     => "Bogen",
            (WeaponKind::Wand, Language::Spanish)    => "Varita",
            (WeaponKind::Wand, Language::English)    => "Wand",
            (WeaponKind::Wand, Language::Portuguese) => "Varinha",
            (WeaponKind::Wand, Language::German)     => "Zauberstab",
            (WeaponKind::Staff, Language::Spanish)    => "Báculo",
            (WeaponKind::Staff, Language::English)    => "Staff",
            (WeaponKind::Staff, Language::Portuguese) => "Cajado",
            (WeaponKind::Staff, Language::German)     => "Stab",
            (WeaponKind::Shield, Language::Spanish)    => "Escudo",
            (WeaponKind::Shield, Language::English)    => "Shield",
            (WeaponKind::Shield, Language::Portuguese) => "Escudo",
            (WeaponKind::Shield, Language::German)     => "Schild",
        }
    }

    /// Daño base del arma (antes de material).
    pub fn base_damage(self) -> i32 {
        match self {
            WeaponKind::Dagger => 3,
            WeaponKind::Sword => 5,
            WeaponKind::Mace => 6,
            WeaponKind::MorningStar => 8,
            WeaponKind::Axe => 6,
            WeaponKind::Bow => 5,
            WeaponKind::Wand => 3,
            WeaponKind::Staff => 4,
            WeaponKind::Shield => 1,
        }
    }

    /// Peso base del arma (antes de material).
    pub fn base_weight(self) -> f32 {
        match self {
            WeaponKind::Dagger => 0.5,
            WeaponKind::Sword => 2.5,
            WeaponKind::Mace => 3.0,
            WeaponKind::MorningStar => 4.5,
            WeaponKind::Axe => 3.5,
            WeaponKind::Bow => 1.5,
            WeaponKind::Wand => 0.4,
            WeaponKind::Staff => 1.8,
            WeaponKind::Shield => 3.0,
        }
    }

    /// Tamaño en inventario.
    pub fn base_size(self) -> i32 {
        match self {
            WeaponKind::Dagger => 1,
            WeaponKind::Sword => 2,
            WeaponKind::Mace => 2,
            WeaponKind::MorningStar => 3,
            WeaponKind::Axe => 3,
            WeaponKind::Bow => 3,
            WeaponKind::Wand => 1,
            WeaponKind::Staff => 2,
            WeaponKind::Shield => 3,
        }
    }

    /// Manos requeridas por defecto.
    pub fn default_handedness(self) -> Handedness {
        match self {
            WeaponKind::Dagger => Handedness::OneHanded,
            WeaponKind::Sword => Handedness::OneHanded,
            WeaponKind::Mace => Handedness::OneHanded,
            WeaponKind::MorningStar => Handedness::TwoHanded,
            WeaponKind::Axe => Handedness::OneHanded,
            WeaponKind::Bow => Handedness::TwoHanded,
            WeaponKind::Wand => Handedness::OneHanded,
            WeaponKind::Staff => Handedness::TwoHanded,
            WeaponKind::Shield => Handedness::OneHanded,
        }
    }

    /// Slot de equipo al que va por defecto.
    pub fn default_slot(self) -> EquipSlot {
        match self {
            WeaponKind::Shield => EquipSlot::OffHand,
            _ => EquipSlot::MainHand,
        }
    }

    /// Bonificación de DES que otorga el arma.
    pub fn dex_bonus(self) -> i32 {
        match self {
            WeaponKind::Dagger => 2,
            WeaponKind::Bow => 1,
            _ => 0,
        }
    }

    /// Bonificación de INT que otorga el arma.
    pub fn int_bonus(self) -> i32 {
        match self {
            WeaponKind::Wand => 2,
            WeaponKind::Staff => 3,
            _ => 0,
        }
    }

    /// Bonificación de FUE que otorga el arma.
    pub fn str_bonus(self) -> i32 {
        match self {
            WeaponKind::Mace => 1,
            WeaponKind::MorningStar => 1,
            WeaponKind::Axe => 1,
            _ => 0,
        }
    }

    /// Defensa base (solo para escudos).
    pub fn base_defense(self) -> i32 {
        match self {
            WeaponKind::Shield => 3,
            _ => 0,
        }
    }

    /// ¿Puede ser también a dos manos? (variante más fuerte)
    pub fn can_be_two_handed(self) -> bool {
        matches!(self, WeaponKind::Sword | WeaponKind::Axe)
    }
}

// ══════════════════════════════════════════════════════
//  EMPUÑADURA (UNA/DOS MANOS)
// ══════════════════════════════════════════════════════

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Handedness {
    OneHanded,
    TwoHanded,
}

// ══════════════════════════════════════════════════════
//  SLOT DE EQUIPO
// ══════════════════════════════════════════════════════

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EquipSlot {
    Head,
    Body,
    MainHand,
    OffHand,
    Legs,
    Feet,
}

impl EquipSlot {
    pub fn name(self, lang: Language) -> &'static str {
        match (self, lang) {
            (EquipSlot::Head, Language::Spanish)    => "Cabeza",
            (EquipSlot::Head, Language::English)    => "Head",
            (EquipSlot::Head, Language::Portuguese) => "Cabeça",
            (EquipSlot::Head, Language::German)     => "Kopf",
            (EquipSlot::Body, Language::Spanish)    => "Cuerpo",
            (EquipSlot::Body, Language::English)    => "Body",
            (EquipSlot::Body, Language::Portuguese) => "Corpo",
            (EquipSlot::Body, Language::German)     => "Körper",
            (EquipSlot::MainHand, Language::Spanish)    => "Mano Princ.",
            (EquipSlot::MainHand, Language::English)    => "Main Hand",
            (EquipSlot::MainHand, Language::Portuguese) => "Mão Princ.",
            (EquipSlot::MainHand, Language::German)     => "Haupthand",
            (EquipSlot::OffHand, Language::Spanish)    => "Mano Sec.",
            (EquipSlot::OffHand, Language::English)    => "Off Hand",
            (EquipSlot::OffHand, Language::Portuguese) => "Mão Sec.",
            (EquipSlot::OffHand, Language::German)     => "Nebenhand",
            (EquipSlot::Legs, Language::Spanish)    => "Piernas",
            (EquipSlot::Legs, Language::English)    => "Legs",
            (EquipSlot::Legs, Language::Portuguese) => "Pernas",
            (EquipSlot::Legs, Language::German)     => "Beine",
            (EquipSlot::Feet, Language::Spanish)    => "Pies",
            (EquipSlot::Feet, Language::English)    => "Feet",
            (EquipSlot::Feet, Language::Portuguese) => "Pés",
            (EquipSlot::Feet, Language::German)     => "Füße",
        }
    }

    pub const ALL: [EquipSlot; 6] = [
        EquipSlot::Head,
        EquipSlot::Body,
        EquipSlot::MainHand,
        EquipSlot::OffHand,
        EquipSlot::Legs,
        EquipSlot::Feet,
    ];

}

// ══════════════════════════════════════════════════════
//  ITEM
// ══════════════════════════════════════════════════════

/// Un item del juego.
#[derive(Debug, Clone)]
pub struct Item {
    pub kind: ItemKind,
    pub name: String,
    pub description: String,
    pub weight: f32,   // En unidades de peso (kg-ish).
    pub size: i32,     // Espacio que ocupa en inventario (1-4).
    pub cursed: bool,  // Item maldito: descripción oculta sin INT.
    pub value: i32,    // Valor en oro.
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ItemKind {
    Equipment(EquipmentData),
    Potion(PotionKind),
    Scroll(ScrollKind),
}

/// Datos de una pieza de equipamiento (armadura o arma).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EquipmentData {
    pub slot: EquipSlot,
    pub material: Material,
    pub defense: i32,
    pub attack_bonus: i32,
    pub str_bonus: i32,
    pub dex_bonus: i32,
    pub int_bonus: i32,
    pub lck_bonus: i32,
    pub durability: i32,
    pub max_durability: i32,
    // ── Campos de arma (None si es armadura pura) ──
    pub weapon_kind: Option<WeaponKind>,
    pub weapon_material: Option<WeaponMaterial>,
    pub handedness: Handedness,
    pub base_damage: i32,
    /// Nivel de encantamiento acumulado (cada Scroll de Enchant suma 1).
    pub enchant_level: i32,
}

impl EquipmentData {
    /// Aplica un encantamiento: +2 durabilidad max, restaurar, +1 nivel, +1 stat principal.
    pub fn apply_enchant(&mut self) {
        self.max_durability += 2;
        self.durability = self.max_durability;
        self.enchant_level += 1;
        if self.weapon_kind.is_some() && self.defense == 0 {
            self.base_damage += 1;
            self.attack_bonus += 1;
        } else {
            self.defense += 1;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PotionKind {
    Healing,
    Strength,
    Speed,
    Luck,
    Poison,
    Weakness,
    Blindness,
    Decay,
}

impl PotionKind {
    pub const ALL: [PotionKind; 8] = [
        PotionKind::Healing,
        PotionKind::Strength,
        PotionKind::Speed,
        PotionKind::Luck,
        PotionKind::Poison,
        PotionKind::Weakness,
        PotionKind::Blindness,
        PotionKind::Decay,
    ];

    pub const COUNT: usize = 8;

    pub fn index(self) -> usize {
        match self {
            PotionKind::Healing => 0,
            PotionKind::Strength => 1,
            PotionKind::Speed => 2,
            PotionKind::Luck => 3,
            PotionKind::Poison => 4,
            PotionKind::Weakness => 5,
            PotionKind::Blindness => 6,
            PotionKind::Decay => 7,
        }
    }

    pub fn from_index(i: usize) -> Self {
        Self::ALL[i.min(Self::COUNT - 1)]
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollKind {
    Identify,
    Fireball,
    Teleport,
    MagicMap,
    Lightning,
    Enchant,
}

impl Item {
    /// Valor efectivo de venta: para equipamiento, escala con la durabilidad.
    pub fn sell_value(&self) -> i32 {
        match &self.kind {
            ItemKind::Equipment(eq) if eq.max_durability > 0 => {
                let ratio = eq.durability as f64 / eq.max_durability as f64;
                (self.value as f64 * ratio).floor() as i32
            }
            _ => self.value,
        }
    }

    // ── Generadores de equipo ──

    pub fn helmet(material: Material, cursed: bool) -> Self {
        let base_def = 1;
        let def = (base_def as f32 * material.def_mult()) as i32;
        let weight = 1.5 * material.weight_mult();
        let dur = material.durability_base() * 3;
        let mat_name = material.name(Language::Spanish);
        let name = match material {
            Material::Iron => format!("Yelmo de {}", mat_name),
            Material::Leather => format!("Capucha de {}", mat_name),
            Material::Cloth => format!("Sombrero de {}", mat_name),
        };
        let curse_text = if cursed { " [Maldito]" } else { "" };
        Self {
            description: format!("DEF +{}, {} {:.1}kg{}", def, mat_name, weight, curse_text),
            kind: ItemKind::Equipment(EquipmentData {
                slot: EquipSlot::Head,
                material,
                defense: def,
                attack_bonus: 0,
                str_bonus: 0,
                dex_bonus: material.dex_bonus(),
                int_bonus: material.int_bonus(),
                lck_bonus: 0,
                durability: dur,
                max_durability: dur,
                weapon_kind: None,
                weapon_material: None,
                handedness: Handedness::OneHanded,
                base_damage: 0,
                enchant_level: 0,
            }),
            name,
            weight,
            size: 2,
            cursed,
            value: (def + 1) * 5,
        }
    }

    pub fn armor(material: Material, cursed: bool) -> Self {
        let base_def = 2;
        let def = (base_def as f32 * material.def_mult()) as i32;
        let weight = 5.0 * material.weight_mult();
        let dur = material.durability_base() * 5;
        let mat_name = material.name(Language::Spanish);
        let name = match material {
            Material::Iron => format!("Armadura de {}", mat_name),
            Material::Leather => format!("Chaleco de {}", mat_name),
            Material::Cloth => format!("Túnica de {}", mat_name),
        };
        let curse_text = if cursed { " [Maldito]" } else { "" };
        Self {
            description: format!("DEF +{}, {} {:.1}kg{}", def, mat_name, weight, curse_text),
            kind: ItemKind::Equipment(EquipmentData {
                slot: EquipSlot::Body,
                material,
                defense: def,
                attack_bonus: 0,
                str_bonus: 0,
                dex_bonus: material.dex_bonus(),
                int_bonus: material.int_bonus(),
                lck_bonus: 0,
                durability: dur,
                max_durability: dur,
                weapon_kind: None,
                weapon_material: None,
                handedness: Handedness::OneHanded,
                base_damage: 0,
                enchant_level: 0,
            }),
            name,
            weight,
            size: 4,
            cursed,
            value: (def + 2) * 8,
        }
    }

    /// Genera un arma a partir de tipo, material y empuñadura.
    pub fn weapon(kind: WeaponKind, wmat: WeaponMaterial, handedness: Handedness, cursed: bool) -> Self {
        let two_handed = handedness == Handedness::TwoHanded;
        // Daño: tipo base × material mult. A dos manos +40%.
        let base_dmg = kind.base_damage() as f32 * wmat.atk_mult();
        let damage = if two_handed { (base_dmg * 1.4) as i32 } else { base_dmg as i32 }.max(1);

        // Defensa (escudos).
        let defense = if kind == WeaponKind::Shield {
            (kind.base_defense() as f32 * wmat.def_mult()) as i32
        } else {
            0
        };

        let weight = kind.base_weight() * wmat.weight_mult()
            * if two_handed { 1.3 } else { 1.0 };
        let dur = wmat.durability_base() * 3;
        let size = kind.base_size();
        let slot = kind.default_slot();

        let kind_name = kind.name(Language::Spanish);
        let mat_name = wmat.name(Language::Spanish);
        let handed_tag = if two_handed { " (2M)" } else { "" };
        let name = format!("{} de {}{}", kind_name, mat_name, handed_tag);

        let curse_text = if cursed { " [Maldito]" } else { "" };
        let desc = if kind == WeaponKind::Shield {
            format!("DEF +{}, {} {:.1}kg{}", defense, mat_name, weight, curse_text)
        } else {
            format!("DMG {}, {} {:.1}kg{}{}", damage, mat_name, weight, handed_tag, curse_text)
        };

        let value = (damage + defense + wmat.tier()) * 5;

        Self {
            description: desc,
            kind: ItemKind::Equipment(EquipmentData {
                slot,
                material: Material::Iron, // inerte para armas; el material real es weapon_material
                defense,
                attack_bonus: if kind != WeaponKind::Shield { damage } else { 0 },
                str_bonus: kind.str_bonus(),
                dex_bonus: kind.dex_bonus(),
                int_bonus: kind.int_bonus(),
                lck_bonus: 0,
                durability: dur,
                max_durability: dur,
                weapon_kind: Some(kind),
                weapon_material: Some(wmat),
                handedness,
                base_damage: damage,
                enchant_level: 0,
            }),
            name,
            weight,
            size,
            cursed,
            value,
        }
    }

    pub fn pants(material: Material, cursed: bool) -> Self {
        let base_def = 1;
        let def = (base_def as f32 * material.def_mult()) as i32;
        let weight = 2.5 * material.weight_mult();
        let dur = material.durability_base() * 4;
        let mat_name = material.name(Language::Spanish);
        let name = match material {
            Material::Iron => format!("Grebas de {}", mat_name),
            Material::Leather => format!("Pantalón de {}", mat_name),
            Material::Cloth => format!("Faldón de {}", mat_name),
        };
        let curse_text = if cursed { " [Maldito]" } else { "" };
        Self {
            description: format!("DEF +{}, {} {:.1}kg{}", def, mat_name, weight, curse_text),
            kind: ItemKind::Equipment(EquipmentData {
                slot: EquipSlot::Legs,
                material,
                defense: def,
                attack_bonus: 0,
                str_bonus: 0,
                dex_bonus: material.dex_bonus(),
                int_bonus: material.int_bonus(),
                lck_bonus: 0,
                durability: dur,
                max_durability: dur,
                weapon_kind: None,
                weapon_material: None,
                handedness: Handedness::OneHanded,
                base_damage: 0,
                enchant_level: 0,
            }),
            name,
            weight,
            size: 3,
            cursed,
            value: (def + 1) * 6,
        }
    }

    pub fn boots(material: Material, cursed: bool) -> Self {
        let base_def = 1;
        let def = (base_def as f32 * material.def_mult()) as i32;
        let weight = 1.2 * material.weight_mult();
        let dur = material.durability_base() * 3;
        let mat_name = material.name(Language::Spanish);
        let name = match material {
            Material::Iron => format!("Botas de {}", mat_name),
            Material::Leather => format!("Botas de {}", mat_name),
            Material::Cloth => format!("Sandalias de {}", mat_name),
        };
        let curse_text = if cursed { " [Maldito]" } else { "" };
        Self {
            description: format!("DEF +{}, {} {:.1}kg{}", def, mat_name, weight, curse_text),
            kind: ItemKind::Equipment(EquipmentData {
                slot: EquipSlot::Feet,
                material,
                defense: def,
                attack_bonus: 0,
                str_bonus: 0,
                dex_bonus: material.dex_bonus(),
                int_bonus: material.int_bonus(),
                lck_bonus: 0,
                durability: dur,
                max_durability: dur,
                weapon_kind: None,
                weapon_material: None,
                handedness: Handedness::OneHanded,
                base_damage: 0,
                enchant_level: 0,
            }),
            name,
            weight,
            size: 2,
            cursed,
            value: (def + 1) * 4,
        }
    }

    // ── Consumibles ──

    /// Genera una poción genérica a partir de su tipo.
    /// El nombre y descripción se usan como placeholder; el sistema de disfraz
    /// puede reemplazar el nombre visible.
    pub fn potion(kind: PotionKind) -> Self {
        let (name, desc, value) = match kind {
            PotionKind::Healing   => ("Poción de Curación",   "Restaura 15 HP.",                       10),
            PotionKind::Strength  => ("Poción de Fuerza",     "Aumenta FUE permanentemente en +1.",    25),
            PotionKind::Speed     => ("Poción de Velocidad",  "Aumenta DES permanentemente en +1.",    25),
            PotionKind::Luck      => ("Poción de Suerte",     "Aumenta SUE permanentemente en +1.",    25),
            PotionKind::Poison    => ("Poción de Veneno",     "¡Tóxica! Pierdes 15 HP.",               5),
            PotionKind::Weakness  => ("Poción de Debilidad",  "FUE -1 permanentemente.",               5),
            PotionKind::Blindness => ("Poción de Ceguera",    "INT -2 permanentemente.",               5),
            PotionKind::Decay     => ("Poción de Deterioro",  "DES -1 permanentemente.",               5),
        };
        Self {
            kind: ItemKind::Potion(kind),
            name: name.to_string(),
            description: desc.to_string(),
            weight: 0.3,
            size: 1,
            cursed: false,
            value,
        }
    }

    /// Genera un pergamino a partir de su tipo.
    pub fn scroll(kind: ScrollKind) -> Self {
        let (name, desc, value) = match kind {
            ScrollKind::Identify  => ("Pergamino de Identificar",   "Identifica un objeto seleccionado.",           15),
            ScrollKind::Fireball  => ("Pergamino de Bola de Fuego", "Lanza una bola de fuego (daño = INT×3).",      30),
            ScrollKind::Teleport  => ("Pergamino de Teletransporte","Te teletransporta a una zona aleatoria.",      20),
            ScrollKind::MagicMap  => ("Pergamino de Mapa Mágico",   "Revela todo el mapa del piso actual.",         25),
            ScrollKind::Lightning => ("Pergamino de Rayo",          "Lanza un rayo al enemigo más fuerte visible.", 30),
            ScrollKind::Enchant   => ("Pergamino de Encantamiento", "Repara y mejora un equipo aleatorio.",         35),
        };
        Self {
            kind: ItemKind::Scroll(kind),
            name: name.to_string(),
            description: desc.to_string(),
            weight: 0.1,
            size: 1,
            cursed: false,
            value,
        }
    }

    /// ¿Es equipamiento?
    pub fn equipment_data(&self) -> Option<&EquipmentData> {
        match &self.kind {
            ItemKind::Equipment(data) => Some(data),
            _ => None,
        }
    }

    /// Nombre localizado del item (sin marcador de maldición).
    pub fn display_name(&self, lang: Language) -> String {
        match &self.kind {
            ItemKind::Equipment(data) => {
                let ench = if data.enchant_level > 0 {
                    format!(" +{}", data.enchant_level)
                } else {
                    String::new()
                };
                if let Some(wk) = data.weapon_kind {
                    // Arma o escudo.
                    let wmat = data.weapon_material.unwrap_or(WeaponMaterial::Iron);
                    let handed = if data.handedness == Handedness::TwoHanded {
                        match lang {
                            Language::Spanish | Language::Portuguese => " (2M)",
                            _ => " (2H)",
                        }
                    } else {
                        ""
                    };
                    match lang {
                        Language::Spanish    => format!("{} de {}{}{}", wk.name(lang), wmat.name(lang), handed, ench),
                        Language::English    => format!("{} {}{}{}", wmat.name(lang), wk.name(lang), handed, ench),
                        Language::Portuguese => format!("{} de {}{}{}", wk.name(lang), wmat.name(lang), handed, ench),
                        Language::German     => format!("{}{} aus {}{}", wk.name(lang), handed, wmat.name(lang), ench),
                    }
                } else {
                    // Armadura.
                    let base = armor_piece_name(data.slot, data.material, lang);
                    format!("{}{}", base, ench)
                }
            }
            ItemKind::Potion(pk) => potion_name(*pk, lang),
            ItemKind::Scroll(sk) => scroll_name(*sk, lang),
        }
    }

    /// Descripción localizada del item.
    pub fn display_desc(&self, lang: Language) -> String {
        match &self.kind {
            ItemKind::Equipment(data) => {
                let cursed_tag = if self.cursed { cursed_suffix(lang) } else { "" };
                if let Some(_wk) = data.weapon_kind {
                    let wmat = data.weapon_material.unwrap_or(WeaponMaterial::Iron);
                    let mat_name = wmat.name(lang);
                    let handed = if data.handedness == Handedness::TwoHanded {
                        match lang {
                            Language::Spanish | Language::Portuguese => " (2M)",
                            _ => " (2H)",
                        }
                    } else {
                        ""
                    };
                    if data.defense > 0 && data.attack_bonus == 0 {
                        // Shield.
                        format!("DEF +{}, {} {:.1}kg{}", data.defense, mat_name, self.weight, cursed_tag)
                    } else {
                        format!("DMG {}, {} {:.1}kg{}{}", data.base_damage, mat_name, self.weight, handed, cursed_tag)
                    }
                } else {
                    let mat_name = data.material.name(lang);
                    format!("DEF +{}, {} {:.1}kg{}", data.defense, mat_name, self.weight, cursed_tag)
                }
            }
            ItemKind::Potion(_) => self.description.clone(),
            ItemKind::Scroll(sk) => scroll_desc(*sk, lang),
        }
    }

    /// Nombre visible localizado con indicador de maldición.
    pub fn localized_visible_name(&self, player_int: i32, lang: Language) -> String {
        let base = self.display_name(lang);
        if self.cursed && player_int < CURSED_DETECT_INT {
            format!("{}?", base)
        } else if self.cursed {
            format!("{} {}", base, cursed_suffix(lang))
        } else {
            base
        }
    }

    /// Descripción visible localizada (oculta detalles si maldito).
    pub fn localized_visible_desc(&self, player_int: i32, lang: Language) -> String {
        if self.cursed && player_int < CURSED_DETECT_INT {
            "???".to_string()
        } else {
            self.display_desc(lang)
        }
    }

}

/// Nombre localizado de una pieza de armadura según slot, material e idioma.
fn armor_piece_name(slot: EquipSlot, mat: Material, lang: Language) -> String {
    let mat_name = mat.name(lang);
    match (slot, mat, lang) {
        // Helmet
        (EquipSlot::Head, Material::Iron, Language::Spanish)      => format!("Yelmo de {}", mat_name),
        (EquipSlot::Head, Material::Leather, Language::Spanish)   => format!("Capucha de {}", mat_name),
        (EquipSlot::Head, Material::Cloth, Language::Spanish)     => format!("Sombrero de {}", mat_name),
        (EquipSlot::Head, Material::Iron, Language::English)      => format!("{} Helm", mat_name),
        (EquipSlot::Head, Material::Leather, Language::English)   => format!("{} Hood", mat_name),
        (EquipSlot::Head, Material::Cloth, Language::English)     => format!("{} Hat", mat_name),
        (EquipSlot::Head, Material::Iron, Language::Portuguese)   => format!("Elmo de {}", mat_name),
        (EquipSlot::Head, Material::Leather, Language::Portuguese)=> format!("Capuz de {}", mat_name),
        (EquipSlot::Head, Material::Cloth, Language::Portuguese)  => format!("Chapéu de {}", mat_name),
        (EquipSlot::Head, Material::Iron, Language::German)       => format!("{}-Helm", mat_name),
        (EquipSlot::Head, Material::Leather, Language::German)    => format!("{}-Kapuze", mat_name),
        (EquipSlot::Head, Material::Cloth, Language::German)      => format!("{}-Hut", mat_name),
        // Body
        (EquipSlot::Body, Material::Iron, Language::Spanish)      => format!("Armadura de {}", mat_name),
        (EquipSlot::Body, Material::Leather, Language::Spanish)   => format!("Chaleco de {}", mat_name),
        (EquipSlot::Body, Material::Cloth, Language::Spanish)     => format!("Túnica de {}", mat_name),
        (EquipSlot::Body, Material::Iron, Language::English)      => format!("{} Armor", mat_name),
        (EquipSlot::Body, Material::Leather, Language::English)   => format!("{} Vest", mat_name),
        (EquipSlot::Body, Material::Cloth, Language::English)     => format!("{} Robe", mat_name),
        (EquipSlot::Body, Material::Iron, Language::Portuguese)   => format!("Armadura de {}", mat_name),
        (EquipSlot::Body, Material::Leather, Language::Portuguese)=> format!("Colete de {}", mat_name),
        (EquipSlot::Body, Material::Cloth, Language::Portuguese)  => format!("Túnica de {}", mat_name),
        (EquipSlot::Body, Material::Iron, Language::German)       => format!("{}-Rüstung", mat_name),
        (EquipSlot::Body, Material::Leather, Language::German)    => format!("{}-Weste", mat_name),
        (EquipSlot::Body, Material::Cloth, Language::German)      => format!("{}-Robe", mat_name),
        // Legs
        (EquipSlot::Legs, Material::Iron, Language::Spanish)      => format!("Grebas de {}", mat_name),
        (EquipSlot::Legs, Material::Leather, Language::Spanish)   => format!("Pantalón de {}", mat_name),
        (EquipSlot::Legs, Material::Cloth, Language::Spanish)     => format!("Faldón de {}", mat_name),
        (EquipSlot::Legs, Material::Iron, Language::English)      => format!("{} Greaves", mat_name),
        (EquipSlot::Legs, Material::Leather, Language::English)   => format!("{} Pants", mat_name),
        (EquipSlot::Legs, Material::Cloth, Language::English)     => format!("{} Skirt", mat_name),
        (EquipSlot::Legs, Material::Iron, Language::Portuguese)   => format!("Grevas de {}", mat_name),
        (EquipSlot::Legs, Material::Leather, Language::Portuguese)=> format!("Calça de {}", mat_name),
        (EquipSlot::Legs, Material::Cloth, Language::Portuguese)  => format!("Saia de {}", mat_name),
        (EquipSlot::Legs, Material::Iron, Language::German)       => format!("{}-Beinschienen", mat_name),
        (EquipSlot::Legs, Material::Leather, Language::German)    => format!("{}-Hose", mat_name),
        (EquipSlot::Legs, Material::Cloth, Language::German)      => format!("{}-Rock", mat_name),
        // Feet
        (EquipSlot::Feet, Material::Iron, Language::Spanish)      => format!("Botas de {}", mat_name),
        (EquipSlot::Feet, Material::Leather, Language::Spanish)   => format!("Botas de {}", mat_name),
        (EquipSlot::Feet, Material::Cloth, Language::Spanish)     => format!("Sandalias de {}", mat_name),
        (EquipSlot::Feet, Material::Iron, Language::English)      => format!("{} Boots", mat_name),
        (EquipSlot::Feet, Material::Leather, Language::English)   => format!("{} Boots", mat_name),
        (EquipSlot::Feet, Material::Cloth, Language::English)     => format!("{} Sandals", mat_name),
        (EquipSlot::Feet, Material::Iron, Language::Portuguese)   => format!("Botas de {}", mat_name),
        (EquipSlot::Feet, Material::Leather, Language::Portuguese)=> format!("Botas de {}", mat_name),
        (EquipSlot::Feet, Material::Cloth, Language::Portuguese)  => format!("Sandálias de {}", mat_name),
        (EquipSlot::Feet, Material::Iron, Language::German)       => format!("{}-Stiefel", mat_name),
        (EquipSlot::Feet, Material::Leather, Language::German)    => format!("{}-Stiefel", mat_name),
        (EquipSlot::Feet, Material::Cloth, Language::German)      => format!("{}-Sandalen", mat_name),
        // Fallback (MainHand/OffHand shouldn't appear as armor)
        _ => format!("{} ({})", mat_name, slot.name(lang)),
    }
}

/// Sufijo de maldición localizado.
fn cursed_suffix(lang: Language) -> &'static str {
    match lang {
        Language::Spanish    => "[Maldito]",
        Language::English    => "[Cursed]",
        Language::Portuguese => "[Amaldiçoado]",
        Language::German     => "[Verflucht]",
    }
}

/// Nombre localizado de un pergamino.
fn potion_name(kind: PotionKind, lang: Language) -> String {
    match (kind, lang) {
        (PotionKind::Healing,   Language::Spanish)    => "Poción de Curación".into(),
        (PotionKind::Healing,   Language::English)    => "Potion of Healing".into(),
        (PotionKind::Healing,   Language::Portuguese) => "Poção de Cura".into(),
        (PotionKind::Healing,   Language::German)     => "Heiltrank".into(),
        (PotionKind::Strength,  Language::Spanish)    => "Poción de Fuerza".into(),
        (PotionKind::Strength,  Language::English)    => "Potion of Strength".into(),
        (PotionKind::Strength,  Language::Portuguese) => "Poção de Força".into(),
        (PotionKind::Strength,  Language::German)     => "Stärketrank".into(),
        (PotionKind::Speed,     Language::Spanish)    => "Poción de Velocidad".into(),
        (PotionKind::Speed,     Language::English)    => "Potion of Speed".into(),
        (PotionKind::Speed,     Language::Portuguese) => "Poção de Velocidade".into(),
        (PotionKind::Speed,     Language::German)     => "Geschwindigkeitstrank".into(),
        (PotionKind::Luck,      Language::Spanish)    => "Poción de Suerte".into(),
        (PotionKind::Luck,      Language::English)    => "Potion of Luck".into(),
        (PotionKind::Luck,      Language::Portuguese) => "Poção de Sorte".into(),
        (PotionKind::Luck,      Language::German)     => "Glückstrank".into(),
        (PotionKind::Poison,    Language::Spanish)    => "Poción de Veneno".into(),
        (PotionKind::Poison,    Language::English)    => "Potion of Poison".into(),
        (PotionKind::Poison,    Language::Portuguese) => "Poção de Veneno".into(),
        (PotionKind::Poison,    Language::German)     => "Gifttrank".into(),
        (PotionKind::Weakness,  Language::Spanish)    => "Poción de Debilidad".into(),
        (PotionKind::Weakness,  Language::English)    => "Potion of Weakness".into(),
        (PotionKind::Weakness,  Language::Portuguese) => "Poção de Fraqueza".into(),
        (PotionKind::Weakness,  Language::German)     => "Schwächetrank".into(),
        (PotionKind::Blindness, Language::Spanish)    => "Poción de Ceguera".into(),
        (PotionKind::Blindness, Language::English)    => "Potion of Blindness".into(),
        (PotionKind::Blindness, Language::Portuguese) => "Poção de Cegueira".into(),
        (PotionKind::Blindness, Language::German)     => "Blindheitstrank".into(),
        (PotionKind::Decay,     Language::Spanish)    => "Poción de Deterioro".into(),
        (PotionKind::Decay,     Language::English)    => "Potion of Decay".into(),
        (PotionKind::Decay,     Language::Portuguese) => "Poção de Deterioração".into(),
        (PotionKind::Decay,     Language::German)     => "Verfalltrank".into(),
    }
}

fn scroll_name(kind: ScrollKind, lang: Language) -> String {
    match (kind, lang) {
        (ScrollKind::Identify,  Language::Spanish)    => "Pergamino de Identificar".into(),
        (ScrollKind::Identify,  Language::English)    => "Scroll of Identify".into(),
        (ScrollKind::Identify,  Language::Portuguese) => "Pergaminho de Identificar".into(),
        (ScrollKind::Identify,  Language::German)     => "Schriftrolle: Identifizieren".into(),
        (ScrollKind::Fireball,  Language::Spanish)    => "Pergamino de Bola de Fuego".into(),
        (ScrollKind::Fireball,  Language::English)    => "Scroll of Fireball".into(),
        (ScrollKind::Fireball,  Language::Portuguese) => "Pergaminho de Bola de Fogo".into(),
        (ScrollKind::Fireball,  Language::German)     => "Schriftrolle: Feuerball".into(),
        (ScrollKind::Teleport,  Language::Spanish)    => "Pergamino de Teletransporte".into(),
        (ScrollKind::Teleport,  Language::English)    => "Scroll of Teleport".into(),
        (ScrollKind::Teleport,  Language::Portuguese) => "Pergaminho de Teletransporte".into(),
        (ScrollKind::Teleport,  Language::German)     => "Schriftrolle: Teleport".into(),
        (ScrollKind::MagicMap,  Language::Spanish)    => "Pergamino de Mapa Mágico".into(),
        (ScrollKind::MagicMap,  Language::English)    => "Scroll of Magic Map".into(),
        (ScrollKind::MagicMap,  Language::Portuguese) => "Pergaminho de Mapa Mágico".into(),
        (ScrollKind::MagicMap,  Language::German)     => "Schriftrolle: Magiekarte".into(),
        (ScrollKind::Lightning, Language::Spanish)    => "Pergamino de Rayo".into(),
        (ScrollKind::Lightning, Language::English)    => "Scroll of Lightning".into(),
        (ScrollKind::Lightning, Language::Portuguese) => "Pergaminho de Relâmpago".into(),
        (ScrollKind::Lightning, Language::German)     => "Schriftrolle: Blitz".into(),
        (ScrollKind::Enchant,   Language::Spanish)    => "Pergamino de Encantamiento".into(),
        (ScrollKind::Enchant,   Language::English)    => "Scroll of Enchantment".into(),
        (ScrollKind::Enchant,   Language::Portuguese) => "Pergaminho de Encantamento".into(),
        (ScrollKind::Enchant,   Language::German)     => "Schriftrolle: Verzauberung".into(),
    }
}

/// Descripción localizada de un pergamino.
fn scroll_desc(kind: ScrollKind, lang: Language) -> String {
    match (kind, lang) {
        (ScrollKind::Identify,  Language::Spanish)    => "Identifica un objeto seleccionado.".into(),
        (ScrollKind::Identify,  Language::English)    => "Identifies a selected item.".into(),
        (ScrollKind::Identify,  Language::Portuguese) => "Identifica um objeto selecionado.".into(),
        (ScrollKind::Identify,  Language::German)     => "Identifiziert einen Gegenstand.".into(),
        (ScrollKind::Fireball,  Language::Spanish)    => "Lanza una bola de fuego (daño = INT×3).".into(),
        (ScrollKind::Fireball,  Language::English)    => "Hurls a fireball (damage = INT×3).".into(),
        (ScrollKind::Fireball,  Language::Portuguese) => "Lança uma bola de fogo (dano = INT×3).".into(),
        (ScrollKind::Fireball,  Language::German)     => "Schleudert einen Feuerball (Schaden = INT×3).".into(),
        (ScrollKind::Teleport,  Language::Spanish)    => "Te teletransporta a una zona aleatoria.".into(),
        (ScrollKind::Teleport,  Language::English)    => "Teleports you to a random area.".into(),
        (ScrollKind::Teleport,  Language::Portuguese) => "Teletransporta para uma área aleatória.".into(),
        (ScrollKind::Teleport,  Language::German)     => "Teleportiert dich an einen zufälligen Ort.".into(),
        (ScrollKind::MagicMap,  Language::Spanish)    => "Revela todo el mapa del piso actual.".into(),
        (ScrollKind::MagicMap,  Language::English)    => "Reveals the entire map of the current floor.".into(),
        (ScrollKind::MagicMap,  Language::Portuguese) => "Revela o mapa inteiro do andar atual.".into(),
        (ScrollKind::MagicMap,  Language::German)     => "Enthüllt die gesamte Karte der Etage.".into(),
        (ScrollKind::Lightning, Language::Spanish)    => "Lanza un rayo al enemigo más fuerte visible.".into(),
        (ScrollKind::Lightning, Language::English)    => "Strikes the strongest visible enemy with lightning.".into(),
        (ScrollKind::Lightning, Language::Portuguese) => "Lança um raio no inimigo mais forte visível.".into(),
        (ScrollKind::Lightning, Language::German)     => "Trifft den stärksten sichtbaren Feind mit Blitz.".into(),
        (ScrollKind::Enchant,   Language::Spanish)    => "Repara y mejora un equipo aleatorio.".into(),
        (ScrollKind::Enchant,   Language::English)    => "Repairs and improves a random piece of equipment.".into(),
        (ScrollKind::Enchant,   Language::Portuguese) => "Repara e melhora um equipamento aleatório.".into(),
        (ScrollKind::Enchant,   Language::German)     => "Repariert und verbessert eine zufällige Ausrüstung.".into(),
    }
}

// ══════════════════════════════════════════════════════
//  COFRE
// ══════════════════════════════════════════════════════

/// Un cofre en el mundo con items dentro.
#[derive(Debug, Clone)]
pub struct Chest {
    pub x: i32,
    pub y: i32,
    pub items: Vec<Item>,
    pub opened: bool,
}

impl Chest {
    pub fn new(x: i32, y: i32, items: Vec<Item>) -> Self {
        Self {
            x,
            y,
            items,
            opened: false,
        }
    }
}

// ══════════════════════════════════════════════════════
//  GENERACIÓN DE LOOT
// ══════════════════════════════════════════════════════

/// Genera los items de un cofre basado en profundidad y suerte del jugador.
pub fn generate_chest_loot(depth: i32, luck: i32, rng: &mut Rng) -> Vec<Item> {
    let mut items = Vec::new();

    // Más suerte → más items (1-3 base, +1 si luck >= 5, +1 si luck >= 8).
    let mut num_items = rng.range(1, 3);
    if luck >= 5 { num_items += 1; }
    if luck >= 8 { num_items += 1; }

    for _ in 0..num_items {
        // Mayor profundidad → más probabilidad de maldición.
        let curse_chance = (depth * 5 - luck * 2).max(0).min(40);
        let cursed = rng.range(0, 99) < curse_chance;

        // Tipo de item: 30% armadura, 30% arma, 20% poción, 20% pergamino.
        let item_roll = rng.range(0, 99);
        let item = if item_roll < 30 {
            // Armadura.
            let luck_roll = rng.range(0, 99) + luck * 3;
            let material = if luck_roll > 60 {
                let mat_roll = rng.range(0, 2);
                match mat_roll {
                    0 => Material::Iron,
                    1 => Material::Leather,
                    _ => Material::Cloth,
                }
            } else if luck_roll > 50 {
                let mat_roll = rng.range(0, 1);
                match mat_roll {
                    0 => Material::Leather,
                    _ => Material::Cloth,
                }
            } else {
                Material::Leather
            };
            let slot_roll = rng.range(0, 3);
            match slot_roll {
                0 => Item::helmet(material, cursed),
                1 => Item::armor(material, cursed),
                2 => Item::pants(material, cursed),
                _ => Item::boots(material, cursed),
            }
        } else if item_roll < 60 {
            // Arma.
            let wmat = WeaponMaterial::for_depth(depth, luck, rng);
            let kind_roll = rng.range(0, 8);
            let kind = WeaponKind::ALL[kind_roll as usize];
            // Determinar empuñadura.
            let handedness = if kind.can_be_two_handed() && rng.range(0, 1) == 1 {
                Handedness::TwoHanded
            } else {
                kind.default_handedness()
            };
            Item::weapon(kind, wmat, handedness, cursed)
        } else if item_roll < 80 {
            // Pociones: positivas más comunes, adversas en profundidades mayores.
            let pot_roll = rng.range(0, 99);
            let adverse_chance = (depth * 8).min(50); // hasta 50% adversas en pisos profundos
            if pot_roll < (100 - adverse_chance) {
                // Poción positiva.
                match rng.range(0, 3) {
                    0 => Item::potion(PotionKind::Healing),
                    1 => Item::potion(PotionKind::Strength),
                    2 => Item::potion(PotionKind::Speed),
                    _ => Item::potion(PotionKind::Luck),
                }
            } else {
                // Poción adversa.
                match rng.range(0, 3) {
                    0 => Item::potion(PotionKind::Poison),
                    1 => Item::potion(PotionKind::Weakness),
                    2 => Item::potion(PotionKind::Blindness),
                    _ => Item::potion(PotionKind::Decay),
                }
            }
        } else {
            // Pergaminos.
            match rng.range(0, 5) {
                0 => Item::scroll(ScrollKind::Identify),
                1 => Item::scroll(ScrollKind::Fireball),
                2 => Item::scroll(ScrollKind::Teleport),
                3 => Item::scroll(ScrollKind::MagicMap),
                4 => Item::scroll(ScrollKind::Lightning),
                _ => Item::scroll(ScrollKind::Enchant),
            }
        };

        items.push(item);
    }

    items
}

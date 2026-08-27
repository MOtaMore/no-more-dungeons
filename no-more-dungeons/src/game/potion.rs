/// Potion and scroll system with color-disguise mechanic.
///
/// Potions are randomised per run: each PotionKind gets a random color name
/// until the player identifies it (via Identify scroll or trial-and-error).

use serde::{Serialize, Deserialize};
use crate::engine::Color;
use crate::game::i18n::{t, tf};
use super::rng::Rng;

// ════════════════════════════════════════════════════
//  Potion kinds
// ════════════════════════════════════════════════════

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PotionKind {
    Healing,       // Restores HP
    Strength,      // +1 STR for N turns
    Speed,         // +1 DEX for N turns
    Luck,          // +1 LCK for N turns
    Poison,        // Deals damage over time
    Weakness,      // -1 STR for N turns
    Blindness,     // Reduces FOV for N turns
    Decay,         // Damages a random equipment piece
    Invisibility,  // Grants Lesser Noise (stealth) for 5 turns
}

impl PotionKind {
    pub const ALL: [PotionKind; 9] = [
        PotionKind::Healing, PotionKind::Strength, PotionKind::Speed,
        PotionKind::Luck, PotionKind::Poison, PotionKind::Weakness,
        PotionKind::Blindness, PotionKind::Decay, PotionKind::Invisibility,
    ];

    pub fn is_positive(&self) -> bool {
        matches!(self, PotionKind::Healing | PotionKind::Strength
                     | PotionKind::Speed | PotionKind::Luck
                     | PotionKind::Invisibility)
    }

    /// Revealed name (shown after identification).
    pub fn name(&self) -> &'static str {
        match self {
            PotionKind::Healing      => "Potion of Healing",
            PotionKind::Strength     => "Potion of Strength",
            PotionKind::Speed        => "Potion of Speed",
            PotionKind::Luck         => "Potion of Luck",
            PotionKind::Poison       => "Potion of Poison",
            PotionKind::Weakness     => "Potion of Weakness",
            PotionKind::Blindness    => "Potion of Blindness",
            PotionKind::Decay        => "Potion of Decay",
            PotionKind::Invisibility => "Potion of Invisibility",
        }
    }

    /// Glyph displayed for all potions.
    pub fn glyph(&self) -> char { '!' }
}

/// Turns of "Lesser Noise" (reduced enemy detection range) granted by each
/// stealth-granting consumable. The potion is a short burst; the scroll (see
/// `ScrollKind::Stealth`) lasts substantially longer.
pub const INVISIBILITY_POTION_TURNS: u32 = 5;
pub const STEALTH_SCROLL_TURNS: u32 = 12;

// ══════════════════════════════════════════════════════
//  Scroll kinds
// ══════════════════════════════════════════════════════

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ScrollKind {
    Identify,   // Reveals a potion's true identity
    Fireball,   // AoE damage (INT × 3)
    Teleport,   // Warp to random room
    MagicMap,   // Reveal entire floor
    Lightning,  // Single target damage
    Enchant,    // +1 stat to held weapon
    Stealth,    // Grants Lesser Noise (stealth) for 12 turns
}

impl ScrollKind {
    pub const ALL: [ScrollKind; 7] = [
        ScrollKind::Identify, ScrollKind::Fireball, ScrollKind::Teleport,
        ScrollKind::MagicMap, ScrollKind::Lightning, ScrollKind::Enchant,
        ScrollKind::Stealth,
    ];

    pub fn name(&self) -> &'static str {
        match self {
            ScrollKind::Identify  => "Scroll of Identify",
            ScrollKind::Fireball  => "Scroll of Fireball",
            ScrollKind::Teleport  => "Scroll of Teleport",
            ScrollKind::MagicMap  => "Scroll of Magic Map",
            ScrollKind::Lightning => "Scroll of Lightning",
            ScrollKind::Enchant   => "Scroll of Enchant",
            ScrollKind::Stealth   => "Scroll of Stealth",
        }
    }

    pub fn glyph(&self) -> char { '?' }

    pub fn color(&self) -> Color {
        match self {
            ScrollKind::Identify  => Color::White,
            ScrollKind::Fireball  => Color::Red,
            ScrollKind::Teleport  => Color::Cyan,
            ScrollKind::MagicMap  => Color::Green,
            ScrollKind::Lightning => Color::Yellow,
            ScrollKind::Enchant   => Color::Magenta,
            ScrollKind::Stealth   => Color::DarkCyan,
        }
    }
}

// ══════════════════════════════════════════════════════
//  Disguise colors — shuffled per run
// ══════════════════════════════════════════════════════

/// The color disguises for potions (randomised assignment each run). Kept in
/// lockstep with `PotionKind::ALL` (one disguise per potion kind).
const DISGUISE_NAMES: [&str; 9] = [
    "Red", "Blue", "Green", "Yellow", "Purple", "Orange", "White", "Black", "Cyan",
];

const DISGUISE_COLORS: [Color; 9] = [
    Color::Red, Color::Blue, Color::Green, Color::Yellow,
    Color::Magenta, Color::DarkYellow, Color::White, Color::DarkGray, Color::Cyan,
];

/// Per-run potion colour assignments + identification state.
///
/// `mapping`/`identified` are `Vec`s rather than fixed-size arrays
/// specifically so that a save file written before a new `PotionKind` was
/// added (i.e. shorter than today's `PotionKind::ALL`) still deserializes —
/// a fixed-size array would hard-fail on the length mismatch. Any index
/// beyond what an old save has degrades gracefully (see `display_name`)
/// instead of panicking or refusing to load.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PotionDisguise {
    /// Maps PotionKind index → disguise index.
    mapping: Vec<usize>,
    /// Which potion kinds have been identified this run.
    identified: Vec<bool>,
}

impl PotionDisguise {
    /// Create a new random disguise mapping.
    pub fn new(rng: &mut Rng) -> Self {
        let mut indices: Vec<usize> = (0..DISGUISE_NAMES.len()).collect();
        rng.shuffle(&mut indices);
        Self {
            mapping: indices,
            identified: vec![false; PotionKind::ALL.len()],
        }
    }

    /// Display name for a potion: disguised colour if not identified, real name if identified.
    pub fn display_name(&self, kind: PotionKind) -> String {
        let idx = kind as usize;
        if self.identified.get(idx).copied().unwrap_or(false) {
            t(kind.name())
        } else if let Some(&disguise) = self.mapping.get(idx) {
            tf("{color} Potion", &[("color", &t(DISGUISE_NAMES[disguise]))])
        } else {
            // A potion kind added after this (old) save's mapping was
            // generated — no disguise was ever assigned to it.
            t("Unlabeled Potion")
        }
    }

    /// Display color for a potion.
    pub fn display_color(&self, kind: PotionKind) -> Color {
        let idx = kind as usize;
        if self.identified.get(idx).copied().unwrap_or(false) {
            if kind.is_positive() { Color::Green } else { Color::Red }
        } else if let Some(&disguise) = self.mapping.get(idx) {
            DISGUISE_COLORS[disguise]
        } else {
            Color::Gray
        }
    }

    /// Mark a potion kind as identified.
    pub fn identify(&mut self, kind: PotionKind) {
        let idx = kind as usize;
        if self.identified.len() <= idx {
            self.identified.resize(idx + 1, false);
        }
        self.identified[idx] = true;
    }

    /// Whether a potion kind has been identified.
    pub fn is_identified(&self, kind: PotionKind) -> bool {
        self.identified.get(kind as usize).copied().unwrap_or(false)
    }

    /// Identify all potions (e.g. from a scroll).
    pub fn identify_all(&mut self) {
        self.identified = vec![true; PotionKind::ALL.len()];
    }
}

// ══════════════════════════════════════════════════════
//  Consumable item
// ══════════════════════════════════════════════════════

/// A consumable item that can be carried and used.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Consumable {
    Potion(PotionKind),
    Scroll(ScrollKind),
}

impl Consumable {
    /// Display glyph.
    pub fn glyph(&self) -> char {
        match self {
            Consumable::Potion(_) => '!',
            Consumable::Scroll(_) => '?',
        }
    }

    /// Display name (potions use disguise, scrolls always show real name).
    pub fn display_name(&self, disguise: &PotionDisguise) -> String {
        match self {
            Consumable::Potion(k) => disguise.display_name(*k),
            Consumable::Scroll(k) => t(k.name()),
        }
    }

    /// Display color.
    pub fn display_color(&self, disguise: &PotionDisguise) -> Color {
        match self {
            Consumable::Potion(k) => disguise.display_color(*k),
            Consumable::Scroll(k) => k.color(),
        }
    }
}

// ══════════════════════════════════════════════════════
//  Loot generation
// ══════════════════════════════════════════════════════

/// Generate a random potion kind weighted by depth.
/// Deeper floors have higher chance of negative potions.
pub fn random_potion(rng: &mut Rng, depth: i32) -> PotionKind {
    // Positive potions are more common early; negative ones scale with depth.
    let poison_weight = (5 + depth * 2).min(30);
    let roll = rng.range(0, 99);
    if roll < 30 {
        PotionKind::Healing
    } else if roll < 45 {
        PotionKind::Strength
    } else if roll < 55 {
        PotionKind::Speed
    } else if roll < 65 {
        PotionKind::Luck
    } else if roll < 75 {
        PotionKind::Invisibility
    } else if roll < 75 + poison_weight {
        // Negative potions grouped together.
        let neg = rng.range(0, 3);
        match neg {
            0 => PotionKind::Poison,
            1 => PotionKind::Weakness,
            2 => PotionKind::Blindness,
            _ => PotionKind::Decay,
        }
    } else {
        PotionKind::Healing
    }
}

/// Generate a random scroll kind.
pub fn random_scroll(rng: &mut Rng) -> ScrollKind {
    *rng.choose(&ScrollKind::ALL)
}

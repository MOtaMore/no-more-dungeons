use serde::{Serialize, Deserialize};

/// Character stats.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Stats {
    pub strength: u8,
    pub dexterity: u8,
    pub intelligence: u8,
    pub perception: u8,
    pub charisma: u8,
    pub luck: u8,
}

impl Stats {
    pub fn base() -> Self {
        Self {
            strength: 2,
            dexterity: 2,
            intelligence: 2,
            perception: 2,
            charisma: 2,
            luck: 2,
        }
    }

    pub fn get(&self, idx: usize) -> u8 {
        match idx {
            0 => self.strength,
            1 => self.dexterity,
            2 => self.intelligence,
            3 => self.perception,
            4 => self.charisma,
            5 => self.luck,
            _ => 0,
        }
    }

    pub fn set(&mut self, idx: usize, val: u8) {
        match idx {
            0 => self.strength = val,
            1 => self.dexterity = val,
            2 => self.intelligence = val,
            3 => self.perception = val,
            4 => self.charisma = val,
            5 => self.luck = val,
            _ => {}
        }
    }
}

pub const STAT_NAMES: &[&str] = &[
    "Strength",
    "Dexterity",
    "Intelligence",
    "Perception",
    "Charisma",
    "Luck",
];

pub const STAT_SHORT: &[&str] = &["STR", "DEX", "INT", "PER", "CHA", "LCK"];

// ── Classes ──

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Class {
    Warrior,
    Archer,
    Mage,
}

impl Class {
    pub const ALL: &[Class] = &[Class::Warrior, Class::Archer, Class::Mage];

    pub fn name(&self) -> &'static str {
        match self {
            Class::Warrior => "Warrior",
            Class::Archer => "Archer",
            Class::Mage => "Mage",
        }
    }

    pub fn subclasses(&self) -> &[Subclass] {
        match self {
            Class::Warrior => &[Subclass::Knight, Subclass::Barbarian, Subclass::Assassin],
            Class::Archer => &[Subclass::Hunter, Subclass::RoyalCrossbowman, Subclass::Ranger],
            Class::Mage => &[Subclass::Sorcerer, Subclass::Warlock, Subclass::Cleric],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Subclass {
    // Warrior
    Knight,
    Barbarian,
    Assassin,
    // Archer
    Hunter,
    RoyalCrossbowman,
    Ranger,
    // Mage
    Sorcerer,
    Warlock,
    Cleric,
}

impl Subclass {
    pub fn name(&self) -> &'static str {
        match self {
            Subclass::Knight => "Knight",
            Subclass::Barbarian => "Barbarian",
            Subclass::Assassin => "Assassin",
            Subclass::Hunter => "Hunter",
            Subclass::RoyalCrossbowman => "Royal Crossbowman",
            Subclass::Ranger => "Ranger",
            Subclass::Sorcerer => "Sorcerer",
            Subclass::Warlock => "Warlock",
            Subclass::Cleric => "Cleric",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            Subclass::Knight => "Heavy armor, sword and shield. Balanced offense and defense.",
            Subclass::Barbarian => "Raw power and fury. Devastating melee strikes.",
            Subclass::Assassin => "Swift and deadly. Strikes from the shadows.",
            Subclass::Hunter => "Master tracker and sharpshooter. One with nature.",
            Subclass::RoyalCrossbowman => "Disciplined marksman. Precision and range.",
            Subclass::Ranger => "Wilderness survival expert. Versatile and resourceful.",
            Subclass::Sorcerer => "Raw arcane power. Destructive elemental magic.",
            Subclass::Warlock => "Dark pacts and forbidden knowledge. Curses and hexes.",
            Subclass::Cleric => "Divine healing and protection. Holy magic.",
        }
    }

    pub fn main_class(&self) -> Class {
        match self {
            Subclass::Knight | Subclass::Barbarian | Subclass::Assassin => Class::Warrior,
            Subclass::Hunter | Subclass::RoyalCrossbowman | Subclass::Ranger => Class::Archer,
            Subclass::Sorcerer | Subclass::Warlock | Subclass::Cleric => Class::Mage,
        }
    }

    /// Recommended stat offsets from base 4.
    /// Returns [STR, DEX, INT, PER, CHA, LCK] — values can be negative.
    pub fn recommended_stats(&self) -> [i8; 6] {
        match self {
            //                             STR  DEX  INT  PER  CHA  LCK
            // Warrior subclasses
            Subclass::Knight =>           [ 3,   0, -1,  -1,   2,   1],
            Subclass::Barbarian =>        [ 4,   1, -2,   0,  -1,   2],
            Subclass::Assassin =>         [ 1,   4, -1,   2,  -2,   0],
            // Archer subclasses
            Subclass::Hunter =>           [-1,   3, -1,   4,  -1,   0],
            Subclass::RoyalCrossbowman => [ 0,   4,  0,   3,  -2,  -1],
            Subclass::Ranger =>           [ 1,   2, -1,   3,   0,  -1],
            // Mage subclasses
            Subclass::Sorcerer =>         [-2,  -1,  4,   1,   1,   1],
            Subclass::Warlock =>          [-1,  -1,  4,   0,   3,  -1],
            Subclass::Cleric =>           [-1,   0,  3,   1,   3,  -2],
        }
    }
}

// ── Talents ──

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum Talent {
    SkilledGambler,
    AnimalFriend,
    Sadist,
    Reckless,
    ThickSkin,
    Materialist,
}

impl Talent {
    pub const ALL: &[Talent] = &[
        Talent::SkilledGambler,
        Talent::AnimalFriend,
        Talent::Sadist,
        Talent::Reckless,
        Talent::ThickSkin,
        Talent::Materialist,
    ];

    pub fn name(&self) -> &'static str {
        match self {
            Talent::SkilledGambler => "Skilled Gambler",
            Talent::AnimalFriend => "Animal Friend",
            Talent::Sadist => "Sadist",
            Talent::Reckless => "Reckless",
            Talent::ThickSkin => "Thick Skin",
            Talent::Materialist => "Materialist",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            Talent::SkilledGambler => "+5% Luck in actions and dialogues that require it.",
            Talent::AnimalFriend => "Animals of equal or lower level are friendly or neutral.",
            Talent::Sadist => "30% chance to recover 5% HP on critical damage dealt.",
            Talent::Reckless => "20% chance to resist intimidation by Strength superiority.",
            Talent::ThickSkin => "-10% damage received from punches and small weapons.",
            Talent::Materialist => "+10% Perception when investigating objects.",
        }
    }
}

// ── Character ──

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Character {
    pub name: String,
    pub age: u8,
    pub class: Class,
    pub subclass: Option<Subclass>,
    pub stats: Stats,
    pub talent: Option<Talent>,
}

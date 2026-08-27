/// World entities: enemies, NPCs, chests, and anything that exists on the map
/// independent of tiles.

use serde::{Serialize, Deserialize};
use crate::engine::Color;
use super::dungeon::DungeonZone;
use super::item::Item;
use super::npc::NpcProfession;
use super::rng::Rng;

// ── Entity kind ──

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum EntityKind {
    Enemy(EnemyData),
    Npc(NpcData),
    Chest(ChestData),
    Summon(SummonData),
}

// ── Enemy ──

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct EnemyData {
    pub name: String,
    pub hp: i32,
    pub max_hp: i32,
    pub damage: u16,
    pub defense: u16,
    pub monster_kind: Option<MonsterKind>,
    /// Boss AI state counter (phase tracking, turn counting, etc.).
    #[serde(default)]
    pub ai_state: u16,
    /// Boss lives for multi-life bosses (e.g. Necromancer).
    #[serde(default)]
    pub boss_lives: u8,
}

// ── Monster kind ──

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum MonsterKind {
    // Sewer (floors 1–5)
    Rat,
    Centipede,
    Slime,
    Toad,
    Crocodile,
    Snake,
    // Mines (floors 7–13)
    Goblin,
    Kobold,
    Spider,
    Bat,
    Hobgoblin,
    Orc,
    Troll,
    // Necropolis (floors 15–23)
    Skeleton,
    Zombie,
    Wraith,
    Ghoul,
    Specter,
    Lich,
    DarkKnight,
    // Bosses
    RatKing,
    HobgoblinKing,
    CursedNecromancer,
    // Boss minions
    RatQueen,
}

impl MonsterKind {
    pub fn name(&self) -> &'static str {
        match self {
            MonsterKind::Rat => "Rat",
            MonsterKind::Centipede => "Centipede",
            MonsterKind::Slime => "Slime",
            MonsterKind::Toad => "Toad",
            MonsterKind::Crocodile => "Crocodile",
            MonsterKind::Snake => "Snake",
            MonsterKind::Goblin => "Goblin",
            MonsterKind::Kobold => "Kobold",
            MonsterKind::Spider => "Spider",
            MonsterKind::Bat => "Bat",
            MonsterKind::Hobgoblin => "Hobgoblin",
            MonsterKind::Orc => "Orc",
            MonsterKind::Troll => "Troll",
            MonsterKind::Skeleton => "Skeleton",
            MonsterKind::Zombie => "Zombie",
            MonsterKind::Wraith => "Wraith",
            MonsterKind::Ghoul => "Ghoul",
            MonsterKind::Specter => "Specter",
            MonsterKind::Lich => "Lich",
            MonsterKind::DarkKnight => "Dark Knight",
            MonsterKind::RatKing => "Rat King",
            MonsterKind::HobgoblinKing => "Hobgoblin King",
            MonsterKind::CursedNecromancer => "The Cursed Necromancer",
            MonsterKind::RatQueen => "Rat Queen",
        }
    }

    pub fn glyph(&self) -> char {
        match self {
            MonsterKind::Rat => 'r',
            MonsterKind::Centipede => 'c',
            MonsterKind::Slime => 's',
            MonsterKind::Toad => 't',
            MonsterKind::Crocodile => 'C',
            MonsterKind::Snake => 'S',
            MonsterKind::Goblin => 'g',
            MonsterKind::Kobold => 'k',
            MonsterKind::Spider => 'a',
            MonsterKind::Bat => 'b',
            MonsterKind::Hobgoblin => 'h',
            MonsterKind::Orc => 'o',
            MonsterKind::Troll => 'T',
            MonsterKind::Skeleton => 'K',
            MonsterKind::Zombie => 'z',
            MonsterKind::Wraith => 'w',
            MonsterKind::Ghoul => 'G',
            MonsterKind::Specter => 'A',
            MonsterKind::Lich => 'L',
            MonsterKind::DarkKnight => 'D',
            MonsterKind::RatKing => 'R',
            MonsterKind::HobgoblinKing => 'H',
            MonsterKind::CursedNecromancer => 'N',
            MonsterKind::RatQueen => 'q',
        }
    }

    pub fn color(&self) -> Color {
        match self {
            MonsterKind::Rat => Color::Rgb(140, 100, 60),
            MonsterKind::Centipede => Color::Rgb(160, 80, 40),
            MonsterKind::Slime => Color::Green,
            MonsterKind::Toad => Color::DarkGreen,
            MonsterKind::Crocodile => Color::Rgb(50, 120, 50),
            MonsterKind::Snake => Color::Rgb(80, 160, 40),
            MonsterKind::Goblin => Color::Rgb(100, 180, 60),
            MonsterKind::Kobold => Color::Rgb(180, 120, 60),
            MonsterKind::Spider => Color::Rgb(80, 60, 80),
            MonsterKind::Bat => Color::Rgb(100, 80, 120),
            MonsterKind::Hobgoblin => Color::Rgb(120, 160, 40),
            MonsterKind::Orc => Color::Rgb(60, 140, 60),
            MonsterKind::Troll => Color::Rgb(80, 120, 80),
            MonsterKind::Skeleton => Color::White,
            MonsterKind::Zombie => Color::Rgb(100, 140, 80),
            MonsterKind::Wraith => Color::Rgb(140, 140, 200),
            MonsterKind::Ghoul => Color::Rgb(120, 100, 140),
            MonsterKind::Specter => Color::Rgb(180, 180, 220),
            MonsterKind::Lich => Color::Rgb(200, 160, 255),
            MonsterKind::DarkKnight => Color::Rgb(80, 80, 120),
            MonsterKind::RatKing => Color::DarkYellow,
            MonsterKind::HobgoblinKing => Color::Red,
            MonsterKind::CursedNecromancer => Color::Magenta,
            MonsterKind::RatQueen => Color::Rgb(180, 130, 80),
        }
    }

    /// Base stats: (hp, damage, defense) scaled by floor depth.
    pub fn base_stats(&self, floor: u32) -> (i32, u16, u16) {
        let scale = 1.0 + (floor as f32 - 1.0) * 0.08;
        let (hp, dmg, def) = match self {
            MonsterKind::Rat            => (3, 1, 0),
            MonsterKind::Centipede      => (4, 1, 0),
            MonsterKind::Slime          => (5, 1, 1),
            MonsterKind::Toad           => (2, 1, 0),
            MonsterKind::Crocodile      => (7, 2, 1),
            MonsterKind::Snake          => (3, 2, 0),
            MonsterKind::Goblin         => (5, 2, 1),
            MonsterKind::Kobold         => (4, 2, 0),
            MonsterKind::Spider         => (3, 2, 0),
            MonsterKind::Bat            => (2, 1, 0),
            MonsterKind::Hobgoblin      => (8, 2, 1),
            MonsterKind::Orc            => (9, 3, 1),
            MonsterKind::Troll          => (13, 3, 2),
            MonsterKind::Skeleton       => (6, 2, 1),
            MonsterKind::Zombie         => (8, 2, 1),
            MonsterKind::Wraith         => (7, 3, 0),
            MonsterKind::Ghoul          => (7, 2, 1),
            MonsterKind::Specter        => (5, 3, 0),
            MonsterKind::Lich           => (11, 4, 2),
            MonsterKind::DarkKnight     => (13, 3, 3),
            // Bosses
            MonsterKind::RatKing            => (30, 4, 2),
            MonsterKind::HobgoblinKing      => (55, 5, 3),
            MonsterKind::CursedNecromancer  => (90, 7, 4),
            MonsterKind::RatQueen           => (6, 2, 0),
        };
        // Balance pass: every monster's hp/damage/defense is doubled on top
        // of the usual floor-depth scaling (paired with spawning ~1/3 fewer
        // enemies per floor and halved XP rewards below — see `xp_reward`
        // and `spawn::spawn_floor_entities`).
        const STAT_MULT: f32 = 2.0;
        (
            (hp as f32 * scale * STAT_MULT).round() as i32,
            (dmg as f32 * scale * STAT_MULT).round() as u16,
            (def as f32 * scale * STAT_MULT).round() as u16,
        )
    }

    pub fn is_boss(&self) -> bool {
        matches!(
            self,
            MonsterKind::RatKing | MonsterKind::HobgoblinKing | MonsterKind::CursedNecromancer
        )
    }

    /// XP reward for killing this monster.
    ///
    /// Balance pass: halved from the original table (rounded up so a kill
    /// always grants at least 1 XP) — paired with doubled monster stats and
    /// ~1/3 fewer spawns per floor in `base_stats`/`spawn::spawn_floor_entities`.
    pub fn xp_reward(&self) -> u32 {
        let base = match self {
            MonsterKind::Rat            => 3,
            MonsterKind::Centipede      => 4,
            MonsterKind::Slime          => 4,
            MonsterKind::Toad           => 3,
            MonsterKind::Crocodile      => 8,
            MonsterKind::Snake          => 5,
            MonsterKind::Goblin         => 5,
            MonsterKind::Kobold         => 4,
            MonsterKind::Spider         => 4,
            MonsterKind::Bat            => 3,
            MonsterKind::Hobgoblin      => 10,
            MonsterKind::Orc            => 12,
            MonsterKind::Troll          => 16,
            MonsterKind::Skeleton       => 8,
            MonsterKind::Zombie         => 8,
            MonsterKind::Wraith         => 12,
            MonsterKind::Ghoul          => 10,
            MonsterKind::Specter        => 12,
            MonsterKind::Lich           => 18,
            MonsterKind::DarkKnight     => 20,
            MonsterKind::RatKing            => 100,
            MonsterKind::HobgoblinKing      => 100,
            MonsterKind::CursedNecromancer  => 100,
            MonsterKind::RatQueen           => 5,
        };
        (base / 2).max(1)
    }

    /// Boss for a given boss floor number.
    pub fn boss_for_floor(floor: u32) -> Option<Self> {
        match floor {
            6 => Some(MonsterKind::RatKing),
            14 => Some(MonsterKind::HobgoblinKing),
            24 => Some(MonsterKind::CursedNecromancer),
            _ => None,
        }
    }

    /// Sound effect ID for procedural creature audio.
    pub fn sfx_id(&self) -> u8 {
        match self {
            MonsterKind::Rat => 0,
            MonsterKind::Centipede => 1,
            MonsterKind::Slime => 2,
            MonsterKind::Toad => 3,
            MonsterKind::Crocodile => 4,
            MonsterKind::Snake => 5,
            MonsterKind::Goblin => 6,
            MonsterKind::Kobold => 7,
            MonsterKind::Spider => 8,
            MonsterKind::Bat => 9,
            MonsterKind::Hobgoblin => 10,
            MonsterKind::Orc => 11,
            MonsterKind::Troll => 12,
            MonsterKind::Skeleton => 13,
            MonsterKind::Zombie => 14,
            MonsterKind::Wraith => 15,
            MonsterKind::Ghoul => 16,
            MonsterKind::Specter => 17,
            MonsterKind::Lich => 18,
            MonsterKind::DarkKnight => 19,
            MonsterKind::RatKing => 20,
            MonsterKind::HobgoblinKing => 21,
            MonsterKind::CursedNecromancer => 22,
            MonsterKind::RatQueen => 0,
        }
    }

    pub fn is_animal(&self) -> bool {
        matches!(
            self,
            MonsterKind::Rat | MonsterKind::Toad | MonsterKind::Crocodile
                | MonsterKind::Snake | MonsterKind::Spider | MonsterKind::Bat
                | MonsterKind::RatQueen
        )
    }

    /// Texture-pack sprite for this monster.
    pub fn sprite(&self) -> crate::game::texturepack::SpriteKind {
        use crate::game::texturepack::SpriteKind as S;
        match self {
            MonsterKind::Rat => S::Rat,
            MonsterKind::Centipede => S::Centipede,
            MonsterKind::Slime => S::Slime,
            MonsterKind::Toad => S::Toad,
            MonsterKind::Crocodile => S::Crocodile,
            MonsterKind::Snake => S::Snake,
            MonsterKind::Goblin => S::Goblin,
            MonsterKind::Kobold => S::Kobold,
            MonsterKind::Spider => S::Spider,
            MonsterKind::Bat => S::Bat,
            MonsterKind::Hobgoblin => S::Hobgoblin,
            MonsterKind::Orc => S::Orc,
            MonsterKind::Troll => S::Troll,
            MonsterKind::Skeleton => S::Skeleton,
            MonsterKind::Zombie => S::Zombie,
            MonsterKind::Wraith => S::Wraith,
            MonsterKind::Ghoul => S::Ghoul,
            MonsterKind::Specter => S::Specter,
            MonsterKind::Lich => S::Lich,
            MonsterKind::DarkKnight => S::DarkKnight,
            MonsterKind::RatKing => S::RatKing,
            MonsterKind::HobgoblinKing => S::HobgoblinKing,
            MonsterKind::CursedNecromancer => S::CursedNecromancer,
            MonsterKind::RatQueen => S::RatQueen,
        }
    }
}

/// Pick a random monster from the given zone's pool.
pub fn random_monster_for_zone(zone: DungeonZone, rng: &mut Rng) -> MonsterKind {
    let pool: &[MonsterKind] = match zone {
        DungeonZone::Sewer => &[
            MonsterKind::Rat,
            MonsterKind::Centipede,
            MonsterKind::Slime,
            MonsterKind::Toad,
            MonsterKind::Crocodile,
            MonsterKind::Snake,
        ],
        DungeonZone::Mines => &[
            MonsterKind::Goblin,
            MonsterKind::Kobold,
            MonsterKind::Spider,
            MonsterKind::Bat,
            MonsterKind::Hobgoblin,
            MonsterKind::Orc,
            MonsterKind::Troll,
        ],
        DungeonZone::Necropolis => &[
            MonsterKind::Skeleton,
            MonsterKind::Zombie,
            MonsterKind::Wraith,
            MonsterKind::Ghoul,
            MonsterKind::Specter,
            MonsterKind::Lich,
            MonsterKind::DarkKnight,
        ],
    };
    *rng.choose(pool)
}

/// Pick a random monster scaled to the current floor depth.
/// Weaker enemies appear on early floors of each zone;
/// stronger enemies are gradually introduced on deeper floors.
pub fn random_monster_for_floor(floor: u32, rng: &mut Rng) -> MonsterKind {
    let zone = DungeonZone::from_floor(floor);
    // Depth within the current zone (0-based).
    let depth = match zone {
        DungeonZone::Sewer     => floor.saturating_sub(1),       // 0..4
        DungeonZone::Mines     => floor.saturating_sub(7),       // 0..6
        DungeonZone::Necropolis => floor.saturating_sub(15),     // 0..8
    };

    // Each zone's monsters ordered weakest → strongest.
    // The pool expands as depth increases within the zone.
    let pool: &[MonsterKind] = match zone {
        DungeonZone::Sewer => match depth {
            0 => &[MonsterKind::Rat, MonsterKind::Centipede, MonsterKind::Toad],
            1 => &[MonsterKind::Rat, MonsterKind::Centipede, MonsterKind::Toad, MonsterKind::Slime],
            2 => &[MonsterKind::Centipede, MonsterKind::Slime, MonsterKind::Toad, MonsterKind::Snake],
            3 => &[MonsterKind::Slime, MonsterKind::Snake, MonsterKind::Crocodile],
            _ => &[MonsterKind::Snake, MonsterKind::Crocodile, MonsterKind::Slime],
        },
        DungeonZone::Mines => match depth {
            0 => &[MonsterKind::Goblin, MonsterKind::Kobold, MonsterKind::Bat],
            1 => &[MonsterKind::Goblin, MonsterKind::Kobold, MonsterKind::Bat, MonsterKind::Spider],
            2 => &[MonsterKind::Kobold, MonsterKind::Spider, MonsterKind::Bat, MonsterKind::Hobgoblin],
            3 => &[MonsterKind::Spider, MonsterKind::Hobgoblin, MonsterKind::Orc],
            4 => &[MonsterKind::Hobgoblin, MonsterKind::Orc, MonsterKind::Spider],
            5 => &[MonsterKind::Hobgoblin, MonsterKind::Orc, MonsterKind::Troll],
            _ => &[MonsterKind::Orc, MonsterKind::Troll, MonsterKind::Hobgoblin],
        },
        DungeonZone::Necropolis => match depth {
            0 => &[MonsterKind::Skeleton, MonsterKind::Zombie],
            1 => &[MonsterKind::Skeleton, MonsterKind::Zombie, MonsterKind::Ghoul],
            2 => &[MonsterKind::Zombie, MonsterKind::Ghoul, MonsterKind::Wraith],
            3 => &[MonsterKind::Ghoul, MonsterKind::Wraith, MonsterKind::Specter],
            4 => &[MonsterKind::Wraith, MonsterKind::Specter, MonsterKind::Ghoul],
            5 => &[MonsterKind::Specter, MonsterKind::Wraith, MonsterKind::Lich],
            6 => &[MonsterKind::Specter, MonsterKind::Lich, MonsterKind::DarkKnight],
            7 => &[MonsterKind::Lich, MonsterKind::DarkKnight, MonsterKind::Specter],
            _ => &[MonsterKind::Lich, MonsterKind::DarkKnight],
        },
    };

    *rng.choose(pool)
}

// ── NPC ──

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NpcData {
    pub name: String,
    pub dialogue: Vec<String>,
    /// Index into dialogue for the current line.
    pub dialogue_idx: usize,
    /// Optional profession (Blacksmith, Seamstress, etc.).
    pub profession: Option<NpcProfession>,
}

// ── Chest ──

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ChestData {
    pub items: Vec<Item>,
    pub opened: bool,
}

// ── Summon (Warlock's Q ability) ──

/// A fighting ally conjured by the Warlock's Q special. Fights nearby enemies
/// on its own each enemy turn (see `ai::tick_summon`), grows stronger with
/// each kill it lands, and disappears when its lifespan runs out or its HP
/// reaches 0.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SummonData {
    pub name: String,
    pub hp: i32,
    pub max_hp: i32,
    pub damage: u16,
    pub defense: u16,
    /// Kills landed by this summon. Level is derived from this, not stored
    /// directly, so stats always stay in sync with kill count.
    pub kills: u32,
    /// Turns remaining before it fades away on its own (independent of HP).
    pub turns_left: u32,
}

impl SummonData {
    pub const BASE_HP: i32 = 10;
    pub const BASE_DAMAGE: u16 = 3;
    pub const BASE_DEFENSE: u16 = 1;
    /// Levels gained per kill. At this rate, 6 kills reach the level cap.
    pub const LEVEL_PER_KILL: f32 = 0.5;
    pub const MAX_LEVEL: f32 = 4.0;
    pub const LIFESPAN_TURNS: u32 = 22;

    /// Fractional level: starts at 1.0, +0.5 per kill, capped at 4.0.
    pub fn level_for_kills(kills: u32) -> f32 {
        (1.0 + kills as f32 * Self::LEVEL_PER_KILL).min(Self::MAX_LEVEL)
    }

    /// (max_hp, damage, defense) at a given fractional level. Level 1 is the
    /// base stats; level 4 (the cap) is 2.2x the base stats.
    pub fn stats_for_level(level: f32) -> (i32, u16, u16) {
        let scale = 1.0 + (level - 1.0) * 0.4;
        (
            (Self::BASE_HP as f32 * scale).round() as i32,
            (Self::BASE_DAMAGE as f32 * scale).round() as u16,
            (Self::BASE_DEFENSE as f32 * scale).round() as u16,
        )
    }
}

// ── Entity ──

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Entity {
    pub x: i32,
    pub y: i32,
    pub glyph: char,
    pub color: Color,
    pub kind: EntityKind,
    /// Whether this entity blocks movement.
    pub blocks: bool,
    /// Whether this entity is still alive / active.
    pub alive: bool,
}

impl Entity {
    /// Create a test enemy.
    pub fn enemy(x: i32, y: i32, name: &str, glyph: char, color: Color, hp: i32, dmg: u16, def: u16) -> Self {
        Self {
            x,
            y,
            glyph,
            color,
            kind: EntityKind::Enemy(EnemyData {
                name: name.into(),
                hp,
                max_hp: hp,
                damage: dmg,
                defense: def,
                monster_kind: None,
                ai_state: 0,
                boss_lives: 0,
            }),
            blocks: true,
            alive: true,
        }
    }

    /// Create an NPC with dialogue lines.
    pub fn npc(x: i32, y: i32, name: &str, glyph: char, color: Color, dialogue: Vec<String>) -> Self {
        Self {
            x,
            y,
            glyph,
            color,
            kind: EntityKind::Npc(NpcData {
                name: name.into(),
                dialogue,
                dialogue_idx: 0,
                profession: None,
            }),
            blocks: true,
            alive: true,
        }
    }

    /// Create a chest with items inside.
    pub fn chest(x: i32, y: i32, items: Vec<Item>) -> Self {
        Self {
            x,
            y,
            glyph: '$',
            color: Color::DarkYellow,
            kind: EntityKind::Chest(ChestData {
                items,
                opened: false,
            }),
            blocks: true,
            alive: true,
        }
    }

    /// Display name regardless of entity kind.
    pub fn name(&self) -> &str {
        match &self.kind {
            EntityKind::Enemy(e) => &e.name,
            EntityKind::Npc(n) => &n.name,
            EntityKind::Chest(_) => "Chest",
            EntityKind::Summon(s) => &s.name,
        }
    }

    /// Apply damage to an enemy or summon. Returns true if it died.
    pub fn take_damage(&mut self, amount: i32) -> bool {
        if amount <= 0 { return false; }
        match self.kind {
            EntityKind::Enemy(ref mut e) => {
                e.hp -= amount;
                if e.hp <= 0 {
                    // Necromancer revive: if boss_lives > 1, revive to full HP.
                    if e.boss_lives > 1 {
                        e.boss_lives -= 1;
                        e.hp = e.max_hp;
                        return false; // Not truly dead.
                    }
                    e.hp = 0;
                    self.alive = false;
                    self.blocks = false;
                    return true;
                }
                false
            }
            EntityKind::Summon(ref mut s) => {
                s.hp -= amount;
                if s.hp <= 0 {
                    s.hp = 0;
                    self.alive = false;
                    self.blocks = false;
                    return true;
                }
                false
            }
            _ => false,
        }
    }

    /// Check if this enemy just revived (boss_lives changed). Returns remaining lives if it's a multi-life boss.
    pub fn boss_lives(&self) -> u8 {
        if let EntityKind::Enemy(ref e) = self.kind {
            e.boss_lives
        } else {
            0
        }
    }

    /// Create a monster entity from its kind and floor.
    pub fn monster(x: i32, y: i32, kind: MonsterKind, floor: u32) -> Self {
        let (hp, dmg, def) = kind.base_stats(floor);
        let mut e = Self::enemy(x, y, kind.name(), kind.glyph(), kind.color(), hp, dmg, def);
        if let EntityKind::Enemy(ref mut ed) = e.kind {
            ed.monster_kind = Some(kind);
            if kind == MonsterKind::CursedNecromancer {
                ed.boss_lives = 3;
            }
        }
        e
    }

    /// Create a Warlock-summoned Imp ally at level 1.
    pub fn summon(x: i32, y: i32) -> Self {
        let (max_hp, dmg, def) = SummonData::stats_for_level(1.0);
        Self {
            x,
            y,
            glyph: 'i',
            color: Color::Rgb(190, 70, 210),
            kind: EntityKind::Summon(SummonData {
                name: "Imp".into(),
                hp: max_hp,
                max_hp,
                damage: dmg,
                defense: def,
                kills: 0,
                turns_left: SummonData::LIFESPAN_TURNS,
            }),
            blocks: true,
            alive: true,
        }
    }

    /// Create a profession NPC.
    /// Texture-pack sprite id for this entity, or 0 when a pack can't replace
    /// it (an ad-hoc test enemy with no `MonsterKind`, for instance).
    pub fn sprite(&self) -> u16 {
        use crate::game::texturepack::SpriteKind as S;
        match &self.kind {
            EntityKind::Enemy(e) => e.monster_kind.map(|k| k.sprite().id()).unwrap_or(0),
            EntityKind::Npc(n) => match n.profession {
                Some(NpcProfession::Blacksmith) => S::NpcBlacksmith.id(),
                Some(NpcProfession::Seamstress) => S::NpcSeamstress.id(),
                Some(NpcProfession::Merchant) => S::NpcMerchant.id(),
                Some(NpcProfession::Hunter) => S::NpcHunter.id(),
                None => 0,
            },
            EntityKind::Chest(c) => {
                if c.opened { S::ChestOpen.id() } else { S::Chest.id() }
            }
            EntityKind::Summon(_) => S::Imp.id(),
        }
    }

    pub fn profession_npc(x: i32, y: i32, profession: NpcProfession) -> Self {
        Self {
            x,
            y,
            glyph: profession.glyph(),
            color: Color::DarkYellow,
            kind: EntityKind::Npc(NpcData {
                name: profession.name().into(),
                dialogue: vec![profession.greeting().into()],
                dialogue_idx: 0,
                profession: Some(profession),
            }),
            blocks: true,
            alive: true,
        }
    }
}

// ── PartialEq for Item (needed by ChestData derive) ──
impl PartialEq for Item {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name
    }
}

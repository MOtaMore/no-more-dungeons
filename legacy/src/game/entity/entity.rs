use crate::game::entity::body::{BodyRegion, BodyState};
use crate::game::rng::Rng;
use crate::game::infra::i18n::Language;
use crate::game::item::item::Item;

// ══════════════════════════════════════════════════════
//  ATRIBUTOS PRIMARIOS
// ══════════════════════════════════════════════════════

/// Los 6 atributos primarios del jugador.
#[derive(Debug, Clone, Copy)]
pub struct Attributes {
    pub strength: i32,     // FUE: peso que cargas, daño melee
    pub dexterity: i32,    // DES: esquivar golpes
    pub intelligence: i32, // INT: magia, leer items malditos
    pub luck: i32,         // SUE: mejor loot en cofres
    pub charisma: i32,     // CAR: mejores precios, diálogos
    pub mind: i32,         // MEN: capacidad de efectos activos/pasivos
}

impl Attributes {
    pub fn player_default() -> Self {
        Self {
            strength: 5,
            dexterity: 3,
            intelligence: 2,
            luck: 3,
            charisma: 2,
            mind: 2,
        }
    }

    /// Atributos "vacíos" para monstruos (no usan el sistema completo).
    pub fn monster_default() -> Self {
        Self {
            strength: 3,
            dexterity: 2,
            intelligence: 1,
            luck: 1,
            charisma: 1,
            mind: 1,
        }
    }
}

// ══════════════════════════════════════════════════════
//  STATS DE COMBATE
// ══════════════════════════════════════════════════════

/// Stats de combate de una entidad.
#[derive(Debug, Clone)]
pub struct Stats {
    pub hp: i32,
    pub max_hp: i32,
    pub attack: i32,
    pub defense: i32,
    pub level: i32,
    pub xp: i32,
    pub xp_next: i32,
}

impl Stats {
    pub fn player() -> Self {
        use crate::game::constants::*;
        Self {
            hp: PLAYER_BASE_HP,
            max_hp: PLAYER_BASE_HP,
            attack: PLAYER_BASE_ATK,
            defense: PLAYER_BASE_DEF,
            level: 1,
            xp: 0,
            xp_next: PLAYER_BASE_XP_NEXT,
        }
    }

    pub fn is_dead(&self) -> bool {
        self.hp <= 0
    }

    pub fn heal(&mut self, amount: i32) {
        self.hp = (self.hp + amount).min(self.max_hp);
    }

    /// Intenta subir de nivel. Retorna true si subió.
    /// También sube un atributo aleatorio.
    pub fn try_level_up(&mut self, attrs: &mut Attributes, rng: &mut Rng) -> bool {
        if self.xp >= self.xp_next {
            use crate::game::constants::PLAYER_HP_PER_LEVEL;
            self.xp -= self.xp_next;
            self.level += 1;
            self.max_hp += PLAYER_HP_PER_LEVEL;
            self.hp = self.max_hp;
            // No sube ATK/DEF automáticamente — depende del equipo.
            self.xp_next = self.xp_next * 3 / 2;

            // Subir un atributo aleatorio al subir de nivel.
            match rng.range(0, 5) {
                0 => attrs.strength += 1,
                1 => attrs.dexterity += 1,
                2 => attrs.intelligence += 1,
                3 => attrs.luck += 1,
                4 => attrs.charisma += 1,
                _ => attrs.mind += 1,
            }

            true
        } else {
            false
        }
    }
}

// ══════════════════════════════════════════════════════
//  ZONAS DE MAZMORRA
// ══════════════════════════════════════════════════════

/// Las tres zonas subterráneas bajo la capital de Moren.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DungeonZone {
    /// El Desagüe Capital — alcantarillado infestado.
    Sewer,
    /// El Necro Limbo — catacumbas hechas de huesos.
    Necropolis,
    /// Las Minas Pútridas — minas agotadas.
    Mines,
}

impl DungeonZone {
    /// Selección aleatoria de zona al inicio de partida.
    pub fn random(rng: &mut Rng) -> Self {
        match rng.range(0, 2) {
            0 => DungeonZone::Sewer,
            1 => DungeonZone::Necropolis,
            _ => DungeonZone::Mines,
        }
    }

    /// Nombre localizado de la zona.
    pub fn name(self, lang: Language) -> &'static str {
        match (self, lang) {
            (DungeonZone::Sewer, Language::Spanish)        => "El Desagüe Capital",
            (DungeonZone::Sewer, Language::English)        => "The Capital Sewer",
            (DungeonZone::Sewer, Language::Portuguese)     => "O Esgoto Capital",
            (DungeonZone::Sewer, Language::German)         => "Die Hauptkanalisation",
            (DungeonZone::Necropolis, Language::Spanish)   => "El Necro Limbo",
            (DungeonZone::Necropolis, Language::English)   => "The Necro Limbo",
            (DungeonZone::Necropolis, Language::Portuguese)=> "O Necro Limbo",
            (DungeonZone::Necropolis, Language::German)    => "Das Nekro-Limbo",
            (DungeonZone::Mines, Language::Spanish)        => "Las Minas Pútridas",
            (DungeonZone::Mines, Language::English)        => "The Putrid Mines",
            (DungeonZone::Mines, Language::Portuguese)     => "As Minas Pútridas",
            (DungeonZone::Mines, Language::German)         => "Die Fauligen Minen",
        }
    }

    /// Jefe de esta zona (aparece en piso 10).
    pub fn boss_kind(self) -> MonsterKind {
        match self {
            DungeonZone::Sewer => MonsterKind::RatKing,
            DungeonZone::Necropolis => MonsterKind::CursedNecromancer,
            DungeonZone::Mines => MonsterKind::HobgoblinKing,
        }
    }

    /// Índice numérico para serialización.
    pub fn to_u8(self) -> u8 {
        match self {
            DungeonZone::Sewer => 0,
            DungeonZone::Necropolis => 1,
            DungeonZone::Mines => 2,
        }
    }

    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0 => Some(DungeonZone::Sewer),
            1 => Some(DungeonZone::Necropolis),
            2 => Some(DungeonZone::Mines),
            _ => None,
        }
    }
}

// ══════════════════════════════════════════════════════
//  TIPO DE MONSTRUO
// ══════════════════════════════════════════════════════

/// Tipo de monstruo, con su nombre, glifo y stats base.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MonsterKind {
    // ── Desagüe Capital ──
    Rat,
    Crocodile,
    GiantCentipede,
    WildDog,
    Gremlin,
    RatKing,          // Boss
    RatQueen,         // Concubina del Rey Rata

    // ── Necro Limbo ──
    Zombie,
    SkeletonDog,
    Homunculus,
    Wraith,           // Espectro
    Skeleton,         // Guerrero esquelético
    SoulInPain,
    CursedNecromancer, // Boss

    // ── Minas Pútridas ──
    MoleRat,
    Goblin,
    Orc,
    Hobgoblin,        // Trasgo
    Golem,
    HobgoblinKing,    // Rey Trasgo — Boss
}

impl MonsterKind {
    pub fn name(self, lang: Language) -> &'static str {
        match (self, lang) {
            // ── Desagüe ──
            (MonsterKind::Rat, Language::Spanish)               => "Rata",
            (MonsterKind::Rat, Language::English)               => "Rat",
            (MonsterKind::Rat, Language::Portuguese)            => "Rato",
            (MonsterKind::Rat, Language::German)                => "Ratte",
            (MonsterKind::Crocodile, Language::Spanish)         => "Cocodrilo",
            (MonsterKind::Crocodile, Language::English)         => "Crocodile",
            (MonsterKind::Crocodile, Language::Portuguese)      => "Crocodilo",
            (MonsterKind::Crocodile, Language::German)          => "Krokodil",
            (MonsterKind::GiantCentipede, Language::Spanish)    => "Ciempiés Gigante",
            (MonsterKind::GiantCentipede, Language::English)    => "Giant Centipede",
            (MonsterKind::GiantCentipede, Language::Portuguese) => "Centopeia Gigante",
            (MonsterKind::GiantCentipede, Language::German)     => "Riesentausendfüßler",
            (MonsterKind::WildDog, Language::Spanish)           => "Perro Salvaje",
            (MonsterKind::WildDog, Language::English)           => "Wild Dog",
            (MonsterKind::WildDog, Language::Portuguese)        => "Cão Selvagem",
            (MonsterKind::WildDog, Language::German)            => "Wilder Hund",
            (MonsterKind::Gremlin, Language::Spanish)           => "Gremlin",
            (MonsterKind::Gremlin, Language::English)           => "Gremlin",
            (MonsterKind::Gremlin, Language::Portuguese)        => "Gremlin",
            (MonsterKind::Gremlin, Language::German)            => "Gremlin",
            (MonsterKind::RatKing, Language::Spanish)           => "Rey Rata",
            (MonsterKind::RatKing, Language::English)           => "Rat King",
            (MonsterKind::RatKing, Language::Portuguese)        => "Rei Rato",
            (MonsterKind::RatKing, Language::German)            => "Rattenkönig",            (MonsterKind::RatQueen, Language::Spanish)          => "Reina Rata",
            (MonsterKind::RatQueen, Language::English)          => "Rat Queen",
            (MonsterKind::RatQueen, Language::Portuguese)       => "Rainha Rato",
            (MonsterKind::RatQueen, Language::German)           => "Rattenkönigin",
            // ── Necro Limbo ──
            (MonsterKind::Zombie, Language::Spanish)            => "Zombie",
            (MonsterKind::Zombie, Language::English)            => "Zombie",
            (MonsterKind::Zombie, Language::Portuguese)         => "Zumbi",
            (MonsterKind::Zombie, Language::German)             => "Zombie",
            (MonsterKind::SkeletonDog, Language::Spanish)       => "Perro Esqueleto",
            (MonsterKind::SkeletonDog, Language::English)       => "Skeleton Dog",
            (MonsterKind::SkeletonDog, Language::Portuguese)    => "Cão Esqueleto",
            (MonsterKind::SkeletonDog, Language::German)        => "Skeletthund",
            (MonsterKind::Homunculus, Language::Spanish)        => "Homúnculo",
            (MonsterKind::Homunculus, Language::English)        => "Homunculus",
            (MonsterKind::Homunculus, Language::Portuguese)     => "Homúnculo",
            (MonsterKind::Homunculus, Language::German)         => "Homunkulus",
            (MonsterKind::Wraith, Language::Spanish)            => "Espectro",
            (MonsterKind::Wraith, Language::English)            => "Wraith",
            (MonsterKind::Wraith, Language::Portuguese)         => "Espectro",
            (MonsterKind::Wraith, Language::German)             => "Geist",
            (MonsterKind::Skeleton, Language::Spanish)          => "Guerrero Esquelético",
            (MonsterKind::Skeleton, Language::English)          => "Skeleton Warrior",
            (MonsterKind::Skeleton, Language::Portuguese)       => "Guerreiro Esqueleto",
            (MonsterKind::Skeleton, Language::German)           => "Skelettkrieger",
            (MonsterKind::SoulInPain, Language::Spanish)        => "Alma en Pena",
            (MonsterKind::SoulInPain, Language::English)        => "Soul in Pain",
            (MonsterKind::SoulInPain, Language::Portuguese)     => "Alma Penada",
            (MonsterKind::SoulInPain, Language::German)         => "Schmerzensseele",
            (MonsterKind::CursedNecromancer, Language::Spanish) => "Nigromante Maldito",
            (MonsterKind::CursedNecromancer, Language::English) => "Cursed Necromancer",
            (MonsterKind::CursedNecromancer, Language::Portuguese) => "Necromante Maldito",
            (MonsterKind::CursedNecromancer, Language::German)  => "Verfluchter Nekromant",

            // ── Minas ──
            (MonsterKind::MoleRat, Language::Spanish)           => "Rata Topo",
            (MonsterKind::MoleRat, Language::English)           => "Mole Rat",
            (MonsterKind::MoleRat, Language::Portuguese)        => "Rato-toupeira",
            (MonsterKind::MoleRat, Language::German)            => "Maulwurfsratte",
            (MonsterKind::Goblin, Language::Spanish)            => "Goblin",
            (MonsterKind::Goblin, Language::English)            => "Goblin",
            (MonsterKind::Goblin, Language::Portuguese)         => "Goblin",
            (MonsterKind::Goblin, Language::German)             => "Goblin",
            (MonsterKind::Orc, Language::Spanish)               => "Orco",
            (MonsterKind::Orc, Language::English)               => "Orc",
            (MonsterKind::Orc, Language::Portuguese)            => "Orc",
            (MonsterKind::Orc, Language::German)                => "Ork",
            (MonsterKind::Hobgoblin, Language::Spanish)         => "Trasgo",
            (MonsterKind::Hobgoblin, Language::English)         => "Hobgoblin",
            (MonsterKind::Hobgoblin, Language::Portuguese)      => "Trasgo",
            (MonsterKind::Hobgoblin, Language::German)          => "Hobgoblin",
            (MonsterKind::Golem, Language::Spanish)             => "Golem",
            (MonsterKind::Golem, Language::English)             => "Golem",
            (MonsterKind::Golem, Language::Portuguese)          => "Golem",
            (MonsterKind::Golem, Language::German)              => "Golem",
            (MonsterKind::HobgoblinKing, Language::Spanish)     => "Rey Trasgo",
            (MonsterKind::HobgoblinKing, Language::English)     => "Hobgoblin King",
            (MonsterKind::HobgoblinKing, Language::Portuguese)  => "Rei Trasgo",
            (MonsterKind::HobgoblinKing, Language::German)      => "Hobgoblinkönig",
        }
    }

    pub fn glyph(self) -> char {
        match self {
            // Desagüe
            MonsterKind::Rat             => 'r',
            MonsterKind::Crocodile       => 'C',
            MonsterKind::GiantCentipede  => 'c',
            MonsterKind::WildDog         => 'd',
            MonsterKind::Gremlin         => 'G',
            MonsterKind::RatKing         => 'R',
            MonsterKind::RatQueen        => 'Q',
            // Necro Limbo
            MonsterKind::Zombie          => 'z',
            MonsterKind::SkeletonDog     => 'D',
            MonsterKind::Homunculus      => 'h',
            MonsterKind::Wraith          => 'W',
            MonsterKind::Skeleton        => 's',
            MonsterKind::SoulInPain      => 'S',
            MonsterKind::CursedNecromancer => 'N',
            // Minas
            MonsterKind::MoleRat         => 'm',
            MonsterKind::Goblin          => 'g',
            MonsterKind::Orc             => 'o',
            MonsterKind::Hobgoblin       => 'T',
            MonsterKind::Golem           => 'O',
            MonsterKind::HobgoblinKing   => 'K',
        }
    }

    /// Stats base de cada tipo de monstruo.
    ///                                        HP  ATK DEF LVL
    pub fn base_stats(self) -> Stats {
        let (hp, atk, def, lvl) = match self {
            // ── Desagüe Capital ──
            MonsterKind::Rat            => ( 5,  2, 0, 1),  // débil, en grupo
            MonsterKind::Crocodile      => (20,  6, 3, 2),  // tanque fuerte, pocos
            MonsterKind::GiantCentipede => (22,  8, 2, 3),  // daño brutal
            MonsterKind::WildDog        => ( 7,  3, 0, 1),  // en jauría
            MonsterKind::Gremlin        => ( 6,  3, 0, 1),  // como rata pero escurridizo
            MonsterKind::RatKing        => (80, 10, 4, 5),  // BOSS
            MonsterKind::RatQueen       => (15,  4, 2, 2),  // concubina, escudo viviente

            // ── Necro Limbo ──
            MonsterKind::Zombie         => (10,  3, 1, 1),  // persistente
            MonsterKind::SkeletonDog    => ( 6,  3, 0, 1),  // acompaña a otro
            MonsterKind::Homunculus     => (12,  4, 1, 2),  // deambula
            MonsterKind::Wraith         => (18,  6, 1, 3),  // dañino, etereo
            MonsterKind::Skeleton       => (14,  4, 4, 2),  // tanque lento
            MonsterKind::SoulInPain     => (16,  5, 2, 2),  // pasivo (por ahora normal)
            MonsterKind::CursedNecromancer => (60, 8, 3, 5), // BOSS, 3 vidas

            // ── Minas Pútridas ──
            MonsterKind::MoleRat        => ( 5,  2, 0, 1),  // = rata, grupos pequeños
            MonsterKind::Goblin         => ( 8,  3, 1, 1),  // saqueador
            MonsterKind::Orc            => (15,  5, 2, 2),  // bruto
            MonsterKind::Hobgoblin      => (20,  6, 2, 3),  // trasgo inteligente
            MonsterKind::Golem          => (30,  5, 5, 3),  // muy tanque, lento
            MonsterKind::HobgoblinKing  => (100, 12, 5, 5),  // BOSS, el que más vida tiene
        };
        Stats { hp, max_hp: hp, attack: atk, defense: def, level: lvl, xp: 0, xp_next: 0 }
    }

    /// Stats escaladas por profundidad del dungeon.
    pub fn scaled_stats(self, depth: i32) -> Stats {
        use crate::game::constants::*;
        let mut s = self.base_stats();
        let bonus = (depth - 1).max(0);
        s.hp += bonus * MONSTER_HP_PER_DEPTH;
        s.max_hp += bonus * MONSTER_HP_PER_DEPTH;
        s.attack += bonus * MONSTER_ATK_PER_DEPTH;
        s.defense += bonus * MONSTER_DEF_PER_DEPTH;
        s
    }

    /// XP que otorga al morir.
    pub fn xp_reward(self) -> i32 {
        match self {
            MonsterKind::Rat | MonsterKind::MoleRat       =>  3,
            MonsterKind::Gremlin | MonsterKind::WildDog   =>  4,
            MonsterKind::Zombie | MonsterKind::SkeletonDog=>  4,
            MonsterKind::RatQueen                         =>  5,
            MonsterKind::Goblin                           =>  5,
            MonsterKind::Homunculus                        =>  6,
            MonsterKind::Skeleton                         =>  8,
            MonsterKind::SoulInPain                       =>  8,
            MonsterKind::Orc                              => 10,
            MonsterKind::Crocodile                        => 12,
            MonsterKind::Wraith                           => 15,
            MonsterKind::Hobgoblin                        => 16,
            MonsterKind::GiantCentipede                   => 18,
            MonsterKind::Golem                            => 20,
            MonsterKind::RatKing                          => 100,
            MonsterKind::CursedNecromancer                => 100,
            MonsterKind::HobgoblinKing                    => 100,
        }
    }

    /// ¿Es un jefe de zona?
    pub fn is_boss(self) -> bool {
        matches!(self, MonsterKind::RatKing | MonsterKind::CursedNecromancer | MonsterKind::HobgoblinKing)
    }

    /// Monstruos que pueden aparecer en una zona y profundidad dadas.
    pub fn for_zone_depth(zone: DungeonZone, depth: i32, rng: &mut Rng) -> Self {
        let roll = rng.range(0, 99);
        match zone {
            DungeonZone::Sewer => match depth {
                1..=2 => {
                    if roll < 50 { MonsterKind::Rat }
                    else if roll < 80 { MonsterKind::WildDog }
                    else { MonsterKind::Gremlin }
                }
                3..=4 => {
                    if roll < 30 { MonsterKind::Rat }
                    else if roll < 55 { MonsterKind::WildDog }
                    else if roll < 75 { MonsterKind::Gremlin }
                    else { MonsterKind::Crocodile }
                }
                5..=7 => {
                    if roll < 15 { MonsterKind::Rat }
                    else if roll < 35 { MonsterKind::WildDog }
                    else if roll < 50 { MonsterKind::Gremlin }
                    else if roll < 75 { MonsterKind::Crocodile }
                    else { MonsterKind::GiantCentipede }
                }
                _ => {
                    if roll < 10 { MonsterKind::WildDog }
                    else if roll < 25 { MonsterKind::Gremlin }
                    else if roll < 50 { MonsterKind::Crocodile }
                    else { MonsterKind::GiantCentipede }
                }
            }
            DungeonZone::Necropolis => match depth {
                1..=2 => {
                    if roll < 50 { MonsterKind::Zombie }
                    else if roll < 75 { MonsterKind::SkeletonDog }
                    else { MonsterKind::Homunculus }
                }
                3..=4 => {
                    if roll < 25 { MonsterKind::Zombie }
                    else if roll < 45 { MonsterKind::SkeletonDog }
                    else if roll < 65 { MonsterKind::Homunculus }
                    else if roll < 85 { MonsterKind::Skeleton }
                    else { MonsterKind::SoulInPain }
                }
                5..=7 => {
                    if roll < 15 { MonsterKind::Zombie }
                    else if roll < 30 { MonsterKind::SkeletonDog }
                    else if roll < 45 { MonsterKind::Homunculus }
                    else if roll < 65 { MonsterKind::Skeleton }
                    else if roll < 80 { MonsterKind::SoulInPain }
                    else { MonsterKind::Wraith }
                }
                _ => {
                    if roll < 10 { MonsterKind::Zombie }
                    else if roll < 25 { MonsterKind::Homunculus }
                    else if roll < 45 { MonsterKind::Skeleton }
                    else if roll < 65 { MonsterKind::SoulInPain }
                    else { MonsterKind::Wraith }
                }
            }
            DungeonZone::Mines => match depth {
                1..=2 => {
                    if roll < 50 { MonsterKind::MoleRat }
                    else { MonsterKind::Goblin }
                }
                3..=4 => {
                    if roll < 25 { MonsterKind::MoleRat }
                    else if roll < 55 { MonsterKind::Goblin }
                    else if roll < 80 { MonsterKind::Orc }
                    else { MonsterKind::Hobgoblin }
                }
                5..=7 => {
                    if roll < 10 { MonsterKind::MoleRat }
                    else if roll < 30 { MonsterKind::Goblin }
                    else if roll < 55 { MonsterKind::Orc }
                    else if roll < 80 { MonsterKind::Hobgoblin }
                    else { MonsterKind::Golem }
                }
                _ => {
                    if roll < 15 { MonsterKind::Goblin }
                    else if roll < 35 { MonsterKind::Orc }
                    else if roll < 60 { MonsterKind::Hobgoblin }
                    else { MonsterKind::Golem }
                }
            }
        }
    }

    /// Índice numérico para serialización.
    pub fn to_u8(self) -> u8 {
        match self {
            MonsterKind::Rat              => 0,
            MonsterKind::Goblin           => 1,
            MonsterKind::Orc              => 2,
            MonsterKind::Hobgoblin        => 3,
            MonsterKind::Skeleton         => 4,
            MonsterKind::Wraith           => 5,
            MonsterKind::Crocodile        => 6,
            MonsterKind::GiantCentipede   => 7,
            MonsterKind::WildDog          => 8,
            MonsterKind::Gremlin          => 9,
            MonsterKind::RatKing          => 10,
            MonsterKind::Zombie           => 11,
            MonsterKind::SkeletonDog      => 12,
            MonsterKind::Homunculus       => 13,
            MonsterKind::SoulInPain       => 14,
            MonsterKind::CursedNecromancer=> 15,
            MonsterKind::MoleRat          => 16,
            MonsterKind::Golem            => 17,
            MonsterKind::HobgoblinKing    => 18,
            MonsterKind::RatQueen         => 19,
        }
    }

    pub fn from_u8(v: u8) -> Option<Self> {
        match v {
            0  => Some(MonsterKind::Rat),
            1  => Some(MonsterKind::Goblin),
            2  => Some(MonsterKind::Orc),
            3  => Some(MonsterKind::Hobgoblin),
            4  => Some(MonsterKind::Skeleton),
            5  => Some(MonsterKind::Wraith),
            6  => Some(MonsterKind::Crocodile),
            7  => Some(MonsterKind::GiantCentipede),
            8  => Some(MonsterKind::WildDog),
            9  => Some(MonsterKind::Gremlin),
            10 => Some(MonsterKind::RatKing),
            11 => Some(MonsterKind::Zombie),
            12 => Some(MonsterKind::SkeletonDog),
            13 => Some(MonsterKind::Homunculus),
            14 => Some(MonsterKind::SoulInPain),
            15 => Some(MonsterKind::CursedNecromancer),
            16 => Some(MonsterKind::MoleRat),
            17 => Some(MonsterKind::Golem),
            18 => Some(MonsterKind::HobgoblinKing),
            19 => Some(MonsterKind::RatQueen),
            _  => None,
        }
    }
}

/// Una entidad del mundo (jugador o monstruo).
#[derive(Debug, Clone)]
pub struct Entity {
    pub x: i32,
    pub y: i32,
    pub glyph: char,
    pub name: String,
    pub stats: Stats,
    pub attrs: Attributes,
    pub kind: EntityKind,
    pub body: BodyState,
    /// Estado genérico de IA por monstruo.
    /// - Goblin: nº de golpes dados al jugador (bits 0-7).
    ///   Bit 8 = 1 significa "huyendo con objeto robado".
    /// - SoulInPain: 0 = dormida, 1 = despierta/hostil.
    /// - Skeleton/Golem: contador de turnos (par=se mueve, impar=no).
    /// - SkeletonDog: índice del amo (0xFFFF = sin amo).
    pub ai_state: u16,
    /// Objeto robado por un Goblin ladrón (se devuelve al morir).
    pub stolen_item: Option<Item>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntityKind {
    Player,
    Monster(MonsterKind),
}

impl Entity {
    pub fn player(x: i32, y: i32) -> Self {
        Self {
            x,
            y,
            glyph: '@',
            name: "Jugador".to_string(),
            stats: Stats::player(),
            attrs: Attributes::player_default(),
            kind: EntityKind::Player,
            body: BodyState::healthy(),
            ai_state: 0,
            stolen_item: None,
        }
    }

    pub fn monster_scaled(x: i32, y: i32, kind: MonsterKind, depth: i32, lang: Language) -> Self {
        Self {
            x,
            y,
            glyph: kind.glyph(),
            name: kind.name(lang).to_string(),
            stats: kind.scaled_stats(depth),
            attrs: Attributes::monster_default(),
            kind: EntityKind::Monster(kind),
            body: BodyState::healthy(),
            ai_state: 0,
            stolen_item: None,
        }
    }

    pub fn is_dead(&self) -> bool {
        self.stats.is_dead()
    }
}

/// Resultado de un ataque.
pub struct AttackResult {
    pub damage: i32,
    pub killed: bool,
    pub dodged: bool,
    pub critical: bool,
}

/// Datos de combate efectivos (stats + equipo + atributos).
pub struct CombatStats {
    pub attack: i32,
    pub defense: i32,
    pub strength: i32,
    pub dexterity: i32,
}

/// Resuelve un ataque considerando atributos y regiones corporales.
/// FUE del atacante suma al daño.
/// DES del defensor da chance de esquivar.
/// La región impactada modifica el daño final.
pub fn resolve_attack(
    attacker: &CombatStats,
    defender: &CombatStats,
    defender_stats: &mut Stats,
    hit_region: BodyRegion,
    rng: &mut Rng,
) -> AttackResult {
    use crate::game::constants::*;

    // Esquivar: chance = DES_defensor * DODGE_PER_DEX %, máximo MAX_DODGE_CHANCE %.
    let dodge_chance = (defender.dexterity * DODGE_PER_DEX).min(MAX_DODGE_CHANCE);
    let dodge_roll = rng.range(0, 99);
    if dodge_roll < dodge_chance {
        return AttackResult {
            damage: 0,
            killed: false,
            dodged: true,
            critical: false,
        };
    }

    // Crítico: chance = DES_atacante * CRIT_PER_DEX %, máximo MAX_CRIT_CHANCE %.
    let crit_chance = (attacker.dexterity * CRIT_PER_DEX).min(MAX_CRIT_CHANCE);
    let crit_roll = rng.range(0, 99);
    let is_crit = crit_roll < crit_chance;

    // Daño = (ataque + FUE/2) - defensa + variación
    // Mínimo MIN_HIT_DAMAGE si no se esquivó.
    let variation = rng.range(DAMAGE_VAR_MIN, DAMAGE_VAR_MAX);
    let str_bonus = attacker.strength / 2;
    let raw_damage = attacker.attack + str_bonus - defender.defense + variation;

    // Multiplicador de región corporal.
    let region_mult = hit_region.damage_mult();
    let mut damage = ((raw_damage as f32 * region_mult) as i32).max(MIN_HIT_DAMAGE);

    // Aplicar multiplicador de crítico.
    if is_crit {
        damage = damage * CRIT_MULT_NUM / CRIT_MULT_DEN;
    }

    defender_stats.hp -= damage;

    AttackResult {
        damage,
        killed: defender_stats.hp <= 0,
        dodged: false,
        critical: is_crit,
    }
}

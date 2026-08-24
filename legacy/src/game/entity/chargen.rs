//! Creación de personaje estilo Fallout 1.
//!
//! - Clase base (Soldado, Arquero, Mago) o Aleatorio.
//! - 6 atributos: FUE, DES, INT, SUE, CAR, MEN con 5 puntos libres.
//! - 5 Dones (perks) que cambian radicalmente el modo de juego.
//! - 6 Destrezas (skills) de las cuales 3 se pueden marcar como "favoritas" (suben más rápido).

use crate::game::rng::Rng;
use crate::game::entity::entity::Attributes;

// ══════════════════════════════════════════════════════
//  CLASE DE PERSONAJE
// ══════════════════════════════════════════════════════

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharClass {
    Soldier,
    Archer,
    Mage,
    Custom,
}

impl CharClass {
    pub const PRESETS: [CharClass; 3] = [
        CharClass::Soldier,
        CharClass::Archer,
        CharClass::Mage,
    ];

    /// Atributos base para la clase (antes de puntos libres).
    pub fn base_attrs(self) -> Attributes {
        match self {
            CharClass::Soldier => Attributes {
                strength: 6, dexterity: 4, intelligence: 1,
                luck: 2, charisma: 2, mind: 1,
            },
            CharClass::Archer => Attributes {
                strength: 3, dexterity: 6, intelligence: 2,
                luck: 3, charisma: 1, mind: 1,
            },
            CharClass::Mage => Attributes {
                strength: 1, dexterity: 2, intelligence: 6,
                luck: 2, charisma: 1, mind: 4,
            },
            CharClass::Custom => Attributes {
                strength: 3, dexterity: 3, intelligence: 3,
                luck: 3, charisma: 2, mind: 2,
            },
        }
    }

    /// Destrezas favoritas por defecto de cada clase.
    pub fn default_tag_skills(self) -> [Skill; 3] {
        match self {
            CharClass::Soldier => [Skill::Melee, Skill::Defense, Skill::Survival],
            CharClass::Archer => [Skill::Ranged, Skill::Evasion, Skill::Survival],
            CharClass::Mage => [Skill::Arcane, Skill::Evasion, Skill::Defense],
            CharClass::Custom => [Skill::Melee, Skill::Evasion, Skill::Survival],
        }
    }

    /// Don predefinido de cada clase (None para Custom).
    pub fn default_perk(self) -> Option<Perk> {
        match self {
            CharClass::Soldier => Some(Perk::Berserker),
            CharClass::Archer => Some(Perk::EagleEye),
            CharClass::Mage => Some(Perk::ArcaneFlow),
            CharClass::Custom => None,
        }
    }
}

// ══════════════════════════════════════════════════════
//  DONES (PERKS) — 5 en total
// ══════════════════════════════════════════════════════

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Perk {
    /// Berserker: Más daño cuanto menos HP te quede.
    Berserker,
    /// Ojo de Águila: Los ataques a distancia nunca fallan y +50% daño con arcos.
    EagleEye,
    /// Flujo Arcano: Los pergaminos no se consumen al usarlos (50% de chance).
    ArcaneFlow,
    /// Alma Afortunada: Duplica la suerte para loot y esquivar trampas.
    LuckySoul,
    /// Piel Dura: Reducción de daño plana de 2 en cada golpe recibido.
    ThickSkin,
}

impl Perk {
    pub const ALL: [Perk; 5] = [
        Perk::Berserker,
        Perk::EagleEye,
        Perk::ArcaneFlow,
        Perk::LuckySoul,
        Perk::ThickSkin,
    ];

    pub fn index(self) -> usize {
        match self {
            Perk::Berserker => 0,
            Perk::EagleEye => 1,
            Perk::ArcaneFlow => 2,
            Perk::LuckySoul => 3,
            Perk::ThickSkin => 4,
        }
    }
}

// ══════════════════════════════════════════════════════
//  DESTREZAS (SKILLS) — 6 en total
// ══════════════════════════════════════════════════════

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Skill {
    /// Cuerpo a cuerpo: daño melee +skill/5.
    Melee,
    /// A distancia: daño con arcos/varas +skill/5.
    Ranged,
    /// Defensa: reducción de daño recibido +skill/10.
    Defense,
    /// Evasión: +skill/4 % de esquivar.
    Evasion,
    /// Arcano: potencia de pergaminos +skill/5.
    Arcane,
    /// Supervivencia: curación extra de pociones +skill/5.
    Survival,
}

impl Skill {
    pub fn index(self) -> usize {
        match self {
            Skill::Melee => 0,
            Skill::Ranged => 1,
            Skill::Defense => 2,
            Skill::Evasion => 3,
            Skill::Arcane => 4,
            Skill::Survival => 5,
        }
    }
}

// ══════════════════════════════════════════════════════
//  FICHA DE PERSONAJE (resultado de la creación)
// ══════════════════════════════════════════════════════

#[derive(Debug, Clone)]
pub struct CharSheet {
    pub class: CharClass,
    pub attrs: Attributes,
    pub perk: Option<Perk>,
    pub skills: [i32; 6],       // Nivel actual de cada destreza (0+).
    pub tag_skills: [bool; 6],  // Cuáles están marcadas como "favoritas" (max 3).
}

impl CharSheet {
    /// Crea una ficha completamente por defecto (presets).
    pub fn from_class(class: CharClass) -> Self {
        let attrs = class.base_attrs();
        let perk = class.default_perk();
        let tags = class.default_tag_skills();

        let mut skills = [0i32; 6];
        let mut tag_skills = [false; 6];
        for &t in &tags {
            tag_skills[t.index()] = true;
            skills[t.index()] = 10; // Las tag skills empiezan en 10.
        }
        // Las no-tag empiezan en 5.
        for i in 0..6 {
            if !tag_skills[i] { skills[i] = 5; }
        }

        Self { class, attrs, perk, skills, tag_skills }
    }

    /// Genera una ficha aleatoria.
    pub fn random(rng: &mut Rng) -> Self {
        let class = CharClass::PRESETS[rng.range(0, 2) as usize];
        let mut sheet = Self::from_class(class);

        // Redistribuir 5 puntos al azar.
        for _ in 0..5 {
            match rng.range(0, 5) {
                0 => sheet.attrs.strength += 1,
                1 => sheet.attrs.dexterity += 1,
                2 => sheet.attrs.intelligence += 1,
                3 => sheet.attrs.luck += 1,
                4 => sheet.attrs.charisma += 1,
                _ => sheet.attrs.mind += 1,
            }
        }

        // Perk aleatorio.
        sheet.perk = Some(Perk::ALL[rng.range(0, 4) as usize]);

        // Tag skills aleatorias.
        sheet.tag_skills = [false; 6];
        let mut tagged = 0;
        while tagged < 3 {
            let idx = rng.range(0, 5) as usize;
            if !sheet.tag_skills[idx] {
                sheet.tag_skills[idx] = true;
                sheet.skills[idx] = 10;
                tagged += 1;
            }
        }
        for i in 0..6 {
            if !sheet.tag_skills[i] { sheet.skills[i] = 5; }
        }

        sheet
    }

    /// Número de tag skills activas.
    pub fn tag_count(&self) -> usize {
        self.tag_skills.iter().filter(|&&t| t).count()
    }

    /// Bonus de destreza al subir de nivel: tag skills suben 3, el resto 1.
    pub fn level_up_skills(&mut self) {
        for i in 0..6 {
            if self.tag_skills[i] {
                self.skills[i] += 3;
            } else {
                self.skills[i] += 1;
            }
        }
    }

    /// Retorna el valor de una destreza.
    pub fn skill_value(&self, s: Skill) -> i32 {
        self.skills[s.index()]
    }
}

// ══════════════════════════════════════════════════════
//  ESTADO DE LA PANTALLA DE CREACIÓN
// ══════════════════════════════════════════════════════

/// Fase de la creación de personaje.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChargenPhase {
    /// Elegir clase o aleatorio.
    ClassSelect,
    /// Distribuir puntos de atributo.
    Attributes,
    /// Elegir un Don.
    Perk,
    /// Elegir 3 destrezas favoritas.
    TagSkills,
    /// Resumen final; confirmar o volver.
    Summary,
}

/// Estado mutable de la pantalla de creación.
pub struct ChargenState {
    pub phase: ChargenPhase,
    pub cursor: usize,
    pub sheet: CharSheet,
    pub free_points: i32,
}

impl ChargenState {
    pub fn new() -> Self {
        Self {
            phase: ChargenPhase::ClassSelect,
            cursor: 0,
            sheet: CharSheet::from_class(CharClass::Soldier),
            free_points: 5,
        }
    }

    /// Selecciona una clase y avanza a la siguiente fase.
    pub fn select_class(&mut self, idx: usize) {
        match idx {
            0 => {
                self.sheet = CharSheet::from_class(CharClass::Soldier);
                self.free_points = 5;
                self.phase = ChargenPhase::Attributes;
            }
            1 => {
                self.sheet = CharSheet::from_class(CharClass::Archer);
                self.free_points = 5;
                self.phase = ChargenPhase::Attributes;
            }
            2 => {
                self.sheet = CharSheet::from_class(CharClass::Mage);
                self.free_points = 5;
                self.phase = ChargenPhase::Attributes;
            }
            3 => {
                // Custom: atributos genéricos, sin perk, sin tags.
                self.sheet = CharSheet::from_class(CharClass::Custom);
                self.free_points = 5;
                self.phase = ChargenPhase::Attributes;
            }
            _ => {
                // Aleatorio: generar todo y saltar al resumen.
                let mut rng = Rng::from_optional_seed(None);
                self.sheet = CharSheet::random(&mut rng);
                self.free_points = 0;
                self.phase = ChargenPhase::Summary;
            }
        }
        self.cursor = 0;
    }

    /// Incrementa el atributo seleccionado.
    pub fn attr_inc(&mut self) {
        if self.free_points <= 0 { return; }
        match self.cursor {
            0 => { self.sheet.attrs.strength += 1; self.free_points -= 1; }
            1 => { self.sheet.attrs.dexterity += 1; self.free_points -= 1; }
            2 => { self.sheet.attrs.intelligence += 1; self.free_points -= 1; }
            3 => { self.sheet.attrs.luck += 1; self.free_points -= 1; }
            4 => { self.sheet.attrs.charisma += 1; self.free_points -= 1; }
            5 => { self.sheet.attrs.mind += 1; self.free_points -= 1; }
            _ => {}
        }
    }

    /// Decrementa el atributo seleccionado (mínimo 1).
    pub fn attr_dec(&mut self) {
        let min = 1;
        match self.cursor {
            0 if self.sheet.attrs.strength > min => { self.sheet.attrs.strength -= 1; self.free_points += 1; }
            1 if self.sheet.attrs.dexterity > min => { self.sheet.attrs.dexterity -= 1; self.free_points += 1; }
            2 if self.sheet.attrs.intelligence > min => { self.sheet.attrs.intelligence -= 1; self.free_points += 1; }
            3 if self.sheet.attrs.luck > min => { self.sheet.attrs.luck -= 1; self.free_points += 1; }
            4 if self.sheet.attrs.charisma > min => { self.sheet.attrs.charisma -= 1; self.free_points += 1; }
            5 if self.sheet.attrs.mind > min => { self.sheet.attrs.mind -= 1; self.free_points += 1; }
            _ => {}
        }
    }

    /// Confirma atributos y pasa a la siguiente fase.
    pub fn confirm_attrs(&mut self) {
        if self.free_points > 0 { return; } // Debe gastar todos los puntos.
        if self.sheet.class == CharClass::Custom || self.sheet.perk.is_none() {
            self.phase = ChargenPhase::Perk;
        } else {
            self.phase = ChargenPhase::TagSkills;
        }
        self.cursor = 0;
    }

    /// Selecciona un perk.
    pub fn select_perk(&mut self, idx: usize) {
        if idx < 5 {
            self.sheet.perk = Some(Perk::ALL[idx]);
        }
        self.phase = ChargenPhase::TagSkills;
        self.cursor = 0;
    }

    /// Toggle una destreza como tag skill.
    pub fn toggle_tag(&mut self, idx: usize) {
        if idx >= 6 { return; }
        if self.sheet.tag_skills[idx] {
            // Quitar tag.
            self.sheet.tag_skills[idx] = false;
            self.sheet.skills[idx] = 5;
        } else if self.sheet.tag_count() < 3 {
            // Agregar tag.
            self.sheet.tag_skills[idx] = true;
            self.sheet.skills[idx] = 10;
        }
    }

    /// Confirma tag skills y pasa al resumen.
    pub fn confirm_tags(&mut self) {
        if self.sheet.tag_count() != 3 { return; }
        self.phase = ChargenPhase::Summary;
        self.cursor = 0;
    }

    /// Máximo del cursor según la fase actual.
    pub fn max_cursor(&self) -> usize {
        match self.phase {
            ChargenPhase::ClassSelect => 4, // Soldado, Arquero, Mago, Personalizado, Aleatorio
            ChargenPhase::Attributes => 5,  // 6 atributos (0-5)
            ChargenPhase::Perk => 4,        // 5 perks (0-4)
            ChargenPhase::TagSkills => 5,   // 6 skills (0-5)
            ChargenPhase::Summary => 1,     // Confirmar / Volver
        }
    }
}

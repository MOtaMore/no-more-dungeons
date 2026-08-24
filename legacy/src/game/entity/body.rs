//! Sistema de regiones corporales, heridas y puntería.
//!
//! Cada entidad (jugador y monstruos) tiene un `BodyState` con 6 regiones.
//! Al recibir daño, se elige la región impactada según la habilidad del atacante.
//! Las heridas causan penalizaciones de combate y movimiento.

use crate::game::rng::Rng;
use crate::game::item::item::WeaponKind;

// ══════════════════════════════════════════════════════
//  REGIONES CORPORALES
// ══════════════════════════════════════════════════════

/// Las 6 regiones corporales, mapeadas 1:1 con EquipSlot.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyRegion {
    Head,     // EquipSlot::Head     (índice 0)
    Torso,    // EquipSlot::Body     (índice 1)
    MainArm,  // EquipSlot::MainHand (índice 2)
    OffArm,   // EquipSlot::OffHand  (índice 3)
    Legs,     // EquipSlot::Legs     (índice 4)
    Feet,     // EquipSlot::Feet     (índice 5)
}

impl BodyRegion {
    pub const ALL: [BodyRegion; 6] = [
        BodyRegion::Head,
        BodyRegion::Torso,
        BodyRegion::MainArm,
        BodyRegion::OffArm,
        BodyRegion::Legs,
        BodyRegion::Feet,
    ];

    pub fn index(self) -> usize {
        match self {
            BodyRegion::Head => 0,
            BodyRegion::Torso => 1,
            BodyRegion::MainArm => 2,
            BodyRegion::OffArm => 3,
            BodyRegion::Legs => 4,
            BodyRegion::Feet => 5,
        }
    }

    pub fn from_index(i: usize) -> Self {
        match i {
            0 => BodyRegion::Head,
            1 => BodyRegion::Torso,
            2 => BodyRegion::MainArm,
            3 => BodyRegion::OffArm,
            4 => BodyRegion::Legs,
            _ => BodyRegion::Feet,
        }
    }

    /// Mapea al índice de EquipSlot (para verificar armadura en esa zona).
    pub fn equip_slot_index(self) -> usize {
        self.index()
    }

    /// Multiplicador de daño al impactar en esta región.
    pub fn damage_mult(self) -> f32 {
        match self {
            BodyRegion::Head => 1.5,
            BodyRegion::Torso => 1.0,
            BodyRegion::MainArm => 0.8,
            BodyRegion::OffArm => 0.8,
            BodyRegion::Legs => 0.7,
            BodyRegion::Feet => 0.6,
        }
    }
}

// ══════════════════════════════════════════════════════
//  NIVELES DE HERIDA
// ══════════════════════════════════════════════════════

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum InjuryLevel {
    Healthy = 0,  // Sin penalización
    Bruised = 1,  // Leve (-1). Se cura sola con turnos.
    Wounded = 2,  // Media (-2). Requiere poción o muchos turnos.
    Broken  = 3,  // Grave (-3). Solo poción.
}

impl InjuryLevel {
    /// Penalización numérica de esta herida.
    pub fn penalty(self) -> i32 {
        match self {
            InjuryLevel::Healthy => 0,
            InjuryLevel::Bruised => 1,
            InjuryLevel::Wounded => 2,
            InjuryLevel::Broken => 3,
        }
    }

    /// Turnos para que una Bruised se cure sola.
    pub fn natural_heal_turns(self) -> u32 {
        match self {
            InjuryLevel::Healthy => 0,
            InjuryLevel::Bruised => 15,
            InjuryLevel::Wounded => 60,
            InjuryLevel::Broken => 0, // No se cura sola.
        }
    }

    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => InjuryLevel::Healthy,
            1 => InjuryLevel::Bruised,
            2 => InjuryLevel::Wounded,
            _ => InjuryLevel::Broken,
        }
    }

    pub fn to_u8(self) -> u8 {
        self as u8
    }
}

// ══════════════════════════════════════════════════════
//  ESTADO CORPORAL
// ══════════════════════════════════════════════════════

/// Estado de heridas de las 6 regiones corporales de una entidad.
#[derive(Debug, Clone)]
pub struct BodyState {
    pub regions: [InjuryLevel; 6],
    /// Turnos restantes para curación natural de cada región.
    pub heal_timers: [u32; 6],
}

impl BodyState {
    pub fn healthy() -> Self {
        Self {
            regions: [InjuryLevel::Healthy; 6],
            heal_timers: [0; 6],
        }
    }

    pub fn injury(&self, region: BodyRegion) -> InjuryLevel {
        self.regions[region.index()]
    }

    /// Aplica una herida a una región. Solo empeora, nunca mejora.
    pub fn injure(&mut self, region: BodyRegion, level: InjuryLevel) {
        let idx = region.index();
        if level > self.regions[idx] {
            self.regions[idx] = level;
            self.heal_timers[idx] = level.natural_heal_turns();
        }
    }

    /// Avanza un turno de curación natural.
    pub fn tick_healing(&mut self) {
        for i in 0..6 {
            if self.regions[i] == InjuryLevel::Healthy { continue; }
            if self.heal_timers[i] > 0 {
                self.heal_timers[i] -= 1;
                if self.heal_timers[i] == 0 {
                    // Baja un nivel de herida.
                    self.regions[i] = match self.regions[i] {
                        InjuryLevel::Bruised => InjuryLevel::Healthy,
                        InjuryLevel::Wounded => InjuryLevel::Bruised,
                        InjuryLevel::Broken => InjuryLevel::Broken, // No se cura sola.
                        InjuryLevel::Healthy => InjuryLevel::Healthy,
                    };
                    // Si bajó a Bruised/Wounded, reiniciar timer.
                    if self.regions[i] != InjuryLevel::Healthy {
                        self.heal_timers[i] = self.regions[i].natural_heal_turns();
                    }
                }
            }
        }
    }

    /// Cura la herida más grave (usada por pociones).
    pub fn heal_worst(&mut self) {
        // Encontrar la región con peor herida.
        let worst_idx = self.regions.iter()
            .enumerate()
            .max_by_key(|(_, lvl)| **lvl)
            .map(|(i, _)| i);
        if let Some(i) = worst_idx {
            if self.regions[i] != InjuryLevel::Healthy {
                // Bajar un nivel.
                self.regions[i] = match self.regions[i] {
                    InjuryLevel::Broken => InjuryLevel::Wounded,
                    InjuryLevel::Wounded => InjuryLevel::Bruised,
                    InjuryLevel::Bruised => InjuryLevel::Healthy,
                    InjuryLevel::Healthy => InjuryLevel::Healthy,
                };
                self.heal_timers[i] = self.regions[i].natural_heal_turns();
            }
        }
    }

    /// ¿Tiene alguna herida?
    pub fn has_any_injury(&self) -> bool {
        self.regions.iter().any(|&lvl| lvl != InjuryLevel::Healthy)
    }

    // ── Penalizaciones calculadas ──

    /// Penalización de ATK por herida en brazo principal.
    pub fn attack_penalty(&self) -> i32 {
        self.regions[BodyRegion::MainArm.index()].penalty()
    }

    /// Penalización de DEF por herida en brazo secundario.
    pub fn defense_penalty(&self) -> i32 {
        self.regions[BodyRegion::OffArm.index()].penalty()
    }

    /// Penalización de DEX por herida en piernas.
    pub fn dexterity_penalty(&self) -> i32 {
        self.regions[BodyRegion::Legs.index()].penalty()
    }

    /// Probabilidad (%) de fallar movimiento por herida en pies.
    pub fn move_fail_chance(&self) -> i32 {
        self.regions[BodyRegion::Feet.index()].penalty() * 8
    }

    /// Probabilidad (%) de perder turno por aturdimiento (cabeza herida).
    pub fn stun_chance(&self) -> i32 {
        match self.regions[BodyRegion::Head.index()] {
            InjuryLevel::Healthy => 0,
            InjuryLevel::Bruised => 5,
            InjuryLevel::Wounded => 12,
            InjuryLevel::Broken => 20,
        }
    }

}

// ══════════════════════════════════════════════════════
//  PUNTERÍA — Distribución de impacto por habilidad
// ══════════════════════════════════════════════════════

/// Pesos base de impacto por región (suman 100).
/// Un atacante poco hábil tiende a dar al torso/piernas.
const BASE_WEIGHTS: [i32; 6] = [
    5,   // Head     — difícil de acertar
    35,  // Torso    — objetivo grande, fácil
    15,  // MainArm
    15,  // OffArm
    20,  // Legs
    10,  // Feet
];

/// Bonus de peso hacia cabeza/torso por punto de habilidad relevante.
/// Un atacante experto redirige sus golpes a zonas vitales.
const SKILL_HEAD_BONUS: i32 = 2;  // +2% cabeza por punto de skill
const SKILL_TORSO_BONUS: i32 = 1; // +1% torso por punto de skill

/// Elige qué región corporal recibe el impacto.
///
/// `relevant_skill`: nivel de la skill relevante (Melee para melee, Ranged para arcos).
/// `weapon`: tipo de arma (si existe), modifica la distribución.
pub fn roll_hit_region(
    relevant_skill: i32,
    weapon: Option<WeaponKind>,
    rng: &mut Rng,
) -> BodyRegion {
    let mut weights = BASE_WEIGHTS;

    // Puntería: más skill → más golpes a cabeza/torso.
    let head_extra = (relevant_skill * SKILL_HEAD_BONUS).min(25);
    let torso_extra = (relevant_skill * SKILL_TORSO_BONUS).min(15);
    weights[0] += head_extra;
    weights[1] += torso_extra;
    // Compensar restando de piernas y pies.
    weights[4] = (weights[4] - head_extra / 2).max(5);
    weights[5] = (weights[5] - torso_extra).max(2);

    // Modificadores por tipo de arma.
    match weapon {
        Some(WeaponKind::Dagger) => {
            // Dagas apuntan más al torso (apuñalada).
            weights[1] += 10;
            weights[4] -= 5;
            weights[5] -= 5;
        }
        Some(WeaponKind::Bow) => {
            // Arcos concentran en torso (blanco grande a distancia).
            weights[1] += 8;
            weights[2] -= 3;
            weights[3] -= 3;
        }
        Some(WeaponKind::Mace | WeaponKind::MorningStar) => {
            // Contundentes: menos cabeza, más brazos/piernas.
            weights[0] -= 3;
            weights[2] += 5;
            weights[4] += 5;
        }
        _ => {}
    }

    // Asegurar mínimos.
    for w in weights.iter_mut() {
        if *w < 1 { *w = 1; }
    }

    // Roll ponderado.
    let total: i32 = weights.iter().sum();
    let mut roll = rng.range(0, total - 1);
    for (i, &w) in weights.iter().enumerate() {
        roll -= w;
        if roll < 0 {
            return BodyRegion::from_index(i);
        }
    }
    BodyRegion::Torso // fallback
}

// ══════════════════════════════════════════════════════
//  DETERMINAR HERIDA POR DAÑO RECIBIDO
// ══════════════════════════════════════════════════════

/// Determina el nivel de herida según el daño recibido y la defensa de la zona.
///
/// `damage`: daño después de aplicar multiplicador de región.
/// `armor_def`: defensa de la pieza de armadura en esa zona (0 si desnudo).
pub fn determine_injury(damage: i32, armor_def: i32, rng: &mut Rng) -> InjuryLevel {
    // Daño neto que causa herida (armadura absorbe parte).
    let effective = (damage - armor_def / 2).max(0);

    if effective <= 1 {
        // Golpe amortiguado: baja probabilidad de magullar.
        if rng.range(0, 99) < 20 {
            InjuryLevel::Bruised
        } else {
            InjuryLevel::Healthy
        }
    } else if effective <= 4 {
        // Golpe moderado.
        let roll = rng.range(0, 99);
        if roll < 50 { InjuryLevel::Bruised }
        else { InjuryLevel::Wounded }
    } else if effective <= 8 {
        // Golpe fuerte.
        let roll = rng.range(0, 99);
        if roll < 30 { InjuryLevel::Bruised }
        else if roll < 75 { InjuryLevel::Wounded }
        else { InjuryLevel::Broken }
    } else {
        // Golpe devastador.
        let roll = rng.range(0, 99);
        if roll < 20 { InjuryLevel::Wounded }
        else { InjuryLevel::Broken }
    }
}

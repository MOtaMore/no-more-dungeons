//! Constantes del juego centralizadas.
//!
//! Todos los "números mágicos" que antes estaban dispersos por el código
//! se reúnen aquí para facilitar el balanceo y la configuración.

// ══════════════════════════════════════════════════════
//  CAMPO DE VISIÓN
// ══════════════════════════════════════════════════════

/// Radio de visión del jugador (en celdas).
pub const FOV_RADIUS: i32 = 8;

// ══════════════════════════════════════════════════════
//  COMBATE
// ══════════════════════════════════════════════════════

/// Chance máxima de esquivar un ataque (%).
pub const MAX_DODGE_CHANCE: i32 = 30;

/// Multiplicador de DES del defensor para chance de esquiva (% por punto).
pub const DODGE_PER_DEX: i32 = 3;

/// Variación de daño: rango [DAMAGE_VAR_MIN, DAMAGE_VAR_MAX].
pub const DAMAGE_VAR_MIN: i32 = -1;
pub const DAMAGE_VAR_MAX: i32 = 2;

/// Daño mínimo si el ataque no es esquivado.
pub const MIN_HIT_DAMAGE: i32 = 1;

/// Probabilidad de crítico por punto de DES del atacante (%).
pub const CRIT_PER_DEX: i32 = 2;

/// Probabilidad máxima de golpe crítico (%).
pub const MAX_CRIT_CHANCE: i32 = 25;

/// Multiplicador de daño crítico (numerador / denominador = 3/2 = 1.5×).
pub const CRIT_MULT_NUM: i32 = 3;
pub const CRIT_MULT_DEN: i32 = 2;

/// Reducción plana de daño del perk ThickSkin.
pub const THICK_SKIN_DR: i32 = 2;

/// Divisor del HP faltante para el bonus de Berserker.
pub const BERSERKER_MISSING_HP_DIV: i32 = 5;

/// Alcance máximo de ataques a distancia (en tiles).
pub const RANGED_ATTACK_RANGE: i32 = 6;

// ══════════════════════════════════════════════════════
//  SKILLS — Divisores de bonus
// ══════════════════════════════════════════════════════

/// Melee/Ranged: +skill/DIV al ataque.
pub const SKILL_ATTACK_DIV: i32 = 5;

/// Defense: +skill/DIV a la defensa.
pub const SKILL_DEFENSE_DIV: i32 = 10;

/// Evasion: +skill/DIV a la destreza para esquivar.
pub const SKILL_EVASION_DIV: i32 = 4;

/// Arcane: +skill/DIV al daño de pergaminos.
pub const SKILL_ARCANE_DIV: i32 = 5;

/// Survival: +skill/DIV a la curación de pociones.
pub const SKILL_SURVIVAL_DIV: i32 = 5;

// ══════════════════════════════════════════════════════
//  MONSTRUOS — Escalado por profundidad
// ══════════════════════════════════════════════════════

/// HP extra por nivel de profundidad.
pub const MONSTER_HP_PER_DEPTH: i32 = 3;

/// Ataque extra por nivel de profundidad.
pub const MONSTER_ATK_PER_DEPTH: i32 = 1;

/// Defensa extra por nivel de profundidad.
pub const MONSTER_DEF_PER_DEPTH: i32 = 1;

/// Rango de monstruos a generar por sala (0..=MAX).
pub const MONSTERS_PER_ROOM_MAX: i32 = 3;

// ══════════════════════════════════════════════════════
//  JUGADOR
// ══════════════════════════════════════════════════════

/// HP iniciales del jugador.
pub const PLAYER_BASE_HP: i32 = 30;

/// Ataque base del jugador.
pub const PLAYER_BASE_ATK: i32 = 5;

/// Defensa base del jugador.
pub const PLAYER_BASE_DEF: i32 = 2;

/// XP para subir al nivel 2.
pub const PLAYER_BASE_XP_NEXT: i32 = 20;

/// HP ganados por nivel.
pub const PLAYER_HP_PER_LEVEL: i32 = 3;

/// Curación al descender de planta (fracción del max_hp).
pub const DESCEND_HEAL_FRACTION: i32 = 4;

// ══════════════════════════════════════════════════════
//  INVENTARIO Y PESO
// ══════════════════════════════════════════════════════

/// Slots base de la mochila.
pub const BAG_BASE_SIZE: i32 = 20;

/// Peso base del inventario.
pub const BAG_BASE_WEIGHT: f32 = 20.0;

/// Peso extra por punto de FUE.
pub const WEIGHT_PER_STR: f32 = 5.0;

/// Umbral de peso (fracción) a partir del cual hay penalización.
pub const WEIGHT_PENALTY_THRESHOLD: f32 = 0.8;

/// Fallo de movimiento máximo (%) a peso máximo.
pub const WEIGHT_FAIL_MAX_PCT: f32 = 50.0;

/// Penalización mínima (nunca menor a esto).
pub const WEIGHT_PENALTY_MIN: f32 = 0.3;

// ══════════════════════════════════════════════════════
//  ECONOMÍA (NPCs)
// ══════════════════════════════════════════════════════

/// Oro mínimo del mercader al inicio de la partida.
pub const MERCHANT_GOLD_MIN: i32 = 260;

/// Oro máximo del mercader al inicio de la partida.
pub const MERCHANT_GOLD_MAX: i32 = 480;

/// Costo por punto de durabilidad faltante (herrero, hierro/armas).
pub const BLACKSMITH_REPAIR_COST_PER_POINT: i32 = 5;

/// Costo de mejora del herrero.
pub const BLACKSMITH_IMPROVE_COST: i32 = 20;

/// Costo por punto de durabilidad faltante (costurera, tela/cuero).
pub const SEAMSTRESS_REPAIR_COST_PER_POINT: i32 = 3;

/// Costo de mejora de la costurera.
pub const SEAMSTRESS_IMPROVE_COST: i32 = 15;

/// Costo base de la mejora de mochila (se duplica cada vez).
pub const BAG_UPGRADE_BASE_COST: i32 = 25;

/// Slots ganados por mejora de mochila.
pub const BAG_UPGRADE_SIZE_BONUS: i32 = 5;

/// Peso ganado por mejora de mochila.
pub const BAG_UPGRADE_WEIGHT_BONUS: f32 = 5.0;

// ══════════════════════════════════════════════════════
//  DUNGEON
// ══════════════════════════════════════════════════════

/// Probabilidad (%) de cofre por sala.
pub const CHEST_SPAWN_CHANCE: i32 = 40;

/// Probabilidad (%) de sala especial (herrero/tienda/costurera).
pub const SPECIAL_ROOM_CHANCE: i32 = 8;

// ══════════════════════════════════════════════════════
//  POCIONES
// ══════════════════════════════════════════════════════

/// Curación base de la poción de curación.
pub const POTION_HEAL_AMOUNT: i32 = 15;

/// Daño de la poción de veneno.
pub const POTION_POISON_DAMAGE: i32 = 15;

/// INT mínima para leer pergaminos.
pub const SCROLL_MIN_INT: i32 = 3;

/// INT mínima para elegir objetivo del pergamino de encantamiento.
pub const ENCHANT_CHOOSE_INT: i32 = 5;

/// Chance (%) del perk ArcaneFlow de preservar el pergamino.
pub const ARCANE_FLOW_CHANCE: i32 = 50;

// ══════════════════════════════════════════════════════
//  PERGAMINOS — Fórmulas de daño
// ══════════════════════════════════════════════════════

/// Multiplicador de INT para daño de Fireball.
pub const FIREBALL_INT_MULT: i32 = 3;

/// Multiplicador de INT para daño de Lightning.
pub const LIGHTNING_INT_MULT: i32 = 4;

// ══════════════════════════════════════════════════════
//  LOG
// ══════════════════════════════════════════════════════

/// Máximo de mensajes en el log.
pub const LOG_MAX_MESSAGES: usize = 200;

// ══════════════════════════════════════════════════════
//  IDENTIFICACIÓN DE ITEMS
// ══════════════════════════════════════════════════════

/// INT mínima para ver si un item está maldito.
pub const CURSED_DETECT_INT: i32 = 5;

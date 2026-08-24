// ══════════════════════════════════════════════════════
//  SISTEMA DE LOCALIZACIÓN
// ══════════════════════════════════════════════════════

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Language {
    Spanish,
    English,
    Portuguese,
    German,
}

impl Language {
    pub fn name(self) -> &'static str {
        match self {
            Language::Spanish => "Español",
            Language::English => "English",
            Language::Portuguese => "Português",
            Language::German => "Deutsch",
        }
    }

    pub fn next(self) -> Language {
        match self {
            Language::Spanish => Language::English,
            Language::English => Language::Portuguese,
            Language::Portuguese => Language::German,
            Language::German => Language::Spanish,
        }
    }

    pub fn prev(self) -> Language {
        match self {
            Language::Spanish => Language::German,
            Language::English => Language::Spanish,
            Language::Portuguese => Language::English,
            Language::German => Language::Portuguese,
        }
    }
}

/// Helper: reemplaza {0}, {1}, {2} en un template.
pub fn fmt1(t: &str, a: &str) -> String {
    t.replace("{0}", a)
}

pub fn fmt2(t: &str, a: &str, b: &str) -> String {
    t.replace("{0}", a).replace("{1}", b)
}

pub fn fmt3(t: &str, a: &str, b: &str, c: &str) -> String {
    t.replace("{0}", a).replace("{1}", b).replace("{2}", c)
}

/// Todas las cadenas de texto traducibles.
pub struct Locale {
    // ── Menú ──
    pub play: &'static str,
    pub settings: &'static str,
    pub exit: &'static str,
    pub new_game: &'static str,
    pub seed_label: &'static str,
    pub seed_hint: &'static str,
    pub random_key: &'static str,
    pub start_enter: &'static str,
    pub back_esc: &'static str,
    pub music_volume: &'static str,
    pub language_label: &'static str,
    pub crt_label: &'static str,

    // ── UI del juego ──
    pub stats: &'static str,
    pub floor_label: &'static str,
    pub turn_label: &'static str,
    pub level_label: &'static str,
    pub messages: &'static str,
    pub visible_label: &'static str,
    pub game_over_text: &'static str,
    pub player_name: &'static str,
    pub quit_hint: &'static str,
    pub equipment_title: &'static str,
    pub bag_title: &'static str,
    pub empty_slot: &'static str,
    pub empty_bag: &'static str,
    pub unequip_hint: &'static str,
    pub close_hint: &'static str,
    pub equip_drop_hint: &'static str,
    pub use_drop_hint: &'static str,

    // Atributos
    pub str_label: &'static str,
    pub dex_label: &'static str,
    pub int_label: &'static str,
    pub lck_label: &'static str,

    // Combate (tooltips / comparación)
    pub dmg_label: &'static str,
    pub def_label: &'static str,
    pub atk_label: &'static str,
    pub hp_label: &'static str,
    pub xp_label: &'static str,

    // Slots
    pub slot_head: &'static str,
    pub slot_body: &'static str,
    pub slot_main_hand: &'static str,
    pub slot_off_hand: &'static str,
    pub slot_legs: &'static str,
    pub slot_feet: &'static str,

    // ── Mensajes dinámicos (con {0}, {1}, {2}) ──
    pub intro: &'static str,
    pub controls_intro: &'static str,
    pub you_wait: &'static str,
    pub open_door: &'static str,
    pub too_heavy: &'static str,
    pub no_chest: &'static str,
    pub no_stairs: &'static str,
    pub not_enough_int: &'static str,
    pub cursed_stuck: &'static str,     // {0}=name
    pub nothing_equipped: &'static str,
    pub cant_equip: &'static str,
    pub invalid_idx: &'static str,

    // Combate
    pub monster_dodges: &'static str,   // {0}=name
    pub no_damage_to: &'static str,     // {0}=name
    pub monster_dies: &'static str,     // {0}=name {1}=xp
    pub level_up: &'static str,        // {0}=level
    pub you_dodge: &'static str,        // {0}=name
    pub monster_no_dmg: &'static str,   // {0}=name
    pub death_msg: &'static str,        // {0}=floor {1}=turns

    // Escaleras
    pub descend: &'static str,          // {0}=floor
    pub heal_msg: &'static str,         // {0}=hp

    // Cofres
    pub item_no_space: &'static str,    // {0}=name
    pub chest_title: &'static str,
    pub chest_your_inv: &'static str,
    pub chest_empty: &'static str,
    pub chest_take_hint: &'static str,
    pub chest_store_hint: &'static str,
    pub chest_close_hint: &'static str,
    pub chest_tab_hint: &'static str,
    pub chest_stored: &'static str,     // {0}=name
    pub chest_taken: &'static str,      // {0}=name

    // Inventario
    pub equip_msg: &'static str,        // {0}=name
    pub unequip_msg: &'static str,      // {0}=name
    pub drop_msg: &'static str,         // {0}=name
    pub drink_heal: &'static str,       // {0}=name
    pub drink_str: &'static str,        // {0}=name
    pub drink_dex: &'static str,        // {0}=name
    pub drink_lck: &'static str,        // {0}=name
    pub drink_poison: &'static str,     // {0}=name
    pub drink_weakness: &'static str,   // {0}=name
    pub drink_blind: &'static str,      // {0}=name
    pub drink_decay: &'static str,      // {0}=name
    pub potion_identified: &'static str, // {0}=real_name
    pub scroll_fire: &'static str,      // {0}=name {1}=dmg {2}=kills
    pub scroll_teleport: &'static str,  // {0}=name
    pub scroll_teleport_fail: &'static str,
    pub scroll_map: &'static str,       // {0}=name
    pub scroll_lightning: &'static str, // {0}=name {1}=dmg {2}=monster
    pub scroll_enchant: &'static str,   // {0}=name {1}=item
    pub no_visible_enemy: &'static str,
    pub nothing_to_enchant: &'static str,
    pub enchant_prompt: &'static str,
    pub enchant_title: &'static str,
    pub enchant_select: &'static str,
    pub enchant_hint: &'static str,
    pub no_ranged_weapon: &'static str,
    pub no_target_in_range: &'static str,
    pub targeting_hint: &'static str,
    pub identify_prompt: &'static str,
    pub identify_title: &'static str,
    pub identify_select: &'static str,
    pub identify_hint: &'static str,
    pub item_identified: &'static str,  // {0}=name
    pub item_is_cursed: &'static str,   // {0}=name
    pub item_is_safe: &'static str,     // {0}=name
    pub nothing_to_identify: &'static str,

    // Nombres reales de pociones
    pub pot_healing: &'static str,
    pub pot_strength: &'static str,
    pub pot_speed: &'static str,
    pub pot_luck: &'static str,
    pub pot_poison: &'static str,
    pub pot_weakness: &'static str,
    pub pot_blindness: &'static str,
    pub pot_decay: &'static str,
    // Descripciones de pociones
    pub pot_healing_desc: &'static str,
    pub pot_strength_desc: &'static str,
    pub pot_speed_desc: &'static str,
    pub pot_luck_desc: &'static str,
    pub pot_poison_desc: &'static str,
    pub pot_weakness_desc: &'static str,
    pub pot_blindness_desc: &'static str,
    pub pot_decay_desc: &'static str,
    pub pot_unknown_desc: &'static str,

    // Materiales

    // Materiales de arma

    // Tipos de arma

    // Empuñadura
    pub two_hand_block: &'static str,
    pub cursed_blocks_offhand: &'static str, // {0}=name

    // Pausa y guardado
    pub pause_title: &'static str,
    pub continue_game: &'static str,
    pub save_and_quit: &'static str,
    pub continue_saved: &'static str,

    // Durabilidad y economía
    pub item_broke: &'static str,       // {0}=name
    pub gold_label: &'static str,
    pub gold_unit: &'static str,
    pub not_enough_gold: &'static str,

    // Herrero
    pub blacksmith_title: &'static str,
    pub blacksmith_repair: &'static str,
    pub blacksmith_improve: &'static str,
    pub blacksmith_leave: &'static str,
    pub nothing_to_repair: &'static str,
    pub item_repaired: &'static str,    // {0}=name
    pub item_improved: &'static str,    // {0}=name {1}=stat

    // Comerciante
    pub merchant_title: &'static str,
    pub merchant_hint: &'static str,
    pub item_sold: &'static str,        // {0}=name {1}=gold
    pub item_bought: &'static str,      // {0}=name {1}=gold
    pub merchant_empty: &'static str,
    pub merchant_no_gold: &'static str,
    pub merchant_stock_empty: &'static str,
    pub merchant_gold_label: &'static str,
    pub merchant_tab_sell: &'static str,
    pub merchant_tab_buy: &'static str,

    // Costurera
    pub seamstress_title: &'static str,
    pub seamstress_repair: &'static str,
    pub seamstress_improve: &'static str,
    pub seamstress_leave: &'static str,
    pub seamstress_upgrade_bag: &'static str,
    pub seamstress_wrong_material: &'static str,
    pub blacksmith_wrong_material: &'static str,
    pub bag_upgraded: &'static str,     // {0}=new_capacity

    // Salas especiales
    pub interact_hint: &'static str,

    // Teclas / Key bindings
    pub keybindings_title: &'static str,
    pub press_key_hint: &'static str,
    pub reset_keys: &'static str,

    // Nombres de acciones
    pub act_move_up: &'static str,
    pub act_move_down: &'static str,
    pub act_move_left: &'static str,
    pub act_move_right: &'static str,
    pub act_wait: &'static str,
    pub act_inventory: &'static str,
    pub act_interact: &'static str,

    // ── Creación de personaje ──
    pub chargen_title: &'static str,
    pub chargen_class: &'static str,
    pub chargen_attrs: &'static str,
    pub chargen_perk: &'static str,
    pub chargen_tags: &'static str,
    pub chargen_free_pts: &'static str,   // "Puntos libres: {0}"
    pub chargen_random: &'static str,
    pub chargen_custom: &'static str,
    pub chargen_tag: &'static str,         // "(FAV)"

    // Clases
    pub class_soldier: &'static str,
    pub class_archer: &'static str,
    pub class_mage: &'static str,

    // Atributos nuevos
    pub cha_label: &'static str,
    pub mnd_label: &'static str,

    // Dones
    pub perk_berserker: &'static str,
    pub perk_berserker_desc: &'static str,
    pub perk_eagle_eye: &'static str,
    pub perk_eagle_eye_desc: &'static str,
    pub perk_arcane_flow: &'static str,
    pub perk_arcane_flow_desc: &'static str,
    pub perk_lucky_soul: &'static str,
    pub perk_lucky_soul_desc: &'static str,
    pub perk_thick_skin: &'static str,
    pub perk_thick_skin_desc: &'static str,

    // Destrezas
    pub skill_melee: &'static str,
    pub skill_ranged: &'static str,
    pub skill_defense: &'static str,
    pub skill_evasion: &'static str,
    pub skill_arcane: &'static str,
    pub skill_survival: &'static str,

    // Calificaciones de atributos (chargen)
    pub rating_terrible: &'static str,
    pub rating_bad: &'static str,
    pub rating_normal: &'static str,
    pub rating_good: &'static str,
    pub rating_great: &'static str,
    pub rating_grand: &'static str,
    pub rating_heroic: &'static str,

    // Chargen navigation hints
    pub cg_nav_select: &'static str,
    pub cg_nav_attrs: &'static str,
    pub cg_nav_attrs_done: &'static str,
    pub cg_nav_perk: &'static str,
    pub cg_nav_tags: &'static str,
    pub cg_nav_tags_done: &'static str,
    pub cg_nav_summary: &'static str,

    // Chargen misc
    pub perk_label: &'static str,

    // Menu/settings navigation hints
    pub menu_hint: &'static str,
    pub settings_hint: &'static str,
    pub keybind_hint: &'static str,
    pub chargen_done: &'static str,
    pub nav_select_hint: &'static str,

    // Regiones corporales
    pub body_head: &'static str,
    pub body_torso: &'static str,
    pub body_main_arm: &'static str,
    pub body_off_arm: &'static str,
    pub body_legs: &'static str,
    pub body_feet: &'static str,

    // Heridas
    pub injury_healthy: &'static str,
    pub injury_bruised: &'static str,
    pub injury_wounded: &'static str,
    pub injury_broken: &'static str,

    // Combate con regiones
    pub hit_monster_body: &'static str,     // {0}=name {1}=region {2}=dmg
    pub monster_hits_body: &'static str,    // {0}=name {1}=region {2}=dmg
    pub critical_hit_player: &'static str,  // jugador hace crítico
    pub critical_hit_monster: &'static str, // {0}=name, monstruo hace crítico
    pub feet_injured_stumble: &'static str,

    // Jefes
    pub boss_revives: &'static str,
    pub boss_summons_rats: &'static str,
    pub boss_throws_debris: &'static str,
    pub debris_hits_you: &'static str, // {0}=damage
    pub necro_ranged: &'static str,    // {0}=name, {1}=damage
    pub goblin_steals: &'static str,   // {0}=goblin, {1}=item
    pub goblin_drops: &'static str,    // {0}=item
    pub soul_awakens: &'static str,

    // Fin de demo
    pub demo_end_title: &'static str,
    pub demo_end_zone: &'static str,
    pub demo_end_depth: &'static str,
    pub demo_end_level: &'static str,
    pub demo_end_turns: &'static str,
    pub demo_end_gold: &'static str,
    pub demo_end_thanks: &'static str,
    pub demo_end_press_key: &'static str,

    // Bounty (cazadores)
    pub bounty_accepted: &'static str,      // {0}=monster
    pub bounty_completed: &'static str,     // {0}=monster
    pub bounty_reward: &'static str,        // {0}=gold
    pub bounty_lost: &'static str,
}

use crate::game::entity::body::{BodyRegion, InjuryLevel};

impl Locale {
    pub fn body_region_name(&self, region: BodyRegion) -> &'static str {
        match region {
            BodyRegion::Head => self.body_head,
            BodyRegion::Torso => self.body_torso,
            BodyRegion::MainArm => self.body_main_arm,
            BodyRegion::OffArm => self.body_off_arm,
            BodyRegion::Legs => self.body_legs,
            BodyRegion::Feet => self.body_feet,
        }
    }

    pub fn injury_name(&self, level: InjuryLevel) -> &'static str {
        match level {
            InjuryLevel::Healthy => self.injury_healthy,
            InjuryLevel::Bruised => self.injury_bruised,
            InjuryLevel::Wounded => self.injury_wounded,
            InjuryLevel::Broken => self.injury_broken,
        }
    }
}

pub fn locale(lang: Language) -> &'static Locale {
    match lang {
        Language::Spanish => &ES,
        Language::English => &EN,
        Language::Portuguese => &PT,
        Language::German => &DE,
    }
}

pub fn slot_name(index: usize, lang: Language) -> &'static str {
    let l = locale(lang);
    match index {
        0 => l.slot_head,
        1 => l.slot_body,
        2 => l.slot_main_hand,
        3 => l.slot_off_hand,
        4 => l.slot_legs,
        _ => l.slot_feet,
    }
}

/// Retorna el nombre traducido de una acción (por índice en GameAction::ALL).
pub fn action_name(index: usize, loc: &Locale) -> &'static str {
    match index {
        0 => loc.act_move_up,
        1 => loc.act_move_down,
        2 => loc.act_move_left,
        3 => loc.act_move_right,
        4 => loc.act_wait,
        5 => loc.act_inventory,
        _ => loc.act_interact,
    }
}

pub fn perk_name(index: usize, loc: &Locale) -> &'static str {
    match index {
        0 => loc.perk_berserker,
        1 => loc.perk_eagle_eye,
        2 => loc.perk_arcane_flow,
        3 => loc.perk_lucky_soul,
        _ => loc.perk_thick_skin,
    }
}

pub fn perk_desc(index: usize, loc: &Locale) -> &'static str {
    match index {
        0 => loc.perk_berserker_desc,
        1 => loc.perk_eagle_eye_desc,
        2 => loc.perk_arcane_flow_desc,
        3 => loc.perk_lucky_soul_desc,
        _ => loc.perk_thick_skin_desc,
    }
}

pub fn skill_name(index: usize, loc: &Locale) -> &'static str {
    match index {
        0 => loc.skill_melee,
        1 => loc.skill_ranged,
        2 => loc.skill_defense,
        3 => loc.skill_evasion,
        4 => loc.skill_arcane,
        _ => loc.skill_survival,
    }
}

// ══════════════════════════════════════════════════════
//  ESPAÑOL
// ══════════════════════════════════════════════════════
static ES: Locale = Locale {
    play: "Jugar",
    settings: "Configuración",
    exit: "Salir",
    new_game: "Nueva Partida",
    seed_label: "Semilla:",
    seed_hint: "1-12 caracteres o",
    random_key: "[R] Aleatorio",
    start_enter: "[Enter] Comenzar",
    back_esc: "[Esc] Volver",
    music_volume: "Volumen:",
    language_label: "Idioma:",
    crt_label: "Efecto CRT:",

    stats: "Stats",
    floor_label: "Planta:",
    turn_label: "Turno:",
    level_label: "Nivel:",
    messages: "Mensajes",
    visible_label: "Visible:",
    game_over_text: "== GAME OVER ==",
    player_name: "@  Jugador",
    quit_hint: "[Esc] Salir",
    equipment_title: "Equipo",
    bag_title: "Mochila",
    empty_slot: "(vacío)",
    empty_bag: "(vacía)",
    unequip_hint: "[1-6] Desequipar",
    close_hint: "[I] Cerrar",
    equip_drop_hint: "[Enter] Equipar [D] Tirar [A] Info",
    use_drop_hint: "[Enter] Usar [D] Tirar [A] Info",

    str_label: "FUE",
    dex_label: "DES",
    int_label: "INT",
    lck_label: "SUE",

    dmg_label: "DAÑ",
    def_label: "DEF",
    atk_label: "ATQ",
    hp_label: "PV",
    xp_label: "EXP",

    slot_head: "Cabeza",
    slot_body: "Cuerpo",
    slot_main_hand: "Mano Princ.",
    slot_off_hand: "Mano Sec.",
    slot_legs: "Piernas",
    slot_feet: "Pies",

    intro: "Despiertas en una mazmorra oscura...",
    controls_intro: "WASD:mover | [I]nventario | [Enter] interactuar",
    you_wait: "Esperas un momento...",
    open_door: "Abres la puerta.",
    too_heavy: "Llevas demasiado peso, te cuesta moverte...",
    no_chest: "No hay ningún cofre aquí.",
    no_stairs: "No hay escaleras aquí.",
    not_enough_int: "No tienes suficiente INT para leer pergaminos (necesitas 3).",
    cursed_stuck: "¡{0} está maldito y no puedes quitártelo!",
    nothing_equipped: "No hay nada equipado en ese slot.",
    cant_equip: "Este item no se puede equipar.",
    invalid_idx: "Índice inválido.",

    monster_dodges: "El {0} esquiva tu ataque.",
    no_damage_to: "Atacas al {0} pero no le haces daño.",
    monster_dies: "¡El {0} cae derrotado! (+{1} XP)",
    level_up: "¡Nivel {0}! HP restaurado. Un atributo sube.",
    you_dodge: "¡Esquivas el ataque del {0}!",
    monster_no_dmg: "El {0} te ataca pero no te hace daño.",
    death_msg: "¡Has muerto en la planta {0} tras {1} turnos!",

    descend: "Desciendes a la planta {0}...",
    heal_msg: "El aire cambia. Recuperas {0} HP.",

    item_no_space: "  ¡No cabe {0}! (sin espacio/peso)",
    chest_title: "Cofre",
    chest_your_inv: "Tu Inventario",
    chest_empty: "(vacío)",
    chest_take_hint: "[Enter] Tomar",
    chest_store_hint: "[Enter] Guardar",
    chest_close_hint: "[Esc] Cerrar",
    chest_tab_hint: "[Tab] Cambiar",
    chest_stored: "Guardas: {0}",
    chest_taken: "Tomas: {0}",

    equip_msg: "Equipas: {0}",
    unequip_msg: "Desequipas: {0}",
    drop_msg: "Tiras: {0}",
    drink_heal: "Bebes {0}. +{1} HP.",
    drink_str: "Bebes {0}. ¡FUE +1!",
    drink_dex: "Bebes {0}. ¡DES +1!",
    drink_lck: "Bebes {0}. ¡SUE +1!",
    drink_poison: "¡Bebes {0}! ¡Es venenosa! -{1} HP.",
    drink_weakness: "¡Bebes {0}! Te sientes débil... FUE -1.",
    drink_blind: "¡Bebes {0}! Tu visión se nubla... INT -2.",
    drink_decay: "¡Bebes {0}! Tus músculos se entumecen... DES -1.",
    potion_identified: "Ahora reconoces: {0}.",
    scroll_fire: "¡{0}! {1} daño a enemigos visibles ({2} muertos).",
    scroll_teleport: "¡{0}! Te teletransportas a otro lugar.",
    scroll_teleport_fail: "El pergamino brilla... pero nada ocurre.",
    scroll_map: "¡{0}! El mapa se revela ante tus ojos.",
    scroll_lightning: "¡{0}! Un rayo cae sobre {2} causando {1} daño.",
    scroll_enchant: "¡{0}! {1} brilla con nueva energía.",
    no_visible_enemy: "No hay enemigos visibles.",
    nothing_to_enchant: "No tienes nada equipado para encantar.",
    enchant_prompt: "Selecciona un equipo para encantar.",
    enchant_title: "Encantar",
    enchant_select: "\u{25b8} Elige un equipo y pulsa [Enter]:",
    enchant_hint: "[Enter] Encantar | [Esc] Cancelar",
    no_ranged_weapon: "Necesitas un arma a distancia equipada.",
    no_target_in_range: "No hay enemigos al alcance.",
    targeting_hint: "[Tab] Cambiar objetivo  [Enter] Disparar  [Esc] Cancelar",
    identify_prompt: "Selecciona un objeto para identificar.",
    identify_title: "Identificar",
    identify_select: "▸ Elige un objeto y pulsa [Enter]:",
    identify_hint: "[Enter] Identificar | [Esc] Cancelar",
    item_identified: "¡Identificado: {0}!",
    item_is_cursed: "¡{0} está maldito!",
    item_is_safe: "{0} está limpio.",
    nothing_to_identify: "No hay nada relevante que identificar.",

    pot_healing: "Poción de Curación",
    pot_strength: "Poción de Fuerza",
    pot_speed: "Poción de Velocidad",
    pot_luck: "Poción de Suerte",
    pot_poison: "Poción de Veneno",
    pot_weakness: "Poción de Debilidad",
    pot_blindness: "Poción de Ceguera",
    pot_decay: "Poción de Deterioro",
    pot_healing_desc: "Restaura {0} HP.",
    pot_strength_desc: "FUE +1 permanente.",
    pot_speed_desc: "DES +1 permanente.",
    pot_luck_desc: "SUE +1 permanente.",
    pot_poison_desc: "¡Tóxica! -{0} HP.",
    pot_weakness_desc: "FUE -1 permanente.",
    pot_blindness_desc: "INT -2 permanente.",
    pot_decay_desc: "DES -1 permanente.",
    pot_unknown_desc: "Poción sin identificar.",




    two_hand_block: "No puedes usar mano secundaria con arma a dos manos.",
    cursed_blocks_offhand: "¡{0} está maldito y bloquea la mano secundaria!",

    pause_title: "Pausa",
    continue_game: "Continuar",
    save_and_quit: "Guardar y Salir",
    continue_saved: "Continuar Partida",

    item_broke: "¡{0} se ha roto!",
    gold_label: "Oro:",
    gold_unit: "oro",
    not_enough_gold: "No tienes suficiente oro.",

    blacksmith_title: "Herrero",
    blacksmith_repair: "Reparar",
    blacksmith_improve: "Mejorar",
    blacksmith_leave: "Salir",
    nothing_to_repair: "No hay nada que reparar.",
    item_repaired: "{0} reparado completamente.",
    item_improved: "¡{0} mejorado! {1}",

    merchant_title: "Comerciante",
    merchant_hint: "[Enter] Vender | [Tab] Comprar | [Esc] Salir",
    item_sold: "Vendes {0} por {1} oro.",
    item_bought: "Compras {0} por {1} oro.",
    merchant_empty: "No tienes nada que vender.",
    merchant_no_gold: "El mercader no tiene suficiente oro.",
    merchant_stock_empty: "El mercader no tiene nada en venta.",
    merchant_gold_label: "Oro mercader:",
    merchant_tab_sell: "Vender",
    merchant_tab_buy: "Comprar",

    seamstress_title: "Costurera",
    seamstress_repair: "Remendar",
    seamstress_improve: "Mejorar",
    seamstress_leave: "Salir",
    seamstress_upgrade_bag: "Ampliar Mochila",
    seamstress_wrong_material: "La costurera solo trabaja con tela y cuero.",
    blacksmith_wrong_material: "El herrero solo trabaja con hierro y armas.",
    bag_upgraded: "¡Mochila ampliada! Capacidad: {0}",

    interact_hint: "[Enter] Interactuar",

    keybindings_title: "Teclas",
    press_key_hint: "Pulsa una tecla...",
    reset_keys: "[R] Restablecer",

    act_move_up: "Mover Arriba",
    act_move_down: "Mover Abajo",
    act_move_left: "Mover Izquierda",
    act_move_right: "Mover Derecha",
    act_wait: "Esperar",
    act_inventory: "Inventario",
    act_interact: "Interactuar",

    // Creación de personaje
    chargen_title: "Creación de Personaje",
    chargen_class: "Elige tu Clase",
    chargen_attrs: "Atributos",
    chargen_perk: "Elige un Don",
    chargen_tags: "Destrezas Favoritas (3)",
    chargen_free_pts: "Puntos libres: {0}",
    chargen_random: "Aleatorio",
    chargen_custom: "Personalizado",
    chargen_tag: "(FAV)",

    class_soldier: "Soldado",
    class_archer: "Arquero",
    class_mage: "Mago",

    cha_label: "CAR",
    mnd_label: "MEN",

    perk_berserker: "Berserker",
    perk_berserker_desc: "Más daño cuanto menos HP te quede.",
    perk_eagle_eye: "Ojo de Águila",
    perk_eagle_eye_desc: "Ataques a distancia certeros, +50% daño arcos.",
    perk_arcane_flow: "Flujo Arcano",
    perk_arcane_flow_desc: "50% de no consumir pergaminos al usarlos.",
    perk_lucky_soul: "Alma Afortunada",
    perk_lucky_soul_desc: "Duplica suerte para loot y eventos.",
    perk_thick_skin: "Piel Dura",
    perk_thick_skin_desc: "Reduce 2 puntos de cada golpe recibido.",

    skill_melee: "Cuerpo a Cuerpo",
    skill_ranged: "A Distancia",
    skill_defense: "Defensa",
    skill_evasion: "Evasión",
    skill_arcane: "Arcano",
    skill_survival: "Supervivencia",

    rating_terrible: "Pésimo",
    rating_bad: "Malo",
    rating_normal: "Normal",
    rating_good: "Bueno",
    rating_great: "Genial",
    rating_grand: "Grande",
    rating_heroic: "Heroico",

    cg_nav_select: "↑↓ Navegar   Enter Seleccionar   Esc Volver",
    cg_nav_attrs: "↑↓ Navegar  ←→ Ajustar  Esc Volver",
    cg_nav_attrs_done: "↑↓ Navegar  ←→ Ajustar  Enter Confirmar  Esc Volver",
    cg_nav_perk: "↑↓ Navegar   Enter Elegir   Esc Volver",
    cg_nav_tags: "↑↓ Navegar  Enter Marcar/Desmarcar  Esc Volver",
    cg_nav_tags_done: "↑↓ Navegar  Enter Marcar  [N] Confirmar  Esc Volver",
    cg_nav_summary: "Enter Confirmar   Esc Volver",

    perk_label: "Don:",

    menu_hint: "↑↓ Navegar  Enter Seleccionar  Esc Salir",
    settings_hint: "←→ Ajustar  ↑↓ Navegar  Enter Seleccionar",
    keybind_hint: "↑↓ Navegar  Enter Cambiar tecla",
    chargen_done: "✓ Listo",
    nav_select_hint: "↑↓ Seleccionar",

    // Regiones corporales
    body_head: "cabeza",
    body_torso: "torso",
    body_main_arm: "brazo principal",
    body_off_arm: "brazo secundario",
    body_legs: "piernas",
    body_feet: "pies",

    // Heridas
    injury_healthy: "Sano",
    injury_bruised: "Magullado",
    injury_wounded: "Herido",
    injury_broken: "Fracturado",

    // Combate con regiones
    hit_monster_body: "Golpeas al {0} en {1} por {2} de daño.",
    monster_hits_body: "El {0} te golpea en {1} por {2} de daño.",
    critical_hit_player: "¡Golpe crítico!",
    critical_hit_monster: "¡El {0} asesta un golpe crítico!",
    feet_injured_stumble: "Tropiezas por la herida en tus pies.",

    // Jefes
    boss_revives: "¡El jefe se levanta de nuevo!",
    boss_summons_rats: "¡El Rey Rata convoca una oleada de ratas!",
    boss_throws_debris: "¡El Rey Trasgo lanza escombros!",
    debris_hits_you: "¡Los escombros te golpean por {0} de daño!",
    necro_ranged: "¡{0} lanza un hechizo oscuro! ({1} daño)",
    goblin_steals: "¡{0} te roba {1} y huye!",
    goblin_drops: "¡Recuperas {0}!",
    soul_awakens: "¡Un Alma en Pena despierta furiosa!",

    // Fin de demo
    demo_end_title: "=== FIN DE LA DEMO ===",
    demo_end_zone: "Zona",
    demo_end_depth: "Piso",
    demo_end_level: "Nivel",
    demo_end_turns: "Turnos",
    demo_end_gold: "Oro",
    demo_end_thanks: "¡Gracias por jugar!",
    demo_end_press_key: "Pulsa cualquier tecla para volver al menú.",

    bounty_accepted: "Misión aceptada: cazar a un {0}.",
    bounty_completed: "Objetivo eliminado: {0}.",
    bounty_reward: "Recompensa cobrada: {0} de oro.",
    bounty_lost: "Misión perdida al cambiar de piso.",
};
// ══════════════════════════════════════════════════════
static EN: Locale = Locale {
    play: "Play",
    settings: "Settings",
    exit: "Exit",
    new_game: "New Game",
    seed_label: "Seed:",
    seed_hint: "1-12 characters or",
    random_key: "[R] Random",
    start_enter: "[Enter] Start",
    back_esc: "[Esc] Back",
    music_volume: "Volume:",
    language_label: "Language:",
    crt_label: "CRT Effect:",
    stats: "Stats",
    floor_label: "Floor:",
    turn_label: "Turn:",
    level_label: "Level:",
    messages: "Messages",
    visible_label: "Visible:",
    game_over_text: "== GAME OVER ==",
    player_name: "@  Player",
    quit_hint: "[Esc] Quit",
    equipment_title: "Equipment",
    bag_title: "Bag",
    empty_slot: "(empty)",
    empty_bag: "(empty)",
    unequip_hint: "[1-6] Unequip",
    close_hint: "[I] Close",
    equip_drop_hint: "[Enter] Equip [D] Drop [A] Info",
    use_drop_hint: "[Enter] Use [D] Drop [A] Info",

    str_label: "STR",
    dex_label: "DEX",
    int_label: "INT",
    lck_label: "LCK",

    dmg_label: "DMG",
    def_label: "DEF",
    atk_label: "ATK",
    hp_label: "HP",
    xp_label: "XP",

    slot_head: "Head",
    slot_body: "Body",
    slot_main_hand: "Main Hand",
    slot_off_hand: "Off Hand",
    slot_legs: "Legs",
    slot_feet: "Feet",

    intro: "You wake up in a dark dungeon...",
    controls_intro: "WASD:move | [I]nventory | [Enter] interact",
    you_wait: "You wait a moment...",
    open_door: "You open the door.",
    too_heavy: "You carry too much weight, it's hard to move...",
    no_chest: "No chest here.",
    no_stairs: "No stairs here.",
    not_enough_int: "Not enough INT to read scrolls (need 3).",
    cursed_stuck: "{0} is cursed and you can't remove it!",
    nothing_equipped: "Nothing equipped in that slot.",
    cant_equip: "This item cannot be equipped.",
    invalid_idx: "Invalid index.",

    monster_dodges: "The {0} dodges your attack.",
    no_damage_to: "You attack the {0} but deal no damage.",
    monster_dies: "The {0} is slain! (+{1} XP)",
    level_up: "Level {0}! HP restored. One attribute rises.",
    you_dodge: "You dodge the {0}'s attack!",
    monster_no_dmg: "The {0} attacks but deals no damage.",
    death_msg: "You died on floor {0} after {1} turns!",

    descend: "You descend to floor {0}...",
    heal_msg: "The air shifts. You recover {0} HP.",

    item_no_space: "  {0} won't fit! (no space/weight)",
    chest_title: "Chest",
    chest_your_inv: "Your Inventory",
    chest_empty: "(empty)",
    chest_take_hint: "[Enter] Take",
    chest_store_hint: "[Enter] Store",
    chest_close_hint: "[Esc] Close",
    chest_tab_hint: "[Tab] Switch",
    chest_stored: "Stored: {0}",
    chest_taken: "Taken: {0}",

    equip_msg: "Equip: {0}",
    unequip_msg: "Unequip: {0}",
    drop_msg: "Drop: {0}",
    drink_heal: "You drink {0}. +{1} HP.",
    drink_str: "You drink {0}. STR +1!",
    drink_dex: "You drink {0}. DEX +1!",
    drink_lck: "You drink {0}. LCK +1!",
    drink_poison: "You drink {0}! It's poison! -{1} HP.",
    drink_weakness: "You drink {0}! You feel weak... STR -1.",
    drink_blind: "You drink {0}! Your vision blurs... INT -2.",
    drink_decay: "You drink {0}! Your muscles stiffen... DEX -1.",
    potion_identified: "You now recognize: {0}.",
    scroll_fire: "{0}! {1} damage to visible enemies ({2} slain).",
    scroll_teleport: "{0}! You teleport to a new location.",
    scroll_teleport_fail: "The scroll glows... but nothing happens.",
    scroll_map: "{0}! The map reveals itself.",
    scroll_lightning: "{0}! Lightning strikes {2} for {1} damage.",
    scroll_enchant: "{0}! {1} shines with new energy.",
    no_visible_enemy: "No visible enemies.",
    nothing_to_enchant: "Nothing equipped to enchant.",
    enchant_prompt: "Select an equipped item to enchant.",
    enchant_title: "Enchant",
    enchant_select: "\u{25b8} Choose an item and press [Enter]:",
    enchant_hint: "[Enter] Enchant | [Esc] Cancel",
    no_ranged_weapon: "You need a ranged weapon equipped.",
    no_target_in_range: "No enemies in range.",
    targeting_hint: "[Tab] Switch target  [Enter] Fire  [Esc] Cancel",
    identify_prompt: "Select an item to identify.",
    identify_title: "Identify",
    identify_select: "▸ Choose an item and press [Enter]:",
    identify_hint: "[Enter] Identify | [Esc] Cancel",
    item_identified: "Identified: {0}!",
    item_is_cursed: "{0} is cursed!",
    item_is_safe: "{0} is clean.",
    nothing_to_identify: "Nothing relevant to identify.",

    pot_healing: "Healing Potion",
    pot_strength: "Strength Potion",
    pot_speed: "Speed Potion",
    pot_luck: "Luck Potion",
    pot_poison: "Poison Potion",
    pot_weakness: "Weakness Potion",
    pot_blindness: "Blindness Potion",
    pot_decay: "Decay Potion",
    pot_healing_desc: "Restores {0} HP.",
    pot_strength_desc: "STR +1 permanent.",
    pot_speed_desc: "DEX +1 permanent.",
    pot_luck_desc: "LCK +1 permanent.",
    pot_poison_desc: "Toxic! -{0} HP.",
    pot_weakness_desc: "STR -1 permanent.",
    pot_blindness_desc: "INT -2 permanent.",
    pot_decay_desc: "DEX -1 permanent.",
    pot_unknown_desc: "Unidentified potion.",




    two_hand_block: "Cannot use off-hand with a two-handed weapon.",
    cursed_blocks_offhand: "{0} is cursed and blocks the off-hand!",

    pause_title: "Paused",
    continue_game: "Continue",
    save_and_quit: "Save & Quit",
    continue_saved: "Continue Game",

    item_broke: "{0} has broken!",
    gold_label: "Gold:",
    gold_unit: "gold",
    not_enough_gold: "Not enough gold.",

    blacksmith_title: "Blacksmith",
    blacksmith_repair: "Repair",
    blacksmith_improve: "Improve",
    blacksmith_leave: "Leave",
    nothing_to_repair: "Nothing to repair.",
    item_repaired: "{0} fully repaired.",
    item_improved: "{0} improved! {1}",

    merchant_title: "Merchant",
    merchant_hint: "[Enter] Sell | [Tab] Buy | [Esc] Leave",
    item_sold: "You sell {0} for {1} gold.",
    item_bought: "You buy {0} for {1} gold.",
    merchant_empty: "You have nothing to sell.",
    merchant_no_gold: "The merchant doesn't have enough gold.",
    merchant_stock_empty: "The merchant has nothing for sale.",
    merchant_gold_label: "Merchant gold:",
    merchant_tab_sell: "Sell",
    merchant_tab_buy: "Buy",

    seamstress_title: "Seamstress",
    seamstress_repair: "Mend",
    seamstress_improve: "Improve",
    seamstress_leave: "Leave",
    seamstress_upgrade_bag: "Upgrade Bag",
    seamstress_wrong_material: "The seamstress only works with cloth and leather.",
    blacksmith_wrong_material: "The blacksmith only works with iron and weapons.",
    bag_upgraded: "Bag upgraded! Capacity: {0}",

    interact_hint: "[Enter] Interact",

    keybindings_title: "Key Bindings",
    press_key_hint: "Press a key...",
    reset_keys: "[R] Reset",

    act_move_up: "Move Up",
    act_move_down: "Move Down",
    act_move_left: "Move Left",
    act_move_right: "Move Right",
    act_wait: "Wait",
    act_inventory: "Inventory",
    act_interact: "Interact",

    chargen_title: "Character Creation",
    chargen_class: "Choose your Class",
    chargen_attrs: "Attributes",
    chargen_perk: "Choose a Gift",
    chargen_tags: "Favorite Skills (3)",
    chargen_free_pts: "Free points: {0}",
    chargen_random: "Random",
    chargen_custom: "Custom",
    chargen_tag: "(TAG)",

    class_soldier: "Soldier",
    class_archer: "Archer",
    class_mage: "Mage",

    cha_label: "CHA",
    mnd_label: "MND",

    perk_berserker: "Berserker",
    perk_berserker_desc: "More damage the less HP you have.",
    perk_eagle_eye: "Eagle Eye",
    perk_eagle_eye_desc: "Ranged attacks never miss, +50% bow damage.",
    perk_arcane_flow: "Arcane Flow",
    perk_arcane_flow_desc: "50% chance scrolls are not consumed.",
    perk_lucky_soul: "Lucky Soul",
    perk_lucky_soul_desc: "Doubles luck for loot and events.",
    perk_thick_skin: "Thick Skin",
    perk_thick_skin_desc: "Reduces 2 damage from every hit taken.",

    skill_melee: "Melee",
    skill_ranged: "Ranged",
    skill_defense: "Defense",
    skill_evasion: "Evasion",
    skill_arcane: "Arcane",
    skill_survival: "Survival",

    rating_terrible: "Terrible",
    rating_bad: "Bad",
    rating_normal: "Normal",
    rating_good: "Good",
    rating_great: "Great",
    rating_grand: "Grand",
    rating_heroic: "Heroic",

    cg_nav_select: "↑↓ Navigate   Enter Select   Esc Back",
    cg_nav_attrs: "↑↓ Navigate  ←→ Adjust  Esc Back",
    cg_nav_attrs_done: "↑↓ Navigate  ←→ Adjust  Enter Confirm  Esc Back",
    cg_nav_perk: "↑↓ Navigate   Enter Choose   Esc Back",
    cg_nav_tags: "↑↓ Navigate  Enter Toggle  Esc Back",
    cg_nav_tags_done: "↑↓ Navigate  Enter Toggle  [N] Confirm  Esc Back",
    cg_nav_summary: "Enter Confirm   Esc Back",

    perk_label: "Perk:",

    menu_hint: "↑↓ Navigate  Enter Select  Esc Exit",
    settings_hint: "←→ Adjust  ↑↓ Navigate  Enter Select",
    keybind_hint: "↑↓ Navigate  Enter Rebind key",
    chargen_done: "✓ Done",
    nav_select_hint: "↑↓ Select",

    // Body regions
    body_head: "head",
    body_torso: "torso",
    body_main_arm: "main arm",
    body_off_arm: "off arm",
    body_legs: "legs",
    body_feet: "feet",

    // Injuries
    injury_healthy: "Healthy",
    injury_bruised: "Bruised",
    injury_wounded: "Wounded",
    injury_broken: "Broken",

    // Combat with body regions
    hit_monster_body: "You hit the {0} in the {1} for {2} damage.",
    monster_hits_body: "The {0} hits your {1} for {2} damage.",
    critical_hit_player: "Critical hit!",
    critical_hit_monster: "The {0} lands a critical hit!",
    feet_injured_stumble: "You stumble from your injured feet.",

    // Bosses
    boss_revives: "The boss rises again!",
    boss_summons_rats: "The Rat King summons a wave of rats!",
    boss_throws_debris: "The Hobgoblin King hurls debris!",
    debris_hits_you: "Debris strikes you for {0} damage!",
    necro_ranged: "{0} casts a dark spell! ({1} damage)",
    goblin_steals: "{0} steals {1} and flees!",
    goblin_drops: "You recover {0}!",
    soul_awakens: "A Soul in Pain awakens in fury!",

    // Demo end
    demo_end_title: "=== END OF DEMO ===",
    demo_end_zone: "Zone",
    demo_end_depth: "Floor",
    demo_end_level: "Level",
    demo_end_turns: "Turns",
    demo_end_gold: "Gold",
    demo_end_thanks: "Thanks for playing!",
    demo_end_press_key: "Press any key to return to the menu.",

    bounty_accepted: "Mission accepted: hunt a {0}.",
    bounty_completed: "Target eliminated: {0}.",
    bounty_reward: "Reward collected: {0} gold.",
    bounty_lost: "Mission lost upon changing floor.",
};
// ══════════════════════════════════════════════════════
static PT: Locale = Locale {
    play: "Jogar",
    settings: "Configurações",
    exit: "Sair",
    new_game: "Novo Jogo",
    seed_label: "Semente:",
    seed_hint: "1-12 caracteres ou",
    random_key: "[R] Aleatório",
    start_enter: "[Enter] Iniciar",
    back_esc: "[Esc] Voltar",
    music_volume: "Volume:",
    language_label: "Idioma:",
    crt_label: "Efeito CRT:",

    stats: "Stats",
    floor_label: "Andar:",
    turn_label: "Turno:",
    level_label: "Nível:",
    messages: "Mensagens",
    visible_label: "Visível:",
    game_over_text: "== FIM DE JOGO ==",
    player_name: "@  Jogador",
    quit_hint: "[Esc] Sair",
    equipment_title: "Equipamento",
    bag_title: "Mochila",
    empty_slot: "(vazio)",
    empty_bag: "(vazia)",
    unequip_hint: "[1-6] Desequipar",
    close_hint: "[I] Fechar",
    equip_drop_hint: "[Enter] Equipar [D] Largar [A] Info",
    use_drop_hint: "[Enter] Usar [D] Largar [A] Info",

    str_label: "FOR",
    dex_label: "DES",
    int_label: "INT",
    lck_label: "SOR",

    dmg_label: "DAN",
    def_label: "DEF",
    atk_label: "ATQ",
    hp_label: "PV",
    xp_label: "EXP",

    slot_head: "Cabeça",
    slot_body: "Corpo",
    slot_main_hand: "Mão Princ.",
    slot_off_hand: "Mão Sec.",
    slot_legs: "Pernas",
    slot_feet: "Pés",

    intro: "Você acorda em uma masmorra escura...",
    controls_intro: "WASD:mover | [I]nventário | [Enter] interagir",
    you_wait: "Você espera um momento...",
    open_door: "Você abre a porta.",
    too_heavy: "Muito peso, é difícil se mover...",
    no_chest: "Nenhum baú aqui.",
    no_stairs: "Não há escadas aqui.",
    not_enough_int: "INT insuficiente para ler pergaminhos (precisa 3).",
    cursed_stuck: "{0} está amaldiçoado e não pode ser removido!",
    nothing_equipped: "Nada equipado nesse slot.",
    cant_equip: "Este item não pode ser equipado.",
    invalid_idx: "Índice inválido.",

    monster_dodges: "O {0} esquiva seu ataque.",
    no_damage_to: "Você ataca o {0} mas não causa dano.",
    monster_dies: "O {0} é derrotado! (+{1} XP)",
    level_up: "Nível {0}! HP restaurado. Um atributo sobe.",
    you_dodge: "Você esquiva o ataque do {0}!",
    monster_no_dmg: "O {0} ataca mas não causa dano.",
    death_msg: "Você morreu no andar {0} após {1} turnos!",

    descend: "Você desce ao andar {0}...",
    heal_msg: "O ar muda. Você recupera {0} HP.",

    item_no_space: "  {0} não cabe! (sem espaço/peso)",
    chest_title: "Baú",
    chest_your_inv: "Seu Inventário",
    chest_empty: "(vazio)",
    chest_take_hint: "[Enter] Pegar",
    chest_store_hint: "[Enter] Guardar",
    chest_close_hint: "[Esc] Fechar",
    chest_tab_hint: "[Tab] Trocar",
    chest_stored: "Guardou: {0}",
    chest_taken: "Pegou: {0}",

    equip_msg: "Equipar: {0}",
    unequip_msg: "Desequipar: {0}",
    drop_msg: "Largar: {0}",
    drink_heal: "Você bebe {0}. +{1} HP.",
    drink_str: "Você bebe {0}. FOR +1!",
    drink_dex: "Você bebe {0}. DES +1!",
    drink_lck: "Você bebe {0}. SOR +1!",
    drink_poison: "Você bebe {0}! É veneno! -{1} HP.",
    drink_weakness: "Você bebe {0}! Você se sente fraco... FOR -1.",
    drink_blind: "Você bebe {0}! Sua visão escurece... INT -2.",
    drink_decay: "Você bebe {0}! Seus músculos enrijecem... DES -1.",
    potion_identified: "Agora você reconhece: {0}.",
    scroll_fire: "{0}! {1} dano aos inimigos visíveis ({2} mortos).",
    scroll_teleport: "{0}! Você se teletransporta para outro lugar.",
    scroll_teleport_fail: "O pergaminho brilha... mas nada acontece.",
    scroll_map: "{0}! O mapa se revela diante de seus olhos.",
    scroll_lightning: "{0}! Um raio atinge {2} causando {1} de dano.",
    scroll_enchant: "{0}! {1} brilha com nova energia.",
    no_visible_enemy: "Nenhum inimigo visível.",
    nothing_to_enchant: "Nada equipado para encantar.",
    enchant_prompt: "Selecione um equipamento para encantar.",
    enchant_title: "Encantar",
    enchant_select: "\u{25b8} Escolha um equipamento e pressione [Enter]:",
    enchant_hint: "[Enter] Encantar | [Esc] Cancelar",
    no_ranged_weapon: "Precisas de uma arma de longo alcance equipada.",
    no_target_in_range: "Nenhum inimigo ao alcance.",
    targeting_hint: "[Tab] Mudar alvo  [Enter] Disparar  [Esc] Cancelar",
    identify_prompt: "Selecione um item para identificar.",
    identify_title: "Identificar",
    identify_select: "▸ Escolha um item e pressione [Enter]:",
    identify_hint: "[Enter] Identificar | [Esc] Cancelar",
    item_identified: "Identificado: {0}!",
    item_is_cursed: "{0} está amaldiçoado!",
    item_is_safe: "{0} está limpo.",
    nothing_to_identify: "Nada relevante para identificar.",

    pot_healing: "Poção de Cura",
    pot_strength: "Poção de Força",
    pot_speed: "Poção de Velocidade",
    pot_luck: "Poção de Sorte",
    pot_poison: "Poção de Veneno",
    pot_weakness: "Poção de Fraqueza",
    pot_blindness: "Poção de Cegueira",
    pot_decay: "Poção de Deterioração",
    pot_healing_desc: "Restaura {0} HP.",
    pot_strength_desc: "FOR +1 permanente.",
    pot_speed_desc: "DES +1 permanente.",
    pot_luck_desc: "SOR +1 permanente.",
    pot_poison_desc: "Tóxica! -{0} HP.",
    pot_weakness_desc: "FOR -1 permanente.",
    pot_blindness_desc: "INT -2 permanente.",
    pot_decay_desc: "DES -1 permanente.",
    pot_unknown_desc: "Poção não identificada.",




    two_hand_block: "Não pode usar mão secundária com arma de duas mãos.",
    cursed_blocks_offhand: "{0} está amaldiçoado e bloqueia a mão secundária!",

    pause_title: "Pausado",
    continue_game: "Continuar",
    save_and_quit: "Salvar e Sair",
    continue_saved: "Continuar Jogo",

    item_broke: "{0} quebrou!",
    gold_label: "Ouro:",
    gold_unit: "ouro",
    not_enough_gold: "Ouro insuficiente.",

    blacksmith_title: "Ferreiro",
    blacksmith_repair: "Reparar",
    blacksmith_improve: "Melhorar",
    blacksmith_leave: "Sair",
    nothing_to_repair: "Nada para reparar.",
    item_repaired: "{0} totalmente reparado.",
    item_improved: "{0} melhorado! {1}",

    merchant_title: "Comerciante",
    merchant_hint: "[Enter] Vender | [Tab] Comprar | [Esc] Sair",
    item_sold: "Você vende {0} por {1} ouro.",
    item_bought: "Você compra {0} por {1} ouro.",
    merchant_empty: "Você não tem nada para vender.",
    merchant_no_gold: "O mercador não tem ouro suficiente.",
    merchant_stock_empty: "O mercador não tem nada à venda.",
    merchant_gold_label: "Ouro mercador:",
    merchant_tab_sell: "Vender",
    merchant_tab_buy: "Comprar",

    seamstress_title: "Costureira",
    seamstress_repair: "Remendar",
    seamstress_improve: "Melhorar",
    seamstress_leave: "Sair",
    seamstress_upgrade_bag: "Ampliar Mochila",
    seamstress_wrong_material: "A costureira só trabalha com tecido e couro.",
    blacksmith_wrong_material: "O ferreiro só trabalha com ferro e armas.",
    bag_upgraded: "Mochila ampliada! Capacidade: {0}",

    interact_hint: "[Enter] Interagir",

    keybindings_title: "Teclas",
    press_key_hint: "Pressione uma tecla...",
    reset_keys: "[R] Redefinir",

    act_move_up: "Mover Cima",
    act_move_down: "Mover Baixo",
    act_move_left: "Mover Esquerda",
    act_move_right: "Mover Direita",
    act_wait: "Esperar",
    act_inventory: "Inventário",
    act_interact: "Interagir",

    chargen_title: "Criação de Personagem",
    chargen_class: "Escolha sua Classe",
    chargen_attrs: "Atributos",
    chargen_perk: "Escolha um Dom",
    chargen_tags: "Perícias Favoritas (3)",
    chargen_free_pts: "Pontos livres: {0}",
    chargen_random: "Aleatório",
    chargen_custom: "Personalizado",
    chargen_tag: "(FAV)",

    class_soldier: "Soldado",
    class_archer: "Arqueiro",
    class_mage: "Mago",

    cha_label: "CAR",
    mnd_label: "MEN",

    perk_berserker: "Berserker",
    perk_berserker_desc: "Mais dano quanto menos HP você tiver.",
    perk_eagle_eye: "Olho de Águia",
    perk_eagle_eye_desc: "Ataques à distância certeiros, +50% dano arcos.",
    perk_arcane_flow: "Fluxo Arcano",
    perk_arcane_flow_desc: "50% de chance de não consumir pergaminhos.",
    perk_lucky_soul: "Alma Sortuda",
    perk_lucky_soul_desc: "Dobra sorte para loot e eventos.",
    perk_thick_skin: "Pele Dura",
    perk_thick_skin_desc: "Reduz 2 pontos de cada golpe recebido.",

    skill_melee: "Corpo a Corpo",
    skill_ranged: "À Distância",
    skill_defense: "Defesa",
    skill_evasion: "Evasão",
    skill_arcane: "Arcano",
    skill_survival: "Sobrevivência",

    rating_terrible: "Péssimo",
    rating_bad: "Ruim",
    rating_normal: "Normal",
    rating_good: "Bom",
    rating_great: "Ótimo",
    rating_grand: "Grande",
    rating_heroic: "Heróico",

    cg_nav_select: "↑↓ Navegar   Enter Selecionar   Esc Voltar",
    cg_nav_attrs: "↑↓ Navegar  ←→ Ajustar  Esc Voltar",
    cg_nav_attrs_done: "↑↓ Navegar  ←→ Ajustar  Enter Confirmar  Esc Voltar",
    cg_nav_perk: "↑↓ Navegar   Enter Escolher   Esc Voltar",
    cg_nav_tags: "↑↓ Navegar  Enter Marcar/Desmarcar  Esc Voltar",
    cg_nav_tags_done: "↑↓ Navegar  Enter Marcar  [N] Confirmar  Esc Voltar",
    cg_nav_summary: "Enter Confirmar   Esc Voltar",

    perk_label: "Dom:",

    menu_hint: "↑↓ Navegar  Enter Selecionar  Esc Sair",
    settings_hint: "←→ Ajustar  ↑↓ Navegar  Enter Selecionar",
    keybind_hint: "↑↓ Navegar  Enter Mudar tecla",
    chargen_done: "✓ Pronto",
    nav_select_hint: "↑↓ Selecionar",

    // Regiões corporais
    body_head: "cabeça",
    body_torso: "torso",
    body_main_arm: "braço principal",
    body_off_arm: "braço secundário",
    body_legs: "pernas",
    body_feet: "pés",

    // Ferimentos
    injury_healthy: "Saudável",
    injury_bruised: "Machucado",
    injury_wounded: "Ferido",
    injury_broken: "Fraturado",

    // Combate com regiões
    hit_monster_body: "Você atinge o {0} no {1} por {2} de dano.",
    monster_hits_body: "O {0} te atinge no {1} por {2} de dano.",
    critical_hit_player: "Golpe crítico!",
    critical_hit_monster: "O {0} acerta um golpe crítico!",
    feet_injured_stumble: "Você tropeça por causa dos seus pés feridos.",

    // Chefes
    boss_revives: "O chefe se levanta novamente!",
    boss_summons_rats: "O Rei Rato convoca uma onda de ratos!",
    boss_throws_debris: "O Rei Trasgo lança escombros!",
    debris_hits_you: "Escombros te atingem por {0} de dano!",
    necro_ranged: "{0} lança um feitiço sombrio! ({1} dano)",
    goblin_steals: "{0} rouba {1} e foge!",
    goblin_drops: "Você recupera {0}!",
    soul_awakens: "Uma Alma Penada desperta furiosa!",

    // Fim da demo
    demo_end_title: "=== FIM DA DEMO ===",
    demo_end_zone: "Zona",
    demo_end_depth: "Andar",
    demo_end_level: "Nível",
    demo_end_turns: "Turnos",
    demo_end_gold: "Ouro",
    demo_end_thanks: "Obrigado por jogar!",
    demo_end_press_key: "Pressione qualquer tecla para voltar ao menu.",

    bounty_accepted: "Missão aceita: caçar um {0}.",
    bounty_completed: "Alvo eliminado: {0}.",
    bounty_reward: "Recompensa cobrada: {0} de ouro.",
    bounty_lost: "Missão perdida ao trocar de andar.",
};
// ══════════════════════════════════════════════════════
static DE: Locale = Locale {
    play: "Spielen",
    settings: "Einstellungen",
    exit: "Beenden",
    new_game: "Neues Spiel",
    seed_label: "Seed:",
    seed_hint: "1-12 Zeichen oder",
    random_key: "[R] Zufällig",
    start_enter: "[Enter] Starten",
    back_esc: "[Esc] Zurück",
    music_volume: "Lautstärke:",
    language_label: "Sprache:",
    crt_label: "CRT-Effekt:",

    stats: "Stats",
    floor_label: "Etage:",
    turn_label: "Zug:",
    level_label: "Stufe:",
    messages: "Nachrichten",
    visible_label: "Sichtbar:",
    game_over_text: "== GAME OVER ==",
    player_name: "@  Spieler",
    quit_hint: "[Esc] Beenden",
    equipment_title: "Ausrüstung",
    bag_title: "Rucksack",
    empty_slot: "(leer)",
    empty_bag: "(leer)",
    unequip_hint: "[1-6] Ablegen",
    close_hint: "[I] Schließen",
    equip_drop_hint: "[Enter] Ausrüsten [D] Wegwerfen [A] Info",
    use_drop_hint: "[Enter] Benutzen [D] Wegwerfen [A] Info",

    str_label: "STÄ",
    dex_label: "GES",
    int_label: "INT",
    lck_label: "GLÜ",

    dmg_label: "SCH",
    def_label: "VER",
    atk_label: "ANG",
    hp_label: "LP",
    xp_label: "EP",

    slot_head: "Kopf",
    slot_body: "Körper",
    slot_main_hand: "Haupthand",
    slot_off_hand: "Nebenhand",
    slot_legs: "Beine",
    slot_feet: "Füße",

    intro: "Du erwachst in einem dunklen Verlies...",
    controls_intro: "WASD:bewegen | [I]nventar | [Enter] Interagieren",
    you_wait: "Du wartest einen Moment...",
    open_door: "Du öffnest die Tür.",
    too_heavy: "Zu viel Gewicht, du kannst dich kaum bewegen...",
    no_chest: "Keine Truhe hier.",
    no_stairs: "Hier gibt es keine Treppe.",
    not_enough_int: "Nicht genug INT um Schriftrollen zu lesen (3 nötig).",
    cursed_stuck: "{0} ist verflucht und kann nicht entfernt werden!",
    nothing_equipped: "Nichts in diesem Slot ausgerüstet.",
    cant_equip: "Dieses Item kann nicht ausgerüstet werden.",
    invalid_idx: "Ungültiger Index.",

    monster_dodges: "Der {0} weicht deinem Angriff aus.",
    no_damage_to: "Du greifst den {0} an, verursachst aber keinen Schaden.",
    monster_dies: "Der {0} ist besiegt! (+{1} XP)",
    level_up: "Stufe {0}! LP wiederhergestellt. Ein Attribut steigt.",
    you_dodge: "Du weichst dem Angriff des {0} aus!",
    monster_no_dmg: "Der {0} greift an, verursacht aber keinen Schaden.",
    death_msg: "Du bist auf Etage {0} nach {1} Zügen gestorben!",

    descend: "Du steigst in Etage {0} hinab...",
    heal_msg: "Die Luft verändert sich. Du regenerierst {0} LP.",

    item_no_space: "  {0} passt nicht! (kein Platz/Gewicht)",
    chest_title: "Truhe",
    chest_your_inv: "Dein Inventar",
    chest_empty: "(leer)",
    chest_take_hint: "[Enter] Nehmen",
    chest_store_hint: "[Enter] Lagern",
    chest_close_hint: "[Esc] Schließen",
    chest_tab_hint: "[Tab] Wechseln",
    chest_stored: "Gelagert: {0}",
    chest_taken: "Genommen: {0}",

    equip_msg: "Ausrüsten: {0}",
    unequip_msg: "Ablegen: {0}",
    drop_msg: "Wegwerfen: {0}",
    drink_heal: "Du trinkst {0}. +{1} LP.",
    drink_str: "Du trinkst {0}. STÄ +1!",
    drink_dex: "Du trinkst {0}. GES +1!",
    drink_lck: "Du trinkst {0}. GLÜ +1!",
    drink_poison: "Du trinkst {0}! Es ist Gift! -{1} LP.",
    drink_weakness: "Du trinkst {0}! Du fühlst dich schwach... STÄ -1.",
    drink_blind: "Du trinkst {0}! Deine Sicht verschwimmt... INT -2.",
    drink_decay: "Du trinkst {0}! Deine Muskeln erstarren... GES -1.",
    potion_identified: "Du erkennst jetzt: {0}.",
    scroll_fire: "{0}! {1} Schaden an sichtbare Feinde ({2} besiegt).",
    scroll_teleport: "{0}! Du teleportierst dich an einen anderen Ort.",
    scroll_teleport_fail: "Die Schriftrolle leuchtet... aber nichts passiert.",
    scroll_map: "{0}! Die Karte offenbart sich.",
    scroll_lightning: "{0}! Ein Blitz trifft {2} mit {1} Schaden.",
    scroll_enchant: "{0}! {1} leuchtet mit neuer Energie.",
    no_visible_enemy: "Keine sichtbaren Feinde.",
    nothing_to_enchant: "Nichts ausgerüstet zum Verzaubern.",
    enchant_prompt: "Wähle eine Ausrüstung zum Verzaubern.",
    enchant_title: "Verzaubern",
    enchant_select: "▸ Wähle einen Gegenstand und drücke [Enter]:",
    enchant_hint: "[Enter] Verzaubern | [Esc] Abbrechen",
    no_ranged_weapon: "Du brauchst eine Fernkampfwaffe.",
    no_target_in_range: "Keine Feinde in Reichweite.",
    targeting_hint: "[Tab] Ziel wechseln  [Enter] Feuern  [Esc] Abbrechen",
    identify_prompt: "Wähle einen Gegenstand zum Identifizieren.",
    identify_title: "Identifizieren",
    identify_select: "▸ Wähle einen Gegenstand und drücke [Enter]:",
    identify_hint: "[Enter] Identifizieren | [Esc] Abbrechen",
    item_identified: "Identifiziert: {0}!",
    item_is_cursed: "{0} ist verflucht!",
    item_is_safe: "{0} ist sauber.",
    nothing_to_identify: "Nichts Relevantes zu identifizieren.",

    pot_healing: "Heiltrank",
    pot_strength: "Stärketrank",
    pot_speed: "Geschwindigkeitstrank",
    pot_luck: "Glückstrank",
    pot_poison: "Gifttrank",
    pot_weakness: "Schwächetrank",
    pot_blindness: "Blindheitstrank",
    pot_decay: "Verfallstrank",
    pot_healing_desc: "Stellt {0} LP wieder her.",
    pot_strength_desc: "STÄ +1 permanent.",
    pot_speed_desc: "GES +1 permanent.",
    pot_luck_desc: "GLÜ +1 permanent.",
    pot_poison_desc: "Giftig! -{0} LP.",
    pot_weakness_desc: "STÄ -1 permanent.",
    pot_blindness_desc: "INT -2 permanent.",
    pot_decay_desc: "GES -1 permanent.",
    pot_unknown_desc: "Nicht identifizierter Trank.",




    two_hand_block: "Nebenhand kann nicht mit Zweihänder benutzt werden.",
    cursed_blocks_offhand: "{0} ist verflucht und blockiert die Nebenhand!",

    pause_title: "Pause",
    continue_game: "Fortsetzen",
    save_and_quit: "Speichern & Beenden",
    continue_saved: "Spiel Fortsetzen",

    item_broke: "{0} ist zerbrochen!",
    gold_label: "Gold:",
    gold_unit: "Gold",
    not_enough_gold: "Nicht genug Gold.",

    blacksmith_title: "Schmied",
    blacksmith_repair: "Reparieren",
    blacksmith_improve: "Verbessern",
    blacksmith_leave: "Verlassen",
    nothing_to_repair: "Nichts zu reparieren.",
    item_repaired: "{0} vollständig repariert.",
    item_improved: "{0} verbessert! {1}",

    merchant_title: "Händler",
    merchant_hint: "[Enter] Verkaufen | [Tab] Kaufen | [Esc] Verlassen",
    item_sold: "Du verkaufst {0} für {1} Gold.",
    item_bought: "Du kaufst {0} für {1} Gold.",
    merchant_empty: "Du hast nichts zu verkaufen.",
    merchant_no_gold: "Der Händler hat nicht genug Gold.",
    merchant_stock_empty: "Der Händler hat nichts im Angebot.",
    merchant_gold_label: "Händler-Gold:",
    merchant_tab_sell: "Verkaufen",
    merchant_tab_buy: "Kaufen",

    seamstress_title: "Schneiderin",
    seamstress_repair: "Flicken",
    seamstress_improve: "Verbessern",
    seamstress_leave: "Verlassen",
    seamstress_upgrade_bag: "Tasche Erweitern",
    seamstress_wrong_material: "Die Schneiderin arbeitet nur mit Stoff und Leder.",
    blacksmith_wrong_material: "Der Schmied arbeitet nur mit Eisen und Waffen.",
    bag_upgraded: "Tasche erweitert! Kapazität: {0}",

    interact_hint: "[Enter] Interagieren",

    keybindings_title: "Tasten",
    press_key_hint: "Drücke eine Taste...",
    reset_keys: "[R] Zurücksetzen",

    act_move_up: "Nach Oben",
    act_move_down: "Nach Unten",
    act_move_left: "Nach Links",
    act_move_right: "Nach Rechts",
    act_wait: "Warten",
    act_inventory: "Inventar",
    act_interact: "Interagieren",

    chargen_title: "Charaktererstellung",
    chargen_class: "Wähle deine Klasse",
    chargen_attrs: "Attribute",
    chargen_perk: "Wähle eine Gabe",
    chargen_tags: "Lieblingsfähigkeiten (3)",
    chargen_free_pts: "Freie Punkte: {0}",
    chargen_random: "Zufällig",
    chargen_custom: "Benutzerdefiniert",
    chargen_tag: "(FAV)",

    class_soldier: "Soldat",
    class_archer: "Bogenschütze",
    class_mage: "Magier",

    cha_label: "CHA",
    mnd_label: "GEI",

    perk_berserker: "Berserker",
    perk_berserker_desc: "Mehr Schaden je weniger LP du hast.",
    perk_eagle_eye: "Adlerauge",
    perk_eagle_eye_desc: "Fernkampf trifft immer, +50% Bogenschaden.",
    perk_arcane_flow: "Arkaner Fluss",
    perk_arcane_flow_desc: "50% Chance Schriftrollen nicht zu verbrauchen.",
    perk_lucky_soul: "Glücksseele",
    perk_lucky_soul_desc: "Verdoppelt Glück für Beute und Ereignisse.",
    perk_thick_skin: "Dicke Haut",
    perk_thick_skin_desc: "Reduziert 2 Schaden pro erhaltenem Treffer.",

    skill_melee: "Nahkampf",
    skill_ranged: "Fernkampf",
    skill_defense: "Verteidigung",
    skill_evasion: "Ausweichen",
    skill_arcane: "Arkan",
    skill_survival: "Überleben",

    rating_terrible: "Furchtbar",
    rating_bad: "Schlecht",
    rating_normal: "Normal",
    rating_good: "Gut",
    rating_great: "Großartig",
    rating_grand: "Prächtig",
    rating_heroic: "Heroisch",

    cg_nav_select: "↑↓ Navigieren   Enter Auswählen   Esc Zurück",
    cg_nav_attrs: "↑↓ Navigieren  ←→ Anpassen  Esc Zurück",
    cg_nav_attrs_done: "↑↓ Navigieren  ←→ Anpassen  Enter Bestätigen  Esc Zurück",
    cg_nav_perk: "↑↓ Navigieren   Enter Wählen   Esc Zurück",
    cg_nav_tags: "↑↓ Navigieren  Enter Markieren  Esc Zurück",
    cg_nav_tags_done: "↑↓ Navigieren  Enter Markieren  [N] Bestätigen  Esc Zurück",
    cg_nav_summary: "Enter Bestätigen   Esc Zurück",

    perk_label: "Gabe:",

    menu_hint: "↑↓ Navigieren  Enter Auswählen  Esc Beenden",
    settings_hint: "←→ Anpassen  ↑↓ Navigieren  Enter Auswählen",
    keybind_hint: "↑↓ Navigieren  Enter Taste ändern",
    chargen_done: "✓ Fertig",
    nav_select_hint: "↑↓ Auswählen",

    // Körperregionen
    body_head: "Kopf",
    body_torso: "Rumpf",
    body_main_arm: "Hauptarm",
    body_off_arm: "Nebenarm",
    body_legs: "Beine",
    body_feet: "Füße",

    // Verletzungen
    injury_healthy: "Gesund",
    injury_bruised: "Geprellt",
    injury_wounded: "Verwundet",
    injury_broken: "Gebrochen",

    // Kampf mit Körperregionen
    hit_monster_body: "Du triffst den {0} am {1} für {2} Schaden.",
    monster_hits_body: "Der {0} trifft deinen {1} für {2} Schaden.",
    critical_hit_player: "Kritischer Treffer!",
    critical_hit_monster: "Der {0} landet einen kritischen Treffer!",
    feet_injured_stumble: "Du stolperst wegen deiner verletzten Füße.",

    // Bosse
    boss_revives: "Der Boss erhebt sich erneut!",
    boss_summons_rats: "Der Rattenkönig ruft eine Welle von Ratten!",
    boss_throws_debris: "Der Hobgoblinkönig schleudert Trümmer!",
    debris_hits_you: "Trümmer treffen dich für {0} Schaden!",
    necro_ranged: "{0} wirkt einen dunklen Zauber! ({1} Schaden)",
    goblin_steals: "{0} stiehlt {1} und flieht!",
    goblin_drops: "Du erhältst {0} zurück!",
    soul_awakens: "Eine Schmerzensseele erwacht wütend!",

    // Demo-Ende
    demo_end_title: "=== ENDE DER DEMO ===",
    demo_end_zone: "Zone",
    demo_end_depth: "Etage",
    demo_end_level: "Stufe",
    demo_end_turns: "Züge",
    demo_end_gold: "Gold",
    demo_end_thanks: "Danke fürs Spielen!",
    demo_end_press_key: "Drücke eine Taste, um zum Menü zurückzukehren.",

    bounty_accepted: "Mission angenommen: einen {0} jagen.",
    bounty_completed: "Ziel eliminiert: {0}.",
    bounty_reward: "Belohnung kassiert: {0} Gold.",
    bounty_lost: "Mission verloren beim Etagenwechsel.",
};



use crate::game::entity::chargen::CharSheet;
use crate::game::constants::*;
use crate::game::world::dungeon::{self, DungeonParams};
use crate::game::rng::Rng;
use crate::game::entity::entity::{Attributes, CombatStats, DungeonZone, Entity, EntityKind, MonsterKind};
use crate::game::world::fov;
use crate::game::infra::i18n::{self, Language, Locale};
use crate::game::item::inventory::Inventory;
use crate::game::item::item::{Chest, Item, ItemKind, PotionKind};
use crate::game::infra::log::MessageLog;
use crate::game::world::map::Map;
use crate::game::entity::npc::{Bounty, DialogueState, Npc};
use crate::game::audio::sfx::Sfx;

/// Numero de apariencias de pociones (= PotionKind::COUNT).
pub const POTION_DISGUISE_COUNT: usize = 8;

/// Nombres de disfraz para pociones (colores aleatorios).
/// El indice en este array se baraja y mapea a cada PotionKind.
const POTION_COLORS_ES: [&str; POTION_DISGUISE_COUNT] = [
    "Poci\u{00f3}n Roja", "Poci\u{00f3}n Azul", "Poci\u{00f3}n Verde", "Poci\u{00f3}n Morada",
    "Poci\u{00f3}n Amarilla", "Poci\u{00f3}n Negra", "Poci\u{00f3}n Turbia", "Poci\u{00f3}n Brillante",
];
const POTION_COLORS_EN: [&str; POTION_DISGUISE_COUNT] = [
    "Red Potion", "Blue Potion", "Green Potion", "Purple Potion",
    "Yellow Potion", "Black Potion", "Murky Potion", "Glowing Potion",
];
const POTION_COLORS_PT: [&str; POTION_DISGUISE_COUNT] = [
    "Po\u{00e7}\u{00e3}o Vermelha", "Po\u{00e7}\u{00e3}o Azul", "Po\u{00e7}\u{00e3}o Verde", "Po\u{00e7}\u{00e3}o Roxa",
    "Po\u{00e7}\u{00e3}o Amarela", "Po\u{00e7}\u{00e3}o Preta", "Po\u{00e7}\u{00e3}o Turva", "Po\u{00e7}\u{00e3}o Brilhante",
];
const POTION_COLORS_DE: [&str; POTION_DISGUISE_COUNT] = [
    "Roter Trank", "Blauer Trank", "Gr\u{00fc}ner Trank", "Lila Trank",
    "Gelber Trank", "Schwarzer Trank", "Tr\u{00fc}ber Trank", "Leuchtender Trank",
];

/// Accion que el jugador puede tomar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlayerAction {
    Move(i32, i32),
    Wait,
    Interact,
    ToggleInventory,
    UseItem(usize),
    EquipItem(usize),
    UnequipSlot(usize),
    DropItem(usize),
}

/// Modo de visualizacion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    Game,
    Inventory,
    Paused,
    ChestView,
    Blacksmith,
    Merchant,
    Seamstress,
    Identifying,
    Enchanting,
    Targeting,
    DemoEnd,
    DebugConsole,
    Dialogue,
}

/// Resultado del procesamiento de input en el game loop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputResult {
    /// Continuar el ciclo de juego.
    Continue,
    /// Guardar partida y volver al menu.
    SaveAndQuit,
    /// Partida terminada (game over), volver al menu.
    QuitGameOver,
}

/// Estado global del juego.
pub struct GameState {
    pub(crate) map: Map,
    pub(crate) player: Entity,
    pub(crate) monsters: Vec<Entity>,
    pub(crate) chests: Vec<Chest>,
    pub(crate) inventory: Inventory,
    pub(crate) log: MessageLog,
    pub(crate) rng: Rng,
    pub(crate) depth: i32,
    pub(crate) turn: u64,
    pub(crate) game_over: bool,
    pub(crate) view_mode: ViewMode,
    pub(crate) inv_cursor: usize,
    pub(crate) language: Language,
    pub(crate) pause_cursor: usize,
    pub(crate) chest_cursor: usize,
    pub(crate) chest_focus: usize,     // 0 = cofre, 1 = inventario
    pub(crate) active_chest_idx: Option<usize>,
    pub(crate) gold: i32,
    /// Numero de veces que se ha mejorado la mochila en la costurera.
    pub(crate) bag_upgrades: i32,
    /// Tick para animacion de scroll de texto (se incrementa cada frame).
    pub(crate) scroll_tick: u32,
    /// Offset de scroll del log de mensajes (0 = mas reciente).
    pub(crate) log_scroll: usize,
    /// Cola de efectos de sonido pendientes.
    pub(crate) sfx_queue: Vec<Sfx>,
    /// Ficha de personaje (clase, dones, destrezas).
    pub(crate) char_sheet: CharSheet,
    /// Mapeo de disfraz: potion_appearances[PotionKind::index()] = indice de color.
    /// Se baraja al inicio de la partida.
    pub(crate) potion_appearances: [usize; POTION_DISGUISE_COUNT],
    /// Memoria de pociones identificadas en esta partida.
    pub(crate) identified_potions: [bool; POTION_DISGUISE_COUNT],
    /// Indice del pergamino de identificar pendiente (en inventario).
    pub(crate) pending_identify_scroll: Option<usize>,
    /// Indice del pergamino de encantamiento pendiente (en inventario).
    pub(crate) pending_enchant_scroll: Option<usize>,
    /// Indice del cursor de seleccion de objetivo en modo Targeting.
    pub(crate) target_cursor: usize,
    /// Inventario: alternar entre barras de salud corporal y objetos equipados.
    pub(crate) equip_show_bars: bool,
    /// Zona de mazmorra actual (elegida al azar al inicio).
    pub(crate) zone: DungeonZone,
    /// Vidas restantes del jefe (Nigromante: 3, otros: 1). 0 = muerto definitivamente.
    pub(crate) boss_lives: u8,
    /// Avisos de escombros del Rey Trasgo: (x, y, turnos_restantes).
    /// Cuando turnos_restantes llega a 0, causan dano y desaparecen.
    pub(crate) debris_warnings: Vec<(i32, i32, u8)>,
    /// Progreso del codigo Konami (0..10).
    pub(crate) konami_progress: usize,
    /// Texto de entrada de la consola de depuracion.
    pub(crate) debug_input: String,
    /// NPCs presentes en el piso actual.
    pub(crate) npcs: Vec<Npc>,
    /// Estado de dialogo activo con un NPC.
    pub(crate) dialogue: Option<DialogueState>,
    /// Bounty activo del cazador (1 por piso, se pierde al bajar).
    pub(crate) bounty: Option<Bounty>,
    /// Oro disponible del mercader.
    pub(crate) merchant_gold: i32,
    /// Stock del mercader (items vendidos por el jugador).
    pub(crate) merchant_stock: Vec<Item>,
    /// Pestana del mercader: 0 = vender, 1 = comprar.
    pub(crate) merchant_tab: usize,
    /// Cursor de compra en el stock del mercader.
    pub(crate) merchant_buy_cursor: usize,
}

impl GameState {
    pub fn new_with_config(seed: Option<u64>, language: Language, sheet: CharSheet) -> Self {
        let mut rng = Rng::from_optional_seed(seed);
        let zone = DungeonZone::random(&mut rng);
        let params = DungeonParams::for_zone(zone);
        let (map, (px, py)) = dungeon::generate_dungeon(&params, zone, &mut rng);
        let mut player = Entity::player(px, py);
        // Aplicar atributos de la ficha de personaje.
        player.attrs = sheet.attrs;

        let mut inventory = Inventory::new();
        inventory.update_capacity(player.attrs.strength);

        let loc = i18n::locale(language);

        // Barajar apariencias de pociones para esta partida.
        let mut potion_appearances: [usize; POTION_DISGUISE_COUNT] =
            std::array::from_fn(|i| i);
        // Fisher-Yates shuffle.
        for i in (1..POTION_DISGUISE_COUNT).rev() {
            let j = rng.range(0, i as i32) as usize;
            potion_appearances.swap(i, j);
        }

        let mut state = Self {
            map,
            player,
            monsters: Vec::new(),
            chests: Vec::new(),
            inventory,
            log: MessageLog::new(),
            rng,
            depth: 1,
            turn: 0,
            game_over: false,
            view_mode: ViewMode::Game,
            inv_cursor: 0,
            language,
            pause_cursor: 0,
            chest_cursor: 0,
            chest_focus: 0,
            active_chest_idx: None,
            gold: 0,
            bag_upgrades: 0,
            scroll_tick: 0,
            log_scroll: 0,
            sfx_queue: Vec::new(),
            char_sheet: sheet,
            potion_appearances,
            identified_potions: [false; POTION_DISGUISE_COUNT],
            pending_identify_scroll: None,
            pending_enchant_scroll: None,
            target_cursor: 0,
            equip_show_bars: false,
            zone,
            boss_lives: 0,
            debris_warnings: Vec::new(),
            konami_progress: 0,
            debug_input: String::new(),
            npcs: Vec::new(),
            dialogue: None,
            bounty: None,
            merchant_gold: 0,
            merchant_stock: Vec::new(),
            merchant_tab: 0,
            merchant_buy_cursor: 0,
        };

        state.merchant_gold = state.rng.range(MERCHANT_GOLD_MIN, MERCHANT_GOLD_MAX);

        state.spawn_monsters();
        state.spawn_chests();
        state.populate_npcs();
        state.update_fov();
        state.log.system(loc.intro);
        state.log.system(&format!("  {}", zone.name(language)));
        state.log.info(loc.controls_intro);

        state
    }

    pub fn locale(&self) -> &'static Locale {
        i18n::locale(self.language)
    }

    /// Nombre visible de una pocion. Si esta identificada, muestra el nombre real;
    /// si no, muestra el color disfrazado.
    pub fn potion_display_name(&self, kind: PotionKind) -> String {
        let idx = kind.index();
        if self.identified_potions[idx] {
            // Ya identificada: mostrar nombre real.
            let loc = self.locale();
            match kind {
                PotionKind::Healing   => loc.pot_healing.to_string(),
                PotionKind::Strength  => loc.pot_strength.to_string(),
                PotionKind::Speed     => loc.pot_speed.to_string(),
                PotionKind::Luck      => loc.pot_luck.to_string(),
                PotionKind::Poison    => loc.pot_poison.to_string(),
                PotionKind::Weakness  => loc.pot_weakness.to_string(),
                PotionKind::Blindness => loc.pot_blindness.to_string(),
                PotionKind::Decay     => loc.pot_decay.to_string(),
            }
        } else {
            // Sin identificar: mostrar color disfrazado.
            let color_idx = self.potion_appearances[idx];
            let colors = match self.language {
                Language::Spanish  => &POTION_COLORS_ES,
                Language::English  => &POTION_COLORS_EN,
                Language::Portuguese => &POTION_COLORS_PT,
                Language::German   => &POTION_COLORS_DE,
            };
            colors[color_idx].to_string()
        }
    }

    /// Descripcion visible de una pocion.
    pub fn potion_display_desc(&self, kind: PotionKind) -> String {
        let idx = kind.index();
        if self.identified_potions[idx] {
            let loc = self.locale();
            match kind {
                PotionKind::Healing   => loc.pot_healing_desc.to_string(),
                PotionKind::Strength  => loc.pot_strength_desc.to_string(),
                PotionKind::Speed     => loc.pot_speed_desc.to_string(),
                PotionKind::Luck      => loc.pot_luck_desc.to_string(),
                PotionKind::Poison    => loc.pot_poison_desc.to_string(),
                PotionKind::Weakness  => loc.pot_weakness_desc.to_string(),
                PotionKind::Blindness => loc.pot_blindness_desc.to_string(),
                PotionKind::Decay     => loc.pot_decay_desc.to_string(),
            }
        } else {
            self.locale().pot_unknown_desc.to_string()
        }
    }

    /// Marca una pocion como identificada para el resto de la partida.
    pub fn identify_potion(&mut self, kind: PotionKind) {
        self.identified_potions[kind.index()] = true;
    }

    /// Escribe la descripcion de un item del inventario en el log.
    pub fn describe_item(&mut self, bag_index: usize) {
        if bag_index >= self.inventory.items.len() { return; }
        let int = self.effective_attrs().intelligence;
        let item = &self.inventory.items[bag_index];
        let name = match &item.kind {
            ItemKind::Potion(kind) => self.potion_display_name(*kind),
            _ => item.localized_visible_name(int, self.language),
        };
        let desc = match &item.kind {
            ItemKind::Potion(kind) => self.potion_display_desc(*kind),
            _ => item.localized_visible_desc(int, self.language),
        };
        self.log.info(&format!("{}: {}", name, desc));
    }

    // -- Atributos efectivos --

    pub fn effective_attrs(&self) -> Attributes {
        Attributes {
            strength: self.player.attrs.strength + self.inventory.total_str_bonus(),
            dexterity: self.player.attrs.dexterity + self.inventory.total_dex_bonus(),
            intelligence: self.player.attrs.intelligence + self.inventory.total_int_bonus(),
            luck: self.player.attrs.luck + self.inventory.total_lck_bonus(),
            charisma: self.player.attrs.charisma,
            mind: self.player.attrs.mind,
        }
    }

    // -- Carisma: modificadores de precio --

    /// Porcentaje de descuento en compras por Carisma (0.0 .. 0.50).
    /// Cada punto de CAR por encima de 2 da un 5% de descuento, hasta un 50%.
    pub(crate) fn charisma_discount(&self) -> f64 {
        let cha = self.effective_attrs().charisma;
        let bonus = (cha - 2).max(0) as f64 * 0.05;
        bonus.min(0.50)
    }

    /// Aplica el descuento de Carisma a un coste base de compra (minimo 1).
    pub fn charisma_buy_cost(&self, base: i32) -> i32 {
        let discounted = base as f64 * (1.0 - self.charisma_discount());
        (discounted.ceil() as i32).max(1)
    }

    /// Aplica el bonus de Carisma al precio de venta.
    pub fn charisma_sell_price(&self, base: i32) -> i32 {
        let boosted = base as f64 * (1.0 + self.charisma_discount());
        (boosted.floor() as i32).max(1)
    }

    pub(crate) fn player_combat_stats(&self) -> CombatStats {
        let attrs = self.effective_attrs();
        let body = &self.player.body;
        CombatStats {
            attack: (self.player.stats.attack + self.inventory.total_attack_bonus() + self.inventory.weapon_damage() - body.attack_penalty()).max(0),
            defense: (self.player.stats.defense + self.inventory.total_defense_bonus() - body.defense_penalty()).max(0),
            strength: attrs.strength,
            dexterity: (attrs.dexterity - body.dexterity_penalty()).max(0),
        }
    }

    pub(crate) fn monster_combat_stats(&self, idx: usize) -> CombatStats {
        let m = &self.monsters[idx];
        let body = &m.body;
        CombatStats {
            attack: (m.stats.attack - body.attack_penalty()).max(0),
            defense: (m.stats.defense - body.defense_penalty()).max(0),
            strength: m.attrs.strength,
            dexterity: (m.attrs.dexterity - body.dexterity_penalty()).max(0),
        }
    }

    pub(crate) fn monster_kind_at(&self, idx: usize) -> MonsterKind {
        match &self.monsters[idx].kind {
            EntityKind::Monster(k) => *k,
            _ => unreachable!(),
        }
    }

    // -- Nombre localizado de monstruo --

    pub fn monster_name(&self, kind: MonsterKind) -> &'static str {
        kind.name(self.language)
    }

    pub fn update_fov(&mut self) {
        fov::compute_fov(&mut self.map, self.player.x, self.player.y, FOV_RADIUS);
    }

    /// Retorna los MonsterKind actualmente visibles y vivos.
    pub fn visible_monster_kinds(&self) -> Vec<MonsterKind> {
        let mut kinds = Vec::new();
        for m in &self.monsters {
            if m.is_dead() { continue; }
            if !self.map.is_visible(m.x, m.y) { continue; }
            if let EntityKind::Monster(k) = &m.kind {
                if !kinds.contains(k) {
                    kinds.push(*k);
                }
            }
        }
        kinds
    }

    /// Drena y retorna la cola de efectos de sonido.
    pub fn drain_sfx(&mut self) -> Vec<Sfx> {
        std::mem::take(&mut self.sfx_queue)
    }

    pub(crate) fn monster_at(&self, x: i32, y: i32) -> Option<usize> {
        self.monsters.iter().position(|m| !m.is_dead() && m.x == x && m.y == y)
    }
}

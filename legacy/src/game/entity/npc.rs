//! Sistema de NPCs con identidad, zona, profesión y personalidad.

use crate::game::entity::entity::{Attributes, DungeonZone, MonsterKind};
use crate::game::infra::i18n::Language;

// ══════════════════════════════════════════════════════
//  PROFESIÓN
// ══════════════════════════════════════════════════════

/// Profesión del NPC (determina la mecánica de interacción).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NpcProfession {
    Blacksmith,
    Seamstress,
    Merchant,
    Hunter,
}

// ══════════════════════════════════════════════════════
//  IDENTIDAD ÚNICA
// ══════════════════════════════════════════════════════

/// Identidad única de cada NPC con nombre.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NpcId {
    // ── Costureras ──
    MarySabs,           // Desagüe
    HenriettaLoyal,     // Necro Limbo
    RobertRobertson,    // Minas

    // ── Herreros ──
    GraceSandisk,       // Desagüe
    SoroMahue,          // Necro Limbo
    MinesLiris,         // Minas

    // ── Mercaderes ──
    TaurenMartlock,     // Desagüe
    JuneFortSterling,   // Necro Limbo
    LeoAstora,          // Minas

    // ── Cazadores ──
    Hugnter,            // Desagüe
    MauriceYulien,      // Necro Limbo
    DerredorStein,      // Minas
}

impl NpcId {
    /// Profesión de este NPC.
    pub fn profession(self) -> NpcProfession {
        match self {
            NpcId::MarySabs | NpcId::HenriettaLoyal | NpcId::RobertRobertson
                => NpcProfession::Seamstress,
            NpcId::GraceSandisk | NpcId::SoroMahue | NpcId::MinesLiris
                => NpcProfession::Blacksmith,
            NpcId::TaurenMartlock | NpcId::JuneFortSterling | NpcId::LeoAstora
                => NpcProfession::Merchant,
            NpcId::Hugnter | NpcId::MauriceYulien | NpcId::DerredorStein
                => NpcProfession::Hunter,
        }
    }

    /// Nombre del NPC (no localizado — es un nombre propio).
    pub fn name(self) -> &'static str {
        match self {
            NpcId::MarySabs         => "Mary Sabs",
            NpcId::HenriettaLoyal   => "Henrietta Loyal",
            NpcId::RobertRobertson  => "Robert Robertson",
            NpcId::GraceSandisk     => "Grace Sandisk",
            NpcId::SoroMahue        => "Soro Mahue",
            NpcId::MinesLiris       => "Mines Liris",
            NpcId::TaurenMartlock   => "Tauren de Martlock",
            NpcId::JuneFortSterling => "June de Fort Sterling",
            NpcId::LeoAstora        => "Leo de Astora",
            NpcId::Hugnter          => "Hugnter",
            NpcId::MauriceYulien    => "Maurice Yulien",
            NpcId::DerredorStein    => "Derredor Stein",
        }
    }

    /// Título de profesión localizado.
    pub fn title(self, lang: Language) -> &'static str {
        match (self.profession(), lang) {
            (NpcProfession::Blacksmith, Language::Spanish)    => "Herrero",
            (NpcProfession::Blacksmith, Language::English)    => "Blacksmith",
            (NpcProfession::Blacksmith, Language::Portuguese) => "Ferreiro",
            (NpcProfession::Blacksmith, Language::German)     => "Schmied",
            (NpcProfession::Seamstress, Language::Spanish)    => "Costurera",
            (NpcProfession::Seamstress, Language::English)    => "Seamstress",
            (NpcProfession::Seamstress, Language::Portuguese) => "Costureira",
            (NpcProfession::Seamstress, Language::German)     => "Schneiderin",
            (NpcProfession::Merchant, Language::Spanish)      => "Mercader",
            (NpcProfession::Merchant, Language::English)      => "Merchant",
            (NpcProfession::Merchant, Language::Portuguese)   => "Mercador",
            (NpcProfession::Merchant, Language::German)       => "Händler",
            (NpcProfession::Hunter, Language::Spanish)        => "Cazador",
            (NpcProfession::Hunter, Language::English)        => "Hunter",
            (NpcProfession::Hunter, Language::Portuguese)     => "Caçador",
            (NpcProfession::Hunter, Language::German)         => "Jäger",
        }
    }

    /// Título completo: "Nombre — Profesión".
    pub fn full_title(self, lang: Language) -> String {
        format!("{} — {}", self.name(), self.title(lang))
    }

    /// NPC de una profesión que corresponde a una zona.
    pub fn for_zone(profession: NpcProfession, zone: DungeonZone) -> Self {
        match (profession, zone) {
            (NpcProfession::Seamstress, DungeonZone::Sewer)      => NpcId::MarySabs,
            (NpcProfession::Seamstress, DungeonZone::Necropolis) => NpcId::HenriettaLoyal,
            (NpcProfession::Seamstress, DungeonZone::Mines)      => NpcId::RobertRobertson,
            (NpcProfession::Blacksmith, DungeonZone::Sewer)      => NpcId::GraceSandisk,
            (NpcProfession::Blacksmith, DungeonZone::Necropolis) => NpcId::SoroMahue,
            (NpcProfession::Blacksmith, DungeonZone::Mines)      => NpcId::MinesLiris,
            (NpcProfession::Merchant, DungeonZone::Sewer)        => NpcId::TaurenMartlock,
            (NpcProfession::Merchant, DungeonZone::Necropolis)   => NpcId::JuneFortSterling,
            (NpcProfession::Merchant, DungeonZone::Mines)        => NpcId::LeoAstora,
            (NpcProfession::Hunter, DungeonZone::Sewer)          => NpcId::Hugnter,
            (NpcProfession::Hunter, DungeonZone::Necropolis)     => NpcId::MauriceYulien,
            (NpcProfession::Hunter, DungeonZone::Mines)          => NpcId::DerredorStein,
        }
    }

    /// ID numérico para serialización.
    pub fn save_id(self) -> u8 {
        match self {
            NpcId::MarySabs         => 0,
            NpcId::HenriettaLoyal   => 1,
            NpcId::RobertRobertson  => 2,
            NpcId::GraceSandisk     => 3,
            NpcId::SoroMahue        => 4,
            NpcId::MinesLiris       => 5,
            NpcId::TaurenMartlock   => 6,
            NpcId::JuneFortSterling => 7,
            NpcId::LeoAstora        => 8,
            NpcId::Hugnter          => 9,
            NpcId::MauriceYulien    => 10,
            NpcId::DerredorStein    => 11,
        }
    }

    /// Recuperar NpcId desde su ID numérico.
    pub fn from_save_id(id: u8) -> Option<Self> {
        match id {
            0  => Some(NpcId::MarySabs),
            1  => Some(NpcId::HenriettaLoyal),
            2  => Some(NpcId::RobertRobertson),
            3  => Some(NpcId::GraceSandisk),
            4  => Some(NpcId::SoroMahue),
            5  => Some(NpcId::MinesLiris),
            6  => Some(NpcId::TaurenMartlock),
            7  => Some(NpcId::JuneFortSterling),
            8  => Some(NpcId::LeoAstora),
            9  => Some(NpcId::Hugnter),
            10 => Some(NpcId::MauriceYulien),
            11 => Some(NpcId::DerredorStein),
            _  => None,
        }
    }
}

// ══════════════════════════════════════════════════════
//  NPC (Instancia en el mapa)
// ══════════════════════════════════════════════════════

/// NPC colocado en el mapa.
#[derive(Debug, Clone)]
pub struct Npc {
    pub x: i32,
    pub y: i32,
    pub id: NpcId,
}

impl Npc {
    pub fn new(x: i32, y: i32, id: NpcId) -> Self {
        Self { x, y, id }
    }

}

// ══════════════════════════════════════════════════════
//  SISTEMA DE BOUNTIES (CAZADORES)
// ══════════════════════════════════════════════════════

/// Estado de una misión de caza activa.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BountyStatus {
    /// El jugador debe matar al objetivo.
    Active,
    /// El objetivo fue eliminado; volver al cazador.
    Completed,
}

/// Misión de caza asignada por un cazador.
#[derive(Debug, Clone)]
pub struct Bounty {
    pub target: MonsterKind,
    pub reward: i32,
    pub hunter_id: NpcId,
    pub status: BountyStatus,
}

/// Monstruos válidos como objetivo de bounty para cada zona (sin jefes).
pub fn bounty_targets(zone: DungeonZone) -> &'static [MonsterKind] {
    match zone {
        DungeonZone::Sewer => &[
            MonsterKind::Crocodile,
            MonsterKind::GiantCentipede,
            MonsterKind::Gremlin,
            MonsterKind::WildDog,
        ],
        DungeonZone::Necropolis => &[
            MonsterKind::Wraith,
            MonsterKind::Skeleton,
            MonsterKind::Homunculus,
            MonsterKind::Zombie,
        ],
        DungeonZone::Mines => &[
            MonsterKind::Orc,
            MonsterKind::Hobgoblin,
            MonsterKind::Goblin,
            MonsterKind::MoleRat,
        ],
    }
}

/// Recompensa base para un objetivo de bounty.
pub fn bounty_base_reward(target: MonsterKind) -> i32 {
    target.xp_reward() * 3
}

/// Calcular recompensa con bonus de stats del NPC cazador.
pub fn bounty_reward(hunter: NpcId, target: MonsterKind, attrs: &Attributes) -> i32 {
    let base = bounty_base_reward(target);
    let bonus = match hunter {
        // Hugnter: CHA >= 4 → +50%
        NpcId::Hugnter => if attrs.charisma >= 4 { base / 2 } else { 0 },
        // Maurice: DES >= 4 → +50%
        NpcId::MauriceYulien => if attrs.dexterity >= 4 { base / 2 } else { 0 },
        // Derredor: FUE >= 4 + CAR >= 3 → +50%
        NpcId::DerredorStein => {
            if attrs.strength >= 4 && attrs.charisma >= 3 { base / 2 } else { 0 }
        }
        _ => 0,
    };
    base + bonus
}

// ══════════════════════════════════════════════════════
//  SISTEMA DE DIÁLOGOS
// ══════════════════════════════════════════════════════

/// Resultado de seleccionar una opción de diálogo.
#[derive(Debug, Clone)]
pub enum DialogueNext {
    /// Ir a otro nodo del árbol.
    Node(usize),
    /// Abrir la interfaz de comercio del NPC.
    Trade,
    /// Aceptar misión de caza o cobrar recompensa.
    /// Si el bounty está completado se cobra; si no, se crea con (target, reward).
    AcceptBounty(MonsterKind, i32),
    /// Cobrar recompensa de un bounty completado.
    CollectBounty,
    /// Cerrar el diálogo.
    End,
}

/// Opción que el jugador puede elegir.
#[derive(Debug, Clone)]
pub struct DialogueChoice {
    pub label: String,
    pub next: DialogueNext,
}

/// Nodo de diálogo: el NPC habla y el jugador elige.
#[derive(Debug, Clone)]
pub struct DialogueNode {
    pub npc_lines: Vec<String>,
    pub choices: Vec<DialogueChoice>,
}

/// Árbol de diálogo completo.
#[derive(Debug, Clone)]
pub struct DialogueTree {
    pub nodes: Vec<DialogueNode>,
}

/// Estado activo de un diálogo en curso.
#[derive(Debug, Clone)]
pub struct DialogueState {
    pub npc_id: NpcId,
    pub tree: DialogueTree,
    pub current_node: usize,
    pub choice_cursor: usize,
}

impl DialogueState {
    pub fn new(npc_id: NpcId, tree: DialogueTree) -> Self {
        Self { npc_id, tree, current_node: 0, choice_cursor: 0 }
    }

    pub fn current(&self) -> &DialogueNode {
        &self.tree.nodes[self.current_node]
    }
}

/// Construye el árbol de diálogo de un NPC según los atributos del jugador.
/// `bounty` es la misión activa (si existe), `bounty_target` es el monstruo
/// que el cazador ofrecería si no hay misión activa.
pub fn build_dialogue(
    npc_id: NpcId,
    attrs: &Attributes,
    lang: Language,
    bounty: Option<&Bounty>,
    bounty_target: Option<(MonsterKind, i32)>,
) -> DialogueTree {
    match npc_id {
        // ── Costureras ──
        NpcId::MarySabs         => build_mary_sabs(attrs, lang),
        NpcId::HenriettaLoyal   => build_henrietta(attrs, lang),
        NpcId::RobertRobertson  => build_robert(attrs, lang),
        // ── Herreros ──
        NpcId::GraceSandisk     => build_grace(attrs, lang),
        NpcId::SoroMahue        => build_soro(attrs, lang),
        NpcId::MinesLiris       => build_mines_liris(attrs, lang),
        // ── Mercaderes ──
        NpcId::TaurenMartlock   => build_tauren(attrs, lang),
        NpcId::JuneFortSterling => build_june(attrs, lang),
        NpcId::LeoAstora        => build_leo(attrs, lang),
        // ── Cazadores ──
        NpcId::Hugnter          => build_hugnter(attrs, lang, bounty, bounty_target),
        NpcId::MauriceYulien    => build_maurice(attrs, lang, bounty, bounty_target),
        NpcId::DerredorStein    => build_derredor(attrs, lang, bounty, bounty_target),
    }
}

// ── Helpers para construir nodos ──

fn node(lines: &[&str], choices: Vec<DialogueChoice>) -> DialogueNode {
    DialogueNode {
        npc_lines: lines.iter().map(|s| s.to_string()).collect(),
        choices,
    }
}

fn choice(label: &str, next: DialogueNext) -> DialogueChoice {
    DialogueChoice { label: label.to_string(), next }
}

fn trade_label(lang: Language) -> &'static str {
    match lang {
        Language::Spanish    => "Comerciar",
        Language::English    => "Trade",
        Language::Portuguese => "Negociar",
        Language::German     => "Handeln",
    }
}

fn goodbye_label(lang: Language) -> &'static str {
    match lang {
        Language::Spanish    => "Adios",
        Language::English    => "Goodbye",
        Language::Portuguese => "Adeus",
        Language::German     => "Auf Wiedersehen",
    }
}

fn who_label(lang: Language) -> &'static str {
    match lang {
        Language::Spanish    => "Quien eres?",
        Language::English    => "Who are you?",
        Language::Portuguese => "Quem é você?",
        Language::German     => "Wer bist du?",
    }
}

/// Opciones estándar para NPCs con comercio: ¿Quién eres? (→1), Comerciar, Adiós.
fn standard_choices(lang: Language) -> Vec<DialogueChoice> {
    vec![
        choice(who_label(lang), DialogueNext::Node(1)),
        choice(trade_label(lang), DialogueNext::Trade),
        choice(goodbye_label(lang), DialogueNext::End),
    ]
}

/// Opciones de vuelta: Comerciar, Adiós.
fn back_choices(lang: Language) -> Vec<DialogueChoice> {
    vec![
        choice(trade_label(lang), DialogueNext::Trade),
        choice(goodbye_label(lang), DialogueNext::End),
    ]
}

/// Opciones para cazadores: ¿Quién eres? (→1), opcionalmente bounty, Adiós.
fn hunter_choices_with_bounty(
    lang: Language,
    offer: Option<(MonsterKind, i32)>,
) -> Vec<DialogueChoice> {
    let mut v = vec![choice(who_label(lang), DialogueNext::Node(1))];
    if let Some((target, reward)) = offer {
        let label = match lang {
            Language::Spanish    => "Aceptar mision",
            Language::English    => "Accept mission",
            Language::Portuguese => "Aceitar missão",
            Language::German     => "Mission annehmen",
        };
        v.push(choice(label, DialogueNext::AcceptBounty(target, reward)));
    }
    v.push(choice(goodbye_label(lang), DialogueNext::End));
    v
}

fn hunter_back(lang: Language) -> Vec<DialogueChoice> {
    vec![
        choice(goodbye_label(lang), DialogueNext::End),
    ]
}

// ══════════════════════════════════════════════════════
//  DIÁLOGOS POR NPC
// ══════════════════════════════════════════════════════

// ── Mary Sabs (Costurera / Desagüe) ──
// Hostilidad inteligente. Si CHA o INT bajos → lástima → mejores precios.
fn build_mary_sabs(attrs: &Attributes, lang: Language) -> DialogueTree {
    let kind = attrs.charisma >= 4 || attrs.intelligence >= 4;
    let greeting: &[&str] = match lang {
        Language::Spanish => if kind {
            &["Hmph. Al menos pareces alguien con",
              "cerebro. Que quieres?"]
        } else {
            &["*suspira* ...otro pobre diablo.",
              "Te hare un precio especial. Por lastima."]
        },
        Language::English => if kind {
            &["Hmph. At least you seem like someone",
              "with a brain. What do you want?"]
        } else {
            &["*sigh* ...another poor soul.",
              "I'll give you a special price. Out of pity."]
        },
        Language::Portuguese => if kind {
            &["Hmph. Pelo menos parece alguém com",
              "cerebro. O que quer?"]
        } else {
            &["*suspiro* ...outro pobre coitado.",
              "Vou te fazer um preço especial. Por pena."]
        },
        Language::German => if kind {
            &["Hmph. Du scheinst wenigstens jemand",
              "mit Verstand zu sein. Was willst du?"]
        } else {
            &["*seufz* ...noch ein armer Tropf.",
              "Ich mach dir einen Sonderpreis. Aus Mitleid."]
        },
    };
    let lore: &[&str] = match lang {
        Language::Spanish => &["Era la mujer mas bella de este pozo...",
                               "hasta que un gremlin me quemo media cara.",
                               "Ahora solo tengo mis agujas y mi odio."],
        Language::English => &["I was the most beautiful woman here...",
                               "until a gremlin burned half my face.",
                               "Now I only have my needles and my hatred."],
        Language::Portuguese => &["Eu era a mulher mais bonita daqui...",
                                  "até um gremlin queimar metade do meu rosto.",
                                  "Agora só tenho minhas agulhas e meu ódio."],
        Language::German => &["Ich war die schönste Frau hier...",
                              "bis ein Gremlin mir das halbe Gesicht verbrannte.",
                              "Jetzt habe ich nur meine Nadeln und meinen Hass."],
    };
    DialogueTree {
        nodes: vec![
            node(greeting, standard_choices(lang)),
            node(lore, back_choices(lang)),
        ],
    }
}

// ── Henrietta Loyal (Costurera / Necro Limbo) ──
// Anciana pervertida. Le gustan los musculosos. Odia flacos inteligentes.
fn build_henrietta(attrs: &Attributes, lang: Language) -> DialogueTree {
    let strong = attrs.strength >= 5;
    let nerd = attrs.strength < 4 && attrs.intelligence >= 4;
    let greeting: &[&str] = match lang {
        Language::Spanish => if strong {
            &["Oh my! Mira esos musculos!",
              "Ven aqui, carinio... te hare un buen precio."]
        } else if nerd {
            &["Ugh, otro flacucho sabelotodo.",
              "Que quieres? Rapido, no tengo todo el dia."]
        } else {
            &["Hola querido. Necesitas algo remendado?"]
        },
        Language::English => if strong {
            &["Oh my! Look at those muscles!",
              "Come here, darling... I'll give you a good price."]
        } else if nerd {
            &["Ugh, another scrawny know-it-all.",
              "What do you want? Quick, I don't have all day."]
        } else {
            &["Hello dear. Need something mended?"]
        },
        Language::Portuguese => if strong {
            &["Oh meu! Olha esses músculos!",
              "Vem aqui, querido... vou te fazer um bom preço."]
        } else if nerd {
            &["Ugh, outro magrelo sabe-tudo.",
              "O que quer? Rápido, não tenho o dia todo."]
        } else {
            &["Olá querido. Precisa de algo remendado?"]
        },
        Language::German => if strong {
            &["Oh mein! Schau dir diese Muskeln an!",
              "Komm her, Liebling... guter Preis für dich."]
        } else if nerd {
            &["Ugh, noch so ein dünner Besserwisser.",
              "Was willst du? Schnell, ich hab nicht ewig Zeit."]
        } else {
            &["Hallo Liebling. Brauchst du was geflickt?"]
        },
    };
    let lore: &[&str] = match lang {
        Language::Spanish => &["Soy Henrietta, tengo mas anios que este lugar.",
                               "Adoro la companiia de hombres fuertes...",
                               "y detesto a los enclenques presumidos."],
        Language::English => &["I'm Henrietta, older than this place itself.",
                               "I adore the company of strong men...",
                               "and I despise scrawny showoffs."],
        Language::Portuguese => &["Sou Henrietta, mais velha que este lugar.",
                                  "Adoro a companhia de homens fortes...",
                                  "e detesto os fracos convencidos."],
        Language::German => &["Ich bin Henrietta, älter als dieser Ort.",
                              "Ich liebe die Gesellschaft starker Männer...",
                              "und ich verabscheue dünne Angeber."],
    };
    DialogueTree {
        nodes: vec![
            node(greeting, standard_choices(lang)),
            node(lore, back_choices(lang)),
        ],
    }
}

// ── Robert Robertson (Costurera / Minas) ──
// Joven pasional. Le gustan los carismáticos.
fn build_robert(attrs: &Attributes, lang: Language) -> DialogueTree {
    let charming = attrs.charisma >= 4;
    let greeting: &[&str] = match lang {
        Language::Spanish => if charming {
            &["Ay! Pero que galan! Sientate, cuentame",
              "todo... y de paso vemos tu ropa."]
        } else {
            &["Hm. Otro sin gracia.",
              "Bueno, que necesitas?"]
        },
        Language::English => if charming {
            &["Oh! What a charmer! Sit down, tell me",
              "everything... and let's look at your clothes."]
        } else {
            &["Hm. Another dull one.",
              "Well, what do you need?"]
        },
        Language::Portuguese => if charming {
            &["Ai! Que galante! Senta, me conta",
              "tudo... e vamos ver sua roupa."]
        } else {
            &["Hm. Outro sem graça.",
              "Bem, o que precisa?"]
        },
        Language::German => if charming {
            &["Oh! Was für ein Charmeur! Setz dich,",
              "erzähl mir alles... und zeig mir deine Kleidung."]
        } else {
            &["Hm. Noch einer ohne Charme.",
              "Nun, was brauchst du?"]
        },
    };
    let lore: &[&str] = match lang {
        Language::Spanish => &["Soy Robert. Vivo aqui porque me gusta",
                               "la intensidad de este lugar.",
                               "La vida es corta, hay que disfrutarla!"],
        Language::English => &["I'm Robert. I live here because I enjoy",
                               "the intensity of this place.",
                               "Life is short, you gotta enjoy it!"],
        Language::Portuguese => &["Sou Robert. Moro aqui porque gosto",
                                  "da intensidade deste lugar.",
                                  "A vida é curta, tem que aproveitar!"],
        Language::German => &["Ich bin Robert. Ich lebe hier weil mir",
                              "die Intensität gefällt.",
                              "Das Leben ist kurz, man muss es genießen!"],
    };
    DialogueTree {
        nodes: vec![
            node(greeting, standard_choices(lang)),
            node(lore, back_choices(lang)),
        ],
    }
}

// ── Grace Sandisk (Herrera / Desagüe) ──
// Salvaje, intenta comprar barato. CHA estabiliza precios.
fn build_grace(attrs: &Attributes, lang: Language) -> DialogueTree {
    let smooth = attrs.charisma >= 4;
    let greeting: &[&str] = match lang {
        Language::Spanish => if smooth {
            &["Hmm... tu si sabes negociar.",
              "Precio justo, sin trucos."]
        } else {
            &["Oye! Te compro esa espada por...",
              "dos monedas. Es mi mejor oferta. Que dices?"]
        },
        Language::English => if smooth {
            &["Hmm... you know how to negotiate.",
              "Fair price, no tricks."]
        } else {
            &["Hey! I'll buy that sword for...",
              "two coins. Best offer. What do you say?"]
        },
        Language::Portuguese => if smooth {
            &["Hmm... você sabe negociar.",
              "Preço justo, sem truques."]
        } else {
            &["Ei! Te compro essa espada por...",
              "duas moedas. Melhor oferta. Que diz?"]
        },
        Language::German => if smooth {
            &["Hmm... du kannst verhandeln.",
              "Fairer Preis, keine Tricks."]
        } else {
            &["Hey! Ich kauf dir das Schwert für...",
              "zwei Münzen ab. Bestes Angebot. Na?"]
        },
    };
    let lore: &[&str] = match lang {
        Language::Spanish => &["Soy Grace. Aprendi a forjar robando",
                               "herramientas de otros herreros.",
                               "En este agujero, o robas o mueres."],
        Language::English => &["I'm Grace. I learned to forge by stealing",
                               "tools from other blacksmiths.",
                               "In this hole, you steal or you die."],
        Language::Portuguese => &["Sou Grace. Aprendi a forjar roubando",
                                  "ferramentas de outros ferreiros.",
                                  "Neste buraco, ou rouba ou morre."],
        Language::German => &["Ich bin Grace. Ich lernte das Schmieden",
                              "indem ich Werkzeug anderer stahl.",
                              "In diesem Loch stiehlt man oder stirbt."],
    };
    DialogueTree {
        nodes: vec![
            node(greeting, standard_choices(lang)),
            node(lore, back_choices(lang)),
        ],
    }
}

// ── Soro Mahue (Herrero / Necro Limbo) ──
// Hombre de honor. Nada lo inmuta.
fn build_soro(_attrs: &Attributes, lang: Language) -> DialogueTree {
    let greeting: &[&str] = match lang {
        Language::Spanish => &["Bienvenido. Un precio justo por un",
                               "trabajo justo. Asi ha sido siempre."],
        Language::English => &["Welcome. A fair price for fair work.",
                               "That's how it's always been."],
        Language::Portuguese => &["Bem-vindo. Preço justo por trabalho",
                                  "justo. Assim sempre foi."],
        Language::German => &["Willkommen. Fairer Preis für faire Arbeit.",
                              "So war es schon immer."],
    };
    let lore: &[&str] = match lang {
        Language::Spanish => &["Soy Soro Mahue. Forjo desde que tengo",
                               "memoria. Mi honor es mi yunque:",
                               "ambos son irrompibles."],
        Language::English => &["I'm Soro Mahue. I've forged since I can",
                               "remember. My honor is my anvil:",
                               "both are unbreakable."],
        Language::Portuguese => &["Sou Soro Mahue. Forjo desde que me",
                                  "lembro. Minha honra é minha bigorna:",
                                  "ambas são inquebrantáveis."],
        Language::German => &["Ich bin Soro Mahue. Ich schmiede seit ich",
                              "denken kann. Meine Ehre ist mein Amboss:",
                              "beide sind unzerbrechlich."],
    };
    DialogueTree {
        nodes: vec![
            node(greeting, standard_choices(lang)),
            node(lore, back_choices(lang)),
        ],
    }
}

// ── Mines Liris (Herrero / Minas) ──
// Despreciable, avaricioso. CHA ayuda a negociar.
fn build_mines_liris(attrs: &Attributes, lang: Language) -> DialogueTree {
    let smooth = attrs.charisma >= 4;
    let greeting: &[&str] = match lang {
        Language::Spanish => if smooth {
            &["Tch... esta bien, te hare un descuento.",
              "Pero no se lo digas a nadie."]
        } else {
            &["Quieres calidad? Paga calidad.",
              "Sin excepciones, sin lloriqueos."]
        },
        Language::English => if smooth {
            &["Tch... fine, I'll give you a discount.",
              "But don't tell anyone."]
        } else {
            &["You want quality? Pay for quality.",
              "No exceptions, no whining."]
        },
        Language::Portuguese => if smooth {
            &["Tch... ta bem, te dou um desconto.",
              "Mas não conta pra ninguém."]
        } else {
            &["Quer qualidade? Pague por qualidade.",
              "Sem exceções, sem choramingo."]
        },
        Language::German => if smooth {
            &["Tch... gut, ich geb dir einen Rabatt.",
              "Aber sag es niemandem."]
        } else {
            &["Du willst Qualität? Zahl für Qualität.",
              "Keine Ausnahmen, kein Gejammer."]
        },
    };
    let lore: &[&str] = match lang {
        Language::Spanish => &["Soy Mines Liris. El mejor herrero de",
                               "estas minas. Y el mas caro.",
                               "Si no te gusta, busca otro."],
        Language::English => &["I'm Mines Liris. The best blacksmith in",
                               "these mines. And the priciest.",
                               "Don't like it? Find someone else."],
        Language::Portuguese => &["Sou Mines Liris. O melhor ferreiro",
                                  "destas minas. E o mais caro.",
                                  "Não gostou? Procure outro."],
        Language::German => &["Ich bin Mines Liris. Der beste Schmied",
                              "dieser Minen. Und der teuerste.",
                              "Gefällt dir nicht? Such dir jemand anderen."],
    };
    DialogueTree {
        nodes: vec![
            node(greeting, standard_choices(lang)),
            node(lore, back_choices(lang)),
        ],
    }
}

// ── Tauren de Martlock (Mercader / Desagüe) ──
// Feroz regateador. Odia a los sabelotodo (INT alto = precios caros).
fn build_tauren(attrs: &Attributes, lang: Language) -> DialogueTree {
    let smartass = attrs.intelligence >= 5;
    let greeting: &[&str] = match lang {
        Language::Spanish => if smartass {
            &["Oh, otro 'genio'. Odio a los sabelotodo.",
              "El precio sube. Por ser tu."]
        } else {
            &["Bien, al grano. Compra o vende.",
              "No tengo tiempo para charlas."]
        },
        Language::English => if smartass {
            &["Oh, another 'genius'. I hate know-it-alls.",
              "Price goes up. Just for you."]
        } else {
            &["Right, let's get to it. Buy or sell.",
              "I don't have time for chitchat."]
        },
        Language::Portuguese => if smartass {
            &["Oh, outro 'gênio'. Odeio sabe-tudos.",
              "O preço sobe. Só pra você."]
        } else {
            &["Bem, direto ao ponto. Compra ou vende.",
              "Não tenho tempo pra conversa."]
        },
        Language::German => if smartass {
            &["Oh, noch ein 'Genie'. Ich hasse Besserwisser.",
              "Preis steigt. Nur für dich."]
        } else {
            &["Gut, zur Sache. Kaufen oder verkaufen.",
              "Ich hab keine Zeit für Geplauder."]
        },
    };
    let lore: &[&str] = match lang {
        Language::Spanish => &["Soy Tauren de Martlock. El mejor",
                               "comerciante del Desague.",
                               "Y no, no es negociable."],
        Language::English => &["I'm Tauren de Martlock. The best",
                               "merchant in the Sewer.",
                               "And no, that's not negotiable."],
        Language::Portuguese => &["Sou Tauren de Martlock. O melhor",
                                  "comerciante do Esgoto.",
                                  "E não, isso não é negociável."],
        Language::German => &["Ich bin Tauren von Martlock. Der beste",
                              "Händler der Kanalisation.",
                              "Und nein, das ist nicht verhandelbar."],
    };
    DialogueTree {
        nodes: vec![
            node(greeting, standard_choices(lang)),
            node(lore, back_choices(lang)),
        ],
    }
}

// ── June de Fort Sterling (Mercader / Necro Limbo) ──
// Amigable, le gustan los intelectuales. MEN alto = mejores precios.
fn build_june(attrs: &Attributes, lang: Language) -> DialogueTree {
    let intellectual = attrs.mind >= 4;
    let greeting: &[&str] = match lang {
        Language::Spanish => if intellectual {
            &["Que placer! Alguien con quien tener una",
              "conversacion decente. Bienvenido!"]
        } else {
            &["Hola! Soy June. Necesitas algo?",
              "Tengo de todo un poco."]
        },
        Language::English => if intellectual {
            &["What a pleasure! Someone with whom I can",
              "have a decent conversation. Welcome!"]
        } else {
            &["Hello! I'm June. Need something?",
              "I have a little of everything."]
        },
        Language::Portuguese => if intellectual {
            &["Que prazer! Alguém com quem ter uma",
              "conversa decente. Bem-vindo!"]
        } else {
            &["Olá! Sou June. Precisa de algo?",
              "Tenho de tudo um pouco."]
        },
        Language::German => if intellectual {
            &["Was für eine Freude! Jemand mit dem man",
              "ein anständiges Gespräch führen kann!"]
        } else {
            &["Hallo! Ich bin June. Brauchst du was?",
              "Ich habe von allem etwas."]
        },
    };
    let lore: &[&str] = match lang {
        Language::Spanish => &["Soy June de Fort Sterling. Prefiero crear",
                               "antes que destruir. Este lugar necesita",
                               "mas arte y menos espadas."],
        Language::English => &["I'm June de Fort Sterling. I prefer to create",
                               "rather than destroy. This place needs",
                               "more art and fewer swords."],
        Language::Portuguese => &["Sou June de Fort Sterling. Prefiro criar",
                                  "do que destruir. Este lugar precisa de",
                                  "mais arte e menos espadas."],
        Language::German => &["Ich bin June von Fort Sterling. Ich erschaffe",
                              "lieber als zu zerstören. Dieser Ort braucht",
                              "mehr Kunst und weniger Schwerter."],
    };
    DialogueTree {
        nodes: vec![
            node(greeting, standard_choices(lang)),
            node(lore, back_choices(lang)),
        ],
    }
}

// ── Leo de Astora (Mercader / Minas) ──
// Aventurero, curioso. SUE alto = mejores precios.
fn build_leo(attrs: &Attributes, lang: Language) -> DialogueTree {
    let lucky = attrs.luck >= 5;
    let greeting: &[&str] = match lang {
        Language::Spanish => if lucky {
            &["Tienes suerte! Y los afortunados",
              "merecen un buen trato. Bienvenido!"]
        } else {
            &["Hmm, mala suerte. Pero mis precios",
              "son lo que son. Que buscas?"]
        },
        Language::English => if lucky {
            &["You're lucky! And the lucky ones",
              "deserve a good deal. Welcome!"]
        } else {
            &["Hmm, bad luck. But my prices",
              "are what they are. What are you looking for?"]
        },
        Language::Portuguese => if lucky {
            &["Você tem sorte! E os sortudos",
              "merecem um bom negócio. Bem-vindo!"]
        } else {
            &["Hmm, má sorte. Mas meus preços",
              "são o que são. O que procura?"]
        },
        Language::German => if lucky {
            &["Du hast Glück! Und Glückspilze",
              "verdienen ein gutes Geschäft. Willkommen!"]
        } else {
            &["Hmm, Pech gehabt. Aber meine Preise",
              "sind was sie sind. Was suchst du?"]
        },
    };
    let lore: &[&str] = match lang {
        Language::Spanish => &["Soy Leo de Astora. Aventurero, explorador,",
                               "casi-muerto profesional. Mi curiosidad",
                               "me ha salvado... y casi matado."],
        Language::English => &["I'm Leo de Astora. Adventurer, explorer,",
                               "professional almost-dead. My curiosity",
                               "has saved me... and nearly killed me."],
        Language::Portuguese => &["Sou Leo de Astora. Aventureiro, explorador,",
                                  "quase-morto profissional. Minha curiosidade",
                                  "me salvou... e quase me matou."],
        Language::German => &["Ich bin Leo von Astora. Abenteurer, Entdecker,",
                              "Beinahe-Toter von Beruf. Meine Neugier",
                              "hat mich gerettet... und fast umgebracht."],
    };
    DialogueTree {
        nodes: vec![
            node(greeting, standard_choices(lang)),
            node(lore, back_choices(lang)),
        ],
    }
}

// ── Helpers de texto de bounty para cazadores ──

fn bounty_active_lines(lang: Language) -> &'static [&'static str] {
    match lang {
        Language::Spanish    => &["Ya tienes una mision.",
                                  "Mata al objetivo y vuelve."],
        Language::English    => &["You already have a mission.",
                                  "Kill the target and come back."],
        Language::Portuguese => &["Você já tem uma missão.",
                                  "Mate o alvo e volte."],
        Language::German     => &["Du hast schon eine Mission.",
                                  "Töte das Ziel und komm zurück."],
    }
}

fn bounty_complete_lines(reward: i32, lang: Language) -> Vec<String> {
    match lang {
        Language::Spanish    => vec!["Buen trabajo.".into(),
                                     format!("Toma, {} de oro. Te lo ganaste.", reward)],
        Language::English    => vec!["Good job.".into(),
                                     format!("Here, {} gold. You earned it.", reward)],
        Language::Portuguese => vec!["Bom trabalho.".into(),
                                     format!("Toma, {} de ouro. Você mereceu.", reward)],
        Language::German     => vec!["Gute Arbeit.".into(),
                                     format!("{} Gold. Du hast es dir verdient.", reward)],
    }
}

fn collect_label(lang: Language) -> &'static str {
    match lang {
        Language::Spanish    => "Cobrar recompensa",
        Language::English    => "Collect reward",
        Language::Portuguese => "Cobrar recompensa",
        Language::German     => "Belohnung einsammeln",
    }
}

// ── Hugnter (Cazador / Desagüe) ──
// Anciano fornido, pocas palabras. CHA = mejores recompensas.
fn build_hugnter(
    attrs: &Attributes,
    lang: Language,
    bounty: Option<&Bounty>,
    offer: Option<(MonsterKind, i32)>,
) -> DialogueTree {
    let smooth = attrs.charisma >= 4;

    // ¿Bounty completado y es NUESTRO cazador?
    if let Some(b) = bounty {
        if b.hunter_id == NpcId::Hugnter && b.status == BountyStatus::Completed {
            let lines = bounty_complete_lines(b.reward, lang);
            return DialogueTree {
                nodes: vec![DialogueNode {
                    npc_lines: lines,
                    choices: vec![
                        choice(collect_label(lang), DialogueNext::CollectBounty),
                    ],
                }],
            };
        }
    }

    // ¿Ya tiene bounty activo?
    let has_active = bounty.is_some();

    let greeting: Vec<String> = if has_active {
        bounty_active_lines(lang).iter().map(|s| s.to_string()).collect()
    } else if let Some((target, reward)) = offer {
        let name = target.name(lang);
        match lang {
            Language::Spanish => vec![
                if smooth { "...hm. Buen hombre.".into() } else { "...*grunido*".into() },
                format!("Mata a un {}.", name),
                format!("{} de oro. *asiente*", reward),
            ],
            Language::English => vec![
                if smooth { "...hm. Good man.".into() } else { "...*grunt*".into() },
                format!("Kill a {}.", name),
                format!("{} gold. *nods*", reward),
            ],
            Language::Portuguese => vec![
                if smooth { "...hm. Bom homem.".into() } else { "...*grunhido*".into() },
                format!("Mate um {}.", name),
                format!("{} de ouro. *assente*", reward),
            ],
            Language::German => vec![
                if smooth { "...hm. Guter Mann.".into() } else { "...*Grunzen*".into() },
                format!("Töte einen {}.", name),
                format!("{} Gold. *nickt*", reward),
            ],
        }
    } else {
        match lang {
            Language::Spanish => if smooth {
                vec!["...hm. Buen hombre.".into(), "*asiente lentamente*".into()]
            } else {
                vec!["...*grunido*".into(), "Que?".into()]
            },
            Language::English => if smooth {
                vec!["...hm. Good man.".into(), "*nods slowly*".into()]
            } else {
                vec!["...*grunt*".into(), "What?".into()]
            },
            Language::Portuguese => if smooth {
                vec!["...hm. Bom homem.".into(), "*assente devagar*".into()]
            } else {
                vec!["...*grunhido*".into(), "Que?".into()]
            },
            Language::German => if smooth {
                vec!["...hm. Guter Mann.".into(), "*nickt langsam*".into()]
            } else {
                vec!["...*Grunzen*".into(), "Was?".into()]
            },
        }
    };

    let can_offer = offer.is_some() && !has_active;
    let lore: &[&str] = match lang {
        Language::Spanish => &["...Hugnter. Cazaba antes.",
                               "Ahora... solo quedan sombras.",
                               "*mira al vacio*"],
        Language::English => &["...Hugnter. Used to hunt.",
                               "Now... only shadows remain.",
                               "*stares into the void*"],
        Language::Portuguese => &["...Hugnter. Caçava antes.",
                                  "Agora... só restam sombras.",
                                  "*olha para o vazio*"],
        Language::German => &["...Hugnter. Habe früher gejagt.",
                              "Jetzt... nur noch Schatten.",
                              "*starrt ins Leere*"],
    };
    DialogueTree {
        nodes: vec![
            DialogueNode {
                npc_lines: greeting,
                choices: hunter_choices_with_bounty(lang, if can_offer { offer } else { None }),
            },
            node(lore, hunter_back(lang)),
        ],
    }
}

// ── Maurice Yulien (Cazador / Necro Limbo) ──
// Joven fiestero. DES baja = no ofrece nada, solo se burla.
fn build_maurice(
    attrs: &Attributes,
    lang: Language,
    bounty: Option<&Bounty>,
    offer: Option<(MonsterKind, i32)>,
) -> DialogueTree {
    let agile = attrs.dexterity >= 4;

    // ¿Bounty completado?
    if let Some(b) = bounty {
        if b.hunter_id == NpcId::MauriceYulien && b.status == BountyStatus::Completed {
            let lines = bounty_complete_lines(b.reward, lang);
            return DialogueTree {
                nodes: vec![DialogueNode {
                    npc_lines: lines,
                    choices: vec![
                        choice(collect_label(lang), DialogueNext::CollectBounty),
                    ],
                }],
            };
        }
    }

    let has_active = bounty.is_some();
    // Maurice requiere DES >= 4 para ofrecer misión.
    let can_offer = agile && offer.is_some() && !has_active;

    let greeting: Vec<String> = if has_active {
        bounty_active_lines(lang).iter().map(|s| s.to_string()).collect()
    } else if can_offer {
        let (target, reward) = offer.unwrap();
        let name = target.name(lang);
        match lang {
            Language::Spanish => vec![
                "Ey! Rapido y agil! Me gustas.".into(),
                format!("Caza a un {} por mi.", name),
                format!("Te dare {} de oro. Facil!", reward),
            ],
            Language::English => vec![
                "Hey! Fast and agile! I like you.".into(),
                format!("Hunt a {} for me.", name),
                format!("I'll give you {} gold. Easy!", reward),
            ],
            Language::Portuguese => vec![
                "Ei! Rápido e ágil! Gosto de você.".into(),
                format!("Cace um {} pra mim.", name),
                format!("Te dou {} de ouro. Fácil!", reward),
            ],
            Language::German => vec![
                "Hey! Schnell und wendig! Du gefällst mir.".into(),
                format!("Jag einen {} für mich.", name),
                format!("Ich geb dir {} Gold. Einfach!", reward),
            ],
        }
    } else if agile {
        match lang {
            Language::Spanish => vec!["Ey! Rapido y agil! Me gustas.".into(),
                                      "Pero no tengo nada por ahora.".into()],
            Language::English => vec!["Hey! Fast and agile! I like you.".into(),
                                      "But I've got nothing right now.".into()],
            Language::Portuguese => vec!["Ei! Rápido e ágil! Gosto de você.".into(),
                                         "Mas não tenho nada agora.".into()],
            Language::German => vec!["Hey! Schnell und wendig!".into(),
                                     "Aber ich hab gerade nichts.".into()],
        }
    } else {
        match lang {
            Language::Spanish => vec!["Tu? Cazar? Ja!".into(),
                                      "Ni puedes quitarte los zapatos sin caerte.".into()],
            Language::English => vec!["You? Hunt? Ha!".into(),
                                      "You can't even take your shoes off without falling.".into()],
            Language::Portuguese => vec!["Você? Caçar? Ha!".into(),
                                         "Nem consegue tirar os sapatos sem cair.".into()],
            Language::German => vec!["Du? Jagen? Ha!".into(),
                                     "Du kannst nichtmal die Schuhe ausziehen ohne hinzufallen.".into()],
        }
    };

    let lore: &[&str] = match lang {
        Language::Spanish => &["Soy Maurice Yulien! El alma de la fiesta!",
                               "Me llaman demente por ser feliz aqui...",
                               "pero quien quiere ser triste? No yo!"],
        Language::English => &["I'm Maurice Yulien! Life of the party!",
                               "They call me insane for being happy here...",
                               "but who wants to be sad? Not me!"],
        Language::Portuguese => &["Sou Maurice Yulien! A alma da festa!",
                                  "Me chamam de louco por ser feliz aqui...",
                                  "mas quem quer ser triste? Eu não!"],
        Language::German => &["Ich bin Maurice Yulien! Der Star jeder Party!",
                              "Sie nennen mich verrückt weil ich hier glücklich bin...",
                              "aber wer will schon traurig sein? Ich nicht!"],
    };
    DialogueTree {
        nodes: vec![
            DialogueNode {
                npc_lines: greeting,
                choices: hunter_choices_with_bounty(lang, if can_offer { offer } else { None }),
            },
            node(lore, hunter_back(lang)),
        ],
    }
}

// ── Derredor Stein (Cazador / Minas) ──
// Paternal, ayuda a quien se esfuerza. FUE+CAR = mejores recompensas.
fn build_derredor(
    attrs: &Attributes,
    lang: Language,
    bounty: Option<&Bounty>,
    offer: Option<(MonsterKind, i32)>,
) -> DialogueTree {
    let worthy = attrs.strength >= 4 && attrs.charisma >= 3;

    // ¿Bounty completado?
    if let Some(b) = bounty {
        if b.hunter_id == NpcId::DerredorStein && b.status == BountyStatus::Completed {
            let lines = bounty_complete_lines(b.reward, lang);
            return DialogueTree {
                nodes: vec![DialogueNode {
                    npc_lines: lines,
                    choices: vec![
                        choice(collect_label(lang), DialogueNext::CollectBounty),
                    ],
                }],
            };
        }
    }

    let has_active = bounty.is_some();
    let can_offer = offer.is_some() && !has_active;

    let greeting: Vec<String> = if has_active {
        bounty_active_lines(lang).iter().map(|s| s.to_string()).collect()
    } else if can_offer {
        let (target, reward) = offer.unwrap();
        let name = target.name(lang);
        match lang {
            Language::Spanish => vec![
                if worthy { "Veo fuerza y determinacion en ti.".into() }
                else { "Todos pueden mejorar, muchacho.".into() },
                format!("Necesito que elimines a un {}.", name),
                format!("La paga es {} de oro.", reward),
            ],
            Language::English => vec![
                if worthy { "I see strength and determination in you.".into() }
                else { "Everyone can improve, kid.".into() },
                format!("I need you to eliminate a {}.", name),
                format!("The pay is {} gold.", reward),
            ],
            Language::Portuguese => vec![
                if worthy { "Vejo força e determinação em você.".into() }
                else { "Todos podem melhorar, garoto.".into() },
                format!("Preciso que elimine um {}.", name),
                format!("O pagamento é {} de ouro.", reward),
            ],
            Language::German => vec![
                if worthy { "Ich sehe Stärke und Entschlossenheit.".into() }
                else { "Jeder kann sich verbessern, Junge.".into() },
                format!("Ich brauche dass du einen {} eliminierst.", name),
                format!("Die Bezahlung ist {} Gold.", reward),
            ],
        }
    } else {
        match lang {
            Language::Spanish => if worthy {
                vec!["Veo fuerza y determinacion en ti.".into(),
                     "Bien, hijo. Pero no tengo trabajo ahora.".into()]
            } else {
                vec!["Todos pueden mejorar, muchacho.".into(),
                     "Sigue esforzandote.".into()]
            },
            Language::English => if worthy {
                vec!["I see strength and determination in you.".into(),
                     "Good, son. But I have no work right now.".into()]
            } else {
                vec!["Everyone can improve, kid.".into(),
                     "Keep at it.".into()]
            },
            Language::Portuguese => if worthy {
                vec!["Vejo força e determinação em você.".into(),
                     "Bem, filho. Mas não tenho trabalho agora.".into()]
            } else {
                vec!["Todos podem melhorar, garoto.".into(),
                     "Continue se esforçando.".into()]
            },
            Language::German => if worthy {
                vec!["Ich sehe Stärke und Entschlossenheit.".into(),
                     "Gut, Junge. Aber ich hab gerade keine Arbeit.".into()]
            } else {
                vec!["Jeder kann sich verbessern, Junge.".into(),
                     "Mach weiter so.".into()]
            },
        }
    };

    let lore: &[&str] = match lang {
        Language::Spanish => &["Soy Derredor Stein. Llevo anios aqui",
                               "cuidando a los que bajan.",
                               "Alguien tiene que hacerlo."],
        Language::English => &["I'm Derredor Stein. I've been here for years",
                               "looking after those who descend.",
                               "Someone has to do it."],
        Language::Portuguese => &["Sou Derredor Stein. Estou aqui há anos",
                                  "cuidando dos que descem.",
                                  "Alguém tem que fazer isso."],
        Language::German => &["Ich bin Derredor Stein. Ich bin seit Jahren hier",
                              "und kümmere mich um die Absteiger.",
                              "Irgendjemand muss es ja tun."],
    };
    DialogueTree {
        nodes: vec![
            DialogueNode {
                npc_lines: greeting,
                choices: hunter_choices_with_bounty(lang, if can_offer { offer } else { None }),
            },
            node(lore, hunter_back(lang)),
        ],
    }
}

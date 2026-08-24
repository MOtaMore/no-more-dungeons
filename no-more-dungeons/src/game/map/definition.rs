use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Root structure of a map definition JSON file.
///
/// Each map is defined by a `.json` file that references one or more
/// PNG **layers** and a **palette** mapping pixel colors to tile
/// definitions. Layers are composited in order: later layers override
/// earlier ones wherever a pixel is not fully transparent.
///
/// Example (minimal):
/// ```json
/// {
///   "name": "Test Dungeon",
///   "layers": ["base.png", "objects.png"],
///   "spawn_color": "#FFFF00",
///   "palette": {
///     "#000000": { "kind": "wall", "glyph": "#", "fg": [85,85,85], "material": "stone" }
///   }
/// }
/// ```
#[derive(Deserialize)]
pub struct MapDefinition {
    /// Human-readable name for this map.
    pub name: String,

    /// Ordered list of PNG layer filenames (relative to the JSON file).
    /// Layers are composited bottom-up; later layers override earlier ones
    /// for non-transparent pixels.
    pub layers: Vec<String>,

    /// Hex color string (e.g. `"#FFFF00"`) that marks the player spawn
    /// point. The pixel at this color becomes a floor tile and is
    /// recorded as the spawn position.
    pub spawn_color: String,

    /// Hex color string for the default tile used when a pixel color is
    /// not found in the palette. If omitted, unknown colors become void.
    #[serde(default)]
    pub default_color: Option<String>,

    /// Maps hex color strings (`"#RRGGBB"`) to tile definitions.
    pub palette: HashMap<String, TileDef>,

    /// Optional PNG layer filename for entity placement. Pixel colors
    /// in this layer are mapped via `entities` to spawn game entities.
    /// Pixels with colors not in the entity map (e.g. `#000000`) are
    /// ignored.
    #[serde(default)]
    pub entity_layer: Option<String>,

    /// Maps hex color strings to entity definitions for spawning from
    /// the `entity_layer`.
    #[serde(default)]
    pub entities: HashMap<String, EntityDef>,
}

/// Defines how a single palette color is translated into a game tile.
#[derive(Deserialize)]
pub struct TileDef {
    /// Tile category — used for physics/logic (e.g. `"wall"`, `"floor"`,
    /// `"water"`, `"door"`, `"grass"`, `"stairs_down"`, `"stairs_up"`,
    /// `"void"`).
    pub kind: String,

    /// ASCII character drawn on the terminal (e.g. `"#"`, `"."`, `"~"`).
    /// Must be exactly one character.
    pub glyph: String,

    /// Foreground color as `[R, G, B]`.
    #[serde(default = "default_fg")]
    pub fg: [u8; 3],

    /// Background color as `[R, G, B]`.
    #[serde(default)]
    pub bg: [u8; 3],

    /// Style string: `"none"`, `"bold"`, `"dim"`, `"reverse"`.
    #[serde(default)]
    pub style: Option<String>,

    /// The physical material of this tile (e.g. `"stone"`, `"wood"`,
    /// `"dirt"`, `"water"`, `"metal"`). Used for sound effects,
    /// durability, and flavour text.
    #[serde(default)]
    pub material: Option<String>,

    /// Whether this tile blocks movement. If omitted, inferred from
    /// `kind` (`"wall"` and `"void"` are solid by default).
    #[serde(default)]
    pub solid: Option<bool>,

    /// Whether this tile blocks line of sight. If omitted, same as
    /// `solid`.
    #[serde(default)]
    pub opaque: Option<bool>,

    /// Optional interaction attached to this tile.
    #[serde(default)]
    pub interaction: Option<Interaction>,
}

/// Describes what happens when the player interacts with a tile.
#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Interaction {
    /// Interaction category:
    /// - `"npc"` — references an NPC by `id`.
    /// - `"container"` — item storage (chest, barrel, …) by `id`.
    /// - `"door"` — openable/closeable barrier.
    /// - `"stairs"` — level transition, `target` names the destination.
    /// - `"sign"` — readable text, stored in `text`.
    /// - `"trigger"` — custom scripted event by `id`.
    #[serde(rename = "type")]
    pub interaction_type: String,

    /// Identifier for the referenced entity (NPC id, container id, etc.).
    #[serde(default)]
    pub id: Option<String>,

    /// Target destination (for stairs, portals, etc.).
    #[serde(default)]
    pub target: Option<String>,

    /// Readable text (for signs, plaques, etc.).
    #[serde(default)]
    pub text: Option<String>,
}

/// Defines how a pixel color in the entity layer becomes a game entity.
#[derive(Clone, Debug, Deserialize)]
pub struct EntityDef {
    /// Entity category: `"enemy"`, `"npc"`, or `"chest"`.
    #[serde(rename = "type")]
    pub entity_type: String,

    /// Display name (for enemies and NPCs).
    #[serde(default)]
    pub name: Option<String>,

    /// ASCII glyph character.
    #[serde(default = "default_entity_glyph")]
    pub glyph: String,

    /// Color as `[R, G, B]`.
    #[serde(default = "default_fg")]
    pub color: [u8; 3],

    /// Enemy HP.
    #[serde(default)]
    pub hp: Option<i32>,

    /// Enemy damage.
    #[serde(default)]
    pub damage: Option<u16>,

    /// Enemy defense.
    #[serde(default)]
    pub defense: Option<u16>,

    /// NPC dialogue lines.
    #[serde(default)]
    pub dialogue: Vec<String>,

    /// Chest loot preset name (e.g. `"test_weapons"`).
    #[serde(default)]
    pub loot: Option<String>,
}

fn default_entity_glyph() -> String {
    "?".into()
}

fn default_fg() -> [u8; 3] {
    [170, 170, 170]
}

impl MapDefinition {
    /// Parse a map definition from a JSON string.
    /// Normalizes all hex color keys in palette and entities to uppercase `#RRGGBB`.
    pub fn from_json(json: &str) -> Result<Self, String> {
        let mut def: Self = serde_json::from_str(json).map_err(|e| format!("Invalid map JSON: {e}"))?;
        // Normalize palette keys to uppercase.
        def.palette = def.palette.into_iter()
            .map(|(k, v)| (normalize_hex_key(&k), v))
            .collect();
        def.entities = def.entities.into_iter()
            .map(|(k, v)| (normalize_hex_key(&k), v))
            .collect();
        Ok(def)
    }
}

/// Normalize a hex color key to uppercase `#RRGGBB`.
fn normalize_hex_key(s: &str) -> String {
    let s = s.strip_prefix('#').unwrap_or(s);
    format!("#{}", s.to_ascii_uppercase())
}

impl TileDef {
    /// Whether this tile definition should block movement.
    pub fn is_solid(&self) -> bool {
        self.solid.unwrap_or_else(|| {
            matches!(self.kind.as_str(), "wall" | "void")
        })
    }

    /// Whether this tile definition should block line of sight.
    pub fn is_opaque(&self) -> bool {
        self.opaque.unwrap_or_else(|| self.is_solid())
    }

    /// Get the first character of the glyph string, or '?' if empty.
    pub fn glyph_char(&self) -> char {
        self.glyph.chars().next().unwrap_or('?')
    }

    /// Resolve the style string into a style bitmask.
    pub fn style_bits(&self) -> u8 {
        match self.style.as_deref() {
            Some("bold") => crate::engine::STYLE_BOLD,
            Some("dim") => crate::engine::STYLE_DIM,
            Some("reverse") => crate::engine::STYLE_REVERSE,
            _ => crate::engine::STYLE_NONE,
        }
    }
}

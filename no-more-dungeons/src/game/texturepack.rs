//! Texture pack loading.
//!
//! A pack is a folder under `texturepacks/` (next to the executable)
//! containing a plain-text manifest, `pack.txt`, and the sprite sheet(s) it
//! names. The manifest declares the tile size and then lays out, row by row,
//! which sprite sits in which cell of the sheet — the text mirrors the image
//! grid, so what you read is what you see.
//!
//! ```text
//! name      = Demo Pack
//! author    = Someone
//! tile_size = 16x16
//! sheet     = tiles.png
//!
//! [layout]
//! wall, floor, door, water
//! rat, goblin, ., skeleton
//! ```
//!
//! Anything a pack leaves out (a `.` placeholder, a name it never lists, a
//! whole row it omits) simply keeps rendering as its ASCII character, so a
//! half-finished pack is perfectly playable.

use crate::engine::{Sprite, TexturePack};

// ════════════════════════════════════════════════════════════
//  Sprite ids
// ════════════════════════════════════════════════════════════

/// Everything a texture pack can replace.
///
/// The numeric values are part of the pack format's contract only insofar as
/// they're stable within a save file; packs address sprites by *name*, never
/// by number, so these can be reordered safely as long as 0 stays reserved
/// for "no sprite".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum SpriteKind {
    // ── Terrain (1–31) ──
    Wall = 1,
    Floor = 2,
    Door = 3,
    Water = 4,
    ShallowWater = 5,
    Grass = 6,
    Bone = 7,
    Gravel = 8,
    Moss = 9,
    StairsDown = 10,
    StairsUp = 11,
    Anvil = 12,
    ShopCounter = 13,
    Loom = 14,
    HunterPost = 15,

    // ── Player (32) ──
    Player = 32,

    // ── Monsters (33–63) ──
    Rat = 33,
    Centipede = 34,
    Slime = 35,
    Toad = 36,
    Crocodile = 37,
    Snake = 38,
    Goblin = 39,
    Kobold = 40,
    Spider = 41,
    Bat = 42,
    Hobgoblin = 43,
    Orc = 44,
    Troll = 45,
    Skeleton = 46,
    Zombie = 47,
    Wraith = 48,
    Ghoul = 49,
    Specter = 50,
    Lich = 51,
    DarkKnight = 52,
    RatKing = 53,
    HobgoblinKing = 54,
    CursedNecromancer = 55,
    RatQueen = 56,

    // ── NPCs (64–71) ──
    NpcBlacksmith = 64,
    NpcSeamstress = 65,
    NpcMerchant = 66,
    NpcHunter = 67,

    // ── Objects & summons (72–79) ──
    Chest = 72,
    ChestOpen = 73,
    Imp = 74,
}

impl SpriteKind {
    pub fn id(self) -> u16 {
        self as u16
    }

    /// The name a pack manifest uses for this sprite.
    pub fn name(self) -> &'static str {
        match self {
            SpriteKind::Wall => "wall",
            SpriteKind::Floor => "floor",
            SpriteKind::Door => "door",
            SpriteKind::Water => "water",
            SpriteKind::ShallowWater => "shallow_water",
            SpriteKind::Grass => "grass",
            SpriteKind::Bone => "bone",
            SpriteKind::Gravel => "gravel",
            SpriteKind::Moss => "moss",
            SpriteKind::StairsDown => "stairs_down",
            SpriteKind::StairsUp => "stairs_up",
            SpriteKind::Anvil => "anvil",
            SpriteKind::ShopCounter => "shop_counter",
            SpriteKind::Loom => "loom",
            SpriteKind::HunterPost => "hunter_post",
            SpriteKind::Player => "player",
            SpriteKind::Rat => "rat",
            SpriteKind::Centipede => "centipede",
            SpriteKind::Slime => "slime",
            SpriteKind::Toad => "toad",
            SpriteKind::Crocodile => "crocodile",
            SpriteKind::Snake => "snake",
            SpriteKind::Goblin => "goblin",
            SpriteKind::Kobold => "kobold",
            SpriteKind::Spider => "spider",
            SpriteKind::Bat => "bat",
            SpriteKind::Hobgoblin => "hobgoblin",
            SpriteKind::Orc => "orc",
            SpriteKind::Troll => "troll",
            SpriteKind::Skeleton => "skeleton",
            SpriteKind::Zombie => "zombie",
            SpriteKind::Wraith => "wraith",
            SpriteKind::Ghoul => "ghoul",
            SpriteKind::Specter => "specter",
            SpriteKind::Lich => "lich",
            SpriteKind::DarkKnight => "dark_knight",
            SpriteKind::RatKing => "rat_king",
            SpriteKind::HobgoblinKing => "hobgoblin_king",
            SpriteKind::CursedNecromancer => "cursed_necromancer",
            SpriteKind::RatQueen => "rat_queen",
            SpriteKind::NpcBlacksmith => "npc_blacksmith",
            SpriteKind::NpcSeamstress => "npc_seamstress",
            SpriteKind::NpcMerchant => "npc_merchant",
            SpriteKind::NpcHunter => "npc_hunter",
            SpriteKind::Chest => "chest",
            SpriteKind::ChestOpen => "chest_open",
            SpriteKind::Imp => "imp",
        }
    }

    /// Every sprite a pack may define, in the order the demo pack lays them
    /// out. Also drives manifest-name lookup and the docs.
    pub const ALL: &'static [SpriteKind] = &[
        SpriteKind::Wall,
        SpriteKind::Floor,
        SpriteKind::Door,
        SpriteKind::Water,
        SpriteKind::ShallowWater,
        SpriteKind::Grass,
        SpriteKind::Bone,
        SpriteKind::Gravel,
        SpriteKind::Moss,
        SpriteKind::StairsDown,
        SpriteKind::StairsUp,
        SpriteKind::Anvil,
        SpriteKind::ShopCounter,
        SpriteKind::Loom,
        SpriteKind::HunterPost,
        SpriteKind::Player,
        SpriteKind::Rat,
        SpriteKind::Centipede,
        SpriteKind::Slime,
        SpriteKind::Toad,
        SpriteKind::Crocodile,
        SpriteKind::Snake,
        SpriteKind::Goblin,
        SpriteKind::Kobold,
        SpriteKind::Spider,
        SpriteKind::Bat,
        SpriteKind::Hobgoblin,
        SpriteKind::Orc,
        SpriteKind::Troll,
        SpriteKind::Skeleton,
        SpriteKind::Zombie,
        SpriteKind::Wraith,
        SpriteKind::Ghoul,
        SpriteKind::Specter,
        SpriteKind::Lich,
        SpriteKind::DarkKnight,
        SpriteKind::RatKing,
        SpriteKind::HobgoblinKing,
        SpriteKind::CursedNecromancer,
        SpriteKind::RatQueen,
        SpriteKind::NpcBlacksmith,
        SpriteKind::NpcSeamstress,
        SpriteKind::NpcMerchant,
        SpriteKind::NpcHunter,
        SpriteKind::Chest,
        SpriteKind::ChestOpen,
        SpriteKind::Imp,
    ];

    /// Resolve a manifest name to its sprite. Case- and dash-insensitive so
    /// `Dark-Knight` and `dark_knight` both work.
    pub fn from_name(s: &str) -> Option<SpriteKind> {
        let norm = s.trim().to_ascii_lowercase().replace('-', "_");
        SpriteKind::ALL.iter().copied().find(|k| k.name() == norm)
    }

    /// Highest id in use — the sprite table is sized from this.
    pub fn max_id() -> u16 {
        SpriteKind::ALL.iter().map(|k| k.id()).max().unwrap_or(0)
    }
}

// ════════════════════════════════════════════════════════════
//  Manifest parsing
// ════════════════════════════════════════════════════════════

/// A parsed `pack.txt`.
pub struct Manifest {
    pub name: String,
    pub author: String,
    pub tile_w: u32,
    pub tile_h: u32,
    pub sheet: String,
    /// One entry per sheet row; each is the sprite in that column, or `None`
    /// for a skipped cell.
    pub layout: Vec<Vec<Option<SpriteKind>>>,
}

/// Parse a `pack.txt`. Errors name the offending line so a pack author can
/// find the problem without guessing.
pub fn parse_manifest(text: &str) -> Result<Manifest, String> {
    let mut name = String::new();
    let mut author = String::new();
    let mut sheet = String::new();
    let mut tile_w = 0u32;
    let mut tile_h = 0u32;
    let mut layout: Vec<Vec<Option<SpriteKind>>> = Vec::new();
    let mut in_layout = false;

    for (i, raw) in text.lines().enumerate() {
        let lineno = i + 1;
        // Strip comments (`#` to end of line) and surrounding space.
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() {
            continue;
        }

        if line.eq_ignore_ascii_case("[layout]") {
            in_layout = true;
            continue;
        }

        if !in_layout {
            let Some((key, value)) = line.split_once('=') else {
                return Err(format!(
                    "line {lineno}: expected `key = value` or `[layout]`, found `{line}`"
                ));
            };
            let key = key.trim().to_ascii_lowercase();
            let value = value.trim();
            match key.as_str() {
                "name" => name = value.to_string(),
                "author" => author = value.to_string(),
                "sheet" => sheet = value.to_string(),
                "tile_size" => {
                    let (w, h) = value.split_once(['x', 'X', '*']).ok_or_else(|| {
                        format!("line {lineno}: tile_size must look like `16x16`, found `{value}`")
                    })?;
                    tile_w = w.trim().parse().map_err(|_| {
                        format!("line {lineno}: tile width `{}` is not a number", w.trim())
                    })?;
                    tile_h = h.trim().parse().map_err(|_| {
                        format!("line {lineno}: tile height `{}` is not a number", h.trim())
                    })?;
                }
                other => {
                    return Err(format!("line {lineno}: unknown setting `{other}`"));
                }
            }
            continue;
        }

        // Layout row.
        let mut row = Vec::new();
        for cell in line.split(',') {
            let cell = cell.trim();
            if cell.is_empty() || cell == "." || cell == "-" {
                row.push(None);
                continue;
            }
            match SpriteKind::from_name(cell) {
                Some(k) => row.push(Some(k)),
                None => {
                    return Err(format!("line {lineno}: unknown sprite name `{cell}`"));
                }
            }
        }
        layout.push(row);
    }

    if sheet.is_empty() {
        return Err("missing `sheet = <file.png>`".to_string());
    }
    if tile_w == 0 || tile_h == 0 {
        return Err("missing `tile_size = <width>x<height>`".to_string());
    }
    if layout.is_empty() {
        return Err("missing `[layout]` section".to_string());
    }
    if name.is_empty() {
        name = "Unnamed pack".to_string();
    }

    Ok(Manifest { name, author, tile_w, tile_h, sheet, layout })
}

// ════════════════════════════════════════════════════════════
//  Loading from disk (native only)
// ════════════════════════════════════════════════════════════

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use super::*;
    use std::path::{Path, PathBuf};

    /// Directory holding the installed packs, next to the executable.
    pub fn packs_dir() -> PathBuf {
        let mut dir = std::env::current_exe()
            .unwrap_or_default()
            .parent()
            .unwrap_or(Path::new("."))
            .to_path_buf();
        dir.push("texturepacks");
        dir
    }

    /// Folder names of every pack that has a `pack.txt`, sorted. The manifest
    /// isn't parsed here — a broken pack still appears in the list so the
    /// player can see it and read the error on selecting it.
    pub fn list_packs() -> Vec<String> {
        let dir = packs_dir();
        let Ok(entries) = std::fs::read_dir(&dir) else {
            return Vec::new();
        };
        let mut names: Vec<String> = entries
            .flatten()
            .filter(|e| e.path().is_dir() && e.path().join("pack.txt").is_file())
            .filter_map(|e| e.file_name().into_string().ok())
            .collect();
        names.sort();
        names
    }

    /// Load a pack by folder name, decoding its sheet into per-sprite tiles.
    pub fn load_pack(folder: &str) -> Result<TexturePack, String> {
        let dir = packs_dir().join(folder);
        let manifest_path = dir.join("pack.txt");
        let text = std::fs::read_to_string(&manifest_path)
            .map_err(|e| format!("cannot read {}: {e}", manifest_path.display()))?;
        let manifest = parse_manifest(&text)?;

        let sheet_path = dir.join(&manifest.sheet);
        let img = image::open(&sheet_path)
            .map_err(|e| format!("cannot read {}: {e}", sheet_path.display()))?
            .to_rgba8();
        let (sheet_w, sheet_h) = (img.width(), img.height());

        let cols = sheet_w / manifest.tile_w;
        let rows = sheet_h / manifest.tile_h;
        if cols == 0 || rows == 0 {
            return Err(format!(
                "sheet is {sheet_w}x{sheet_h}px, too small for {}x{} tiles",
                manifest.tile_w, manifest.tile_h
            ));
        }

        let mut sprites: Vec<Option<Sprite>> =
            (0..=SpriteKind::max_id()).map(|_| None).collect();

        for (row_idx, row) in manifest.layout.iter().enumerate() {
            if row_idx as u32 >= rows {
                return Err(format!(
                    "layout has {} rows but the sheet only fits {rows} at {}px tall",
                    manifest.layout.len(),
                    manifest.tile_h
                ));
            }
            for (col_idx, slot) in row.iter().enumerate() {
                let Some(kind) = slot else { continue };
                if col_idx as u32 >= cols {
                    return Err(format!(
                        "`{}` sits in column {} but the sheet only fits {cols} at {}px wide",
                        kind.name(),
                        col_idx + 1,
                        manifest.tile_w
                    ));
                }
                let ox = col_idx as u32 * manifest.tile_w;
                let oy = row_idx as u32 * manifest.tile_h;
                let mut pixels = Vec::with_capacity((manifest.tile_w * manifest.tile_h) as usize);
                for y in 0..manifest.tile_h {
                    for x in 0..manifest.tile_w {
                        let p = img.get_pixel(ox + x, oy + y).0;
                        pixels.push(
                            (p[3] as u32) << 24
                                | (p[0] as u32) << 16
                                | (p[1] as u32) << 8
                                | p[2] as u32,
                        );
                    }
                }
                sprites[kind.id() as usize] = Some(Sprite { pixels });
            }
        }

        Ok(TexturePack::new(
            manifest.name,
            manifest.tile_w,
            manifest.tile_h,
            sprites,
        ))
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub use native::{list_packs, load_pack, packs_dir};

/// Texture packs are a desktop feature: the browser build has no filesystem
/// to scan, so it always reports an empty list and renders in ASCII.
#[cfg(target_arch = "wasm32")]
pub fn list_packs() -> Vec<String> {
    Vec::new()
}

#[cfg(target_arch = "wasm32")]
pub fn load_pack(_folder: &str) -> Result<TexturePack, String> {
    Err("texture packs are not available in the web build".to_string())
}

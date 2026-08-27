/// Save/load game system with 3 save slots.
///
/// Saves are stored as JSON files in a `saves/` directory next to the executable
/// (native) or in localStorage (web).

use serde::{Serialize, Deserialize};
#[cfg(not(target_arch = "wasm32"))]
use std::fs;
#[cfg(not(target_arch = "wasm32"))]
use std::path::PathBuf;

use super::chargen::data::Character;
use super::dungeon::{DungeonZone, Room};
use super::entity::{Entity, MonsterKind};
use super::inventory::Inventory;
use super::map::tile::GameMap;
use super::potion::PotionDisguise;
use super::rng::Rng;
use crate::engine::Color;
use crate::game::i18n::{t, tf};

/// Maximum number of save slots.
pub const MAX_SLOTS: usize = 3;

// ── Save data ──

/// Complete serializable snapshot of the game state.
#[derive(Serialize, Deserialize)]
pub struct SaveData {
    pub character: Character,
    pub floor: u32,
    pub rng: Rng,
    pub potion_disguise: PotionDisguise,
    pub game_map: GameMap,
    pub dungeon_rooms: Vec<Room>,
    pub player_x: i32,
    pub player_y: i32,
    pub hp: i32,
    pub max_hp: i32,
    pub gold: u32,
    pub inventory: Inventory,
    pub turn: u32,
    pub entities: Vec<Entity>,
    pub bounty_target: Option<MonsterKind>,
    pub bounty_reward: u32,
    pub bounty_kills: u32,
    pub bounty_required: u32,
    pub messages: Vec<(String, SerColor)>,
    #[serde(default = "default_level")]
    pub level: u32,
    #[serde(default)]
    pub xp: u32,
    #[serde(default = "default_xp_next")]
    pub xp_next: u32,
    #[serde(default)]
    pub debris_warnings: Vec<(i32, i32, u8)>,
    /// Turns remaining of "Lesser Noise" (stealth — reduced enemy detection
    /// range), granted by the Invisibility Potion / Scroll of Stealth.
    #[serde(default)]
    pub stealth_turns: u32,
}

fn default_level() -> u32 { 1 }
fn default_xp_next() -> u32 { 20 }

/// Lightweight Color wrapper for message serialization.
#[derive(Clone, Serialize, Deserialize)]
pub enum SerColor {
    Named(String),
    Rgb(u8, u8, u8),
}

impl From<Color> for SerColor {
    fn from(c: Color) -> Self {
        match c {
            Color::Rgb(r, g, b) => SerColor::Rgb(r, g, b),
            other => SerColor::Named(format!("{:?}", other)),
        }
    }
}

impl From<SerColor> for Color {
    fn from(sc: SerColor) -> Self {
        match sc {
            SerColor::Rgb(r, g, b) => Color::Rgb(r, g, b),
            SerColor::Named(s) => match s.as_str() {
                "Black" => Color::Black,
                "DarkRed" => Color::DarkRed,
                "DarkGreen" => Color::DarkGreen,
                "DarkYellow" => Color::DarkYellow,
                "DarkBlue" => Color::DarkBlue,
                "DarkMagenta" => Color::DarkMagenta,
                "DarkCyan" => Color::DarkCyan,
                "Gray" => Color::Gray,
                "DarkGray" => Color::DarkGray,
                "Red" => Color::Red,
                "Green" => Color::Green,
                "Yellow" => Color::Yellow,
                "Blue" => Color::Blue,
                "Magenta" => Color::Magenta,
                "Cyan" => Color::Cyan,
                "White" => Color::White,
                _ => Color::Gray,
            },
        }
    }
}

// ── Slot info (lightweight header for menu display) ──

/// Summary info shown in the save-slot selection screen.
#[derive(Clone)]
pub struct SlotInfo {
    pub slot: usize,
    pub name: String,
    pub floor: u32,
    pub zone: String,
    pub turn: u32,
}

// ── Path helpers (native) ──

#[cfg(not(target_arch = "wasm32"))]
fn saves_dir() -> PathBuf {
    let mut dir = std::env::current_exe()
        .unwrap_or_default()
        .parent()
        .unwrap_or(std::path::Path::new("."))
        .to_path_buf();
    dir.push("saves");
    dir
}

#[cfg(not(target_arch = "wasm32"))]
fn slot_path(slot: usize) -> PathBuf {
    let mut p = saves_dir();
    p.push(format!("slot_{}.json", slot + 1));
    p
}

// ── Public API (native) ──

/// Save the game to the given slot (0-based index, 0..MAX_SLOTS).
#[cfg(not(target_arch = "wasm32"))]
pub fn save_game(slot: usize, data: &SaveData) -> Result<(), String> {
    let dir = saves_dir();
    fs::create_dir_all(&dir).map_err(|e| tf("Failed to create saves dir: {err}", &[("err", &e.to_string())]))?;
    let json = serde_json::to_string(data).map_err(|e| tf("Serialize error: {err}", &[("err", &e.to_string())]))?;
    let path = slot_path(slot);
    fs::write(&path, json).map_err(|e| tf("Write error: {err}", &[("err", &e.to_string())]))?;
    Ok(())
}

/// Load a game from the given slot. Returns `None` if no save exists.
#[cfg(not(target_arch = "wasm32"))]
pub fn load_game(slot: usize) -> Result<Option<SaveData>, String> {
    let path = slot_path(slot);
    if !path.exists() {
        return Ok(None);
    }
    let json = fs::read_to_string(&path).map_err(|e| tf("Read error: {err}", &[("err", &e.to_string())]))?;
    let mut data: SaveData =
        serde_json::from_str(&json).map_err(|e| tf("Deserialize error: {err}", &[("err", &e.to_string())]))?;
    // Basic validation.
    if data.game_map.width == 0 || data.game_map.height == 0 {
        return Err(t("Corrupt save: invalid map dimensions"));
    }
    if data.floor == 0 {
        return Err(t("Corrupt save: floor must be >= 1"));
    }
    // Re-initialize transient FOV data (skipped by serde).
    let n = (data.game_map.width * data.game_map.height) as usize;
    data.game_map.visible = vec![false; n];
    Ok(Some(data))
}

/// Get summary info for all slots (for the selection screen).
#[cfg(not(target_arch = "wasm32"))]
pub fn list_slots() -> Vec<Option<SlotInfo>> {
    (0..MAX_SLOTS)
        .map(|slot| {
            let path = slot_path(slot);
            if !path.exists() {
                return None;
            }
            // Parse as generic JSON value to avoid deserializing the entire map.
            let json = fs::read_to_string(&path).ok()?;
            let val: serde_json::Value = serde_json::from_str(&json).ok()?;
            let name = val.get("character")?.get("name")?.as_str()?.to_string();
            let floor = val.get("floor")?.as_u64()? as u32;
            let turn = val.get("turn")?.as_u64()? as u32;
            let zone = t(DungeonZone::from_floor(floor).name());
            Some(SlotInfo {
                slot,
                name,
                floor,
                zone,
                turn,
            })
        })
        .collect()
}

/// Check if any save slot has data.
#[cfg(not(target_arch = "wasm32"))]
pub fn has_any_save() -> bool {
    (0..MAX_SLOTS).any(|slot| slot_path(slot).exists())
}

/// Delete all save files (permadeath wipe).
#[cfg(not(target_arch = "wasm32"))]
pub fn delete_all_saves() {
    for slot in 0..MAX_SLOTS {
        let path = slot_path(slot);
        let _ = fs::remove_file(path);
    }
}

// ── Web storage helpers ──

#[cfg(target_arch = "wasm32")]
fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok()?
}

#[cfg(target_arch = "wasm32")]
fn slot_key(slot: usize) -> String {
    format!("nmd_save_{}", slot + 1)
}

#[cfg(target_arch = "wasm32")]
pub fn save_game(slot: usize, data: &SaveData) -> Result<(), String> {
    let storage = storage().ok_or_else(|| t("No localStorage available"))?;
    let json = serde_json::to_string(data).map_err(|e| tf("Serialize error: {err}", &[("err", &e.to_string())]))?;
    storage
        .set_item(&slot_key(slot), &json)
        .map_err(|_| t("Failed to write to localStorage"))
}

#[cfg(target_arch = "wasm32")]
pub fn load_game(slot: usize) -> Result<Option<SaveData>, String> {
    let storage = storage().ok_or_else(|| t("No localStorage available"))?;
    match storage.get_item(&slot_key(slot)) {
        Ok(Some(json)) => {
            let mut data: SaveData =
                serde_json::from_str(&json).map_err(|e| tf("Deserialize error: {err}", &[("err", &e.to_string())]))?;
            if data.game_map.width == 0 || data.game_map.height == 0 {
                return Err(t("Corrupt save: invalid map dimensions"));
            }
            if data.floor == 0 {
                return Err(t("Corrupt save: floor must be >= 1"));
            }
            let n = (data.game_map.width * data.game_map.height) as usize;
            data.game_map.visible = vec![false; n];
            Ok(Some(data))
        }
        Ok(None) => Ok(None),
        Err(_) => Err(t("Failed to read from localStorage")),
    }
}

#[cfg(target_arch = "wasm32")]
pub fn list_slots() -> Vec<Option<SlotInfo>> {
    let storage = match storage() {
        Some(s) => s,
        None => return vec![None; MAX_SLOTS],
    };
    (0..MAX_SLOTS)
        .map(|slot| {
            let json = storage.get_item(&slot_key(slot)).ok()??;
            let val: serde_json::Value = serde_json::from_str(&json).ok()?;
            let name = val.get("character")?.get("name")?.as_str()?.to_string();
            let floor = val.get("floor")?.as_u64()? as u32;
            let turn = val.get("turn")?.as_u64()? as u32;
            let zone = t(DungeonZone::from_floor(floor).name());
            Some(SlotInfo { slot, name, floor, zone, turn })
        })
        .collect()
}

#[cfg(target_arch = "wasm32")]
pub fn has_any_save() -> bool {
    let storage = match storage() {
        Some(s) => s,
        None => return false,
    };
    (0..MAX_SLOTS).any(|slot| {
        storage.get_item(&slot_key(slot)).ok().flatten().is_some()
    })
}

#[cfg(target_arch = "wasm32")]
pub fn delete_all_saves() {
    if let Some(storage) = storage() {
        for slot in 0..MAX_SLOTS {
            let _ = storage.remove_item(&slot_key(slot));
        }
    }
}

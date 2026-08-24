//! Sistema de guardado y carga del juego.
//!
//! Formato binario simple con escritura/lectura secuencial.
//! El archivo de guardado se elimina automáticamente al morir.

use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;

use crate::game::entity::body::{BodyState, InjuryLevel};
use crate::game::rng::Rng;
use crate::game::entity::entity::{Attributes, DungeonZone, Entity, EntityKind, MonsterKind, Stats};
use crate::game::infra::i18n::Language;
use crate::game::item::inventory::Inventory;
use crate::game::item::item::{
    Chest, EquipSlot, EquipmentData, Handedness, Item, ItemKind, Material, PotionKind, ScrollKind,
    WeaponKind, WeaponMaterial,
};
use crate::game::infra::log::{MessageLog, Severity};
use crate::game::world::map::{Map, Room, Tile};
use crate::game::entity::npc::{Bounty, BountyStatus, Npc, NpcId};
use crate::game::state::{GameState, ViewMode};

const SAVE_MAGIC: &[u8; 4] = b"NMDS";
const SAVE_VERSION: u8 = 16;

fn save_path() -> PathBuf {
    PathBuf::from("nmd_save.dat")
}

/// ¿Existe un archivo de guardado?
pub fn has_save() -> bool {
    save_path().exists()
}

/// Elimina el archivo de guardado (al morir, por ejemplo).
pub fn delete_save() {
    let _ = fs::remove_file(save_path());
}

// ══════════════════════════════════════════════════════
//  ESCRITOR BINARIO
// ══════════════════════════════════════════════════════

struct SaveWriter {
    data: Vec<u8>,
}

impl SaveWriter {
    fn new() -> Self {
        Self {
            data: Vec::with_capacity(16384),
        }
    }

    fn write_u8(&mut self, v: u8) {
        self.data.push(v);
    }

    fn write_i32(&mut self, v: i32) {
        self.data.extend_from_slice(&v.to_le_bytes());
    }

    fn write_u64(&mut self, v: u64) {
        self.data.extend_from_slice(&v.to_le_bytes());
    }

    fn write_f32(&mut self, v: f32) {
        self.data.extend_from_slice(&v.to_le_bytes());
    }

    fn write_bool(&mut self, v: bool) {
        self.data.push(if v { 1 } else { 0 });
    }

    fn write_string(&mut self, s: &str) {
        self.write_i32(s.len() as i32);
        self.data.extend_from_slice(s.as_bytes());
    }

    fn write_char(&mut self, c: char) {
        let mut buf = [0u8; 4];
        let s = c.encode_utf8(&mut buf);
        self.write_string(s);
    }
}

// ══════════════════════════════════════════════════════
//  LECTOR BINARIO
// ══════════════════════════════════════════════════════

struct SaveReader {
    data: Vec<u8>,
    pos: usize,
}

impl SaveReader {
    fn new(data: Vec<u8>) -> Self {
        Self { data, pos: 0 }
    }

    fn read_bytes(&mut self, n: usize) -> io::Result<&[u8]> {
        if self.pos + n > self.data.len() {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "save truncated",
            ));
        }
        let slice = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(slice)
    }

    fn read_u8(&mut self) -> io::Result<u8> {
        Ok(self.read_bytes(1)?[0])
    }

    fn read_i32(&mut self) -> io::Result<i32> {
        let b = self.read_bytes(4)?;
        Ok(i32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn read_u64(&mut self) -> io::Result<u64> {
        let b = self.read_bytes(8)?;
        Ok(u64::from_le_bytes([
            b[0], b[1], b[2], b[3], b[4], b[5], b[6], b[7],
        ]))
    }

    fn read_f32(&mut self) -> io::Result<f32> {
        let b = self.read_bytes(4)?;
        Ok(f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
    }

    fn read_bool(&mut self) -> io::Result<bool> {
        Ok(self.read_u8()? != 0)
    }

    fn read_string(&mut self) -> io::Result<String> {
        let len = self.read_i32()? as usize;
        let bytes = self.read_bytes(len)?.to_vec();
        String::from_utf8(bytes)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidData, "invalid UTF-8"))
    }

    fn read_char(&mut self) -> io::Result<char> {
        let s = self.read_string()?;
        s.chars()
            .next()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "empty char"))
    }
}

// ══════════════════════════════════════════════════════
//  SERIALIZACIÓN DE TIPOS
// ══════════════════════════════════════════════════════

// ── Stats ──

fn write_stats(w: &mut SaveWriter, s: &Stats) {
    w.write_i32(s.hp);
    w.write_i32(s.max_hp);
    w.write_i32(s.attack);
    w.write_i32(s.defense);
    w.write_i32(s.level);
    w.write_i32(s.xp);
    w.write_i32(s.xp_next);
}

fn read_stats(r: &mut SaveReader) -> io::Result<Stats> {
    Ok(Stats {
        hp: r.read_i32()?,
        max_hp: r.read_i32()?,
        attack: r.read_i32()?,
        defense: r.read_i32()?,
        level: r.read_i32()?,
        xp: r.read_i32()?,
        xp_next: r.read_i32()?,
    })
}

// ── Attributes ──

fn write_attrs(w: &mut SaveWriter, a: &Attributes) {
    w.write_i32(a.strength);
    w.write_i32(a.dexterity);
    w.write_i32(a.intelligence);
    w.write_i32(a.luck);
    w.write_i32(a.charisma);
    w.write_i32(a.mind);
}

fn read_attrs(r: &mut SaveReader) -> io::Result<Attributes> {
    Ok(Attributes {
        strength: r.read_i32()?,
        dexterity: r.read_i32()?,
        intelligence: r.read_i32()?,
        luck: r.read_i32()?,
        charisma: r.read_i32()?,
        mind: r.read_i32()?,
    })
}

// ── CharSheet ──

use crate::game::entity::chargen::{CharClass, CharSheet, Perk};

fn write_char_sheet(w: &mut SaveWriter, s: &CharSheet) {
    // Clase: 0=Soldier, 1=Archer, 2=Mage, 3=Custom.
    w.write_u8(match s.class {
        CharClass::Soldier => 0,
        CharClass::Archer => 1,
        CharClass::Mage => 2,
        CharClass::Custom => 3,
    });
    // Perk (255 = None).
    match s.perk {
        Some(p) => w.write_u8(p.index() as u8),
        None => w.write_u8(255),
    }
    // Skills.
    for i in 0..6 { w.write_i32(s.skills[i]); }
    // Tag skills.
    for i in 0..6 { w.write_bool(s.tag_skills[i]); }
}

fn read_char_sheet(r: &mut SaveReader) -> io::Result<CharSheet> {
    let class = match r.read_u8()? {
        0 => CharClass::Soldier,
        1 => CharClass::Archer,
        2 => CharClass::Mage,
        3 => CharClass::Custom,
        _ => CharClass::Soldier,
    };
    let perk_byte = r.read_u8()?;
    let perk = if (perk_byte as usize) < Perk::ALL.len() {
        Some(Perk::ALL[perk_byte as usize])
    } else {
        None
    };
    let mut skills = [0i32; 6];
    for i in 0..6 { skills[i] = r.read_i32()?; }
    let mut tag_skills = [false; 6];
    for i in 0..6 { tag_skills[i] = r.read_bool()?; }

    // Reconstituir atributos desde la entidad del jugador (ya leída).
    // Usamos los de la clase como placeholder; se sobrescribirán en GameState.
    let attrs = class.base_attrs();

    Ok(CharSheet { class, attrs, perk, skills, tag_skills })
}

// ── MonsterKind ──

fn write_monster_kind(w: &mut SaveWriter, k: MonsterKind) {
    w.write_u8(k.to_u8());
}

fn read_monster_kind(r: &mut SaveReader) -> io::Result<MonsterKind> {
    let v = r.read_u8()?;
    MonsterKind::from_u8(v).ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidData, "invalid monster kind")
    })
}

// ── Entity ──

fn write_body_state(w: &mut SaveWriter, b: &BodyState) {
    for i in 0..6 {
        w.write_u8(b.regions[i].to_u8());
        w.write_i32(b.heal_timers[i] as i32);
    }
}

fn read_body_state(r: &mut SaveReader) -> io::Result<BodyState> {
    let mut regions = [InjuryLevel::Healthy; 6];
    let mut heal_timers = [0u32; 6];
    for i in 0..6 {
        regions[i] = InjuryLevel::from_u8(r.read_u8()?);
        heal_timers[i] = r.read_i32()? as u32;
    }
    Ok(BodyState { regions, heal_timers })
}

fn write_entity(w: &mut SaveWriter, e: &Entity) {
    w.write_i32(e.x);
    w.write_i32(e.y);
    w.write_char(e.glyph);
    w.write_string(&e.name);
    write_stats(w, &e.stats);
    write_attrs(w, &e.attrs);
    match &e.kind {
        EntityKind::Player => w.write_u8(0),
        EntityKind::Monster(k) => {
            w.write_u8(1);
            write_monster_kind(w, *k);
        }
    }
    write_body_state(w, &e.body);
    w.write_u8((e.ai_state >> 8) as u8);
    w.write_u8((e.ai_state & 0xFF) as u8);
    match &e.stolen_item {
        Some(item) => { w.write_bool(true); write_item(w, item); }
        None => { w.write_bool(false); }
    }
}

fn read_entity(r: &mut SaveReader) -> io::Result<Entity> {
    let x = r.read_i32()?;
    let y = r.read_i32()?;
    let glyph = r.read_char()?;
    let name = r.read_string()?;
    let stats = read_stats(r)?;
    let attrs = read_attrs(r)?;
    let kind = match r.read_u8()? {
        0 => EntityKind::Player,
        1 => EntityKind::Monster(read_monster_kind(r)?),
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid entity kind",
            ))
        }
    };
    let body = read_body_state(r)?;
    let ai_hi = r.read_u8()? as u16;
    let ai_lo = r.read_u8()? as u16;
    let ai_state = (ai_hi << 8) | ai_lo;
    let stolen_item = if r.read_bool()? {
        Some(read_item(r)?)
    } else {
        None
    };
    Ok(Entity {
        x,
        y,
        glyph,
        name,
        stats,
        attrs,
        kind,
        body,
        ai_state,
        stolen_item,
    })
}

// ── Tile ──

fn write_tile(w: &mut SaveWriter, t: Tile) {
    w.write_u8(match t {
        Tile::Wall => 0,
        Tile::Floor => 1,
        Tile::DoorClosed => 2,
        Tile::DoorOpen => 3,
        Tile::StairsDown => 4,
        Tile::StairsUp => 5,
        Tile::Chest => 6,
        Tile::ChestOpen => 7,
        Tile::Void => 8,
        Tile::Anvil => 9,
        Tile::ShopCounter => 10,
        Tile::Loom => 11,
        Tile::Water => 12,
        Tile::ShallowWater => 13,
        Tile::Blood => 14,
        Tile::Gravel => 15,
        Tile::Moss => 16,
        Tile::Bone => 17,
        Tile::HunterPost => 18,
    });
}

fn read_tile(r: &mut SaveReader) -> io::Result<Tile> {
    match r.read_u8()? {
        0 => Ok(Tile::Wall),
        1 => Ok(Tile::Floor),
        2 => Ok(Tile::DoorClosed),
        3 => Ok(Tile::DoorOpen),
        4 => Ok(Tile::StairsDown),
        5 => Ok(Tile::StairsUp),
        6 => Ok(Tile::Chest),
        7 => Ok(Tile::ChestOpen),
        8 => Ok(Tile::Void),
        9 => Ok(Tile::Anvil),
        10 => Ok(Tile::ShopCounter),
        11 => Ok(Tile::Loom),
        12 => Ok(Tile::Water),
        13 => Ok(Tile::ShallowWater),
        14 => Ok(Tile::Blood),
        15 => Ok(Tile::Gravel),
        16 => Ok(Tile::Moss),
        17 => Ok(Tile::Bone),
        18 => Ok(Tile::HunterPost),
        _ => Err(io::Error::new(io::ErrorKind::InvalidData, "invalid tile")),
    }
}

// ── Room ──

fn write_room(w: &mut SaveWriter, room: &Room) {
    w.write_i32(room.x);
    w.write_i32(room.y);
    w.write_i32(room.w);
    w.write_i32(room.h);
}

fn read_room(r: &mut SaveReader) -> io::Result<Room> {
    Ok(Room::new(
        r.read_i32()?,
        r.read_i32()?,
        r.read_i32()?,
        r.read_i32()?,
    ))
}

// ── Map ──

fn write_map(w: &mut SaveWriter, m: &Map) {
    w.write_i32(m.width);
    w.write_i32(m.height);
    for t in &m.tiles {
        write_tile(w, *t);
    }
    w.write_i32(m.rooms.len() as i32);
    for room in &m.rooms {
        write_room(w, room);
    }
    for &e in &m.explored {
        w.write_bool(e);
    }
    // Cadáveres.
    w.write_i32(m.corpses.len() as i32);
    for &(cx, cy, glyph) in &m.corpses {
        w.write_i32(cx);
        w.write_i32(cy);
        w.write_u8(glyph as u8);
    }
}

fn read_map(r: &mut SaveReader) -> io::Result<Map> {
    let width = r.read_i32()?;
    let height = r.read_i32()?;
    let size = (width * height) as usize;

    let mut tiles = Vec::with_capacity(size);
    for _ in 0..size {
        tiles.push(read_tile(r)?);
    }

    let room_count = r.read_i32()? as usize;
    let mut rooms = Vec::with_capacity(room_count);
    for _ in 0..room_count {
        rooms.push(read_room(r)?);
    }

    let mut explored = Vec::with_capacity(size);
    for _ in 0..size {
        explored.push(r.read_bool()?);
    }

    let visible = vec![false; size];

    // Cadáveres.
    let corpse_count = r.read_i32()? as usize;
    let mut corpses = Vec::with_capacity(corpse_count);
    for _ in 0..corpse_count {
        let cx = r.read_i32()?;
        let cy = r.read_i32()?;
        let glyph = r.read_u8()? as char;
        corpses.push((cx, cy, glyph));
    }

    Ok(Map {
        width,
        height,
        tiles,
        rooms,
        explored,
        visible,
        corpses,
    })
}

// ── Material / EquipSlot ──

fn write_material(w: &mut SaveWriter, m: Material) {
    w.write_u8(match m {
        Material::Iron => 0,
        Material::Leather => 1,
        Material::Cloth => 2,
    });
}

fn read_material(r: &mut SaveReader) -> io::Result<Material> {
    match r.read_u8()? {
        0 => Ok(Material::Iron),
        1 => Ok(Material::Leather),
        2 => Ok(Material::Cloth),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid material",
        )),
    }
}

fn write_equip_slot(w: &mut SaveWriter, s: EquipSlot) {
    w.write_u8(match s {
        EquipSlot::Head => 0,
        EquipSlot::Body => 1,
        EquipSlot::MainHand => 2,
        EquipSlot::OffHand => 3,
        EquipSlot::Legs => 4,
        EquipSlot::Feet => 5,
    });
}

fn read_equip_slot(r: &mut SaveReader) -> io::Result<EquipSlot> {
    match r.read_u8()? {
        0 => Ok(EquipSlot::Head),
        1 => Ok(EquipSlot::Body),
        2 => Ok(EquipSlot::MainHand),
        3 => Ok(EquipSlot::OffHand),
        4 => Ok(EquipSlot::Legs),
        5 => Ok(EquipSlot::Feet),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid equip slot",
        )),
    }
}

fn write_weapon_kind(w: &mut SaveWriter, k: Option<WeaponKind>) {
    match k {
        None => w.write_u8(255),
        Some(wk) => w.write_u8(match wk {
            WeaponKind::Dagger => 0,
            WeaponKind::Sword => 1,
            WeaponKind::Mace => 2,
            WeaponKind::MorningStar => 3,
            WeaponKind::Axe => 4,
            WeaponKind::Bow => 5,
            WeaponKind::Wand => 6,
            WeaponKind::Staff => 7,
            WeaponKind::Shield => 8,
        }),
    }
}

fn read_weapon_kind(r: &mut SaveReader) -> io::Result<Option<WeaponKind>> {
    match r.read_u8()? {
        0 => Ok(Some(WeaponKind::Dagger)),
        1 => Ok(Some(WeaponKind::Sword)),
        2 => Ok(Some(WeaponKind::Mace)),
        3 => Ok(Some(WeaponKind::MorningStar)),
        4 => Ok(Some(WeaponKind::Axe)),
        5 => Ok(Some(WeaponKind::Bow)),
        6 => Ok(Some(WeaponKind::Wand)),
        7 => Ok(Some(WeaponKind::Staff)),
        8 => Ok(Some(WeaponKind::Shield)),
        255 => Ok(None),
        _ => Err(io::Error::new(io::ErrorKind::InvalidData, "invalid weapon kind")),
    }
}

fn write_weapon_material(w: &mut SaveWriter, m: Option<WeaponMaterial>) {
    match m {
        None => w.write_u8(255),
        Some(wm) => w.write_u8(match wm {
            WeaponMaterial::Wood => 0,
            WeaponMaterial::Copper => 1,
            WeaponMaterial::Bronze => 2,
            WeaponMaterial::Iron => 3,
            WeaponMaterial::Silver => 4,
            WeaponMaterial::Gold => 5,
            WeaponMaterial::Mithril => 6,
        }),
    }
}

fn read_weapon_material(r: &mut SaveReader) -> io::Result<Option<WeaponMaterial>> {
    match r.read_u8()? {
        0 => Ok(Some(WeaponMaterial::Wood)),
        1 => Ok(Some(WeaponMaterial::Copper)),
        2 => Ok(Some(WeaponMaterial::Bronze)),
        3 => Ok(Some(WeaponMaterial::Iron)),
        4 => Ok(Some(WeaponMaterial::Silver)),
        5 => Ok(Some(WeaponMaterial::Gold)),
        6 => Ok(Some(WeaponMaterial::Mithril)),
        255 => Ok(None),
        _ => Err(io::Error::new(io::ErrorKind::InvalidData, "invalid weapon material")),
    }
}

fn write_handedness(w: &mut SaveWriter, h: Handedness) {
    w.write_u8(match h {
        Handedness::OneHanded => 0,
        Handedness::TwoHanded => 1,
    });
}

fn read_handedness(r: &mut SaveReader) -> io::Result<Handedness> {
    match r.read_u8()? {
        0 => Ok(Handedness::OneHanded),
        1 => Ok(Handedness::TwoHanded),
        _ => Err(io::Error::new(io::ErrorKind::InvalidData, "invalid handedness")),
    }
}

// ── Item ──

fn write_item(w: &mut SaveWriter, item: &Item) {
    w.write_string(&item.name);
    w.write_string(&item.description);
    w.write_f32(item.weight);
    w.write_i32(item.size);
    w.write_bool(item.cursed);
    w.write_i32(item.value);
    match &item.kind {
        ItemKind::Equipment(data) => {
            w.write_u8(0);
            write_equip_slot(w, data.slot);
            write_material(w, data.material);
            w.write_i32(data.defense);
            w.write_i32(data.attack_bonus);
            w.write_i32(data.str_bonus);
            w.write_i32(data.dex_bonus);
            w.write_i32(data.int_bonus);
            w.write_i32(data.lck_bonus);
            w.write_i32(data.durability);
            w.write_i32(data.max_durability);
            write_weapon_kind(w, data.weapon_kind);
            write_weapon_material(w, data.weapon_material);
            write_handedness(w, data.handedness);
            w.write_i32(data.base_damage);
            w.write_i32(data.enchant_level);
        }
        ItemKind::Potion(kind) => {
            w.write_u8(1);
            w.write_u8(kind.index() as u8);
        }
        ItemKind::Scroll(kind) => {
            w.write_u8(2);
            w.write_u8(match kind {
                ScrollKind::Identify => 0,
                ScrollKind::Fireball => 1,
                ScrollKind::Teleport => 2,
                ScrollKind::MagicMap => 3,
                ScrollKind::Lightning => 4,
                ScrollKind::Enchant => 5,
            });
        }
    }
}

fn read_item(r: &mut SaveReader) -> io::Result<Item> {
    let name = r.read_string()?;
    let description = r.read_string()?;
    let weight = r.read_f32()?;
    let size = r.read_i32()?;
    let cursed = r.read_bool()?;
    let value = r.read_i32()?;
    let kind = match r.read_u8()? {
        0 => {
            let slot = read_equip_slot(r)?;
            let material = read_material(r)?;
            ItemKind::Equipment(EquipmentData {
                slot,
                material,
                defense: r.read_i32()?,
                attack_bonus: r.read_i32()?,
                str_bonus: r.read_i32()?,
                dex_bonus: r.read_i32()?,
                int_bonus: r.read_i32()?,
                lck_bonus: r.read_i32()?,
                durability: r.read_i32()?,
                max_durability: r.read_i32()?,
                weapon_kind: read_weapon_kind(r)?,
                weapon_material: read_weapon_material(r)?,
                handedness: read_handedness(r)?,
                base_damage: r.read_i32()?,
                enchant_level: r.read_i32()?,
            })
        }
        1 => {
            let idx = r.read_u8()? as usize;
            let pk = PotionKind::from_index(idx);
            ItemKind::Potion(pk)
        }
        2 => {
            let sk = match r.read_u8()? {
                0 => ScrollKind::Identify,
                1 => ScrollKind::Fireball,
                2 => ScrollKind::Teleport,
                3 => ScrollKind::MagicMap,
                4 => ScrollKind::Lightning,
                5 => ScrollKind::Enchant,
                _ => return Err(io::Error::new(io::ErrorKind::InvalidData, "invalid scroll kind")),
            };
            ItemKind::Scroll(sk)
        }
        _ => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid item kind",
            ))
        }
    };
    Ok(Item {
        kind,
        name,
        description,
        weight,
        size,
        cursed,
        value,
    })
}

// ── Chest ──

fn write_chest(w: &mut SaveWriter, c: &Chest) {
    w.write_i32(c.x);
    w.write_i32(c.y);
    w.write_bool(c.opened);
    w.write_i32(c.items.len() as i32);
    for item in &c.items {
        write_item(w, item);
    }
}

fn read_chest(r: &mut SaveReader) -> io::Result<Chest> {
    let x = r.read_i32()?;
    let y = r.read_i32()?;
    let opened = r.read_bool()?;
    let count = r.read_i32()? as usize;
    let mut items = Vec::with_capacity(count);
    for _ in 0..count {
        items.push(read_item(r)?);
    }
    Ok(Chest {
        x,
        y,
        items,
        opened,
    })
}

// ── NPC ──

fn write_npc(w: &mut SaveWriter, npc: &Npc) {
    w.write_i32(npc.x);
    w.write_i32(npc.y);
    w.write_u8(npc.id.save_id());
}

fn read_npc(r: &mut SaveReader) -> io::Result<Npc> {
    let x = r.read_i32()?;
    let y = r.read_i32()?;
    let id_byte = r.read_u8()?;
    let id = NpcId::from_save_id(id_byte)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid npc id"))?;
    Ok(Npc::new(x, y, id))
}

// ── Inventory ──

fn write_inventory(w: &mut SaveWriter, inv: &Inventory) {
    w.write_i32(inv.items.len() as i32);
    for item in &inv.items {
        write_item(w, item);
    }
    for slot in &inv.equipped {
        match slot {
            Some(item) => {
                w.write_bool(true);
                write_item(w, item);
            }
            None => {
                w.write_bool(false);
            }
        }
    }
    w.write_i32(inv.max_size);
    w.write_f32(inv.max_weight);
}

fn read_inventory(r: &mut SaveReader) -> io::Result<Inventory> {
    let count = r.read_i32()? as usize;
    let mut items = Vec::with_capacity(count);
    for _ in 0..count {
        items.push(read_item(r)?);
    }
    let mut equipped: [Option<Item>; 6] = [None, None, None, None, None, None];
    for slot in equipped.iter_mut() {
        if r.read_bool()? {
            *slot = Some(read_item(r)?);
        }
    }
    let max_size = r.read_i32()?;
    let max_weight = r.read_f32()?;
    Ok(Inventory {
        items,
        equipped,
        max_size,
        max_weight,
    })
}

// ── Severity / Language ──

fn write_severity(w: &mut SaveWriter, s: Severity) {
    w.write_u8(match s {
        Severity::Info => 0,
        Severity::Combat => 1,
        Severity::Good => 2,
        Severity::Danger => 3,
        Severity::System => 4,
    });
}

fn read_severity(r: &mut SaveReader) -> io::Result<Severity> {
    match r.read_u8()? {
        0 => Ok(Severity::Info),
        1 => Ok(Severity::Combat),
        2 => Ok(Severity::Good),
        3 => Ok(Severity::Danger),
        4 => Ok(Severity::System),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid severity",
        )),
    }
}

fn write_language(w: &mut SaveWriter, l: Language) {
    w.write_u8(match l {
        Language::Spanish => 0,
        Language::English => 1,
        Language::Portuguese => 2,
        Language::German => 3,
    });
}

fn read_language(r: &mut SaveReader) -> io::Result<Language> {
    match r.read_u8()? {
        0 => Ok(Language::Spanish),
        1 => Ok(Language::English),
        2 => Ok(Language::Portuguese),
        3 => Ok(Language::German),
        _ => Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid language",
        )),
    }
}

// ══════════════════════════════════════════════════════
//  GUARDAR PARTIDA
// ══════════════════════════════════════════════════════

/// Guarda el estado completo del juego a disco.
pub fn save_game(state: &GameState) -> io::Result<()> {
    let mut w = SaveWriter::new();

    // Header.
    w.data.extend_from_slice(SAVE_MAGIC);
    w.write_u8(SAVE_VERSION);

    // Estado global.
    w.write_u64(state.rng.state());
    w.write_i32(state.depth);
    w.write_u64(state.turn);
    write_language(&mut w, state.language);
    w.write_bool(state.game_over);
    w.write_i32(state.inv_cursor as i32);
    w.write_i32(state.gold);
    w.write_i32(state.bag_upgrades);
    w.write_u8(state.zone.to_u8());
    w.write_u8(state.boss_lives);

    // Debris warnings (escombros pendientes del Rey Trasgo).
    w.write_i32(state.debris_warnings.len() as i32);
    for &(x, y, turns) in &state.debris_warnings {
        w.write_i32(x);
        w.write_i32(y);
        w.write_u8(turns);
    }

    // Jugador.
    write_entity(&mut w, &state.player);

    // Mapa.
    write_map(&mut w, &state.map);

    // Monstruos (solo los vivos).
    let alive: Vec<&Entity> = state.monsters.iter().filter(|m| !m.is_dead()).collect();
    w.write_i32(alive.len() as i32);
    for m in &alive {
        write_entity(&mut w, m);
    }

    // Cofres.
    w.write_i32(state.chests.len() as i32);
    for c in &state.chests {
        write_chest(&mut w, c);
    }

    // NPCs.
    w.write_i32(state.npcs.len() as i32);
    for npc in &state.npcs {
        write_npc(&mut w, npc);
    }

    // Bounty activo.
    match &state.bounty {
        Some(b) => {
            w.write_bool(true);
            write_monster_kind(&mut w, b.target);
            w.write_i32(b.reward);
            w.write_u8(b.hunter_id.save_id());
            w.write_u8(match b.status { BountyStatus::Active => 0, BountyStatus::Completed => 1 });
        }
        None => w.write_bool(false),
    }

    // Inventario.
    write_inventory(&mut w, &state.inventory);

    // Mensajes (últimos 50 para mantener el archivo pequeño).
    let recent = state.log.recent(50);
    w.write_i32(recent.len() as i32);
    for entry in recent {
        w.write_string(&entry.text);
        write_severity(&mut w, entry.severity);
    }

    // Ficha de personaje.
    write_char_sheet(&mut w, &state.char_sheet);

    // Apariencias de pociones y memoria de identificación.
    for &a in &state.potion_appearances {
        w.write_u8(a as u8);
    }
    for &id in &state.identified_potions {
        w.write_bool(id);
    }

    // Mercader: oro y stock.
    w.write_i32(state.merchant_gold);
    w.write_i32(state.merchant_stock.len() as i32);
    for item in &state.merchant_stock {
        write_item(&mut w, item);
    }

    // Escribir a disco.
    let mut file = fs::File::create(save_path())?;
    file.write_all(&w.data)?;
    file.flush()?;

    Ok(())
}

// ══════════════════════════════════════════════════════
//  CARGAR PARTIDA
// ══════════════════════════════════════════════════════

/// Carga una partida guardada desde disco.
pub fn load_game() -> io::Result<GameState> {
    let data = fs::read(save_path())?;
    let mut r = SaveReader::new(data);

    // Header.
    let magic = r.read_bytes(4)?;
    if magic != SAVE_MAGIC {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "not a valid save file",
        ));
    }
    let version = r.read_u8()?;
    if version < 14 || version > SAVE_VERSION {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "incompatible save version",
        ));
    }

    // Estado global.
    let rng_state = r.read_u64()?;
    let rng = Rng::new(rng_state);
    let depth = r.read_i32()?;
    let turn = r.read_u64()?;
    let language = read_language(&mut r)?;
    let game_over = r.read_bool()?;
    let inv_cursor = r.read_i32()? as usize;
    let gold = r.read_i32()?;
    let bag_upgrades = r.read_i32()?;
    let zone = DungeonZone::from_u8(r.read_u8()?).ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidData, "invalid zone")
    })?;
    let boss_lives = r.read_u8()?;

    // Debris warnings.
    let debris_count = r.read_i32()? as usize;
    let mut debris_warnings = Vec::with_capacity(debris_count);
    for _ in 0..debris_count {
        let x = r.read_i32()?;
        let y = r.read_i32()?;
        let turns = r.read_u8()?;
        debris_warnings.push((x, y, turns));
    }

    // Jugador.
    let player = read_entity(&mut r)?;

    // Mapa.
    let map = read_map(&mut r)?;

    // Monstruos.
    let monster_count = r.read_i32()? as usize;
    let mut monsters = Vec::with_capacity(monster_count);
    for _ in 0..monster_count {
        monsters.push(read_entity(&mut r)?);
    }

    // Cofres.
    let chest_count = r.read_i32()? as usize;
    let mut chests = Vec::with_capacity(chest_count);
    for _ in 0..chest_count {
        chests.push(read_chest(&mut r)?);
    }

    // NPCs.
    let npc_count = if version >= 13 { r.read_i32()? as usize } else { 0 };
    let mut npcs = Vec::with_capacity(npc_count);
    for _ in 0..npc_count {
        npcs.push(read_npc(&mut r)?);
    }

    // Bounty activo.
    let bounty = if version >= 14 && r.read_bool()? {
        let target = read_monster_kind(&mut r)?;
        let reward = r.read_i32()?;
        let hunter_id = NpcId::from_save_id(r.read_u8()?).unwrap_or(NpcId::Hugnter);
        let status = match r.read_u8()? { 1 => BountyStatus::Completed, _ => BountyStatus::Active };
        Some(Bounty { target, reward, hunter_id, status })
    } else {
        None
    };

    // Inventario.
    let inventory = read_inventory(&mut r)?;

    // Mensajes.
    let log_count = r.read_i32()? as usize;
    let mut log = MessageLog::new();
    for _ in 0..log_count {
        let text = r.read_string()?;
        let severity = read_severity(&mut r)?;
        log.add(text, severity);
    }

    // Ficha de personaje.
    let mut char_sheet = read_char_sheet(&mut r)?;
    // Sincronizar los atributos de la ficha con los del jugador (son los reales).
    char_sheet.attrs = player.attrs;

    // Apariencias de pociones y memoria de identificación.
    let mut potion_appearances = [0usize; crate::game::state::POTION_DISGUISE_COUNT];
    for a in &mut potion_appearances {
        *a = r.read_u8()? as usize;
    }
    let mut identified_potions = [false; crate::game::state::POTION_DISGUISE_COUNT];
    for id in &mut identified_potions {
        *id = r.read_bool()?;
    }

    // Mercader: oro y stock.
    let (merchant_gold, merchant_stock) = if version >= 15 {
        let mg = r.read_i32()?;
        let count = r.read_i32()? as usize;
        let mut stock = Vec::with_capacity(count);
        for _ in 0..count {
            stock.push(read_item(&mut r)?);
        }
        (mg, stock)
    } else {
        (0, Vec::new())
    };

    let mut state = GameState {
        map,
        player,
        monsters,
        chests,
        inventory,
        log,
        rng,
        depth,
        turn,
        game_over,
        view_mode: ViewMode::Game,
        inv_cursor,
        language,
        pause_cursor: 0,
        chest_cursor: 0,
        chest_focus: 0,
        active_chest_idx: None,
        gold,
        bag_upgrades,
        zone,
        boss_lives,
        debris_warnings,
        konami_progress: 0,
        debug_input: String::new(),
        scroll_tick: 0,
        sfx_queue: Vec::new(),
        log_scroll: 0,
        char_sheet,
        potion_appearances,
        identified_potions,
        pending_identify_scroll: None,
        pending_enchant_scroll: None,
        target_cursor: 0,
        equip_show_bars: false,
        npcs,
        dialogue: None,
        bounty,
        merchant_gold,
        merchant_stock,
        merchant_tab: 0,
        merchant_buy_cursor: 0,
    };

    // Si viene de una versión anterior, asignar oro al mercader.
    if version < 15 {
        state.merchant_gold = state.rng.range(
            crate::game::constants::MERCHANT_GOLD_MIN,
            crate::game::constants::MERCHANT_GOLD_MAX,
        );
    }

    // Recalcular FOV.
    state.update_fov();

    Ok(state)
}

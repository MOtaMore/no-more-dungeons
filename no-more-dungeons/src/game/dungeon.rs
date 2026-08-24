/// Procedural dungeon generation with zone-themed decoration.
///
/// Floor layout:
///   Floors  1– 5  "The Royal Sewer"    (Sewer)
///   Floor   6      Boss: Rat King
///   Floors  7–13  "The Putrid Mines"   (Mines)
///   Floor  14      Boss: Hobgoblin King
///   Floors 15–23  "The Necro Limbo"    (Necropolis)
///   Floor  24      Boss: The Cursed Necromancer

use serde::{Serialize, Deserialize};
use super::map::tile::{GameMap, Tile, TileKind};
use super::rng::Rng;
use crate::engine::{Color, STYLE_DIM};

/// Chance (out of 100) that a room becomes a special NPC room.
const SPECIAL_ROOM_CHANCE: i32 = 25;

// ── Zone ──

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum DungeonZone {
    Sewer,
    Mines,
    Necropolis,
}

impl DungeonZone {
    /// Determine zone from floor number (1-based).
    pub fn from_floor(floor: u32) -> Self {
        match floor {
            1..=6 => DungeonZone::Sewer,
            7..=14 => DungeonZone::Mines,
            _ => DungeonZone::Necropolis,
        }
    }

    /// Whether this floor is a boss arena.
    pub fn is_boss_floor(floor: u32) -> bool {
        matches!(floor, 6 | 14 | 24)
    }

    /// Display name for this zone.
    pub fn name(&self) -> &'static str {
        match self {
            DungeonZone::Sewer => "The Royal Sewer",
            DungeonZone::Mines => "The Putrid Mines",
            DungeonZone::Necropolis => "The Necro Limbo",
        }
    }
}

// ── Room ──

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Room {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

impl Room {
    pub fn new(x: u32, y: u32, w: u32, h: u32) -> Self {
        Self { x, y, w, h }
    }

    pub fn center(&self) -> (u32, u32) {
        (self.x + self.w / 2, self.y + self.h / 2)
    }

    pub fn intersects(&self, other: &Room) -> bool {
        self.x < other.x + other.w
            && self.x + self.w > other.x
            && self.y < other.y + other.h
            && self.y + self.h > other.y
    }

    pub fn contains(&self, px: u32, py: u32) -> bool {
        px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h
    }
}

// ── Dungeon parameters ──

pub struct DungeonParams {
    pub map_width: u32,
    pub map_height: u32,
    pub max_rooms: usize,
    pub room_min_size: u32,
    pub room_max_size: u32,
}

impl DungeonParams {
    pub fn for_zone(zone: DungeonZone) -> Self {
        match zone {
            DungeonZone::Sewer => Self {
                map_width: 120,
                map_height: 60,
                max_rooms: 35,
                room_min_size: 3,
                room_max_size: 8,
            },
            DungeonZone::Mines => Self {
                map_width: 120,
                map_height: 60,
                max_rooms: 25,
                room_min_size: 4,
                room_max_size: 12,
            },
            DungeonZone::Necropolis => Self {
                map_width: 120,
                map_height: 60,
                max_rooms: 22,
                room_min_size: 5,
                room_max_size: 14,
            },
        }
    }
}

// ── Result ──

/// Output of dungeon generation.
pub struct DungeonResult {
    pub map: GameMap,
    pub rooms: Vec<Room>,
    pub player_pos: (u32, u32),
}

// ── Generation ──

/// Generate a full dungeon for the given floor number.
pub fn generate_floor(floor: u32, rng: &mut Rng) -> DungeonResult {
    let zone = DungeonZone::from_floor(floor);

    if DungeonZone::is_boss_floor(floor) {
        return generate_boss_arena(zone, rng);
    }

    let params = DungeonParams::for_zone(zone);
    generate_dungeon(&params, zone, rng)
}

/// Generate a normal dungeon with rooms and corridors.
fn generate_dungeon(params: &DungeonParams, zone: DungeonZone, rng: &mut Rng) -> DungeonResult {
    // Retry until we get at least 2 rooms.
    for _ in 0..20 {
        let result = try_generate(params, zone, rng);
        if result.rooms.len() >= 2 {
            return result;
        }
    }
    // Fallback: force at least one room.
    let mut result = try_generate(params, zone, rng);
    if result.rooms.is_empty() {
        let rx = params.map_width / 2 - 3;
        let ry = params.map_height / 2 - 3;
        let room = Room::new(rx, ry, 7, 7);
        carve_room(&mut result.map, &room);
        let (cx, cy) = room.center();
        result.map.set(cx, cy, Tile::floor());
        result.player_pos = (cx, cy);
        result.map.spawn = Some((cx, cy));
        result.rooms.push(room);
    }
    result
}

fn try_generate(params: &DungeonParams, zone: DungeonZone, rng: &mut Rng) -> DungeonResult {
    let mut map = GameMap::new(params.map_width, params.map_height);
    let mut rooms: Vec<Room> = Vec::new();

    for _ in 0..params.max_rooms {
        for _ in 0..4 {
            let w = rng.range(params.room_min_size as i32, params.room_max_size as i32) as u32;
            let h = rng.range(params.room_min_size as i32, params.room_max_size as i32) as u32;
            let x = rng.range(1, (params.map_width - w - 1) as i32) as u32;
            let y = rng.range(1, (params.map_height - h - 1) as i32) as u32;

            let room = Room::new(x, y, w, h);
            if rooms.iter().any(|r| room.intersects(r)) {
                continue;
            }

            carve_room(&mut map, &room);

            if let Some(prev) = rooms.last() {
                let (cx, cy) = room.center();
                let (px, py) = prev.center();
                if rng.range(0, 1) == 0 {
                    carve_h_corridor(&mut map, px, cx, py);
                    carve_v_corridor(&mut map, py, cy, cx);
                } else {
                    carve_v_corridor(&mut map, py, cy, px);
                    carve_h_corridor(&mut map, px, cx, cy);
                }
            }

            rooms.push(room);
            break;
        }
    }

    // Sewer: 1–2 wide corridors connecting distant rooms.
    if zone == DungeonZone::Sewer && rooms.len() >= 4 {
        let wide_count = rng.range(1, 2);
        for _ in 0..wide_count {
            let a = rng.range(0, rooms.len() as i32 - 1) as usize;
            let b = rng.range(0, rooms.len() as i32 - 1) as usize;
            if a == b {
                continue;
            }
            let (ax, ay) = rooms[a].center();
            let (bx, by) = rooms[b].center();
            if rng.range(0, 1) == 0 {
                carve_wide_h_corridor(&mut map, ax, bx, ay, 3);
                carve_wide_v_corridor(&mut map, ay, by, bx, 3);
            } else {
                carve_wide_v_corridor(&mut map, ay, by, ax, 3);
                carve_wide_h_corridor(&mut map, ax, bx, by, 3);
            }
        }
    }

    // Place stairs down in the last room.
    if rooms.len() >= 2 {
        let (sx, sy) = rooms.last().unwrap().center();
        map.set(sx, sy, Tile::stairs_down());
    } else if let Some(only) = rooms.first() {
        let sx = only.x + 1;
        let sy = only.y + 1;
        map.set(sx, sy, Tile::stairs_down());
    }

    // Special NPC rooms (up to 2 per floor).
    if rooms.len() > 2 {
        let mut placed = 0;
        for i in 1..rooms.len() - 1 {
            let chance = if placed == 0 {
                SPECIAL_ROOM_CHANCE
            } else {
                SPECIAL_ROOM_CHANCE / 3
            };
            if rng.range(0, 99) < chance {
                let (cx, cy) = rooms[i].center();
                if map.get(cx, cy).kind == TileKind::Floor {
                    let tile = match rng.range(0, 3) {
                        0 => Tile::anvil(),
                        1 => Tile::shop_counter(),
                        2 => Tile::loom(),
                        _ => Tile::hunter_post(),
                    };
                    map.set(cx, cy, tile);
                    placed += 1;
                    if placed >= 2 {
                        break;
                    }
                }
            }
        }
    }

    // Zone decoration.
    apply_zone_decoration(&mut map, zone, &rooms, rng);

    // Wall color variation.
    for y in 0..params.map_height {
        for x in 0..params.map_width {
            if map.get(x, y).kind == TileKind::Wall {
                let variant = match ((x * 7 + y * 13) % 5) as u8 {
                    0 => Color::Rgb(60, 60, 70),
                    1 => Color::Rgb(50, 50, 60),
                    2 => Color::Rgb(70, 65, 60),
                    _ => Color::DarkGray,
                };
                map.set(
                    x,
                    y,
                    Tile::styled(TileKind::Wall, '#', variant, Color::Black, STYLE_DIM),
                );
            }
        }
    }

    let player_pos = rooms
        .first()
        .map(|r| r.center())
        .unwrap_or((params.map_width / 2, params.map_height / 2));

    map.spawn = Some(player_pos);

    DungeonResult {
        map,
        rooms,
        player_pos,
    }
}

// ── Boss arena ──

fn generate_boss_arena(zone: DungeonZone, rng: &mut Rng) -> DungeonResult {
    let w: u32 = 60;
    let h: u32 = 40;
    let mut map = GameMap::new(w, h);

    // Entry room.
    let entry = Room::new(2, 2, 8, 6);
    carve_room(&mut map, &entry);

    // Arena.
    let arena = Room::new(14, 4, 30, 26);
    carve_room(&mut map, &arena);

    // Connecting corridor.
    let (ex, ey) = entry.center();
    let (ax, ay) = arena.center();
    carve_h_corridor(&mut map, ex, ax, ey);
    carve_v_corridor(&mut map, ey, ay, ax);

    // Apply zone-specific decoration to the arena.
    let rooms = vec![entry.clone(), arena];
    apply_zone_decoration(&mut map, zone, &rooms, rng);

    // Wall variation.
    for y in 0..h {
        for x in 0..w {
            if map.get(x, y).kind == TileKind::Wall {
                let variant = match ((x * 7 + y * 13) % 5) as u8 {
                    0 => Color::Rgb(60, 60, 70),
                    1 => Color::Rgb(50, 50, 60),
                    2 => Color::Rgb(70, 65, 60),
                    _ => Color::DarkGray,
                };
                map.set(
                    x,
                    y,
                    Tile::styled(TileKind::Wall, '#', variant, Color::Black, STYLE_DIM),
                );
            }
        }
    }

    let player_pos = entry.center();
    map.spawn = Some(player_pos);

    DungeonResult {
        map,
        rooms,
        player_pos,
    }
}

// ── Carving helpers ──

fn carve_room(map: &mut GameMap, room: &Room) {
    for y in room.y..room.y + room.h {
        for x in room.x..room.x + room.w {
            map.set(x, y, Tile::floor());
        }
    }
}

fn carve_h_corridor(map: &mut GameMap, x1: u32, x2: u32, y: u32) {
    let (start, end) = if x1 < x2 { (x1, x2) } else { (x2, x1) };
    for x in start..=end {
        if y < map.height {
            map.set(x, y, Tile::floor());
        }
    }
}

fn carve_v_corridor(map: &mut GameMap, y1: u32, y2: u32, x: u32) {
    let (start, end) = if y1 < y2 { (y1, y2) } else { (y2, y1) };
    for y in start..=end {
        if x < map.width {
            map.set(x, y, Tile::floor());
        }
    }
}

fn carve_wide_h_corridor(map: &mut GameMap, x1: u32, x2: u32, y: u32, width: u32) {
    let (start, end) = if x1 < x2 { (x1, x2) } else { (x2, x1) };
    let half = width / 2;
    for x in start..=end {
        for dy in 0..width {
            let ny = y.wrapping_add(dy).wrapping_sub(half);
            if ny < map.height {
                map.set(x, ny, Tile::floor());
            }
        }
    }
}

fn carve_wide_v_corridor(map: &mut GameMap, y1: u32, y2: u32, x: u32, width: u32) {
    let (start, end) = if y1 < y2 { (y1, y2) } else { (y2, y1) };
    let half = width / 2;
    for y in start..=end {
        for dx in 0..width {
            let nx = x.wrapping_add(dx).wrapping_sub(half);
            if nx < map.width {
                map.set(nx, y, Tile::floor());
            }
        }
    }
}

// ── Zone decoration ──

fn apply_zone_decoration(
    map: &mut GameMap,
    zone: DungeonZone,
    rooms: &[Room],
    rng: &mut Rng,
) {
    match zone {
        DungeonZone::Sewer => decorate_sewer(map, rooms, rng),
        DungeonZone::Mines => decorate_mines(map, rooms, rng),
        DungeonZone::Necropolis => decorate_necropolis(map, rng),
    }
}

/// Sewer: shallow water in corridors, deep-water puddles inside rooms.
fn decorate_sewer(map: &mut GameMap, rooms: &[Room], rng: &mut Rng) {
    let w = map.width;
    let h = map.height;
    for y in 0..h {
        for x in 0..w {
            if map.get(x, y).kind != TileKind::Floor {
                continue;
            }
            let in_room = rooms.iter().any(|r| r.contains(x, y));
            if !in_room && rng.range(0, 99) < 40 {
                map.set(x, y, Tile::shallow_water());
            }
        }
    }
    for room in rooms.iter().skip(1) {
        if rng.range(0, 99) < 30 && room.w >= 5 && room.h >= 5 {
            let (cx, cy) = room.center();
            for dy in 0..=1 {
                for dx in 0..=1 {
                    let px = cx.wrapping_sub(dx);
                    let py = cy.wrapping_sub(dy);
                    if map.get(px, py).kind == TileKind::Floor {
                        map.set(px, py, Tile::water());
                    }
                }
            }
        }
    }
}

/// Necro Limbo: bone-covered floor.
fn decorate_necropolis(map: &mut GameMap, rng: &mut Rng) {
    let w = map.width;
    let h = map.height;
    for y in 0..h {
        for x in 0..w {
            if map.get(x, y).kind == TileKind::Floor && rng.range(0, 99) < 35 {
                map.set(x, y, Tile::bone());
            }
        }
    }
}

/// Putrid Mines: scattered gravel and moss.
fn decorate_mines(map: &mut GameMap, rooms: &[Room], rng: &mut Rng) {
    let w = map.width;
    let h = map.height;
    for y in 0..h {
        for x in 0..w {
            if map.get(x, y).kind != TileKind::Floor {
                continue;
            }
            let in_room = rooms.iter().any(|r| r.contains(x, y));
            let roll = rng.range(0, 99);
            if in_room {
                if roll < 20 {
                    map.set(x, y, Tile::gravel());
                } else if roll < 35 {
                    map.set(x, y, Tile::moss());
                }
            } else if roll < 30 {
                map.set(x, y, Tile::moss());
            } else if roll < 45 {
                map.set(x, y, Tile::gravel());
            }
        }
    }
}

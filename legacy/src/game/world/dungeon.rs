use crate::game::constants::SPECIAL_ROOM_CHANCE;
use crate::game::entity::entity::DungeonZone;
use crate::game::rng::Rng;
use crate::game::world::map::{Map, Room, Tile};

/// Parámetros de generación de mazmorra.
pub struct DungeonParams {
    pub map_width: i32,
    pub map_height: i32,
    pub max_rooms: usize,
    pub room_min_size: i32,
    pub room_max_size: i32,
}

impl DungeonParams {
    /// Parámetros ajustados por zona.
    pub fn for_zone(zone: DungeonZone) -> Self {
        match zone {
            // Desagüe: muchas salas pequeñas, pasillos estrechos.
            DungeonZone::Sewer => Self {
                map_width: 120,
                map_height: 60,
                max_rooms: 35,
                room_min_size: 3,
                room_max_size: 8,
            },
            // Necro Limbo: salas medianas, más orgánico.
            DungeonZone::Necropolis => Self {
                map_width: 120,
                map_height: 60,
                max_rooms: 22,
                room_min_size: 5,
                room_max_size: 14,
            },
            // Minas: salas irregulares.
            DungeonZone::Mines => Self {
                map_width: 120,
                map_height: 60,
                max_rooms: 25,
                room_min_size: 4,
                room_max_size: 12,
            },
        }
    }
}

/// Genera una mazmorra con salas conectadas por corredores.
/// Retorna el mapa y la posición inicial del jugador (centro de la primera sala).
pub fn generate_dungeon(params: &DungeonParams, zone: DungeonZone, rng: &mut Rng) -> (Map, (i32, i32)) {
    // Reintentar hasta obtener al menos 2 salas (jugador + escalera).
    const MAX_RETRIES: u32 = 20;
    for _ in 0..MAX_RETRIES {
        let result = try_generate_dungeon(params, zone, rng);
        if result.0.rooms.len() >= 2 {
            return result;
        }
    }
    // Último intento: aceptar cualquier resultado.
    try_generate_dungeon(params, zone, rng)
}

fn try_generate_dungeon(params: &DungeonParams, zone: DungeonZone, rng: &mut Rng) -> (Map, (i32, i32)) {
    let mut map = Map::new(params.map_width, params.map_height);

    // Llenar todo con paredes.
    for y in 0..map.height {
        for x in 0..map.width {
            map.set(x, y, Tile::Wall);
        }
    }

    let mut rooms: Vec<Room> = Vec::new();

    // Cada intento de sala tiene varios sub-intentos para hallar posición válida.
    for _ in 0..params.max_rooms {
        let mut placed = false;
        for _ in 0..4 {
            let w = rng.range(params.room_min_size, params.room_max_size);
            let h = rng.range(params.room_min_size, params.room_max_size);
            let x = rng.range(1, params.map_width - w - 1);
            let y = rng.range(1, params.map_height - h - 1);

            let room = Room::new(x, y, w, h);

            if rooms.iter().any(|r| room.intersects(r)) {
                continue;
            }

            carve_room(&mut map, &room);

            if let Some(prev) = rooms.last() {
                let (cx, cy) = room.center();
                let (px, py) = prev.center();

                match zone {
                    DungeonZone::Sewer => {
                        // Corredores normales (1 tile ancho).
                        if rng.range(0, 1) == 0 {
                            carve_h_corridor(&mut map, px, cx, py, 1);
                            carve_v_corridor(&mut map, py, cy, cx, 1);
                        } else {
                            carve_v_corridor(&mut map, py, cy, px, 1);
                            carve_h_corridor(&mut map, px, cx, cy, 1);
                        }
                    }
                    _ => {
                        if rng.range(0, 1) == 0 {
                            carve_h_corridor(&mut map, px, cx, py, 1);
                            carve_v_corridor(&mut map, py, cy, cx, 1);
                        } else {
                            carve_v_corridor(&mut map, py, cy, px, 1);
                            carve_h_corridor(&mut map, px, cx, cy, 1);
                        }
                    }
                }
            }

            rooms.push(room);
            placed = true;
            break;
        }
        let _ = placed;
    }

    // Desagüe: crear 1-2 pasillos anchos (3 tiles) que conecten salas distantes.
    if zone == DungeonZone::Sewer && rooms.len() >= 4 {
        let wide_count = rng.range(1, 2);
        for _ in 0..wide_count {
            let a = rng.range(0, rooms.len() as i32 - 1) as usize;
            let b = rng.range(0, rooms.len() as i32 - 1) as usize;
            if a == b { continue; }
            let (ax, ay) = rooms[a].center();
            let (bx, by) = rooms[b].center();
            if rng.range(0, 1) == 0 {
                carve_h_corridor(&mut map, ax, bx, ay, 3);
                carve_v_corridor(&mut map, ay, by, bx, 3);
            } else {
                carve_v_corridor(&mut map, ay, by, ax, 3);
                carve_h_corridor(&mut map, ax, bx, by, 3);
            }
        }
    }

    // Colocar escaleras descendentes en la última sala.
    if rooms.len() >= 2 {
        let (sx, sy) = rooms.last().unwrap().center();
        map.set(sx, sy, Tile::StairsDown);
    } else if let Some(only) = rooms.first() {
        let sx = only.x + 1;
        let sy = only.y + 1;
        map.set(sx, sy, Tile::StairsDown);
    }

    // Salas especiales: hasta 2 NPCs por piso. El segundo es menos probable.
    if rooms.len() > 2 {
        let mut placed = 0;
        for i in 1..rooms.len() - 1 {
            let chance = if placed == 0 { SPECIAL_ROOM_CHANCE } else { SPECIAL_ROOM_CHANCE / 3 };
            if rng.range(0, 99) < chance {
                let room = &rooms[i];
                let (cx, cy) = room.center();
                if map.get(cx, cy) == Tile::Floor {
                    let roll = rng.range(0, 3);
                    match roll {
                        0 => map.set(cx, cy, Tile::Anvil),
                        1 => map.set(cx, cy, Tile::ShopCounter),
                        2 => map.set(cx, cy, Tile::Loom),
                        _ => map.set(cx, cy, Tile::HunterPost),
                    }
                    placed += 1;
                    if placed >= 2 { break; }
                }
            }
        }
    }

    // ── Decoración de zona ──
    apply_zone_decoration(&mut map, zone, &rooms, rng);

    // Posición del jugador: centro de la primera sala.
    let player_pos = rooms
        .first()
        .map(|r| r.center())
        .unwrap_or((params.map_width / 2, params.map_height / 2));

    map.rooms = rooms;

    (map, player_pos)
}

/// Excava una sala rectangular (la llena de suelo).
fn carve_room(map: &mut Map, room: &Room) {
    for y in room.y..room.y + room.h {
        for x in room.x..room.x + room.w {
            map.set(x, y, Tile::Floor);
        }
    }
}

/// Excava un corredor horizontal con un ancho dado.
fn carve_h_corridor(map: &mut Map, x1: i32, x2: i32, y: i32, width: i32) {
    let (start, end) = if x1 < x2 { (x1, x2) } else { (x2, x1) };
    let half = width / 2;
    for x in start..=end {
        for dy in -half..=half {
            let ny = y + dy;
            if ny >= 0 && ny < map.height {
                map.set(x, ny, Tile::Floor);
            }
        }
    }
}

/// Excava un corredor vertical con un ancho dado.
fn carve_v_corridor(map: &mut Map, y1: i32, y2: i32, x: i32, width: i32) {
    let (start, end) = if y1 < y2 { (y1, y2) } else { (y2, y1) };
    let half = width / 2;
    for y in start..=end {
        for dx in -half..=half {
            let nx = x + dx;
            if nx >= 0 && nx < map.width {
                map.set(nx, y, Tile::Floor);
            }
        }
    }
}

/// Aplica decoración temática según la zona.
fn apply_zone_decoration(map: &mut Map, zone: DungeonZone, rooms: &[Room], rng: &mut Rng) {
    match zone {
        DungeonZone::Sewer => decorate_sewer(map, rooms, rng),
        DungeonZone::Necropolis => decorate_necropolis(map, rooms, rng),
        DungeonZone::Mines => decorate_mines(map, rooms, rng),
    }
}

/// Desagüe: agua en corredores anchos y en algunas salas.
fn decorate_sewer(map: &mut Map, rooms: &[Room], rng: &mut Rng) {
    // Poner agua superficial en corredores (tiles de suelo que no están en salas).
    for y in 0..map.height {
        for x in 0..map.width {
            if map.get(x, y) != Tile::Floor { continue; }
            let in_room = rooms.iter().any(|r| {
                x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h
            });
            if !in_room {
                // Los corredores tienen ~40% de agua poco profunda.
                if rng.range(0, 99) < 40 {
                    map.set(x, y, Tile::ShallowWater);
                }
            }
        }
    }
    // Algunas salas tienen charcos de agua profunda en sus centros.
    for room in rooms.iter().skip(1) {
        if rng.range(0, 99) < 30 && room.w >= 5 && room.h >= 5 {
            // Charco pequeño 2x2 en el centro.
            let (cx, cy) = room.center();
            for dy in -1..=0 {
                for dx in -1..=0 {
                    let tile = map.get(cx + dx, cy + dy);
                    if tile == Tile::Floor {
                        map.set(cx + dx, cy + dy, Tile::Water);
                    }
                }
            }
        }
    }
}

/// Necro Limbo: suelo de hueso, aspecto orgánico.
fn decorate_necropolis(map: &mut Map, _rooms: &[Room], rng: &mut Rng) {
    for y in 0..map.height {
        for x in 0..map.width {
            if map.get(x, y) == Tile::Floor {
                // ~35% de tiles de suelo se convierten en hueso.
                if rng.range(0, 99) < 35 {
                    map.set(x, y, Tile::Bone);
                }
            }
        }
    }
}

/// Minas Pútridas: grava, musgo/moho esparcido.
fn decorate_mines(map: &mut Map, rooms: &[Room], rng: &mut Rng) {
    for y in 0..map.height {
        for x in 0..map.width {
            if map.get(x, y) == Tile::Floor {
                let in_room = rooms.iter().any(|r| {
                    x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h
                });
                let roll = rng.range(0, 99);
                if in_room {
                    // Dentro de salas: ~20% grava, ~15% musgo.
                    if roll < 20 {
                        map.set(x, y, Tile::Gravel);
                    } else if roll < 35 {
                        map.set(x, y, Tile::Moss);
                    }
                } else {
                    // Corredores: más musgo (~30%).
                    if roll < 30 {
                        map.set(x, y, Tile::Moss);
                    } else if roll < 45 {
                        map.set(x, y, Tile::Gravel);
                    }
                }
            }
        }
    }
}

/// Genera un mapa de arena para el combate del jefe (piso 10).
/// Una sala de entrada (spawn del jugador) conectada a una arena grande.
/// No hay escaleras descendentes ni salas especiales.
pub fn generate_boss_arena(_rng: &mut Rng) -> (Map, (i32, i32)) {
    let w = 60;
    let h = 40;
    let mut map = Map::new(w, h);

    // Llenar todo de paredes.
    for y in 0..h {
        for x in 0..w {
            map.set(x, y, Tile::Wall);
        }
    }

    // Sala de entrada (pequeña, arriba a la izquierda).
    let entry = Room::new(2, 2, 8, 6);
    carve_room(&mut map, &entry);

    // Arena principal (grande, centrada).
    let arena = Room::new(14, 4, 30, 26);
    carve_room(&mut map, &arena);

    // Corredor de conexión.
    let (ex, ey) = entry.center();
    let (ax, ay) = arena.center();
    carve_h_corridor(&mut map, ex, ax, ey, 1);
    carve_v_corridor(&mut map, ey, ay, ax, 1);

    let player_pos = entry.center();
    map.rooms = vec![entry, arena];

    (map, player_pos)
}

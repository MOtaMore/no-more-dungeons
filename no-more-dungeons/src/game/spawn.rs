//! Entity spawning for dungeon floors.

use crate::game::dungeon::{DungeonZone, Room};
use crate::game::entity::{Entity, MonsterKind, random_monster_for_floor};
use crate::game::item;
use crate::game::map;
use crate::game::npc::NpcProfession;
use crate::game::potion::{self, Consumable, PotionDisguise};
use crate::game::rng::Rng;

/// Spawn entities for a dungeon floor: monsters, NPCs, and chests.
pub fn spawn_floor_entities(
    floor: u32,
    rooms: &[Room],
    game_map: &map::GameMap,
    rng: &mut Rng,
    player_x: i32,
    player_y: i32,
    disguise: &PotionDisguise,
) -> Vec<Entity> {
    let mut entities: Vec<Entity> = Vec::new();

    if DungeonZone::is_boss_floor(floor) {
        spawn_boss_floor(floor, rooms, game_map, rng, &mut entities);
        return entities;
    }

    spawn_normal_rooms(floor, rooms, game_map, rng, player_x, player_y, &mut entities);
    spawn_chests(floor, rooms, game_map, rng, disguise, &mut entities);
    entities
}

/// Spawn boss and entourage on a boss floor.
fn spawn_boss_floor(
    floor: u32,
    rooms: &[Room],
    game_map: &map::GameMap,
    rng: &mut Rng,
    entities: &mut Vec<Entity>,
) {
    let Some(boss_kind) = MonsterKind::boss_for_floor(floor) else { return };
    let spawn_room = rooms.last().unwrap_or(&rooms[0]);
    let (cx, cy) = spawn_room.center();
    entities.push(Entity::monster(cx as i32, cy as i32, boss_kind, floor));

    if boss_kind == MonsterKind::RatKing {
        for _ in 0..6 {
            let qx = rng.range(cx as i32 - 2, cx as i32 + 2);
            let qy = rng.range(cy as i32 - 2, cy as i32 + 2);
            if game_map.is_walkable(qx, qy) && !entities.iter().any(|e| e.x == qx && e.y == qy) {
                entities.push(Entity::monster(qx, qy, MonsterKind::RatQueen, floor));
            }
        }
    }
}

/// Spawn monsters and profession NPCs in normal rooms.
fn spawn_normal_rooms(
    floor: u32,
    rooms: &[Room],
    game_map: &map::GameMap,
    rng: &mut Rng,
    player_x: i32,
    player_y: i32,
    entities: &mut Vec<Entity>,
) {
    for room in rooms.iter().skip(1) {
        let (cx, cy) = room.center();

        let center_kind = game_map.get(cx, cy).kind;
        let profession = match center_kind {
            map::TileKind::Anvil => Some(NpcProfession::Blacksmith),
            map::TileKind::ShopCounter => Some(NpcProfession::Merchant),
            map::TileKind::Loom => Some(NpcProfession::Seamstress),
            map::TileKind::HunterPost => Some(NpcProfession::Hunter),
            _ => None,
        };

        if let Some(prof) = profession {
            entities.push(Entity::profession_npc(cx as i32, cy as i32, prof));
            continue;
        }

        // Balance pass: cut overall enemy density per floor by ~1/3 (paired
        // with doubled monster stats and halved XP rewards in
        // `entity::MonsterKind::base_stats`/`xp_reward`) by leaving 1 in 3
        // otherwise-eligible rooms unstocked, rather than shrinking the
        // per-room 1-3 roll (which would also flatten its distribution).
        if rng.range(0, 2) == 0 { continue; }

        let monster_count = rng.range(1, 3) as usize;
        for _ in 0..monster_count {
            let mx = rng.range(room.x as i32, (room.x + room.w - 1) as i32);
            let my = rng.range(room.y as i32, (room.y + room.h - 1) as i32);
            if mx == player_x && my == player_y { continue; }
            if entities.iter().any(|e| e.x == mx && e.y == my) { continue; }
            let kind = random_monster_for_floor(floor, rng);
            entities.push(Entity::monster(mx, my, kind, floor));
        }
    }
}

/// Spawn chests with varied loot in eligible rooms.
fn spawn_chests(
    floor: u32,
    rooms: &[Room],
    _game_map: &map::GameMap,
    rng: &mut Rng,
    disguise: &PotionDisguise,
    entities: &mut Vec<Entity>,
) {
    for room in rooms.iter().skip(1) {
        if rng.range(0, 99) >= 30 || room.w < 4 || room.h < 4 { continue; }

        let cx = rng.range(room.x as i32 + 1, (room.x + room.w - 2) as i32);
        let cy = rng.range(room.y as i32 + 1, (room.y + room.h - 2) as i32);
        if entities.iter().any(|e| e.x == cx && e.y == cy) { continue; }

        let item_count = rng.range(1, 3) as usize;
        let mut loot = Vec::with_capacity(item_count);
        for _ in 0..item_count {
            loot.push(random_loot_item(rng, floor, disguise));
        }
        entities.push(Entity::chest(cx, cy, loot));
    }
}

/// Generate a single random loot item (weapon, armor, or consumable).
fn random_loot_item(rng: &mut Rng, floor: u32, disguise: &PotionDisguise) -> item::Item {
    let roll = rng.range(0, 99);
    if roll < 40 {
        item::random_weapon(rng, floor as i32)
    } else if roll < 70 {
        crate::game::armor::random_armor(rng, floor as i32)
    } else if rng.range(0, 1) == 0 {
        let kind = potion::random_potion(rng, floor as i32);
        item::consumable_item(Consumable::Potion(kind), disguise)
    } else {
        let kind = potion::random_scroll(rng);
        item::consumable_item(Consumable::Scroll(kind), disguise)
    }
}

/// Summon monsters near a position. Returns how many were actually spawned.
pub fn summon_near(
    cx: i32, cy: i32,
    kind: MonsterKind,
    count: usize,
    floor: u32,
    game_map: &map::GameMap,
    entities: &mut Vec<Entity>,
    rng: &mut Rng,
) -> usize {
    let mut spawned = 0;
    for _ in 0..count {
        for _ in 0..10 {
            let sx = cx + rng.range(-3, 3);
            let sy = cy + rng.range(-3, 3);
            if !game_map.is_walkable(sx, sy) { continue; }
            if entities.iter().any(|e| e.alive && e.x == sx && e.y == sy) { continue; }
            entities.push(Entity::monster(sx, sy, kind, floor));
            spawned += 1;
            break;
        }
    }
    spawned
}

/// Place a single Warlock-summoned ally near (cx, cy) on a free walkable
/// tile. Returns whether placement succeeded (false if no free tile was
/// found nearby within a few attempts).
pub fn summon_ally_near(
    cx: i32, cy: i32,
    game_map: &map::GameMap,
    entities: &mut Vec<Entity>,
    rng: &mut Rng,
) -> bool {
    for _ in 0..10 {
        let sx = cx + rng.range(-2, 2);
        let sy = cy + rng.range(-2, 2);
        if !game_map.is_walkable(sx, sy) { continue; }
        if entities.iter().any(|e| e.alive && e.x == sx && e.y == sy) { continue; }
        entities.push(Entity::summon(sx, sy));
        return true;
    }
    false
}

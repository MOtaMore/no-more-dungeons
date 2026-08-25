use crate::engine::{AudioEngine, Color};
use crate::game::animation;
use crate::game::chargen::data::Character;
use crate::game::combat::execute_melee_attack;
use crate::game::discord::GameDiscord;
use crate::game::dungeon::{self, DungeonZone};
use crate::game::entity::{EntityKind, MonsterKind};
use crate::game::map;
use crate::game::spawn;
use crate::game::state::{GameMode, GameState};
use crate::game::i18n::{t, tf};

pub(crate) fn try_move(gs: &mut GameState, dx: i32, dy: i32) {
    let nx = gs.player_x + dx;
    let ny = gs.player_y + dy;

    if let Some(e) = gs.entities.iter().find(|e| e.alive && e.blocks && e.x == nx && e.y == ny) {
        match &e.kind {
            EntityKind::Enemy(data) => {
                let name = t(&data.name);
                gs.messages.push((tf("{name} blocks your way! (E to attack or F to shoot)", &[("name", &name)]), Color::DarkYellow));
            }
            EntityKind::Npc(data) => {
                let name = t(&data.name);
                gs.messages.push((tf("{name} is here. Press E to talk.", &[("name", &name)]), Color::Cyan));
            }
            EntityKind::Chest(_) => {
                gs.messages.push((t("A chest! Press E to open."), Color::DarkYellow));
            }
            EntityKind::Summon(data) => {
                let name = t(&data.name);
                gs.messages.push((tf("Your {name} is in the way.", &[("name", &name)]), Color::Magenta));
            }
        }
        return;
    }

    if gs.game_map.is_walkable(nx, ny) {
        gs.player_x = nx;
        gs.player_y = ny;
        gs.turn += 1;
    } else if nx >= 0 && ny >= 0 && (nx as u32) < gs.game_map.width && (ny as u32) < gs.game_map.height {
        gs.messages.push((t("You bump into a wall."), Color::DarkYellow));
    }
}

pub(crate) fn descend_stairs(
    gs: &mut GameState,
    current_zone: &mut DungeonZone,
    discord: &mut GameDiscord,
    audio: &mut Option<AudioEngine>,
) {
    let tile = gs.game_map.get(gs.player_x as u32, gs.player_y as u32);
    if tile.kind != map::TileKind::StairsDown {
        gs.messages.push((t("No stairs here."), Color::Gray));
        return;
    }

    if gs.floor >= 24 {
        gs.messages.push((t("You have conquered the dungeon!"), Color::Cyan));
        return;
    }

    gs.floor += 1;
    let result = dungeon::generate_floor(gs.floor, &mut gs.rng);
    gs.game_map = result.map;
    gs.dungeon_rooms = result.rooms;
    let (sx, sy) = result.player_pos;
    gs.player_x = sx as i32;
    gs.player_y = sy as i32;
    gs.game_map.set(sx, sy, map::Tile::floor());
    gs.entities = spawn::spawn_floor_entities(gs.floor, &gs.dungeon_rooms, &gs.game_map, &mut gs.rng, gs.player_x, gs.player_y, &gs.potion_disguise);
    gs.glyphs = gs.game_map.to_glyphs();
    gs.dialogue_entity = None;
    gs.chest_entity = None;
    gs.chest_cursor = 0;
    gs.debris_warnings.clear();

    let zone = DungeonZone::from_floor(gs.floor);
    let zone_name = t(zone.name());
    gs.messages.push((tf("Floor {floor} \u{2014} {zone}", &[("floor", &gs.floor.to_string()), ("zone", &zone_name)]), Color::DarkYellow));
    gs.animations.push(animation::zone_transition(&zone_name));

    if DungeonZone::is_boss_floor(gs.floor) {
        if let Some(bk) = MonsterKind::boss_for_floor(gs.floor) {
            let boss_name = t(bk.name());
            gs.animations.push(animation::boss_entrance(&boss_name));
            gs.animations.push(animation::screen_shake(3));
        }
    }

    discord.set_in_game(zone.name(), gs.floor as i32, gs.level as i32, gs.hp, gs.max_hp);

    if zone != *current_zone {
        *current_zone = zone;
        if let Some(a) = audio.as_mut() {
            a.play_zone_music(gs.zone_music_id());
        }
    }
}

pub(crate) fn interact_adjacent(
    gs: &mut GameState,
    character: &mut Character,
    audio: &mut Option<AudioEngine>,
) {
    let px = gs.player_x;
    let py = gs.player_y;

    // Find closest adjacent entity.
    let mut best: Option<usize> = None;
    let mut best_dist = f32::MAX;
    for (i, e) in gs.entities.iter().enumerate() {
        if !e.alive { continue; }
        let dx = (e.x - px).abs();
        let dy = (e.y - py).abs();
        if dx <= 1 && dy <= 1 {
            let dist = ((e.x - px) as f32).hypot((e.y - py) as f32);
            if dist < best_dist {
                best_dist = dist;
                best = Some(i);
            }
        }
    }

    let Some(eidx) = best else {
        gs.messages.push((t("Nothing to interact with nearby."), Color::Gray));
        return;
    };

    match &gs.entities[eidx].kind {
        EntityKind::Enemy(_) => {
            execute_melee_attack(gs, character, eidx, audio);
            gs.turn += 1;
        }
        EntityKind::Npc(npc_data) => {
            if npc_data.profession.is_some() {
                gs.shop_entity = Some(eidx);
                gs.shop_cursor = 0;
                gs.shop_tab = 0;
                gs.mode = GameMode::NpcShop;
                let name = t(&npc_data.name);
                let line = t(&npc_data.dialogue[0]);
                gs.messages.push((tf("{name}: \"{line}\"", &[("name", &name), ("line", &line)]), Color::Cyan));
            } else {
                gs.dialogue_entity = Some(eidx);
                gs.mode = GameMode::Dialogue;
            }
        }
        EntityKind::Chest(_) => {
            gs.chest_entity = Some(eidx);
            gs.chest_cursor = 0;
            if let EntityKind::Chest(ref c) = gs.entities[eidx].kind {
                if c.items.is_empty() {
                    gs.mode = GameMode::ChestStore;
                    gs.messages.push((t("Chest is empty. Store items with ENTER."), Color::DarkYellow));
                } else {
                    gs.mode = GameMode::ChestLoot;
                    gs.messages.push((t("Opened chest!"), Color::DarkYellow));
                }
            }
        }
        EntityKind::Summon(data) => {
            let name = t(&data.name);
            gs.messages.push((tf("Your {name} loyally awaits your command.", &[("name", &name)]), Color::Magenta));
        }
    }
}

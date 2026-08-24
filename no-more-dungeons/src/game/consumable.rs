use crate::engine::Color;
use crate::game::animation;
use crate::game::chargen::data::Character;
use crate::game::entity::EntityKind;
use crate::game::item;
use crate::game::potion::{Consumable, PotionKind, ScrollKind};
use crate::game::state::GameState;

pub(crate) fn use_consumable(
    consumable: &Consumable,
    item_name: &str,
    gs: &mut GameState,
    character: &mut Character,
) {
    match consumable {
        Consumable::Potion(kind) => use_potion(kind, item_name, gs, character),
        Consumable::Scroll(kind) => use_scroll(kind, item_name, gs, character),
    }
}

fn use_potion(kind: &PotionKind, item_name: &str, gs: &mut GameState, character: &mut Character) {
    let px = gs.player_x;
    let py = gs.player_y;
    match kind {
        PotionKind::Healing => {
            let heal = gs.max_hp / 3 + 5;
            gs.hp = (gs.hp + heal).min(gs.max_hp);
            gs.animations.push(animation::heal_number(px, py, heal));
            gs.messages.push((format!("Drank {}. Healed {} HP.", item_name, heal), Color::Green));
        }
        PotionKind::Strength => {
            character.stats.strength = character.stats.strength.saturating_add(1);
            let new_max = 15 + character.stats.strength as i32 * 3;
            let gained = new_max - gs.max_hp;
            gs.max_hp = new_max;
            gs.hp += gained;
            gs.messages.push((format!("Drank {}. STR +1! Max HP +{}!", item_name, gained), Color::Cyan));
            gs.animations.push(animation::cell_flash(px, py, '!', Color::Yellow));
        }
        PotionKind::Speed => {
            character.stats.dexterity = character.stats.dexterity.saturating_add(1);
            gs.messages.push((format!("Drank {}. DEX +1! You feel quick!", item_name), Color::Cyan));
            gs.animations.push(animation::cell_flash(px, py, '!', Color::Green));
        }
        PotionKind::Luck => {
            character.stats.luck = character.stats.luck.saturating_add(1);
            gs.messages.push((format!("Drank {}. LCK +1! You feel lucky!", item_name), Color::Cyan));
            gs.animations.push(animation::cell_flash(px, py, '!', Color::DarkYellow));
        }
        PotionKind::Poison => {
            let dmg = (gs.max_hp / 5).max(3);
            gs.hp -= dmg;
            gs.animations.push(animation::damage_number(px, py, dmg));
            gs.animations.push(animation::cell_flash(px, py, '!', Color::DarkGreen));
            gs.messages.push((format!("Drank {}. Poison! -{} HP!", item_name, dmg), Color::Red));
        }
        PotionKind::Weakness => {
            character.stats.strength = character.stats.strength.saturating_sub(1).max(1);
            let new_max = 15 + character.stats.strength as i32 * 3;
            let lost = gs.max_hp - new_max;
            gs.max_hp = new_max;
            gs.hp = gs.hp.min(gs.max_hp);
            gs.messages.push((format!("Drank {}. STR -1! Max HP -{}!", item_name, lost), Color::Red));
            gs.animations.push(animation::cell_flash(px, py, '!', Color::DarkRed));
        }
        PotionKind::Blindness => {
            character.stats.perception = character.stats.perception.saturating_sub(1).max(1);
            gs.messages.push((format!("Drank {}. PER -1! Everything goes dark!", item_name), Color::DarkGray));
            gs.animations.push(animation::screen_shake(2));
        }
        PotionKind::Decay => {
            // Damages a random equipped piece — weapon or armor — not always
            // the main-hand weapon. -1 = main hand, 0..=3 = armor slot.
            let mut candidates: Vec<i32> = Vec::new();
            if gs.inventory.main_hand.is_some() { candidates.push(-1); }
            for (i, slot) in gs.inventory.armor.iter().enumerate() {
                if slot.is_some() { candidates.push(i as i32); }
            }
            let idx = gs.rng.range(0, candidates.len() as i32 - 1) as usize;
            match candidates.get(idx) {
                Some(&-1) => {
                    let item = gs.inventory.main_hand.as_mut().unwrap();
                    if let Some(ref mut ws) = item.weapon {
                        ws.status = match ws.status {
                            item::Status::Unique => item::Status::Handcrafted,
                            item::Status::Handcrafted => item::Status::Rare,
                            _ => item::Status::Common,
                        };
                    }
                    item.refresh_name(); // keep displayed name/color in sync with the new status
                    gs.messages.push((format!("Drank {}. Your weapon corrodes!", item_name), Color::Red));
                }
                Some(&slot_idx) => {
                    let item = gs.inventory.armor[slot_idx as usize].as_mut().unwrap();
                    if let Some(ref mut a) = item.armor {
                        a.status = match a.status {
                            item::Status::Unique => item::Status::Handcrafted,
                            item::Status::Handcrafted => item::Status::Rare,
                            _ => item::Status::Common,
                        };
                    }
                    item.refresh_name();
                    let name = item.name.clone();
                    gs.messages.push((format!("Drank {}. Your {} corrodes!", item_name, name), Color::Red));
                }
                None => {
                    gs.messages.push((format!("Drank {}. A foul taste, but nothing happens.", item_name), Color::DarkGray));
                }
            }
            gs.animations.push(animation::cell_flash(px, py, '!', Color::DarkRed));
        }
    }
}

fn use_scroll(kind: &ScrollKind, item_name: &str, gs: &mut GameState, character: &mut Character) {
    let px = gs.player_x;
    let py = gs.player_y;
    match kind {
        ScrollKind::Fireball => {
            let dmg = (character.stats.intelligence as i32) * 3;
            let mut hit_count = 0u32;
            // First pass: collect targets (to avoid borrow conflict with gs).
            let targets: Vec<usize> = (0..gs.entities.len())
                .filter(|&i| {
                    if !gs.entities[i].alive { return false; }
                    if !matches!(gs.entities[i].kind, EntityKind::Enemy(_)) { return false; }
                    let dist = ((gs.entities[i].x - px).abs() + (gs.entities[i].y - py).abs()) as u32;
                    dist <= 4
                })
                .collect();

            for &i in &targets {
                let ex = gs.entities[i].x;
                let ey = gs.entities[i].y;
                if let EntityKind::Enemy(ref mut ed) = gs.entities[i].kind {
                    ed.hp -= dmg;
                    hit_count += 1;
                    gs.animations.push(animation::spell_impact(ex, ey, Color::Red));
                    gs.animations.push(animation::damage_number(ex, ey, dmg));
                    if ed.hp <= 0 {
                        gs.entities[i].alive = false;
                        gs.entities[i].blocks = false;
                        gs.animations.push(animation::death_burst(ex, ey, Color::Red, &mut gs.rng));
                        let drop = gs.gold_drop(character);
                        gs.gold += drop;
                    }
                }
            }
            // Check bounty kills for all fireball casualties.
            let killed: Vec<crate::game::entity::Entity> = gs.entities.iter()
                .filter(|e| !e.alive && matches!(e.kind, EntityKind::Enemy(_)))
                .cloned()
                .collect();
            for dead in &killed {
                gs.check_bounty_kill(dead);
            }
            gs.animations.push(animation::screen_shake(3));
            gs.messages.push((format!("Read {}! Fireball hits {} enemies for {} dmg!", item_name, hit_count, dmg), Color::Red));
        }
        ScrollKind::Lightning => {
            let dmg = (character.stats.intelligence as i32) * 4;
            let mut best: Option<(usize, u32)> = None;
            for (i, entity) in gs.entities.iter().enumerate() {
                if !entity.alive { continue; }
                if let EntityKind::Enemy(_) = entity.kind {
                    let dist = ((entity.x - px).abs() + (entity.y - py).abs()) as u32;
                    if dist <= 10 && best.map_or(true, |(_, bd)| dist < bd) {
                        best = Some((i, dist));
                    }
                }
            }
            if let Some((idx, _)) = best {
                let ex = gs.entities[idx].x;
                let ey = gs.entities[idx].y;
                let mut killed = false;
                if let EntityKind::Enemy(ref mut ed) = gs.entities[idx].kind {
                    ed.hp -= dmg;
                    let name = ed.name.clone();
                    gs.animations.push(animation::spell_impact(ex, ey, Color::Cyan));
                    gs.animations.push(animation::damage_number(ex, ey, dmg));
                    if ed.hp <= 0 {
                        gs.entities[idx].alive = false;
                        gs.entities[idx].blocks = false;
                        killed = true;
                        gs.animations.push(animation::death_burst(ex, ey, Color::Cyan, &mut gs.rng));
                    }
                    gs.messages.push((format!("Read {}! Lightning strikes {} for {}!", item_name, name, dmg), Color::Cyan));
                }
                if killed {
                    let drop = gs.gold_drop(character);
                    gs.gold += drop;
                    let entity_clone = gs.entities[idx].clone();
                    gs.check_bounty_kill(&entity_clone);
                }
            } else {
                gs.messages.push((format!("Read {}. Lightning crackles but finds no target.", item_name), Color::Gray));
            }
        }
        ScrollKind::Teleport => {
            gs.messages.push((format!("Read {}! You blink to a new location!", item_name), Color::Magenta));
            gs.animations.push(animation::zone_transition("Teleport"));
            for _ in 0..200 {
                let rx = gs.rng.range(1, gs.game_map.width as i32 - 1);
                let ry = gs.rng.range(1, gs.game_map.height as i32 - 1);
                if gs.game_map.is_walkable(rx, ry) && !gs.entities.iter().any(|e| e.alive && e.x == rx && e.y == ry) {
                    gs.player_x = rx;
                    gs.player_y = ry;
                    gs.messages.push((format!("Teleported to ({},{}).", rx, ry), Color::Magenta));
                    break;
                }
            }
        }
        ScrollKind::MagicMap => {
            gs.messages.push((format!("Read {}! The map is revealed!", item_name), Color::Cyan));
            gs.animations.push(animation::cell_flash(px, py, '?', Color::Cyan));
            gs.game_map.reveal_all();
        }
        ScrollKind::Identify => {
            gs.potion_disguise.identify_all();
            gs.messages.push((format!("Read {}! All potions revealed!", item_name), Color::Cyan));
            gs.animations.push(animation::cell_flash(px, py, '?', Color::Cyan));
        }
        ScrollKind::Enchant => {
            if let Some(ref mut held) = gs.inventory.main_hand {
                if let Some(ref mut ws) = held.weapon {
                    ws.base_damage += 2;
                    let name = held.name.clone();
                    gs.messages.push((format!("Read {}! {} glows brightly! (+2 base dmg)", item_name, name), Color::DarkYellow));
                    gs.animations.push(animation::cell_flash(px, py, '+', Color::DarkYellow));
                } else {
                    gs.messages.push((format!("Read {}. Nothing happens (no weapon equipped).", item_name), Color::Gray));
                }
            } else {
                gs.messages.push((format!("Read {}. Nothing happens (no weapon equipped).", item_name), Color::Gray));
            }
        }
    }
}

/// Apply a scroll to a specific inventory item (INT≥5 targeted use).
pub(crate) fn use_scroll_on_item(
    kind: ScrollKind,
    item_idx: usize,
    gs: &mut GameState,
    _character: &mut Character,
) {
    if item_idx >= gs.inventory.backpack.len() {
        gs.messages.push(("No item selected.".into(), Color::Gray));
        return;
    }
    match kind {
        ScrollKind::Identify => {
            // Extract all needed data while the borrow is immutable.
            enum IdentData {
                Potion(PotionKind),
                Weapon(String),   // formatted stat line
                Armor(String),
                Nothing,
            }
            let data = {
                let item = &gs.inventory.backpack[item_idx];
                if let Some(Consumable::Potion(pk)) = &item.consumable {
                    IdentData::Potion(*pk)
                } else if let Some(ref w) = item.weapon {
                    IdentData::Weapon(format!(
                        "[{}] DMG:{} RNG:{} MAT:{} ({})",
                        item.name, w.base_damage, w.range, w.material.name(), w.status.label()
                    ))
                } else if let Some(ref a) = item.armor {
                    IdentData::Armor(format!(
                        "[{}] DEF:{} DUR:{}/{} ({})",
                        item.name, a.defense(), a.current_durability, a.max_durability(), a.status.label()
                    ))
                } else {
                    IdentData::Nothing
                }
            };
            let px = gs.player_x;
            let py = gs.player_y;
            match data {
                IdentData::Potion(pk) => {
                    gs.potion_disguise.identify(pk);
                    gs.messages.push((format!("Identified: {}!", pk.name()), Color::Cyan));
                    gs.animations.push(animation::cell_flash(px, py, '?', Color::Cyan));
                }
                IdentData::Weapon(line) | IdentData::Armor(line) => {
                    gs.messages.push((line, Color::Cyan));
                }
                IdentData::Nothing => {
                    gs.messages.push(("Nothing to identify here.".into(), Color::Gray));
                }
            }
        }
        ScrollKind::Enchant => {
            let has_weapon = gs.inventory.backpack[item_idx].weapon.is_some();
            if has_weapon {
                let name = gs.inventory.backpack[item_idx].name.clone();
                gs.inventory.backpack[item_idx].weapon.as_mut().unwrap().base_damage += 2;
                let px = gs.player_x;
                let py = gs.player_y;
                gs.messages.push((format!("{} enchanted! (+2 dmg)", name), Color::Magenta));
                gs.animations.push(animation::cell_flash(px, py, '+', Color::Magenta));
            } else {
                gs.messages.push(("Only weapons can be enchanted.".into(), Color::Gray));
            }
        }
        _ => {
            gs.messages.push(("This scroll can't target an item.".into(), Color::Gray));
        }
    }
}

/// Apply a scroll at a specific map position (INT≥5 targeted use).
pub(crate) fn use_scroll_at_pos(
    kind: ScrollKind,
    tx: i32,
    ty: i32,
    gs: &mut GameState,
    character: &mut Character,
) {
    let px = gs.player_x;
    let py = gs.player_y;
    match kind {
        ScrollKind::Fireball => {
            let dmg = (character.stats.intelligence as i32) * 3;
            let mut hit_count = 0u32;
            let targets: Vec<usize> = (0..gs.entities.len())
                .filter(|&i| {
                    if !gs.entities[i].alive { return false; }
                    if !matches!(gs.entities[i].kind, EntityKind::Enemy(_)) { return false; }
                    let dist = ((gs.entities[i].x - tx).abs() + (gs.entities[i].y - ty).abs()) as u32;
                    dist <= 4
                })
                .collect();
            for &i in &targets {
                let ex = gs.entities[i].x;
                let ey = gs.entities[i].y;
                if let EntityKind::Enemy(ref mut ed) = gs.entities[i].kind {
                    ed.hp -= dmg;
                    hit_count += 1;
                    gs.animations.push(animation::spell_impact(ex, ey, Color::Red));
                    gs.animations.push(animation::damage_number(ex, ey, dmg));
                    if ed.hp <= 0 {
                        gs.entities[i].alive = false;
                        gs.entities[i].blocks = false;
                        gs.animations.push(animation::death_burst(ex, ey, Color::Red, &mut gs.rng));
                        let drop = gs.gold_drop(character);
                        gs.gold += drop;
                    }
                }
            }
            let killed: Vec<crate::game::entity::Entity> = gs.entities.iter()
                .filter(|e| !e.alive && matches!(e.kind, EntityKind::Enemy(_)))
                .cloned()
                .collect();
            for dead in &killed {
                gs.check_bounty_kill(dead);
            }
            gs.animations.push(animation::screen_shake(3));
            gs.messages.push((format!("Targeted Fireball! Hit {} enemies for {} dmg!", hit_count, dmg), Color::Red));
        }
        ScrollKind::Lightning => {
            let dmg = (character.stats.intelligence as i32) * 4;
            if let Some(idx) = gs.entities.iter().position(|e| {
                e.alive && e.x == tx && e.y == ty && matches!(e.kind, EntityKind::Enemy(_))
            }) {
                let ex = gs.entities[idx].x;
                let ey = gs.entities[idx].y;
                let mut killed = false;
                if let EntityKind::Enemy(ref mut ed) = gs.entities[idx].kind {
                    ed.hp -= dmg;
                    let name = ed.name.clone();
                    gs.animations.push(animation::spell_impact(ex, ey, Color::Cyan));
                    gs.animations.push(animation::damage_number(ex, ey, dmg));
                    if ed.hp <= 0 {
                        gs.entities[idx].alive = false;
                        gs.entities[idx].blocks = false;
                        killed = true;
                        gs.animations.push(animation::death_burst(ex, ey, Color::Cyan, &mut gs.rng));
                    }
                    gs.messages.push((format!("Lightning strikes {} for {}!", name, dmg), Color::Cyan));
                }
                if killed {
                    let drop = gs.gold_drop(character);
                    gs.gold += drop;
                    let entity_clone = gs.entities[idx].clone();
                    gs.check_bounty_kill(&entity_clone);
                }
            } else {
                gs.messages.push(("No target at that position!".into(), Color::Gray));
            }
        }
        ScrollKind::Teleport => {
            if tx != px || ty != py {
                if gs.game_map.is_walkable(tx, ty)
                    && !gs.entities.iter().any(|e| e.alive && e.x == tx && e.y == ty)
                {
                    gs.animations.push(animation::zone_transition("Teleport"));
                    gs.player_x = tx;
                    gs.player_y = ty;
                    gs.messages.push((format!("Teleported to ({},{}).", tx, ty), Color::Magenta));
                } else {
                    gs.messages.push(("Can't teleport there!".into(), Color::Red));
                }
            } else {
                gs.messages.push(("Choose a destination, not your own tile!".into(), Color::Gray));
            }
        }
        _ => {
            gs.messages.push(("This scroll doesn't target a map position.".into(), Color::Gray));
        }
    }
}

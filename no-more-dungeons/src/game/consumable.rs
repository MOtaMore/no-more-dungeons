use crate::engine::Color;
use crate::game::animation;
use crate::game::chargen::data::Character;
use crate::game::entity::EntityKind;
use crate::game::i18n::{t, tf};
use crate::game::item;
use crate::game::potion::{
    Consumable, PotionKind, ScrollKind, INVISIBILITY_POTION_TURNS, STEALTH_SCROLL_TURNS,
};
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
            gs.messages.push((tf("Drank {item}. Healed {heal} HP.", &[("item", item_name), ("heal", &heal.to_string())]), Color::Green));
        }
        PotionKind::Strength => {
            character.stats.strength = character.stats.strength.saturating_add(1);
            let new_max = 15 + character.stats.strength as i32 * 3;
            let gained = new_max - gs.max_hp;
            gs.max_hp = new_max;
            gs.hp += gained;
            gs.messages.push((tf("Drank {item}. STR +1! Max HP +{gained}!", &[("item", item_name), ("gained", &gained.to_string())]), Color::Cyan));
            gs.animations.push(animation::cell_flash(px, py, '!', Color::Yellow));
        }
        PotionKind::Speed => {
            character.stats.dexterity = character.stats.dexterity.saturating_add(1);
            gs.messages.push((tf("Drank {item}. DEX +1! You feel quick!", &[("item", item_name)]), Color::Cyan));
            gs.animations.push(animation::cell_flash(px, py, '!', Color::Green));
        }
        PotionKind::Luck => {
            character.stats.luck = character.stats.luck.saturating_add(1);
            gs.messages.push((tf("Drank {item}. LCK +1! You feel lucky!", &[("item", item_name)]), Color::Cyan));
            gs.animations.push(animation::cell_flash(px, py, '!', Color::DarkYellow));
        }
        PotionKind::Poison => {
            let dmg = (gs.max_hp / 5).max(3);
            gs.hp -= dmg;
            gs.animations.push(animation::damage_number(px, py, dmg));
            gs.animations.push(animation::cell_flash(px, py, '!', Color::DarkGreen));
            gs.messages.push((tf("Drank {item}. Poison! -{dmg} HP!", &[("item", item_name), ("dmg", &dmg.to_string())]), Color::Red));
        }
        PotionKind::Weakness => {
            character.stats.strength = character.stats.strength.saturating_sub(1).max(1);
            let new_max = 15 + character.stats.strength as i32 * 3;
            let lost = gs.max_hp - new_max;
            gs.max_hp = new_max;
            gs.hp = gs.hp.min(gs.max_hp);
            gs.messages.push((tf("Drank {item}. STR -1! Max HP -{lost}!", &[("item", item_name), ("lost", &lost.to_string())]), Color::Red));
            gs.animations.push(animation::cell_flash(px, py, '!', Color::DarkRed));
        }
        PotionKind::Blindness => {
            character.stats.perception = character.stats.perception.saturating_sub(1).max(1);
            gs.messages.push((tf("Drank {item}. PER -1! Everything goes dark!", &[("item", item_name)]), Color::DarkGray));
            gs.animations.push(animation::screen_shake(2));
        }
        PotionKind::Invisibility => {
            gs.stealth_turns = gs.stealth_turns.max(INVISIBILITY_POTION_TURNS);
            gs.messages.push((tf(
                "Drank {item}. You fade from sight! Lesser Noise for {turns} turns.",
                &[("item", item_name), ("turns", &INVISIBILITY_POTION_TURNS.to_string())],
            ), Color::DarkCyan));
            gs.animations.push(animation::cell_flash(px, py, '*', Color::DarkCyan));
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
                    gs.messages.push((tf("Drank {item}. Your weapon corrodes!", &[("item", item_name)]), Color::Red));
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
                    gs.messages.push((tf("Drank {item}. Your {name} corrodes!", &[("item", item_name), ("name", &name)]), Color::Red));
                }
                None => {
                    gs.messages.push((tf("Drank {item}. A foul taste, but nothing happens.", &[("item", item_name)]), Color::DarkGray));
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
            gs.messages.push((tf("Read {item}! Fireball hits {count} enemies for {dmg} dmg!", &[("item", item_name), ("count", &hit_count.to_string()), ("dmg", &dmg.to_string())]), Color::Red));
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
                    gs.messages.push((tf("Read {item}! Lightning strikes {name} for {dmg}!", &[("item", item_name), ("name", &name), ("dmg", &dmg.to_string())]), Color::Cyan));
                }
                if killed {
                    let drop = gs.gold_drop(character);
                    gs.gold += drop;
                    let entity_clone = gs.entities[idx].clone();
                    gs.check_bounty_kill(&entity_clone);
                }
            } else {
                gs.messages.push((tf("Read {item}. Lightning crackles but finds no target.", &[("item", item_name)]), Color::Gray));
            }
        }
        ScrollKind::Teleport => {
            gs.messages.push((tf("Read {item}! You blink to a new location!", &[("item", item_name)]), Color::Magenta));
            gs.animations.push(animation::zone_transition(&t("Teleport")));
            for _ in 0..200 {
                let rx = gs.rng.range(1, gs.game_map.width as i32 - 1);
                let ry = gs.rng.range(1, gs.game_map.height as i32 - 1);
                if gs.game_map.is_walkable(rx, ry) && !gs.entities.iter().any(|e| e.alive && e.x == rx && e.y == ry) {
                    gs.player_x = rx;
                    gs.player_y = ry;
                    gs.messages.push((tf("Teleported to ({x},{y}).", &[("x", &rx.to_string()), ("y", &ry.to_string())]), Color::Magenta));
                    break;
                }
            }
        }
        ScrollKind::MagicMap => {
            gs.messages.push((tf("Read {item}! The map is revealed!", &[("item", item_name)]), Color::Cyan));
            gs.animations.push(animation::cell_flash(px, py, '?', Color::Cyan));
            gs.game_map.reveal_all();
        }
        ScrollKind::Identify => {
            gs.potion_disguise.identify_all();
            gs.messages.push((tf("Read {item}! All potions revealed!", &[("item", item_name)]), Color::Cyan));
            gs.animations.push(animation::cell_flash(px, py, '?', Color::Cyan));
        }
        ScrollKind::Stealth => {
            gs.stealth_turns = gs.stealth_turns.max(STEALTH_SCROLL_TURNS);
            gs.messages.push((tf(
                "Read {item}! Your steps go silent. Lesser Noise for {turns} turns.",
                &[("item", item_name), ("turns", &STEALTH_SCROLL_TURNS.to_string())],
            ), Color::DarkCyan));
            gs.animations.push(animation::cell_flash(px, py, '?', Color::DarkCyan));
        }
        ScrollKind::Enchant => {
            if let Some(ref mut held) = gs.inventory.main_hand {
                if let Some(ref mut ws) = held.weapon {
                    ws.base_damage += 2;
                    let name = held.name.clone();
                    gs.messages.push((tf("Read {item}! {name} glows brightly! (+2 base dmg)", &[("item", item_name), ("name", &name)]), Color::DarkYellow));
                    gs.animations.push(animation::cell_flash(px, py, '+', Color::DarkYellow));
                } else {
                    gs.messages.push((tf("Read {item}. Nothing happens (no weapon equipped).", &[("item", item_name)]), Color::Gray));
                }
            } else {
                gs.messages.push((tf("Read {item}. Nothing happens (no weapon equipped).", &[("item", item_name)]), Color::Gray));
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
        gs.messages.push((t("No item selected."), Color::Gray));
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
                    gs.messages.push((tf("Identified: {name}!", &[("name", &t(pk.name()))]), Color::Cyan));
                    gs.animations.push(animation::cell_flash(px, py, '?', Color::Cyan));
                }
                IdentData::Weapon(line) | IdentData::Armor(line) => {
                    gs.messages.push((line, Color::Cyan));
                }
                IdentData::Nothing => {
                    gs.messages.push((t("Nothing to identify here."), Color::Gray));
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
                gs.messages.push((tf("{name} enchanted! (+2 dmg)", &[("name", &name)]), Color::Magenta));
                gs.animations.push(animation::cell_flash(px, py, '+', Color::Magenta));
            } else {
                gs.messages.push((t("Only weapons can be enchanted."), Color::Gray));
            }
        }
        _ => {
            gs.messages.push((t("This scroll can't target an item."), Color::Gray));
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
            gs.messages.push((tf("Targeted Fireball! Hit {count} enemies for {dmg} dmg!", &[("count", &hit_count.to_string()), ("dmg", &dmg.to_string())]), Color::Red));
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
                    gs.messages.push((tf("Lightning strikes {name} for {dmg}!", &[("name", &name), ("dmg", &dmg.to_string())]), Color::Cyan));
                }
                if killed {
                    let drop = gs.gold_drop(character);
                    gs.gold += drop;
                    let entity_clone = gs.entities[idx].clone();
                    gs.check_bounty_kill(&entity_clone);
                }
            } else {
                gs.messages.push((t("No target at that position!"), Color::Gray));
            }
        }
        ScrollKind::Teleport => {
            if tx != px || ty != py {
                if gs.game_map.is_walkable(tx, ty)
                    && !gs.entities.iter().any(|e| e.alive && e.x == tx && e.y == ty)
                {
                    gs.animations.push(animation::zone_transition(&t("Teleport")));
                    gs.player_x = tx;
                    gs.player_y = ty;
                    gs.messages.push((tf("Teleported to ({x},{y}).", &[("x", &tx.to_string()), ("y", &ty.to_string())]), Color::Magenta));
                } else {
                    gs.messages.push((t("Can't teleport there!"), Color::Red));
                }
            } else {
                gs.messages.push((t("Choose a destination, not your own tile!"), Color::Gray));
            }
        }
        _ => {
            gs.messages.push((t("This scroll doesn't target a map position."), Color::Gray));
        }
    }
}

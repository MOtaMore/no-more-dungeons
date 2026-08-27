use crate::engine::{AudioEngine, Color};
use crate::game::animation;
use crate::game::chargen::data::{Character, Talent};
use crate::game::combat::handle_boss_death_effects;
use crate::game::entity::{EntityKind, Entity, MonsterKind, SummonData};
use crate::game::i18n::{t, tf};
use crate::game::spawn;
use crate::game::state::GameState;

/// Normal enemy-vs-player detection range (Chebyshev-ish, actually
/// Manhattan `|dx|+|dy|` as computed at each call site): beyond this,
/// non-boss enemies don't act at all this turn.
const NORMAL_AGGRO_RANGE: u32 = 8;
/// Detection range while the player has active stealth ("Lesser Noise",
/// see `GameState::stealth_turns`). Enemies effectively need to almost
/// stumble onto the player to react.
const STEALTH_AGGRO_RANGE: u32 = 2;

fn play_entity_sfx(entity: &Entity, audio: &mut Option<AudioEngine>) {
    if let EntityKind::Enemy(ref e) = entity.kind {
        if let Some(mk) = e.monster_kind {
            if let Some(a) = audio.as_mut() {
                a.play_creature_sfx(mk.sfx_id());
            }
        }
    }
}

pub(crate) fn enemy_turn(
    gs: &mut GameState,
    character: &mut Character,
    audio: &mut Option<AudioEngine>,
) {
    gs.tick_crossbow_loading();
    gs.tick_stealth();
    let total_def = gs.inventory.total_defense(character.subclass);
    let entity_count = gs.entities.len();
    let player_dex = character.stats.dexterity as i32;
    // "Lesser Noise": while stealthed, regular enemies only react within a
    // much shorter range. Bosses (`is_boss`) already ignore this range gate
    // entirely, so stealth never affects them — intentional, matches the
    // flavor of a boss always sensing the player regardless.
    let aggro_range = if gs.stealth_turns > 0 { STEALTH_AGGRO_RANGE } else { NORMAL_AGGRO_RANGE };

    tick_debris(gs, character, audio);

    for i in 0..entity_count {
        if !gs.entities[i].alive { continue; }

        if matches!(gs.entities[i].kind, EntityKind::Summon(_)) {
            tick_summon(i, gs, character, audio);
            continue;
        }

        let (mk, enemy_damage, enemy_hp, enemy_max_hp) = {
            let EntityKind::Enemy(ref edata) = gs.entities[i].kind else { continue; };
            (edata.monster_kind, edata.damage, edata.hp, edata.max_hp)
        };

        let ex = gs.entities[i].x;
        let ey = gs.entities[i].y;
        let dist = ((ex - gs.player_x).abs() + (ey - gs.player_y).abs()) as u32;

        let is_boss = mk.as_ref().is_some_and(|m| m.is_boss());
        if dist > aggro_range && !is_boss { continue; }

        if character.talent == Some(Talent::AnimalFriend) {
            if mk.as_ref().is_some_and(|m| m.is_animal()) && gs.rng.range(0, 1) == 0 {
                continue;
            }
        }

        // ── Hobgoblin King ──
        if mk == Some(MonsterKind::HobgoblinKing) {
            if let EntityKind::Enemy(ref mut ed) = gs.entities[i].kind {
                ed.ai_state += 1;
            }
            let ai_state = if let EntityKind::Enemy(ref ed) = gs.entities[i].kind { ed.ai_state } else { 0 };

            if dist <= 1 {
                apply_enemy_attack(i, gs, total_def, player_dex, character, audio);
            } else if ai_state % 3 == 0 {
                let debris_count = gs.rng.range(2, 4) as usize;
                for _ in 0..debris_count {
                    let dx = gs.rng.range(-6, 6);
                    let dy = gs.rng.range(-6, 6);
                    let tx = ex + dx;
                    let ty = ey + dy;
                    if gs.game_map.is_walkable(tx, ty) {
                        gs.debris_warnings.push((tx, ty, 2));
                        gs.animations.push(animation::cell_flash(tx, ty, '!', Color::DarkYellow));
                    }
                }
                gs.messages.push((t("The Hobgoblin King hurls debris!"), Color::Red));
            }
            continue;
        }

        // ── Cursed Necromancer ──
        if mk == Some(MonsterKind::CursedNecromancer) {
            if let EntityKind::Enemy(ref mut ed) = gs.entities[i].kind {
                ed.ai_state += 1;
            }

            if dist <= 1 {
                apply_enemy_attack(i, gs, total_def, player_dex, character, audio);
            } else if dist <= 5 && gs.game_map.is_visible(ex, ey) {
                let raw_dmg = enemy_damage as i32;
                let magic_dmg = (raw_dmg / 2).max(1);
                gs.hp -= magic_dmg;
                gs.animations.push(animation::cell_flash(gs.player_x, gs.player_y, '*', Color::Magenta));
                gs.messages.push((tf("The Cursed Necromancer casts dark magic for {dmg} damage!", &[("dmg", &magic_dmg.to_string())]), Color::Magenta));
            }

            if dist <= 3 {
                let flee_dx = (ex - gs.player_x).signum();
                let flee_dy = (ey - gs.player_y).signum();
                for (mx, my) in [(flee_dx, flee_dy), (flee_dx, 0), (0, flee_dy)] {
                    if mx == 0 && my == 0 { continue; }
                    let nx = ex + mx;
                    let ny = ey + my;
                    if gs.game_map.is_walkable(nx, ny) && !entity_blocks(gs, i, nx, ny) {
                        gs.entities[i].x = nx;
                        gs.entities[i].y = ny;
                        break;
                    }
                }
            } else if dist > 5 {
                let dx = (gs.player_x - ex).signum();
                let dy = (gs.player_y - ey).signum();
                for (mx, my) in [(dx, 0), (0, dy), (dx, dy)] {
                    if mx == 0 && my == 0 { continue; }
                    let nx = ex + mx;
                    let ny = ey + my;
                    if gs.game_map.is_walkable(nx, ny) && !(nx == gs.player_x && ny == gs.player_y)
                        && !entity_blocks(gs, i, nx, ny) {
                        gs.entities[i].x = nx;
                        gs.entities[i].y = ny;
                        break;
                    }
                }
            }
            continue;
        }

        // ── Rat King ──
        if mk == Some(MonsterKind::RatKing) {
            let ai_state = if let EntityKind::Enemy(ref ed) = gs.entities[i].kind { ed.ai_state } else { 0 };
            let hp_ratio = enemy_hp as f32 / enemy_max_hp as f32;

            if hp_ratio <= 0.66 && ai_state < 1 {
                if let EntityKind::Enemy(ref mut ed) = gs.entities[i].kind { ed.ai_state = 1; }
                let spawned = spawn::summon_near(ex, ey, MonsterKind::Rat, 5, gs.floor, &gs.game_map, &mut gs.entities, &mut gs.rng);
                if spawned > 0 {
                    gs.messages.push((tf("The Rat King summons {count} rats!", &[("count", &spawned.to_string())]), Color::Red));
                    gs.animations.push(animation::screen_shake(1));
                }
            }
            if hp_ratio <= 0.33 && ai_state < 2 {
                if let EntityKind::Enemy(ref mut ed) = gs.entities[i].kind { ed.ai_state = 2; }
                let spawned = spawn::summon_near(ex, ey, MonsterKind::Rat, 5, gs.floor, &gs.game_map, &mut gs.entities, &mut gs.rng);
                if spawned > 0 {
                    gs.messages.push((tf("The Rat King summons {count} more rats!", &[("count", &spawned.to_string())]), Color::Red));
                    gs.animations.push(animation::screen_shake(2));
                }
            }
        }

        // ── Rat Queen ──
        if mk == Some(MonsterKind::RatQueen) {
            let king_pos = (0..gs.entities.len()).find(|&j| {
                gs.entities[j].alive && matches!(gs.entities[j].kind, EntityKind::Enemy(ref e) if e.monster_kind == Some(MonsterKind::RatKing))
            }).map(|j| (gs.entities[j].x, gs.entities[j].y));

            if let Some((kx, ky)) = king_pos {
                let dist_to_king = ((ex - kx).abs() + (ey - ky).abs()) as u32;
                if dist <= 1 && dist_to_king <= 2 {
                    apply_enemy_attack(i, gs, total_def, player_dex, character, audio);
                } else if dist_to_king > 1 {
                    let dx = (kx - ex).signum();
                    let dy = (ky - ey).signum();
                    let nx = ex + dx;
                    let ny = ey + dy;
                    if gs.game_map.is_walkable(nx, ny) && !(nx == gs.player_x && ny == gs.player_y)
                        && !entity_blocks(gs, i, nx, ny) {
                        gs.entities[i].x = nx;
                        gs.entities[i].y = ny;
                    }
                }
            }
            continue;
        }

        // ── Standard enemy AI ──
        // If a summoned ally is out and closer than the player, target it
        // instead — this is the only place a Summon can take damage from a
        // regular enemy (bosses keep targeting the player exclusively, to
        // avoid touching their already-bespoke AI branches above).
        let summon_idx = find_living_summon(gs);
        let (target_x, target_y, target_is_summon) = if let Some(sidx) = summon_idx {
            let sx = gs.entities[sidx].x;
            let sy = gs.entities[sidx].y;
            let dist_to_summon = (ex - sx).abs() + (ey - sy).abs();
            let dist_to_player = (ex - gs.player_x).abs() + (ey - gs.player_y).abs();
            if dist_to_summon <= dist_to_player { (sx, sy, true) } else { (gs.player_x, gs.player_y, false) }
        } else {
            (gs.player_x, gs.player_y, false)
        };

        let dist_to_target = (ex - target_x).abs() + (ey - target_y).abs();
        if dist_to_target <= 1 {
            if target_is_summon {
                apply_enemy_attack_on_summon(i, gs, summon_idx.unwrap(), audio);
            } else {
                apply_enemy_attack(i, gs, total_def, player_dex, character, audio);
            }
            continue;
        }

        let dx = (target_x - ex).signum();
        let dy = (target_y - ey).signum();

        let moves = if gs.rng.range(0, 1) == 0 {
            [(dx, 0), (0, dy), (dx, dy)]
        } else {
            [(0, dy), (dx, 0), (dx, dy)]
        };

        let mut moved = false;
        for (mx, my) in moves {
            if mx == 0 && my == 0 { continue; }
            let nx = ex + mx;
            let ny = ey + my;
            if nx == gs.player_x && ny == gs.player_y { continue; }
            if !gs.game_map.is_walkable(nx, ny) { continue; }
            if entity_blocks(gs, i, nx, ny) { continue; }
            gs.entities[i].x = nx;
            gs.entities[i].y = ny;
            moved = true;
            break;
        }

        if !moved {
            let wdx = gs.rng.range(-1, 1);
            let wdy = gs.rng.range(-1, 1);
            let nx = ex + wdx;
            let ny = ey + wdy;
            if gs.game_map.is_walkable(nx, ny) && !(nx == gs.player_x && ny == gs.player_y)
                && !entity_blocks(gs, i, nx, ny) {
                gs.entities[i].x = nx;
                gs.entities[i].y = ny;
            }
        }
    }
}

/// Whether any *other* living, blocking entity currently occupies (nx, ny).
/// Always checks against the live entity list (not a turn-start snapshot) so
/// mid-turn summons (e.g. the Rat King's) are correctly seen as obstacles by
/// entities that haven't acted yet this turn.
pub(crate) fn entity_blocks(gs: &GameState, self_idx: usize, nx: i32, ny: i32) -> bool {
    (0..gs.entities.len()).any(|j| j != self_idx && gs.entities[j].alive && gs.entities[j].blocks && gs.entities[j].x == nx && gs.entities[j].y == ny)
}

pub(crate) fn apply_enemy_attack(
    i: usize,
    gs: &mut GameState,
    total_def: u16,
    player_dex: i32,
    character: &Character,
    audio: &mut Option<AudioEngine>,
) {
    let EntityKind::Enemy(ref edata) = gs.entities[i].kind else { return; };

    let dodge_chance = ((player_dex * 3) as u32).min(30);
    let dodge_roll = gs.rng.range(0, 99) as u32;
    if dodge_roll < dodge_chance {
        let name = t(&edata.name);
        gs.messages.push((tf("You dodge {name}'s attack!", &[("name", &name)]), Color::Cyan));
        gs.animations.push(animation::cell_flash(gs.player_x, gs.player_y, '~', Color::Cyan));
        return;
    }

    let raw_dmg = edata.damage as i32;
    let crit_chance: u32 = if edata.monster_kind.as_ref().is_some_and(|mk| mk.is_boss()) { 15 } else { 8 };
    let crit_roll = gs.rng.range(0, 99) as u32;
    let is_crit = crit_roll < crit_chance;
    let attack_dmg = if is_crit { (raw_dmg * 3 + 1) / 2 } else { raw_dmg };

    let mut dmg = (attack_dmg - total_def as i32).max(1);
    if character.talent == Some(Talent::ThickSkin) {
        dmg = (dmg - 1).max(1);
    }
    if character.talent == Some(Talent::Reckless) {
        dmg = dmg + dmg / 10;
    }
    gs.hp -= dmg;

    // Wear armor on hit.
    let equipped_slots: Vec<usize> = (0..4)
        .filter(|&s| gs.inventory.armor[s].as_ref().and_then(|i| i.armor.as_ref()).is_some())
        .collect();
    if !equipped_slots.is_empty() {
        let pick = equipped_slots[gs.rng.range(0, equipped_slots.len() as i32 - 1) as usize];
        if let Some(ref mut item) = gs.inventory.armor[pick] {
            if let Some(ref mut a) = item.armor {
                let wear = if is_crit { 2 } else { 1 };
                if a.take_wear(wear) {
                    let repairable = a.material.is_repairable();
                    let name = item.name.clone();
                    if !repairable {
                        gs.inventory.armor[pick] = None;
                        gs.messages.push((tf("{name} shattered beyond repair!", &[("name", &name)]), Color::DarkRed));
                    } else {
                        gs.messages.push((tf("{name} broke!", &[("name", &name)]), Color::DarkRed));
                    }
                }
            }
        }
    }

    // Play creature SFX.
    play_entity_sfx(&gs.entities[i], audio);

    let name = if let EntityKind::Enemy(ref e) = gs.entities[i].kind { t(&e.name) } else { String::new() };
    if is_crit {
        gs.animations.push(animation::screen_shake(2));
        gs.animations.push(animation::cell_flash(gs.player_x, gs.player_y, '!', Color::Red));
        gs.messages.push((tf("CRITICAL! {name} smashes you for {dmg} damage!", &[("name", &name), ("dmg", &dmg.to_string())]), Color::Red));
    } else {
        if dmg > raw_dmg / 2 {
            gs.animations.push(animation::screen_shake(1));
        }
        gs.animations.push(animation::cell_flash(gs.player_x, gs.player_y, 'X', Color::Red));
        gs.messages.push((tf("{name} hits you for {dmg} damage!", &[("name", &name), ("dmg", &dmg.to_string())]), Color::Red));
    }
}

/// Index of the player's living summoned ally, if any. Only one can exist at
/// a time (enforced in `execute_warlock_summon`).
fn find_living_summon(gs: &GameState) -> Option<usize> {
    gs.entities.iter().position(|e| e.alive && matches!(e.kind, EntityKind::Summon(_)))
}

/// A regular enemy attacking the player's summoned ally instead of the
/// player. Mirrors `apply_enemy_attack`'s crit/damage math but against the
/// summon's own defense, with no dodge roll (the summon has no DEX stat).
fn apply_enemy_attack_on_summon(
    i: usize,
    gs: &mut GameState,
    summon_idx: usize,
    audio: &mut Option<AudioEngine>,
) {
    let EntityKind::Enemy(ref edata) = gs.entities[i].kind else { return; };

    let raw_dmg = edata.damage as i32;
    let crit_chance: u32 = if edata.monster_kind.as_ref().is_some_and(|mk| mk.is_boss()) { 15 } else { 8 };
    let crit_roll = gs.rng.range(0, 99) as u32;
    let is_crit = crit_roll < crit_chance;
    let attack_dmg = if is_crit { (raw_dmg * 3 + 1) / 2 } else { raw_dmg };

    let summon_def = if let EntityKind::Summon(ref s) = gs.entities[summon_idx].kind { s.defense as i32 } else { 0 };
    let dmg = (attack_dmg - summon_def).max(1);

    play_entity_sfx(&gs.entities[i], audio);

    let attacker_name = if let EntityKind::Enemy(ref e) = gs.entities[i].kind { t(&e.name) } else { String::new() };
    let sx = gs.entities[summon_idx].x;
    let sy = gs.entities[summon_idx].y;
    let summon_name = t(gs.entities[summon_idx].name());
    let died = gs.entities[summon_idx].take_damage(dmg);

    gs.animations.push(animation::damage_number(sx, sy, dmg));
    if died {
        gs.animations.push(animation::cell_flash(sx, sy, 'X', Color::Red));
        gs.messages.push((tf("{attacker} destroys your {summon}!", &[("attacker", &attacker_name), ("summon", &summon_name)]), Color::Red));
    } else if is_crit {
        gs.animations.push(animation::cell_flash(sx, sy, '!', Color::Red));
        gs.messages.push((tf("CRITICAL! {attacker} smashes your {summon} for {dmg} damage!", &[("attacker", &attacker_name), ("summon", &summon_name), ("dmg", &dmg.to_string())]), Color::Red));
    } else {
        gs.animations.push(animation::cell_flash(sx, sy, 'X', Color::Red));
        gs.messages.push((tf("{attacker} hits your {summon} for {dmg} damage!", &[("attacker", &attacker_name), ("summon", &summon_name), ("dmg", &dmg.to_string())]), Color::Red));
    }
}

/// Move one entity a single step toward (tx, ty), respecting walls and other
/// blocking entities. Used by the summon's follow/chase behavior.
fn step_toward(i: usize, gs: &mut GameState, tx: i32, ty: i32) {
    let ex = gs.entities[i].x;
    let ey = gs.entities[i].y;
    let dx = (tx - ex).signum();
    let dy = (ty - ey).signum();
    for (mx, my) in [(dx, dy), (dx, 0), (0, dy)] {
        if mx == 0 && my == 0 { continue; }
        let nx = ex + mx;
        let ny = ey + my;
        if !gs.game_map.is_walkable(nx, ny) { continue; }
        if nx == gs.player_x && ny == gs.player_y { continue; }
        if entity_blocks(gs, i, nx, ny) { continue; }
        gs.entities[i].x = nx;
        gs.entities[i].y = ny;
        break;
    }
}

/// The Warlock's summoned Imp attacking an enemy. On a kill, the player still
/// gets the usual gold/XP/bounty credit (it's fighting *for* them), and the
/// Imp itself gains toward its next level (see `SummonData::level_for_kills`).
fn apply_summon_attack(
    summon_idx: usize,
    target_idx: usize,
    gs: &mut GameState,
    character: &mut Character,
    audio: &mut Option<AudioEngine>,
) {
    let (summon_dmg, summon_name) = if let EntityKind::Summon(ref s) = gs.entities[summon_idx].kind {
        (s.damage as i32, t(&s.name))
    } else { return; };
    let enemy_def = if let EntityKind::Enemy(ref e) = gs.entities[target_idx].kind { e.defense as i32 } else { return; };
    let dmg = (summon_dmg - enemy_def).max(1);

    let tx = gs.entities[target_idx].x;
    let ty = gs.entities[target_idx].y;
    play_entity_sfx(&gs.entities[target_idx], audio);
    gs.animations.push(animation::damage_number(tx, ty, dmg));

    let died = gs.entities[target_idx].take_damage(dmg);
    let killed_mk = if died {
        if let EntityKind::Enemy(ref e) = gs.entities[target_idx].kind { e.monster_kind } else { None }
    } else { None };

    if died {
        let target_name = t(gs.entities[target_idx].name());
        let drop = gs.handle_enemy_kill(target_idx, character);
        gs.messages.push((tf("Your {summon} finishes off {target}! (+{gold}g)", &[("summon", &summon_name), ("target", &target_name), ("gold", &drop.to_string())]), Color::Green));
        handle_boss_death_effects(gs, killed_mk, tx, ty);

        if let EntityKind::Summon(ref mut s) = gs.entities[summon_idx].kind {
            let old_level = SummonData::level_for_kills(s.kills);
            s.kills += 1;
            let new_level = SummonData::level_for_kills(s.kills);
            let (new_max_hp, new_dmg, new_def) = SummonData::stats_for_level(new_level);
            let hp_gain = (new_max_hp - s.max_hp).max(0);
            s.max_hp = new_max_hp;
            s.hp = (s.hp + hp_gain).min(s.max_hp);
            s.damage = new_dmg;
            s.defense = new_def;
            if new_level.floor() > old_level.floor() {
                gs.messages.push((tf("Your {summon} grows stronger! (Level {level})", &[("summon", &t(&s.name)), ("level", &(new_level.floor() as u8).to_string())]), Color::Magenta));
            }
        }
    } else {
        let (hp, max_hp, name) = if let EntityKind::Enemy(ref e) = gs.entities[target_idx].kind {
            (e.hp, e.max_hp, t(&e.name))
        } else { (0, 0, String::new()) };
        gs.messages.push((tf("Your {summon} hits {target} for {dmg} dmg! ({hp}/{max_hp})", &[("summon", &summon_name), ("target", &name), ("dmg", &dmg.to_string()), ("hp", &hp.to_string()), ("max_hp", &max_hp.to_string())]), Color::Green));
    }
}

/// The summoned Imp's own turn: count down its lifespan, then either fight
/// the nearest enemy within range or, if none is close, follow the player.
fn tick_summon(
    i: usize,
    gs: &mut GameState,
    character: &mut Character,
    audio: &mut Option<AudioEngine>,
) {
    let expired = if let EntityKind::Summon(ref mut s) = gs.entities[i].kind {
        if s.turns_left > 0 { s.turns_left -= 1; }
        s.turns_left == 0
    } else {
        false
    };
    if expired {
        let name = t(gs.entities[i].name());
        gs.entities[i].alive = false;
        gs.entities[i].blocks = false;
        gs.messages.push((tf("Your {summon} fades away.", &[("summon", &name)]), Color::DarkGray));
        return;
    }

    let sx = gs.entities[i].x;
    let sy = gs.entities[i].y;

    let mut nearest: Option<(usize, i32)> = None;
    for (j, e) in gs.entities.iter().enumerate() {
        if !e.alive || !matches!(e.kind, EntityKind::Enemy(_)) { continue; }
        let d = (e.x - sx).abs() + (e.y - sy).abs();
        if d > 12 { continue; }
        if nearest.is_none_or(|(_, bd)| d < bd) {
            nearest = Some((j, d));
        }
    }

    if let Some((eidx, d)) = nearest {
        if d <= 1 {
            apply_summon_attack(i, eidx, gs, character, audio);
        } else {
            let ex = gs.entities[eidx].x;
            let ey = gs.entities[eidx].y;
            step_toward(i, gs, ex, ey);
        }
        return;
    }

    // No enemy nearby: stay close to the player.
    let dist_to_player = (sx - gs.player_x).abs() + (sy - gs.player_y).abs();
    if dist_to_player > 1 {
        step_toward(i, gs, gs.player_x, gs.player_y);
    }
}

pub(crate) fn tick_debris(
    gs: &mut GameState,
    character: &mut Character,
    audio: &mut Option<AudioEngine>,
) {
    // First pass: age every warning and note which ones detonate this tick.
    // Kept separate from the damage-resolution pass below because that pass
    // needs whole-`gs` methods (`handle_enemy_kill`, `handle_boss_death_effects`),
    // which can't run while `gs.debris_warnings` is still mutably borrowed by
    // this loop.
    let mut expired = Vec::new();
    let mut detonating: Vec<(i32, i32)> = Vec::new();
    for (idx, &mut (x, y, ref mut turns)) in gs.debris_warnings.iter_mut().enumerate() {
        *turns -= 1;
        if *turns == 0 {
            expired.push(idx);
            detonating.push((x, y));
        }
    }

    // Second pass: resolve damage now that debris_warnings isn't borrowed.
    for (x, y) in detonating {
        gs.animations.push(animation::cell_flash(x, y, '#', Color::DarkRed));
        if x == gs.player_x && y == gs.player_y {
            let dmg = gs.rng.range(5, 12);
            gs.hp -= dmg;
            gs.animations.push(animation::screen_shake(2));
            gs.messages.push((tf("Debris crashes on you for {dmg} damage!", &[("dmg", &dmg.to_string())]), Color::Red));
        }
        // Same treatment as the player: flat damage, no defense mitigation.
        let hit_enemy = gs.entities.iter().position(|e| {
            e.alive && e.x == x && e.y == y && matches!(
                e.kind,
                EntityKind::Enemy(ref ed) if ed.monster_kind != Some(MonsterKind::HobgoblinKing)
            )
        });
        if let Some(eidx) = hit_enemy {
            let dmg = gs.rng.range(5, 12);
            play_entity_sfx(&gs.entities[eidx], audio);
            gs.animations.push(animation::damage_number(x, y, dmg));
            let died = gs.entities[eidx].take_damage(dmg);
            let killed_mk = if died {
                if let EntityKind::Enemy(ref e) = gs.entities[eidx].kind { e.monster_kind } else { None }
            } else { None };
            if died {
                let drop = gs.handle_enemy_kill(eidx, character);
                gs.messages.push((tf("Debris crushes {target}! (+{gold}g)", &[("target", &t(gs.entities[eidx].name())), ("gold", &drop.to_string())]), Color::Red));
                handle_boss_death_effects(gs, killed_mk, x, y);
            } else if let EntityKind::Enemy(ref e) = gs.entities[eidx].kind {
                gs.messages.push((tf("Debris hits {target} for {dmg} dmg! ({hp}/{max_hp})", &[("target", &t(&e.name)), ("dmg", &dmg.to_string()), ("hp", &e.hp.to_string()), ("max_hp", &e.max_hp.to_string())]), Color::DarkYellow));
            }
        }
    }
    for idx in expired.into_iter().rev() {
        gs.debris_warnings.swap_remove(idx);
    }
}

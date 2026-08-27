use crate::engine::{AudioEngine, Color};
use crate::game::animation;
use crate::game::map::tile::Tile;
use crate::game::chargen::data::{Character, Subclass, Talent};
use crate::game::entity::{EntityKind, Entity, MonsterKind};
use crate::game::item::{WeaponKind, WeaponType};
use crate::game::discord::GameDiscord;
use crate::game::spawn;
use crate::game::state::{GameMode, GameState};
use crate::game::targeting::{hit_chance, projectile_path};
use crate::game::ai::enemy_turn;
use crate::game::i18n::{t, tf};

fn play_entity_sfx(entity: &Entity, audio: &mut Option<AudioEngine>) {
    if let EntityKind::Enemy(ref e) = entity.kind {
        if let Some(mk) = e.monster_kind {
            if let Some(a) = audio.as_mut() {
                a.play_creature_sfx(mk.sfx_id());
            }
        }
    }
}

/// Execute a melee attack against a specific entity index.
pub(crate) fn execute_melee_attack(
    gs: &mut GameState,
    character: &mut Character,
    eidx: usize,
    audio: &mut Option<AudioEngine>,
) {
    // Check if weapon is broken before attacking.
    if let Some(w) = gs.inventory.equipped_weapon() {
        if w.is_broken() {
            gs.messages.push((t("Your weapon is broken! Visit a Blacksmith to repair it."), Color::Red));
            return;
        }
    }

    let (pre_def_dmg, is_crit) = gs.calc_melee_damage(character);

    let EntityKind::Enemy(ref edata) = gs.entities[eidx].kind else { return };
    let enemy_def = edata.defense as i32;
    let dmg = (pre_def_dmg - enemy_def).max(1);
    let ex = gs.entities[eidx].x;
    let ey = gs.entities[eidx].y;

    gs.animations.push(animation::melee_slash(ex, ey));
    gs.animations.push(animation::damage_number(ex, ey, dmg));

    // Play creature SFX.
    play_entity_sfx(&gs.entities[eidx], audio);

    let died = gs.entities[eidx].take_damage(dmg);
    let killed_mk = if died {
        if let EntityKind::Enemy(ref e) = gs.entities[eidx].kind { e.monster_kind } else { None }
    } else { None };

    if died {
        let drop = gs.handle_enemy_kill(eidx, character);
        let target_name = t(gs.entities[eidx].name());
        if is_crit {
            gs.messages.push((tf("CRITICAL! {target} is destroyed! (+{gold}g)", &[("target", &target_name), ("gold", &drop.to_string())]), Color::Magenta));
        } else {
            gs.messages.push((tf("{target} is defeated! (+{gold}g)", &[("target", &target_name), ("gold", &drop.to_string())]), Color::Red));
        }
        handle_boss_death_effects(gs, killed_mk, ex, ey);
    } else if let EntityKind::Enemy(ref e) = gs.entities[eidx].kind {
        if e.hp == e.max_hp && e.boss_lives > 0 {
            gs.animations.push(animation::screen_shake(2));
            let name = t(&e.name);
            gs.messages.push((tf("{target} revives! ({lives} lives left)", &[("target", &name), ("lives", &e.boss_lives.to_string())]), Color::Magenta));
        } else {
            gs.animations.push(animation::hit_spark(ex, ey, Color::DarkYellow, &mut gs.rng));
            let name = t(&e.name);
            if is_crit {
                gs.animations.push(animation::screen_shake(1));
                gs.messages.push((tf("CRITICAL hit on {target} for {dmg} damage! (HP: {hp}/{maxhp})",
                    &[("target", &name), ("dmg", &dmg.to_string()), ("hp", &e.hp.to_string()), ("maxhp", &e.max_hp.to_string())]), Color::Magenta));
            } else {
                gs.messages.push((tf("You hit {target} for {dmg} damage! (HP: {hp}/{maxhp})",
                    &[("target", &name), ("dmg", &dmg.to_string()), ("hp", &e.hp.to_string()), ("maxhp", &e.max_hp.to_string())]), Color::Yellow));
            }
        }
    }

    // Sadist talent healing on crit.
    if is_crit && character.talent == Some(Talent::Sadist) && gs.rng.range(0, 99) < 30 {
        let heal = (gs.max_hp / 20).max(1);
        gs.hp = (gs.hp + heal).min(gs.max_hp);
        gs.animations.push(animation::heal_number(gs.player_x, gs.player_y, heal));
        gs.messages.push((tf("Sadistic glee! +{heal} HP!", &[("heal", &heal.to_string())]), Color::DarkGreen));
    }

    // Wear weapon on attack.
    let wear = if is_crit { 2 } else { 1 };
    gs.apply_weapon_wear(wear);
}

/// Execute melee attack from the grid cursor (F with a melee weapon).
pub(crate) fn execute_melee_grid_attack(
    gs: &mut GameState,
    character: &mut Character,
    audio: &mut Option<AudioEngine>,
) {
    let mcx = gs.melee_cursor_x;
    let mcy = gs.melee_cursor_y;

    // Find enemy at cursor.
    let target = gs.entities.iter().position(|e| {
        e.alive && e.x == mcx && e.y == mcy && matches!(e.kind, EntityKind::Enemy(_))
    });

    if let Some(eidx) = target {
        execute_melee_attack(gs, character, eidx, audio);
    } else {
        gs.animations.push(animation::melee_slash(mcx, mcy));
        gs.messages.push((t("Swing misses!"), Color::Gray));
    }
    gs.turn += 1;
}

/// Handle boss-specific death effects (flee minions, clear debris, place stairs).
pub(crate) fn handle_boss_death_effects(gs: &mut GameState, killed_mk: Option<MonsterKind>, boss_x: i32, boss_y: i32) {
    let Some(mk) = killed_mk else { return };

    if mk == MonsterKind::RatKing {
        for e in gs.entities.iter_mut() {
            if e.alive {
                if let EntityKind::Enemy(ref ed) = e.kind {
                    if ed.monster_kind == Some(MonsterKind::RatQueen) {
                        e.alive = false;
                        e.blocks = false;
                    }
                }
            }
        }
        gs.messages.push((t("The Rat Queens scatter and flee!"), Color::DarkYellow));
    }
    if mk == MonsterKind::HobgoblinKing {
        gs.debris_warnings.clear();
    }

    // For all bosses: place a staircase at the boss's position.
    if mk.is_boss() {
        gs.game_map.set(boss_x as u32, boss_y as u32, Tile::stairs_down());
        gs.glyphs = gs.game_map.to_glyphs();
        gs.animations.push(animation::screen_shake(4));
        gs.animations.push(animation::cell_flash(boss_x, boss_y, '>', Color::White));
        gs.messages.push((t("A passage opens into the depths... (press '>' to descend)"), Color::Cyan));
    }
}

pub(crate) fn cycle_target(gs: &mut GameState) {
    let enemies: Vec<usize> = gs.entities.iter().enumerate()
        .filter(|(_, e)| e.alive && matches!(e.kind, EntityKind::Enemy(_)) && gs.game_map.is_visible(e.x, e.y))
        .map(|(i, _)| i)
        .collect();

    if enemies.is_empty() { return; }

    let current = gs.targeting.target_entity.and_then(|cur| enemies.iter().position(|&e| e == cur));
    let next_idx = match current {
        Some(i) => (i + 1) % enemies.len(),
        None => 0,
    };
    let eidx = enemies[next_idx];
    gs.targeting.cursor_x = gs.entities[eidx].x;
    gs.targeting.cursor_y = gs.entities[eidx].y;
    gs.targeting.target_entity = Some(eidx);
}


pub(crate) fn fire_projectile(gs: &mut GameState, character: &Character) {
    // Whatever happens from here resolves the owed second shot, if any.
    gs.ranger_second_shot_pending = false;

    let Some(w) = gs.inventory.equipped_weapon() else { return };

    // Check if weapon is broken (before any weapon-specific behavior, so a
    // broken Staff can't still be used to self-heal for free).
    if w.is_broken() {
        gs.messages.push((t("Your weapon is broken! Visit a Blacksmith to repair it."), Color::Red));
        gs.targeting.deactivate();
        gs.mode = GameMode::Normal;
        return;
    }

    // Cleric staff self-heal: aim at own tile to heal. Exclusive to the
    // Cleric subclass — anyone else holding a Staff can still fight with it,
    // but doesn't know how to channel its healing magic.
    if w.weapon_type == WeaponType::Staff
        && gs.targeting.cursor_x == gs.player_x
        && gs.targeting.cursor_y == gs.player_y
    {
        if character.subclass != Some(Subclass::Cleric) {
            gs.messages.push((t("Only a Cleric can channel the Staff's healing magic!"), Color::Red));
            gs.targeting.deactivate();
            gs.mode = GameMode::Normal;
            return;
        }

        let min_heal = (gs.max_hp / 50).max(1);
        let max_heal = (gs.max_hp * 15 / 100).max(min_heal + 1);
        let heal = gs.rng.range(min_heal, max_heal) as i32;
        gs.hp = (gs.hp + heal).min(gs.max_hp);
        gs.animations.push(animation::heal_number(gs.player_x, gs.player_y, heal));
        gs.messages.push((tf("The Staff channels divine energy! +{heal} HP!", &[("heal", &heal.to_string())]), Color::DarkGreen));
        gs.targeting.deactivate();
        gs.mode = GameMode::Normal;
        gs.apply_weapon_wear(1);
        gs.turn += 1;
        return;
    }

    let dist = ((gs.targeting.cursor_x - gs.player_x) as f32)
        .hypot((gs.targeting.cursor_y - gs.player_y) as f32);
    let stat_val = character.stats.get(w.scaling_stat);
    let chance = hit_chance(dist, w, stat_val);
    let hit = (gs.rng.range(0, 99) as u32) < chance as u32;

    // Determine shot multiplier for special ranged modes.
    // Each bonus only activates for the weapon's specialist subclass.
    let weapon_type = w.weapon_type;
    let is_hunter_dual = gs.hunter_dual_mode
        && matches!(weapon_type, WeaponType::StealthBow | WeaponType::Bow | WeaponType::HuntingBow)
        && character.subclass == Some(Subclass::Hunter);
    // Ranger double shot: two separate normal shots in one player turn, not a
    // damage multiplier — armed by Q, consumed the moment the first shot
    // fires. `resolve_projectile_turn` reopens targeting for the second shot
    // once the first one finishes resolving instead of ending the turn.
    let is_ranger_double = gs.ranger_double_shot
        && matches!(weapon_type, WeaponType::RoyalBow | WeaponType::Longbow | WeaponType::HeavyBow)
        && character.subclass == Some(Subclass::Ranger);
    if is_ranger_double {
        gs.ranger_double_shot = false;
        gs.ranger_shots_left = 1;
    }
    let crossbow_arrows = if matches!(weapon_type,
        WeaponType::LightCrossbow | WeaponType::Crossbow | WeaponType::MechCrossbow)
        && gs.crossbow_arrows_loaded > 0
        && character.subclass == Some(Subclass::RoyalCrossbowman)
        { gs.crossbow_arrows_loaded } else { 0 };
    let wand_charges = if matches!(weapon_type, WeaponType::Wand)
        && gs.wand_charge > 0
        && character.subclass == Some(Subclass::Sorcerer)
        { gs.wand_charge + 1 } else { 0 };

    gs.projectile.path = projectile_path(
        gs.player_x, gs.player_y,
        gs.targeting.cursor_x, gs.targeting.cursor_y,
    );
    gs.projectile.step = 0;
    gs.projectile.ch = w.projectile_char;
    gs.projectile.color = w.projectile_color;
    gs.projectile.is_ranged = w.kind == WeaponKind::Ranged;
    gs.projectile.animating = true;

    if hit {
        // Only living enemies are valid targets — this also keeps the
        // player from ever hitting their own summoned ally with stray fire.
        gs.projectile.target = gs.entities.iter().position(|e| {
            e.alive && e.x == gs.targeting.cursor_x && e.y == gs.targeting.cursor_y
                && matches!(e.kind, EntityKind::Enemy(_))
        });
        let mut dmg = w.effective_damage(stat_val, character.subclass);
        if character.talent == Some(Talent::Reckless) {
            dmg = dmg + dmg / 5;
        }
        // Apply multipliers for special modes.
        if is_hunter_dual { dmg *= 2; }
        if crossbow_arrows > 0 { dmg *= crossbow_arrows as i32; }
        if wand_charges > 0 { dmg *= wand_charges as i32; }
        gs.projectile.damage = dmg;
        let label = if is_hunter_dual { t("Dual shot fired!") }
            else if crossbow_arrows > 0 { t("Multi-bolt fired!") }
            else if wand_charges > 0 { t("Overcharged blast!") }
            else { t("Fired!") };
        gs.messages.push((label, Color::Green));
    } else {
        gs.projectile.target = None;
        gs.projectile.damage = 0;
        gs.messages.push((t("Missed!"), Color::Red));
    }

    // Durability wear: special modes cost more.
    let wear = if is_hunter_dual { 4 }
        else if crossbow_arrows > 0 { crossbow_arrows as u16 }
        else if wand_charges > 0 { wand_charges as u16 }
        else { 1 };
    gs.apply_weapon_wear(wear);

    // Reset special mode flags.
    if is_hunter_dual { gs.hunter_dual_mode = false; }
    if crossbow_arrows > 0 { gs.crossbow_arrows_loaded = 0; }
    if wand_charges > 0 { gs.wand_charge = 0; }

    gs.targeting.deactivate();
    gs.mode = GameMode::Normal;
}

/// Called whenever a projectile's flight fully resolves (wall hit, arrow
/// interception, or reaching the end of its path). Normally this is where the
/// player's turn ends and the enemy turn fires. If a Ranger's Double Shot has
/// a second shot pending, this instead reopens targeting (keeping the cursor
/// where the first shot left it, so re-firing at the same spot needs no
/// re-aiming) without ending the turn.
fn resolve_projectile_turn(
    gs: &mut GameState,
    character: &mut Character,
    discord: &mut GameDiscord,
    audio: &mut Option<AudioEngine>,
) {
    if gs.ranger_shots_left > 0 {
        gs.ranger_shots_left -= 1;
        gs.ranger_second_shot_pending = true;
        gs.targeting.active = true;
        gs.targeting.target_entity = None;
        gs.mode = GameMode::Targeting;
        gs.messages.push((t("Second shot! Aim and fire again."), Color::Yellow));
        return;
    }
    gs.turn += 1;
    enemy_turn(gs, character, audio);
    if gs.hp <= 0 {
        gs.player_died();
        discord.set_game_over(gs.floor as i32);
    }
}

pub(crate) fn tick_projectile(
    gs: &mut GameState,
    character: &mut Character,
    discord: &mut GameDiscord,
    audio: &mut Option<AudioEngine>,
) {
    // Check the tile at the *current* step (including step 0, the tile right
    // next to the shooter) before advancing — advancing first would skip
    // collision/interception checks on that first tile every single shot.

    // Wall collision.
    if gs.projectile.step < gs.projectile.path.len() {
        let (wx, wy) = gs.projectile.path[gs.projectile.step];
        if !gs.game_map.is_transparent(wx, wy) {
            gs.projectile.reset();
            gs.messages.push((t("The projectile hits a wall!"), Color::DarkGray));
            resolve_projectile_turn(gs, character, discord, audio);
            return;
        }
    }

    // Arrow interception for ranged projectiles.
    if gs.projectile.is_ranged && gs.projectile.step < gs.projectile.path.len() {
        let (px, py) = gs.projectile.path[gs.projectile.step];
        if let Some(intercepted) = gs.entities.iter().position(|e| {
            e.alive && e.x == px && e.y == py && matches!(e.kind, EntityKind::Enemy(_))
                && Some(gs.entities.iter().position(|ee| std::ptr::eq(ee, e)).unwrap_or(usize::MAX)) != gs.projectile.target
        }) {
            let roll = gs.rng.range(0, 99) as u32;
            if roll < 40 {
                if gs.projectile.damage > 0 {
                    play_entity_sfx(&gs.entities[intercepted], audio);
                    let died = gs.entities[intercepted].take_damage(gs.projectile.damage);
                    let killed_mk = if died {
                        if let EntityKind::Enemy(ref e) = gs.entities[intercepted].kind { e.monster_kind } else { None }
                    } else { None };
                    if died {
                        let drop = gs.handle_enemy_kill(intercepted, character);
                        let target_name = t(gs.entities[intercepted].name());
                        gs.messages.push((
                            tf("Arrow intercepted! {target} is destroyed! (+{gold}g)",
                                &[("target", &target_name), ("gold", &drop.to_string())]),
                            Color::Red,
                        ));
                        handle_boss_death_effects(gs, killed_mk, px, py);
                    } else if let EntityKind::Enemy(ref e) = gs.entities[intercepted].kind {
                        let target_name = t(gs.entities[intercepted].name());
                        gs.messages.push((
                            tf("Arrow intercepted by {target}! ({dmg} dmg, HP: {hp}/{maxhp})",
                                &[("target", &target_name), ("dmg", &gs.projectile.damage.to_string()), ("hp", &e.hp.to_string()), ("maxhp", &e.max_hp.to_string())]),
                            Color::Yellow,
                        ));
                    }
                } else {
                    let target_name = t(gs.entities[intercepted].name());
                    gs.messages.push((
                        tf("Arrow deflected by {target}!", &[("target", &target_name)]),
                        Color::DarkGray,
                    ));
                }
                gs.projectile.reset();
                resolve_projectile_turn(gs, character, discord, audio);
                return;
            }
        }
    }

    gs.projectile.step += 1;

    if gs.projectile.step >= gs.projectile.path.len() {
        gs.projectile.animating = false;
        if let Some(eidx) = gs.projectile.target {
            if eidx < gs.entities.len() && gs.entities[eidx].alive {
                let ex = gs.entities[eidx].x;
                let ey = gs.entities[eidx].y;
                gs.animations.push(animation::damage_number(ex, ey, gs.projectile.damage));
                play_entity_sfx(&gs.entities[eidx], audio);
                let died = gs.entities[eidx].take_damage(gs.projectile.damage);
                let killed_mk = if died {
                    if let EntityKind::Enemy(ref e) = gs.entities[eidx].kind { e.monster_kind } else { None }
                } else { None };
                if died {
                    let drop = gs.handle_enemy_kill(eidx, character);
                    let target_name = t(gs.entities[eidx].name());
                    gs.messages.push((
                        tf("{target} is destroyed! (+{gold}g)", &[("target", &target_name), ("gold", &drop.to_string())]),
                        Color::Red,
                    ));
                    handle_boss_death_effects(gs, killed_mk, ex, ey);
                } else if let EntityKind::Enemy(ref e) = gs.entities[eidx].kind {
                    gs.animations.push(animation::hit_spark(ex, ey, Color::Yellow, &mut gs.rng));
                    let target_name = t(gs.entities[eidx].name());
                    gs.messages.push((
                        tf("{target} takes {dmg} damage! (HP: {hp}/{maxhp})",
                            &[("target", &target_name), ("dmg", &gs.projectile.damage.to_string()), ("hp", &e.hp.to_string()), ("maxhp", &e.max_hp.to_string())]),
                        Color::Yellow,
                    ));
                }
            }
        }
        gs.projectile.target = None;
        resolve_projectile_turn(gs, character, discord, audio);
    }
}

// ══════════════════════════════════════════════════════
//  Special attacks (Q key)
// ══════════════════════════════════════════════════════

/// Knight line attack — hits up to 2 tiles in a chosen direction.
/// Direction is read from the SpecialMeleeGrid cursor.
pub(crate) fn execute_knight_line(
    gs: &mut GameState,
    character: &mut Character,
    audio: &mut Option<AudioEngine>,
) {
    let dx = (gs.melee_cursor_x - gs.player_x).signum();
    let dy = (gs.melee_cursor_y - gs.player_y).signum();

    if dx == 0 && dy == 0 {
        gs.messages.push((t("Choose a direction first!"), Color::Gray));
        return;
    }

    let mut hit_any = false;
    for step in 1i32..=2 {
        let tx = gs.player_x + dx * step;
        let ty = gs.player_y + dy * step;
        if let Some(eidx) = gs.entities.iter().position(|e| {
            e.alive && e.x == tx && e.y == ty && matches!(e.kind, EntityKind::Enemy(_))
        }) {
            execute_melee_attack(gs, character, eidx, audio);
            hit_any = true;
        } else {
            gs.animations.push(animation::melee_slash(tx, ty));
        }
    }
    if !hit_any {
        gs.messages.push((t("Line strike cuts through empty air!"), Color::Gray));
    }
    gs.turn += 1;
}

/// Barbarian sweep — hits all 8 neighbours at 80% damage, 2× durability wear total.
pub(crate) fn execute_barbarian_sweep(
    gs: &mut GameState,
    character: &mut Character,
    audio: &mut Option<AudioEngine>,
) {
    // Check if weapon is broken before attacking (same gate execute_melee_attack
    // applies to every other melee hit, including the other class specials).
    if let Some(w) = gs.inventory.equipped_weapon() {
        if w.is_broken() {
            gs.messages.push((t("Your weapon is broken! Visit a Blacksmith to repair it."), Color::Red));
            return;
        }
    }

    let (pre_def_dmg, _is_crit) = gs.calc_melee_damage(character);
    let sweep_base = (pre_def_dmg as f32 * 0.8).round() as i32;

    let dirs: [(i32, i32); 8] = [
        (-1,-1),(0,-1),(1,-1),
        (-1, 0),       (1, 0),
        (-1, 1),(0, 1),(1, 1),
    ];
    let mut hit_any = false;
    for (dx, dy) in dirs {
        let tx = gs.player_x + dx;
        let ty = gs.player_y + dy;
        gs.animations.push(animation::melee_slash(tx, ty));
        if let Some(eidx) = gs.entities.iter().position(|e| {
            e.alive && e.x == tx && e.y == ty && matches!(e.kind, EntityKind::Enemy(_))
        }) {
            let enemy_def = if let EntityKind::Enemy(ref ed) = gs.entities[eidx].kind {
                ed.defense as i32
            } else { 0 };
            let dmg = (sweep_base - enemy_def).max(1);
            let ex = gs.entities[eidx].x;
            let ey = gs.entities[eidx].y;
            gs.animations.push(animation::damage_number(ex, ey, dmg));
            play_entity_sfx(&gs.entities[eidx], audio);
            let died = gs.entities[eidx].take_damage(dmg);
            let killed_mk = if died {
                if let EntityKind::Enemy(ref e) = gs.entities[eidx].kind { e.monster_kind } else { None }
            } else { None };
            if died {
                let drop = gs.handle_enemy_kill(eidx, character);
                let target_name = t(gs.entities[eidx].name());
                gs.messages.push((tf("{target} swept away! (+{gold}g)", &[("target", &target_name), ("gold", &drop.to_string())]), Color::Red));
                handle_boss_death_effects(gs, killed_mk, ex, ey);
            } else if let EntityKind::Enemy(ref e) = gs.entities[eidx].kind {
                gs.animations.push(animation::hit_spark(ex, ey, Color::DarkYellow, &mut gs.rng));
                let target_name = t(&e.name);
                gs.messages.push((tf("Sweep: {target} takes {dmg} dmg! ({hp}/{maxhp})",
                    &[("target", &target_name), ("dmg", &dmg.to_string()), ("hp", &e.hp.to_string()), ("maxhp", &e.max_hp.to_string())]), Color::Yellow));
            }
            hit_any = true;
        }
    }
    if !hit_any {
        gs.messages.push((t("Sweep hits nothing!"), Color::Gray));
    }
    gs.apply_weapon_wear(2);
    gs.turn += 1;
}

/// Assassin triple-hit — 1 guaranteed + 2 chance hits on the same target.
pub(crate) fn execute_assassin_triple(
    gs: &mut GameState,
    character: &mut Character,
    eidx: usize,
    audio: &mut Option<AudioEngine>,
) {
    execute_melee_attack(gs, character, eidx, audio);         // Hit 1: guaranteed

    if gs.entities.get(eidx).map(|e| e.alive).unwrap_or(false) {
        if gs.rng.range(0, 99) < 60 {                         // Hit 2: 60% chance
            execute_melee_attack(gs, character, eidx, audio);
        } else {
            gs.messages.push((t("Second strike misses!"), Color::Gray));
        }
    }

    if gs.entities.get(eidx).map(|e| e.alive).unwrap_or(false) {
        if gs.rng.range(0, 99) < 40 {                         // Hit 3: 40% chance
            execute_melee_attack(gs, character, eidx, audio);
        } else {
            gs.messages.push((t("Third strike misses!"), Color::Gray));
        }
    }
    gs.turn += 1;
}

/// Warlock summon — conjures a fighting Imp ally if none is currently active.
/// The Imp fights nearby enemies on its own each enemy turn (see
/// `ai::tick_summon`), grows stronger the more kills it lands (capped at
/// level 4), and fades away after its lifespan runs out or its HP hits 0.
pub(crate) fn execute_warlock_summon(gs: &mut GameState) {
    if let Some(w) = gs.inventory.equipped_weapon() {
        if w.is_broken() {
            gs.messages.push((t("Your weapon is broken! Visit a Blacksmith to repair it."), Color::Red));
            return;
        }
    }

    if gs.entities.iter().any(|e| e.alive && matches!(e.kind, EntityKind::Summon(_))) {
        gs.messages.push((t("You already have a summoned ally!"), Color::DarkYellow));
        return;
    }

    if spawn::summon_ally_near(gs.player_x, gs.player_y, &gs.game_map, &mut gs.entities, &mut gs.rng) {
        gs.animations.push(animation::cell_flash(gs.player_x, gs.player_y, '*', Color::Magenta));
        gs.messages.push((t("You summon a loyal Imp to fight by your side!"), Color::Magenta));
        gs.turn += 1;
    } else {
        gs.messages.push((t("There's no room to summon anything here!"), Color::Gray));
    }
}


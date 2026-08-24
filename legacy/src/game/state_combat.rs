use crate::game::constants::*;
use crate::game::entity::ai;
use crate::game::entity::body;
use crate::game::entity::chargen::{Perk, Skill};
use crate::game::entity::entity::{self, DungeonZone, Entity, EntityKind, MonsterKind};
use crate::game::infra::i18n::{self, fmt1, fmt2, fmt3};
use crate::game::item::item::{self, ItemKind};
use crate::game::audio::sfx::Sfx;
use crate::game::world::map::Tile;

use super::state::{GameState, PlayerAction, ViewMode};

impl GameState {
    // ── Procesamiento de acciones ──

    pub fn process_action(&mut self, action: PlayerAction) -> bool {
        if self.game_over { return false; }

        // Acciones sin coste de turno.
        match &action {
            PlayerAction::ToggleInventory => {
                self.view_mode = match self.view_mode {
                    ViewMode::Game => ViewMode::Inventory,
                    ViewMode::Inventory => ViewMode::Game,
                    other => other,
                };
                return false;
            }
            PlayerAction::EquipItem(idx) => { self.equip_item(*idx); return false; }
            PlayerAction::UnequipSlot(slot_idx) => { self.unequip_slot(*slot_idx); return false; }
            PlayerAction::UseItem(idx) => {
                return self.use_item(*idx);
            }
            PlayerAction::DropItem(idx) => { self.drop_item(*idx); return false; }
            _ => {}
        }

        if self.view_mode == ViewMode::Inventory { return false; }

        let turn_taken = match action {
            PlayerAction::Move(dx, dy) => self.player_move(dx, dy),
            PlayerAction::Wait => {
                self.log.info(self.locale().you_wait);
                true
            }
            PlayerAction::Interact => self.try_interact_context(),
            _ => false,
        };

        if turn_taken {
            self.monster_turns();
            self.update_fov();
            self.turn += 1;
            self.inventory.update_capacity(self.effective_attrs().strength);

            if self.player.stats.is_dead() {
                self.game_over = true;
                let loc = self.locale();
                self.log.danger(fmt2(
                    loc.death_msg,
                    &self.depth.to_string(),
                    &self.turn.to_string(),
                ));
                self.sfx_queue.push(Sfx::PlayerDie);
            }
        }

        turn_taken
    }

    // ── Movimiento y combate ──

    pub(crate) fn player_move(&mut self, dx: i32, dy: i32) -> bool {
        let nx = self.player.x + dx;
        let ny = self.player.y + dy;

        // Penalización de peso.
        let penalty = self.inventory.weight_penalty();
        if penalty < 0.8 {
            let fail_chance = ((1.0 - penalty) * 50.0) as i32;
            if self.rng.range(0, 99) < fail_chance {
                self.log.danger(self.locale().too_heavy);
                return true;
            }
        }

        // Penalización por herida en pies: posibilidad de tropezar.
        let move_fail = self.player.body.move_fail_chance();
        if move_fail > 0 && self.rng.range(0, 99) < move_fail {
            self.log.danger(self.locale().feet_injured_stumble);
            return true;
        }

        if let Some(idx) = self.monster_at(nx, ny) {
            self.player_attack(idx);
            return true;
        }

        if self.map.get(nx, ny) == Tile::DoorClosed {
            self.map.set(nx, ny, Tile::DoorOpen);
            self.log.info(self.locale().open_door);
            self.sfx_queue.push(Sfx::DoorOpen);
            return true;
        }

        if self.map.is_walkable(nx, ny) {
            self.player.x = nx;
            self.player.y = ny;
            // Despertar Almas en Pena adyacentes al jugador.
            self.wake_nearby_souls();
            return true;
        }

        false
    }

    pub(crate) fn player_attack(&mut self, monster_idx: usize) {
        let mut p_combat = self.player_combat_stats();

        // Bonus de destreza: Melee para armas cuerpo a cuerpo, Ranged para arcos/varas/bastones.
        let weapon_kind = self.inventory.equipped_weapon_kind();
        let (_skill_type, skill_val) = match weapon_kind {
            Some(item::WeaponKind::Bow | item::WeaponKind::Wand | item::WeaponKind::Staff) => {
                (Skill::Ranged, self.char_sheet.skill_value(Skill::Ranged))
            }
            _ => (Skill::Melee, self.char_sheet.skill_value(Skill::Melee)),
        };
        p_combat.attack += skill_val / SKILL_ATTACK_DIV;

        // Perk Berserker: bonus de daño = (max_hp - hp) / BERSERKER_MISSING_HP_DIV.
        if self.char_sheet.perk == Some(Perk::Berserker) {
            let missing = self.player.stats.max_hp - self.player.stats.hp;
            p_combat.attack += missing / BERSERKER_MISSING_HP_DIV;
        }

        let m_combat = self.monster_combat_stats(monster_idx);

        // Puntería: la habilidad relevante determina a qué región golpeas.
        let hit_region = body::roll_hit_region(skill_val, weapon_kind, &mut self.rng);

        let result = entity::resolve_attack(
            &p_combat,
            &m_combat,
            &mut self.monsters[monster_idx].stats,
            hit_region,
            &mut self.rng,
        );

        let mon_kind = self.monster_kind_at(monster_idx);
        let name = self.monster_name(mon_kind);
        let loc = self.locale();
        let region_name = loc.body_region_name(hit_region);

        if result.dodged {
            self.log.combat(fmt1(loc.monster_dodges, name));
            self.sfx_queue.push(Sfx::PlayerMiss);
        } else if result.damage > 0 {
            self.log.combat(fmt3(loc.hit_monster_body, name, region_name, &result.damage.to_string()));
            if result.critical {
                self.log.good(loc.critical_hit_player);
            }
            self.sfx_queue.push(Sfx::PlayerHit);
            // Degradar arma en mano principal (slot 2 = MainHand) al atacar.
            self.degrade_equipment(2);

            // Aplicar herida a la región impactada del monstruo.
            let injury = body::determine_injury(result.damage, 0, &mut self.rng);
            self.monsters[monster_idx].body.injure(hit_region, injury);
        } else {
            self.log.combat(fmt1(loc.no_damage_to, name));
            self.sfx_queue.push(Sfx::PlayerHit);
        }

        if result.killed {
            self.handle_monster_kill(mon_kind);
        }
    }

    /// Procesa la muerte de un monstruo: XP, oro, subida de nivel, mecánicas de jefe.
    pub(crate) fn handle_monster_kill(&mut self, mon_kind: MonsterKind) {
        // ── Mecánica de jefe: Nigromante revive ──
        if mon_kind == MonsterKind::CursedNecromancer && self.boss_lives > 1 {
            self.boss_lives -= 1;
            // Revivir al nigromante: encontrar el cadáver y restaurar HP.
            for m in &mut self.monsters {
                if m.is_dead() {
                    if let EntityKind::Monster(MonsterKind::CursedNecromancer) = m.kind {
                        let full_hp = mon_kind.scaled_stats(self.depth).max_hp;
                        m.stats.hp = full_hp;
                        m.stats.max_hp = full_hp;
                        m.body = body::BodyState::healthy();
                        break;
                    }
                }
            }
            let loc = self.locale();
            self.log.combat(loc.boss_revives);
            self.sfx_queue.push(Sfx::MonsterDie);
            return;
        }

        // ── Sangre y cadáver ──
        if self.zone != DungeonZone::Necropolis {
            if let Some(dead) = self.monsters.iter().rev()
                .find(|m| m.is_dead() && matches!(m.kind, EntityKind::Monster(k) if k == mon_kind))
            {
                let (dx, dy) = (dead.x, dead.y);
                let glyph = dead.glyph;
                let tile = self.map.get(dx, dy);
                if tile.is_floor_like() {
                    self.map.set(dx, dy, Tile::Blood);
                }
                self.map.corpses.push((dx, dy, glyph));
            }
        }

        let xp = mon_kind.xp_reward();
        self.player.stats.xp += xp;
        let gold_drop = (xp / 2).max(1);
        self.gold += gold_drop;

        let name = self.monster_name(mon_kind);
        let loc = self.locale();
        self.log.good(fmt2(loc.monster_dies, name, &xp.to_string()));
        self.sfx_queue.push(Sfx::MonsterDie);

        // ── Goblin ladrón: devolver objeto robado ──
        if mon_kind == MonsterKind::Goblin {
            let stolen = self.monsters.iter_mut()
                .filter(|m| m.is_dead() && matches!(m.kind, EntityKind::Monster(MonsterKind::Goblin)))
                .find_map(|m| m.stolen_item.take());
            if let Some(item) = stolen {
                let item_name = item.display_name(self.language);
                let loc = self.locale();
                self.log.good(fmt1(loc.goblin_drops, &item_name));
                self.inventory.add(item);
            }
        }

        // ── Bounty: marcar como completado si coincide ──
        if let Some(ref mut b) = self.bounty {
            if b.target == mon_kind && b.status == crate::game::entity::npc::BountyStatus::Active {
                b.status = crate::game::entity::npc::BountyStatus::Completed;
                let loc = self.locale();
                let name = self.monster_name(mon_kind);
                self.log.good(fmt1(loc.bounty_completed, name));
            }
        }

        // ── Mecánica de jefe: Rey Rata convoca ratas al morir ──
        if mon_kind == MonsterKind::RatKing {
            self.boss_lives = 0;
            self.summon_rats_near_boss(5);
        }

        // ── Mecánica de jefe: otros jefes ──
        if mon_kind.is_boss() {
            self.boss_lives = 0;
        }

        // ── Victoria: jefe del piso 10 muerto definitivamente ──
        if self.depth == 10 && mon_kind.is_boss() {
            self.view_mode = ViewMode::DemoEnd;
            return;
        }

        if self.player.stats.try_level_up(&mut self.player.attrs, &mut self.rng) {
            self.char_sheet.level_up_skills();
            self.log.good(fmt1(loc.level_up, &self.player.stats.level.to_string()));
            self.inventory.update_capacity(self.effective_attrs().strength);
            self.sfx_queue.push(Sfx::LevelUp);
        }
    }

    /// Invoca ratas cerca de la posición del jefe muerto.
    fn summon_rats_near_boss(&mut self, count: i32) {
        let boss_pos = self.monsters.iter()
            .find(|m| matches!(m.kind, EntityKind::Monster(k) if k.is_boss()))
            .map(|m| (m.x, m.y));

        if let Some((bx, by)) = boss_pos {
            for _ in 0..count {
                let rx = bx + self.rng.range(-3, 3);
                let ry = by + self.rng.range(-3, 3);
                if !self.map.in_bounds(rx, ry) { continue; }
                if !self.map.is_walkable(rx, ry) { continue; }
                if self.monsters.iter().any(|m| !m.is_dead() && m.x == rx && m.y == ry) { continue; }
                if rx == self.player.x && ry == self.player.y { continue; }
                let kind = match self.zone {
                    DungeonZone::Sewer => MonsterKind::Rat,
                    DungeonZone::Necropolis => MonsterKind::Zombie,
                    DungeonZone::Mines => MonsterKind::MoleRat,
                };
                self.monsters.push(Entity::monster_scaled(rx, ry, kind, self.depth, self.language));
            }
        }
    }

    /// Comprueba si el Rey Rata ha perdido un tercio de HP y convoca ratas.
    fn check_rat_king_summon(&mut self, idx: usize) {
        let m = &self.monsters[idx];
        let hp = m.stats.hp;
        let max = m.stats.max_hp;
        let waves_done = m.ai_state;

        let threshold = if waves_done == 0 && hp * 3 <= max * 2 {
            true
        } else { waves_done == 1 && hp * 3 <= max };

        if threshold {
            self.monsters[idx].ai_state += 1;
            let loc = self.locale();
            self.log.danger(loc.boss_summons_rats);
            self.summon_rats_near_boss(5);
        }
    }

    fn necromancer_ranged_attack(&mut self, monster_idx: usize) {
        let base_atk = self.monsters[monster_idx].stats.attack;
        let mut damage = (base_atk / 2).max(1);
        if self.char_sheet.perk == Some(Perk::ThickSkin) {
            damage = (damage - THICK_SKIN_DR).max(1);
        }
        self.player.stats.hp -= damage;
        self.player.stats.hp = self.player.stats.hp.max(0);
        let mon_kind = self.monster_kind_at(monster_idx);
        let name = self.monster_name(mon_kind);
        let loc = self.locale();
        self.log.danger(fmt2(loc.necro_ranged, name, &damage.to_string()));
        self.sfx_queue.push(Sfx::MonsterHit);
        if self.player.stats.hp <= 0 {
            self.game_over = true;
        }
    }

    /// Lanza escombros a posiciones aleatorias de la arena con aviso de 2 turnos.
    fn throw_debris(&mut self, boss_idx: usize) {
        let bx = self.monsters[boss_idx].x;
        let by = self.monsters[boss_idx].y;
        let count = self.rng.range(2, 4);
        let loc = self.locale();
        self.log.danger(loc.boss_throws_debris);
        for _ in 0..count {
            let dx = self.rng.range(-6, 6);
            let dy = self.rng.range(-6, 6);
            let tx = bx + dx;
            let ty = by + dy;
            if !self.map.in_bounds(tx, ty) { continue; }
            if !self.map.is_walkable(tx, ty) { continue; }
            if tx == bx && ty == by { continue; }
            if self.debris_warnings.iter().any(|&(x, y, _)| x == tx && y == ty) { continue; }
            self.debris_warnings.push((tx, ty, 2));
        }
    }

    /// Avanza los temporizadores de escombros. Los que llegan a 0 causan daño.
    fn tick_debris(&mut self) {
        if self.debris_warnings.is_empty() { return; }

        let mut damage_positions: Vec<(i32, i32)> = Vec::new();
        let mut remaining = Vec::new();

        for &(x, y, turns) in &self.debris_warnings {
            if turns <= 1 {
                damage_positions.push((x, y));
            } else {
                remaining.push((x, y, turns - 1));
            }
        }
        self.debris_warnings = remaining;

        for (x, y) in &damage_positions {
            if self.player.x == *x && self.player.y == *y {
                let mut damage = self.rng.range(5, 12);
                if self.char_sheet.perk == Some(Perk::ThickSkin) {
                    damage = (damage - THICK_SKIN_DR).max(1);
                }
                self.player.stats.hp -= damage;
                self.player.stats.hp = self.player.stats.hp.max(0);
                let loc = self.locale();
                self.log.danger(fmt1(loc.debris_hits_you, &damage.to_string()));
                self.sfx_queue.push(Sfx::MonsterHit);
                if self.player.stats.hp <= 0 {
                    self.game_over = true;
                }
            }
            for m in &mut self.monsters {
                if m.is_dead() { continue; }
                if m.x == *x && m.y == *y {
                    if let EntityKind::Monster(MonsterKind::HobgoblinKing) = m.kind {
                        continue;
                    }
                    m.stats.hp -= 3;
                }
            }
        }
    }

    /// Llamada desde monster_attack cuando un Goblin golpea al jugador.
    fn goblin_hit_check(&mut self, monster_idx: usize) {
        let hits = (self.monsters[monster_idx].ai_state & 0xFF) + 1;
        self.monsters[monster_idx].ai_state = (self.monsters[monster_idx].ai_state & 0xFF00) | hits;

        if hits >= 2 && !self.inventory.items.is_empty() {
            let bag_len = self.inventory.items.len();
            let steal_idx = self.rng.range(0, (bag_len - 1) as i32) as usize;
            let stolen = self.inventory.remove(steal_idx);
            if let Some(item) = stolen {
                let item_name = item.display_name(self.language);
                let mon_name = self.monster_name(MonsterKind::Goblin);
                let loc = self.locale();
                self.log.danger(fmt2(loc.goblin_steals, mon_name, &item_name));
                self.monsters[monster_idx].stolen_item = Some(item);
                self.monsters[monster_idx].ai_state |= 0x100;
                self.sfx_queue.push(Sfx::DoorOpen);
            }
        }
    }

    /// Comprueba si hay Almas en Pena adyacentes al jugador y las despierta.
    fn wake_nearby_souls(&mut self) {
        let px = self.player.x;
        let py = self.player.y;
        let mut woke_any = false;
        for m in &mut self.monsters {
            if m.is_dead() { continue; }
            if let EntityKind::Monster(MonsterKind::SoulInPain) = m.kind {
                if m.ai_state == 0 {
                    let dx = (m.x - px).abs();
                    let dy = (m.y - py).abs();
                    if dx <= 1 && dy <= 1 {
                        m.ai_state = 1;
                        woke_any = true;
                    }
                }
            }
        }
        if woke_any {
            let loc = self.locale();
            self.log.danger(loc.soul_awakens);
            self.sfx_queue.push(Sfx::MonsterHit);
        }
    }

    /// Asigna a cada SkeletonDog un amo (el monstruo no-perro más cercano).
    pub(crate) fn assign_skeleton_dog_masters(&mut self) {
        for m in &mut self.monsters {
            if !m.is_dead() && matches!(m.kind, EntityKind::Monster(MonsterKind::SkeletonDog)) && m.ai_state == 0 {
                m.ai_state = 0xFFFF;
            }
        }

        let dogs: Vec<usize> = self.monsters.iter().enumerate()
            .filter(|(_, m)| !m.is_dead() && matches!(m.kind, EntityKind::Monster(MonsterKind::SkeletonDog)) && m.ai_state == 0xFFFF)
            .map(|(i, _)| i)
            .collect();

        for dog_idx in dogs {
            let dx = self.monsters[dog_idx].x;
            let dy = self.monsters[dog_idx].y;
            let mut best: Option<(usize, i32)> = None;
            for (j, m) in self.monsters.iter().enumerate() {
                if j == dog_idx || m.is_dead() { continue; }
                if matches!(m.kind, EntityKind::Monster(MonsterKind::SkeletonDog)) { continue; }
                if !matches!(m.kind, EntityKind::Monster(_)) { continue; }
                let dist = (m.x - dx).abs() + (m.y - dy).abs();
                if best.is_none() || dist < best.unwrap().1 {
                    best = Some((j, dist));
                }
            }
            if let Some((master, _)) = best {
                self.monsters[dog_idx].ai_state = master as u16;
            }
        }
    }

    pub(crate) fn monster_turns(&mut self) {
        // Tick de escombros del Rey Trasgo (antes de mover monstruos).
        self.tick_debris();

        for i in 0..self.monsters.len() {
            if self.monsters[i].is_dead() { continue; }

            // Curación natural de heridas del monstruo.
            self.monsters[i].body.tick_healing();

            // Aturdimiento por herida en cabeza: pierde el turno.
            let stun = self.monsters[i].body.stun_chance();
            if stun > 0 && self.rng.range(0, 99) < stun {
                let kind = match self.monsters[i].kind {
                    EntityKind::Monster(k) => k,
                    _ => continue,
                };
                if matches!(kind, MonsterKind::Skeleton | MonsterKind::Golem) {
                    self.monsters[i].ai_state = self.monsters[i].ai_state.wrapping_add(1);
                }
                continue;
            }

            let kind = match self.monsters[i].kind {
                EntityKind::Monster(k) => k,
                _ => continue,
            };

            let action = match kind {
                MonsterKind::WildDog => {
                    ai::ai_pack_flee(&self.monsters[i], &self.player, &self.map, &self.monsters, i, MonsterKind::WildDog)
                }
                MonsterKind::Homunculus => {
                    ai::ai_wander(&self.monsters[i], &self.player, &self.map, &self.monsters, i, &mut self.rng)
                }
                MonsterKind::SoulInPain => {
                    let awake = self.monsters[i].ai_state != 0;
                    ai::ai_dormant(&self.monsters[i], &self.player, &self.map, &self.monsters, i, awake)
                }
                MonsterKind::SkeletonDog => {
                    let master = self.monsters[i].ai_state;
                    let action = ai::ai_companion(&self.monsters[i], &self.player, &self.map, &self.monsters, i, master);
                    let mi = master as usize;
                    if mi >= self.monsters.len() || self.monsters[mi].is_dead() {
                        self.monsters[i].stats.hp = 0;
                        continue;
                    }
                    action
                }
                MonsterKind::Skeleton | MonsterKind::Golem => {
                    let action = ai::ai_slow(&self.monsters[i], &self.player, &self.map, &self.monsters, i);
                    self.monsters[i].ai_state ^= 1;
                    action
                }
                MonsterKind::Goblin => {
                    ai::ai_thief(&self.monsters[i], &self.player, &self.map, &self.monsters, i)
                }
                MonsterKind::CursedNecromancer => {
                    let action = ai::ai_necromancer(&self.monsters[i], &self.player, &self.map, &self.monsters, i);
                    let dx = self.player.x - self.monsters[i].x;
                    let dy = self.player.y - self.monsters[i].y;
                    let dist = dx.abs() + dy.abs();
                    if dist > 1 && dist <= 5 && self.map.is_visible(self.monsters[i].x, self.monsters[i].y) {
                        self.necromancer_ranged_attack(i);
                    }
                    action
                }
                MonsterKind::HobgoblinKing => {
                    let act = ai::ai_hobgoblin_king(&self.monsters[i], &self.player, &self.map);
                    let tk = self.monsters[i].ai_state;
                    self.monsters[i].ai_state = tk.wrapping_add(1);
                    if tk % 3 == 0 {
                        self.throw_debris(i);
                    }
                    act
                }
                MonsterKind::RatKing => {
                    self.check_rat_king_summon(i);
                    ai::ai_chase(&self.monsters[i], &self.player, &self.map, &self.monsters, i)
                }
                MonsterKind::RatQueen => {
                    let master = self.monsters[i].ai_state;
                    let mi = master as usize;
                    if mi >= self.monsters.len() || self.monsters[mi].is_dead() {
                        self.monsters[i].stats.hp = 0;
                        continue;
                    }
                    ai::ai_concubine(&self.monsters[i], &self.player, &self.map, &self.monsters, i, master)
                }
                _ => {
                    ai::ai_chase(&self.monsters[i], &self.player, &self.map, &self.monsters, i)
                }
            };

            match action {
                ai::AiAction::MoveTo(tx, ty) => {
                    if tx == self.player.x && ty == self.player.y {
                        self.monster_attack(i);
                    } else {
                        let move_fail = self.monsters[i].body.move_fail_chance();
                        if move_fail > 0 && self.rng.range(0, 99) < move_fail {
                            continue;
                        }
                        self.monsters[i].x = tx;
                        self.monsters[i].y = ty;
                    }
                }
                ai::AiAction::Flee => {
                    if let Some((fx, fy)) = ai::flee_from(
                        &self.monsters[i], self.player.x, self.player.y,
                        &self.map, &self.monsters, i,
                    ) {
                        self.monsters[i].x = fx;
                        self.monsters[i].y = fy;
                    }
                }
                ai::AiAction::Idle => {}
            }
        }

        // Curación natural del jugador.
        self.player.body.tick_healing();
    }

    fn monster_attack(&mut self, monster_idx: usize) {
        let m_combat = self.monster_combat_stats(monster_idx);
        let mut p_combat = self.player_combat_stats();

        p_combat.defense += self.char_sheet.skill_value(Skill::Defense) / SKILL_DEFENSE_DIV;
        p_combat.dexterity += self.char_sheet.skill_value(Skill::Evasion) / SKILL_EVASION_DIV;

        let monster_skill = self.monsters[monster_idx].stats.level * 2;
        let hit_region = body::roll_hit_region(monster_skill, None, &mut self.rng);

        let mut result = entity::resolve_attack(
            &m_combat,
            &p_combat,
            &mut self.player.stats,
            hit_region,
            &mut self.rng,
        );

        if !result.dodged && result.damage > 0 && self.char_sheet.perk == Some(Perk::ThickSkin) {
            let reduction = result.damage.min(THICK_SKIN_DR);
            self.player.stats.hp += reduction;
            result.damage -= reduction;
            if result.damage <= 0 { result.damage = 1; self.player.stats.hp -= 1; }
            result.killed = self.player.stats.hp <= 0;
        }

        let mon_kind = self.monster_kind_at(monster_idx);
        let name = self.monster_name(mon_kind);
        let loc = self.locale();
        let region_name = loc.body_region_name(hit_region);

        if result.dodged {
            self.log.good(fmt1(loc.you_dodge, name));
            self.sfx_queue.push(Sfx::PlayerDodge);
        } else if result.damage > 0 {
            self.log.danger(fmt3(loc.monster_hits_body, name, region_name, &result.damage.to_string()));
            if result.critical {
                self.log.danger(fmt1(loc.critical_hit_monster, name));
            }
            self.sfx_queue.push(Sfx::MonsterHit);
            self.degrade_random_armor();

            let armor_def = self.inventory.armor_defense_at(hit_region.equip_slot_index());
            let injury = body::determine_injury(result.damage, armor_def, &mut self.rng);
            self.player.body.injure(hit_region, injury);
        } else {
            self.log.combat(fmt1(loc.monster_no_dmg, name));
        }

        if !result.dodged && result.damage > 0 && mon_kind == MonsterKind::Goblin {
            self.goblin_hit_check(monster_idx);
        }
    }

    // ── Durabilidad ──

    pub(crate) fn degrade_equipment(&mut self, slot_idx: usize) {
        let lang = self.language;
        if slot_idx >= 6 { return; }
        if let Some(item) = &mut self.inventory.equipped[slot_idx] {
            if let ItemKind::Equipment(ref mut data) = item.kind {
                data.durability -= 1;
                if data.durability <= 0 {
                    let name = item.display_name(lang);
                    self.inventory.equipped[slot_idx] = None;
                    let loc = self.locale();
                    self.log.danger(i18n::fmt1(loc.item_broke, &name));
                    self.sfx_queue.push(Sfx::ItemBreak);
                }
            }
        }
    }

    /// Degrada una pieza de armadura/escudo aleatoria al recibir daño.
    fn degrade_random_armor(&mut self) {
        const ARMOR_SLOTS: [usize; 5] = [0, 1, 3, 4, 5];
        let pick = self.rng.range(0, 4) as usize;
        self.degrade_equipment(ARMOR_SLOTS[pick]);
    }
}

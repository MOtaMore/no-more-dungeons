use crate::game::constants::*;
use crate::game::entity::entity::{Entity, MonsterKind};
use crate::game::entity::npc::{Npc, NpcId, NpcProfession};
use crate::game::item::item::{self, Chest};
use crate::game::world::map::Tile;

use super::state::GameState;
use crate::game::entity::chargen::Perk;

impl GameState {
    pub(crate) fn spawn_monsters(&mut self) {
        // Floor 10: boss arena — spawn only the boss.
        if self.depth == 10 {
            self.spawn_boss();
            return;
        }

        let rooms = self.map.rooms.clone();
        for (i, room) in rooms.iter().enumerate() {
            if i == 0 { continue; }

            let num_monsters = self.rng.range(0, MONSTERS_PER_ROOM_MAX);
            for _ in 0..num_monsters {
                let mx = self.rng.range(room.x + 1, room.x + room.w - 2);
                let my = self.rng.range(room.y + 1, room.y + room.h - 2);

                if mx == self.player.x && my == self.player.y { continue; }
                if self.monsters.iter().any(|m| m.x == mx && m.y == my) { continue; }
                if !self.map.is_walkable(mx, my) { continue; }

                let kind = MonsterKind::for_zone_depth(self.zone, self.depth, &mut self.rng);
                self.monsters.push(Entity::monster_scaled(mx, my, kind, self.depth, self.language));
            }
        }

        // Asignar amos a los Perros Esqueleto recién generados.
        self.assign_skeleton_dog_masters();
    }

    /// Genera al jefe de zona en la arena del piso 10.
    pub(crate) fn spawn_boss(&mut self) {
        let boss_kind = self.zone.boss_kind();
        // Vidas del jefe: Nigromante tiene 3, los demás 1.
        self.boss_lives = match boss_kind {
            MonsterKind::CursedNecromancer => 3,
            _ => 1,
        };

        // Colocar al jefe en el centro de la última sala (la arena).
        if let Some(room) = self.map.rooms.last() {
            let (bx, by) = room.center();
            self.monsters.push(Entity::monster_scaled(bx, by, boss_kind, self.depth, self.language));

            // Rey Rata empieza con un séquito de 5 ratas y 6 concubinas.
            if boss_kind == MonsterKind::RatKing {
                let king_idx = self.monsters.len() - 1;
                // 6 concubinas en las 8 casillas adyacentes al rey.
                let offsets = [(-1,-1),(-1,0),(-1,1),(0,-1),(0,1),(1,-1),(1,0),(1,1)];
                let mut placed = 0;
                for &(ox, oy) in &offsets {
                    if placed >= 6 { break; }
                    let qx = bx + ox;
                    let qy = by + oy;
                    if !self.map.is_walkable(qx, qy) { continue; }
                    if self.monsters.iter().any(|m| m.x == qx && m.y == qy) { continue; }
                    let mut queen = Entity::monster_scaled(qx, qy, MonsterKind::RatQueen, self.depth, self.language);
                    queen.ai_state = king_idx as u16; // Índice del rey como amo.
                    self.monsters.push(queen);
                    placed += 1;
                }
                // 5 ratas normales en la sala.
                for _ in 0..5 {
                    let rx = self.rng.range(room.x + 1, room.x + room.w - 2);
                    let ry = self.rng.range(room.y + 1, room.y + room.h - 2);
                    if !self.map.is_walkable(rx, ry) { continue; }
                    if self.monsters.iter().any(|m| m.x == rx && m.y == ry) { continue; }
                    self.monsters.push(Entity::monster_scaled(rx, ry, MonsterKind::Rat, self.depth, self.language));
                }
            }
        }
    }

    pub(crate) fn spawn_chests(&mut self) {
        let rooms = self.map.rooms.clone();
        for (i, room) in rooms.iter().enumerate() {
            if i == 0 { continue; }
            if self.rng.range(0, 99) >= CHEST_SPAWN_CHANCE { continue; }

            for _ in 0..10 {
                let cx = self.rng.range(room.x + 1, room.x + room.w - 2);
                let cy = self.rng.range(room.y + 1, room.y + room.h - 2);

                if !self.map.is_walkable(cx, cy) { continue; }
                // No colocar cofres sobre escaleras.
                let tile = self.map.get(cx, cy);
                if tile == Tile::StairsDown || tile == Tile::StairsUp { continue; }
                if self.monsters.iter().any(|m| m.x == cx && m.y == cy) { continue; }
                if cx == self.player.x && cy == self.player.y { continue; }

                let mut luck = self.effective_attrs().luck;
                // Perk LuckySoul: duplica la suerte para loot.
                if self.char_sheet.perk == Some(Perk::LuckySoul) { luck *= 2; }
                let items = item::generate_chest_loot(self.depth, luck, &mut self.rng);
                self.chests.push(Chest::new(cx, cy, items));
                self.map.set(cx, cy, Tile::Chest);
                break;
            }
        }
    }

    /// Busca tiles de NPC en el mapa y crea instancias con la identidad de zona.
    pub(crate) fn populate_npcs(&mut self) {
        self.npcs.clear();
        for y in 0..self.map.height {
            for x in 0..self.map.width {
                let prof = match self.map.get(x, y) {
                    Tile::Anvil       => NpcProfession::Blacksmith,
                    Tile::ShopCounter => NpcProfession::Merchant,
                    Tile::Loom        => NpcProfession::Seamstress,
                    Tile::HunterPost  => NpcProfession::Hunter,
                    _ => continue,
                };
                let id = NpcId::for_zone(prof, self.zone);
                self.npcs.push(Npc::new(x, y, id));
            }
        }
    }
}

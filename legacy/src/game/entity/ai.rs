use std::collections::BinaryHeap;
use std::cmp::Reverse;

use crate::game::rng::Rng;
use crate::game::world::map::Map;
use crate::game::entity::entity::{Entity, EntityKind, MonsterKind};

/// Distancia máxima (Manhattan) para la búsqueda A*.
const PATHFIND_MAX_DIST: i32 = 20;

/// Acciones que la IA puede solicitar al bucle de juego.
#[derive(Debug, Clone)]
pub enum AiAction {
    /// Moverse a (x,y) — si coincide con el jugador, se convierte en ataque.
    MoveTo(i32, i32),
    /// No hacer nada este turno.
    Idle,
    /// Huir del jugador (para Goblins ladrones, perros salvajes, Nigromante).
    Flee,
}

// ══════════════════════════════════════════════════════
//  COMPORTAMIENTOS DE IA
// ══════════════════════════════════════════════════════

/// IA por defecto: perseguir al jugador si es visible.
pub fn ai_chase(
    monster: &Entity,
    player: &Entity,
    map: &Map,
    monsters: &[Entity],
    monster_idx: usize,
) -> AiAction {
    if !map.is_visible(monster.x, monster.y) {
        return AiAction::Idle;
    }
    if let Some(pos) = chase_toward(monster, player.x, player.y, map, monsters, monster_idx) {
        AiAction::MoveTo(pos.0, pos.1)
    } else {
        AiAction::Idle
    }
}

/// IA de manada que huye: persigue al jugador mientras haya suficientes
/// compañeros vivos y visibles. Si mueren ≥ 2/3, huye.
/// `pack_kind` es el MonsterKind para contar compañeros.
pub fn ai_pack_flee(
    monster: &Entity,
    player: &Entity,
    map: &Map,
    monsters: &[Entity],
    monster_idx: usize,
    pack_kind: MonsterKind,
) -> AiAction {
    if !map.is_visible(monster.x, monster.y) {
        return AiAction::Idle;
    }

    // Contar compañeros vivos del mismo tipo que sean visibles.
    let mut alive = 0i32;
    let mut total_visible = 0i32;
    for (i, m) in monsters.iter().enumerate() {
        if m.is_dead() { continue; }
        if let EntityKind::Monster(k) = m.kind {
            if k == pack_kind && map.is_visible(m.x, m.y) {
                total_visible += 1;
                if i != monster_idx { alive += 1; }
            }
        }
    }
    // +1 para contarse a sí mismo.
    alive += 1;

    // Si sobrevive menos de un tercio del grupo visible, huir.
    if total_visible > 2 && alive * 3 <= total_visible {
        return AiAction::Flee;
    }

    // De lo contrario, perseguir.
    if let Some(pos) = chase_toward(monster, player.x, player.y, map, monsters, monster_idx) {
        AiAction::MoveTo(pos.0, pos.1)
    } else {
        AiAction::Idle
    }
}

/// IA de deambular: se mueve aleatoriamente. Si el jugador está adyacente, ataca.
pub fn ai_wander(
    monster: &Entity,
    player: &Entity,
    map: &Map,
    monsters: &[Entity],
    monster_idx: usize,
    rng: &mut Rng,
) -> AiAction {
    if !map.is_visible(monster.x, monster.y) {
        return AiAction::Idle;
    }

    // Si adyacente al jugador, atacar.
    let dx = player.x - monster.x;
    let dy = player.y - monster.y;
    if dx.abs() <= 1 && dy.abs() <= 1 && (dx != 0 || dy != 0) {
        return AiAction::MoveTo(player.x, player.y);
    }

    // Moverse en dirección aleatoria.
    let dirs: [(i32, i32); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];
    let start = rng.range(0, 3) as usize;
    for offset in 0..4 {
        let (ddx, ddy) = dirs[(start + offset) % 4];
        let nx = monster.x + ddx;
        let ny = monster.y + ddy;
        if map.is_walkable(nx, ny) && !is_occupied_by_monster(nx, ny, monsters, monster_idx) {
            return AiAction::MoveTo(nx, ny);
        }
    }
    AiAction::Idle
}

/// IA dormida: no hace nada a menos que `awake` sea true, entonces persigue.
pub fn ai_dormant(
    monster: &Entity,
    player: &Entity,
    map: &Map,
    monsters: &[Entity],
    monster_idx: usize,
    awake: bool,
) -> AiAction {
    if !awake {
        return AiAction::Idle;
    }
    ai_chase(monster, player, map, monsters, monster_idx)
}

/// IA de compañero (Perro Esqueleto): sigue a su amo. Si el amo está muerto,
/// deambula. Si el jugador está adyacente, ataca.
pub fn ai_companion(
    monster: &Entity,
    player: &Entity,
    map: &Map,
    monsters: &[Entity],
    monster_idx: usize,
    master_idx: u16,
) -> AiAction {
    if !map.is_visible(monster.x, monster.y) {
        return AiAction::Idle;
    }

    // Si adyacente al jugador, atacar.
    let dx = player.x - monster.x;
    let dy = player.y - monster.y;
    if dx.abs() <= 1 && dy.abs() <= 1 && (dx != 0 || dy != 0) {
        return AiAction::MoveTo(player.x, player.y);
    }

    // Si el amo está vivo, seguirlo.
    let mi = master_idx as usize;
    if mi < monsters.len() && !monsters[mi].is_dead() {
        let master = &monsters[mi];
        // Si ya estamos adyacentes al amo, quedarnos o perseguir al jugador.
        let mdx = master.x - monster.x;
        let mdy = master.y - monster.y;
        if mdx.abs() <= 1 && mdy.abs() <= 1 {
            // Adyacente al amo: si el jugador es visible, perseguirlo.
            if let Some(pos) = chase_toward(monster, player.x, player.y, map, monsters, monster_idx) {
                return AiAction::MoveTo(pos.0, pos.1);
            }
            return AiAction::Idle;
        }
        // Caminar hacia el amo.
        if let Some(pos) = chase_toward(monster, master.x, master.y, map, monsters, monster_idx) {
            return AiAction::MoveTo(pos.0, pos.1);
        }
        return AiAction::Idle;
    }

    // Amo muerto: el perro desaparece (se marca muerto desde state.rs).
    AiAction::Idle
}

/// IA de concubina (Reina Rata): se pega al Rey Rata formando un bloque.
/// Solo ataca si el jugador está adyacente. Nunca se aleja del rey.
pub fn ai_concubine(
    monster: &Entity,
    player: &Entity,
    map: &Map,
    monsters: &[Entity],
    monster_idx: usize,
    master_idx: u16,
) -> AiAction {
    if !map.is_visible(monster.x, monster.y) {
        return AiAction::Idle;
    }

    let mi = master_idx as usize;
    if mi >= monsters.len() || monsters[mi].is_dead() {
        return AiAction::Idle; // Muere desde state.rs.
    }
    let master = &monsters[mi];

    // Si adyacente al jugador Y adyacente al rey, atacar.
    let pdx = player.x - monster.x;
    let pdy = player.y - monster.y;
    if pdx.abs() <= 1 && pdy.abs() <= 1 && (pdx != 0 || pdy != 0) {
        // Solo atacar si no nos alejaríamos del rey.
        let mdx = master.x - monster.x;
        let mdy = master.y - monster.y;
        if mdx.abs() <= 1 && mdy.abs() <= 1 {
            return AiAction::MoveTo(player.x, player.y);
        }
    }

    // Mantenerse pegada al rey (distancia ≤ 1).
    let mdx = master.x - monster.x;
    let mdy = master.y - monster.y;
    if mdx.abs() <= 1 && mdy.abs() <= 1 {
        // Ya estamos pegadas: no moverse.
        return AiAction::Idle;
    }

    // Caminar hacia el rey.
    if let Some(pos) = chase_toward(monster, master.x, master.y, map, monsters, monster_idx) {
        return AiAction::MoveTo(pos.0, pos.1);
    }
    AiAction::Idle
}

/// IA lenta: solo se mueve en turnos pares (ai_state incrementa cada turno).
pub fn ai_slow(
    monster: &Entity,
    player: &Entity,
    map: &Map,
    monsters: &[Entity],
    monster_idx: usize,
) -> AiAction {
    // ai_state bit 0: 0 = se mueve, 1 = pausa.
    if monster.ai_state & 1 == 1 {
        return AiAction::Idle;
    }
    ai_chase(monster, player, map, monsters, monster_idx)
}

/// IA del Goblin ladrón: persigue al jugador y ataca normalmente.
/// Después de 2 golpes (tracked en state.rs), huye.
pub fn ai_thief(
    monster: &Entity,
    player: &Entity,
    map: &Map,
    monsters: &[Entity],
    monster_idx: usize,
) -> AiAction {
    if !map.is_visible(monster.x, monster.y) {
        return AiAction::Idle;
    }

    // Bit 8 = huyendo con objeto robado.
    let fleeing = monster.ai_state & 0x100 != 0;
    if fleeing {
        return AiAction::Flee;
    }

    // Perseguir normalmente. El robo se gestiona en state.rs al golpear.
    if let Some(pos) = chase_toward(monster, player.x, player.y, map, monsters, monster_idx) {
        AiAction::MoveTo(pos.0, pos.1)
    } else {
        AiAction::Idle
    }
}

/// IA del Nigromante: si el jugador está a distancia ≤ 5, ataque a distancia.
/// Siempre intenta alejarse del jugador.
pub fn ai_necromancer(
    monster: &Entity,
    player: &Entity,
    map: &Map,
    monsters: &[Entity],
    monster_idx: usize,
) -> AiAction {
    if !map.is_visible(monster.x, monster.y) {
        return AiAction::Idle;
    }

    let dx = player.x - monster.x;
    let dy = player.y - monster.y;
    let dist = dx.abs() + dy.abs();

    // Si adyacente, atacar cuerpo a cuerpo (no tiene opción).
    if dx.abs() <= 1 && dy.abs() <= 1 && dist > 0 {
        return AiAction::MoveTo(player.x, player.y);
    }

    // Intentar alejarse del jugador.
    let flee_pos = flee_from(monster, player.x, player.y, map, monsters, monster_idx);

    // Si a distancia ≤ 5, intentar huir (el ataque a distancia se maneja en state.rs).
    if dist <= 5 {
        if let Some((fx, fy)) = flee_pos {
            return AiAction::MoveTo(fx, fy);
        }
        return AiAction::Idle;
    }

    // Fuera de rango: acercarse para poder atacar.
    if let Some(pos) = chase_toward(monster, player.x, player.y, map, monsters, monster_idx) {
        AiAction::MoveTo(pos.0, pos.1)
    } else {
        AiAction::Idle
    }
}

/// IA del Rey Trasgo: se queda quieto (no se mueve). Si el jugador está
/// adyacente, ataca cuerpo a cuerpo. Los escombros se gestionan en state.rs.
pub fn ai_hobgoblin_king(
    monster: &Entity,
    player: &Entity,
    _map: &Map,
) -> AiAction {
    let dx = player.x - monster.x;
    let dy = player.y - monster.y;
    if dx.abs() <= 1 && dy.abs() <= 1 && (dx != 0 || dy != 0) {
        return AiAction::MoveTo(player.x, player.y);
    }
    AiAction::Idle
}

// ══════════════════════════════════════════════════════
//  FUNCIONES AUXILIARES
// ══════════════════════════════════════════════════════

/// Intenta moverse hacia un objetivo (persecución). Retorna (nx, ny).
fn chase_toward(
    monster: &Entity,
    gx: i32, gy: i32,
    map: &Map,
    monsters: &[Entity],
    monster_idx: usize,
) -> Option<(i32, i32)> {
    let dx = gx - monster.x;
    let dy = gy - monster.y;

    // Si está adyacente al objetivo, devolver posición del objetivo.
    if dx.abs() <= 1 && dy.abs() <= 1 && (dx != 0 || dy != 0) {
        return Some((gx, gy));
    }

    // A* hacia el objetivo.
    astar_next_step(monster.x, monster.y, gx, gy, map, monsters, monster_idx)
}

/// Intenta alejarse de una posición (huida). Elige la casilla adyacente
/// que maximice la distancia Manhattan al origen.
pub fn flee_from(
    monster: &Entity,
    ox: i32, oy: i32,
    map: &Map,
    monsters: &[Entity],
    monster_idx: usize,
) -> Option<(i32, i32)> {
    let dirs: [(i32, i32); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];
    let cur_dist = manhattan(monster.x, monster.y, ox, oy);

    let mut best: Option<(i32, i32)> = None;
    let mut best_dist = cur_dist;

    for (ddx, ddy) in &dirs {
        let nx = monster.x + ddx;
        let ny = monster.y + ddy;
        if !map.is_walkable(nx, ny) { continue; }
        if is_occupied_by_monster(nx, ny, monsters, monster_idx) { continue; }
        let d = manhattan(nx, ny, ox, oy);
        if d > best_dist {
            best_dist = d;
            best = Some((nx, ny));
        }
    }
    best
}

// ══════════════════════════════════════════════════════
//  A* PATHFINDING (sin cambios)
// ══════════════════════════════════════════════════════

/// A* pathfinding que devuelve solo el primer paso del camino.
fn astar_next_step(
    sx: i32, sy: i32,
    gx: i32, gy: i32,
    map: &Map,
    monsters: &[Entity],
    skip_idx: usize,
) -> Option<(i32, i32)> {
    if (gx - sx).abs() + (gy - sy).abs() > PATHFIND_MAX_DIST {
        return None;
    }

    let w = map.width;
    let h = map.height;
    let size = (w * h) as usize;

    let mut g_cost = vec![i32::MAX; size];
    let mut came_from = vec![usize::MAX; size];

    let start = (sy * w + sx) as usize;
    let goal = (gy * w + gx) as usize;

    g_cost[start] = 0;

    let mut open: BinaryHeap<Reverse<(i32, usize)>> = BinaryHeap::new();
    open.push(Reverse((manhattan(sx, sy, gx, gy), start)));

    let dirs: [(i32, i32); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];

    while let Some(Reverse((_, current))) = open.pop() {
        if current == goal {
            return Some(reconstruct_first_step(&came_from, start, goal, w));
        }

        let cx = (current % w as usize) as i32;
        let cy = (current / w as usize) as i32;
        let cur_g = g_cost[current];

        for (ddx, ddy) in &dirs {
            let nx = cx + ddx;
            let ny = cy + ddy;

            if nx < 0 || nx >= w || ny < 0 || ny >= h { continue; }

            let ni = (ny * w + nx) as usize;

            if ni != goal {
                if !map.is_walkable(nx, ny) { continue; }
                if is_occupied_by_monster(nx, ny, monsters, skip_idx) { continue; }
            }

            let new_g = cur_g + 1;
            if new_g < g_cost[ni] {
                g_cost[ni] = new_g;
                came_from[ni] = current;
                let f = new_g + manhattan(nx, ny, gx, gy);
                open.push(Reverse((f, ni)));
            }
        }
    }

    None
}

fn manhattan(ax: i32, ay: i32, bx: i32, by: i32) -> i32 {
    (ax - bx).abs() + (ay - by).abs()
}

fn reconstruct_first_step(came_from: &[usize], start: usize, goal: usize, w: i32) -> (i32, i32) {
    let mut current = goal;
    while came_from[current] != start {
        current = came_from[current];
    }
    let x = (current % w as usize) as i32;
    let y = (current / w as usize) as i32;
    (x, y)
}

/// Comprueba si una posición está ocupada por otro monstruo (no el actual).
fn is_occupied_by_monster(x: i32, y: i32, monsters: &[Entity], skip_idx: usize) -> bool {
    monsters
        .iter()
        .enumerate()
        .any(|(i, m)| i != skip_idx && !m.is_dead() && m.x == x && m.y == y)
}

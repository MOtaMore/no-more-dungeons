/// Ranged targeting system inspired by Caves of Qud.
///
/// When the player activates targeting mode, a cursor appears that can be moved
/// around the map. A line is drawn from the player to the cursor using ASCII
/// line characters, coloring the path and showing hit probability. Pressing
/// Enter fires a projectile that animates along the line.

use crate::engine::{Color, Glyph, Terminal, Viewport, STYLE_BOLD};
use super::entity::Entity;
use super::i18n::{t, tf};
use super::item::WeaponStats;

/// State of the targeting mode.
#[derive(Clone, Debug)]
pub struct TargetingState {
    /// Current cursor position (world coordinates).
    pub cursor_x: i32,
    pub cursor_y: i32,
    /// Whether targeting is active.
    pub active: bool,
    /// Index of the entity currently under the cursor, if any.
    pub target_entity: Option<usize>,
}

impl TargetingState {
    pub fn new(px: i32, py: i32) -> Self {
        Self {
            cursor_x: px,
            cursor_y: py,
            active: false,
            target_entity: None,
        }
    }

    pub fn activate(&mut self, px: i32, py: i32) {
        self.cursor_x = px;
        self.cursor_y = py;
        self.active = true;
        self.target_entity = None;
    }

    pub fn deactivate(&mut self) {
        self.active = false;
        self.target_entity = None;
    }

    pub fn move_cursor(&mut self, dx: i32, dy: i32) {
        self.cursor_x += dx;
        self.cursor_y += dy;
    }
}

/// Compute a Bresenham line from (x0,y0) to (x1,y1).
/// Returns all points along the line including start and end.
pub fn bresenham_line(x0: i32, y0: i32, x1: i32, y1: i32) -> Vec<(i32, i32)> {
    let mut points = Vec::new();
    let mut x = x0;
    let mut y = y0;
    let dx = (x1 - x0).abs();
    let dy = -(y1 - y0).abs();
    let sx = if x0 < x1 { 1 } else { -1 };
    let sy = if y0 < y1 { 1 } else { -1 };
    let mut err = dx + dy;

    loop {
        points.push((x, y));
        if x == x1 && y == y1 {
            break;
        }
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
    }
    points
}

/// Pick an ASCII character to represent the direction of a line segment.
fn line_char(dx: i32, dy: i32) -> char {
    match (dx.signum(), dy.signum()) {
        (1, 0) | (-1, 0) => '\u{2500}',  // ─
        (0, 1) | (0, -1) => '\u{2502}',  // │
        (1, 1) | (-1, -1) => '\\',
        (-1, 1) | (1, -1) => '/',
        _ => '*',
    }
}

/// Compute hit chance percentage based on distance, weapon range, and the
/// relevant stat value.
pub fn hit_chance(distance: f32, weapon: &WeaponStats, stat_value: u8) -> u8 {
    if distance <= 1.0 {
        return 95;
    }
    let range = weapon.range as f32;
    // Base chance decreases linearly with distance-to-range ratio.
    let ratio = (distance / range).min(2.0);
    let base = 90.0 - 40.0 * ratio;
    // Stat bonus: each point above 4 gives +3%.
    let bonus = (stat_value as f32 - 4.0) * 3.0;
    (base + bonus).clamp(5.0, 95.0) as u8
}

/// Draw the targeting overlay on the terminal.
///
/// Shows:
/// - A line from the player to the cursor using directional ASCII chars.
/// - Color gradient: green (in range) → yellow (edge) → red (out of range).
/// - The cursor as a blinking-style `X`.
/// - A HUD box near the cursor showing target name + hit chance.
pub fn draw_targeting_overlay(
    terminal: &mut Terminal,
    viewport: &Viewport,
    px: i32,
    py: i32,
    targeting: &TargetingState,
    weapon: &WeaponStats,
    stat_value: u8,
    entities: &[Entity],
) {
    let line = bresenham_line(px, py, targeting.cursor_x, targeting.cursor_y);
    let total_dist = ((targeting.cursor_x - px) as f32).hypot((targeting.cursor_y - py) as f32);
    let range = weapon.range as f32;

    // Draw line segments (skip the first point — that's the player).
    for i in 1..line.len() {
        let (wx, wy) = line[i];
        let dx = wx - line[i - 1].0;
        let dy = wy - line[i - 1].1;
        let ch = line_char(dx, dy);

        // Distance of this point from player.
        let d = ((wx - px) as f32).hypot((wy - py) as f32);
        let color = if d <= range * 0.6 {
            Color::Green
        } else if d <= range {
            Color::Yellow
        } else {
            Color::Red
        };

        if let Some((sx, sy)) = viewport.world_to_screen(wx, wy) {
            terminal.set(sx, sy, Glyph::styled(ch, color, Color::Black, STYLE_BOLD));
        }
    }

    // Draw cursor.
    if let Some((sx, sy)) = viewport.world_to_screen(targeting.cursor_x, targeting.cursor_y) {
        let cursor_color = if total_dist <= range {
            Color::Green
        } else {
            Color::Red
        };
        terminal.set(sx, sy, Glyph::styled('X', cursor_color, Color::Black, STYLE_BOLD));

        // HUD near cursor showing target info.
        let chance = hit_chance(total_dist, weapon, stat_value);
        let hud_x = sx.saturating_add(2);
        let hud_y = sy;

        // Find entity at cursor.
        let target_name = entities
            .iter()
            .find(|e| e.alive && e.x == targeting.cursor_x && e.y == targeting.cursor_y)
            .map(|e| e.name().to_string());

        if let Some(name) = &target_name {
            let label = format!(" {} [{}%] ", name, chance);
            let bg = Color::Rgb(20, 20, 40);
            let fg = if total_dist <= range { Color::Green } else { Color::Red };
            terminal.print(hud_x, hud_y, &label, fg, bg);
        } else {
            let label = format!(" {}% ", chance);
            let bg = Color::Rgb(20, 20, 40);
            let fg = if total_dist <= range { Color::Gray } else { Color::Red };
            terminal.print(hud_x, hud_y, &label, fg, bg);
        }

        // Weapon info bar at the bottom of the targeting line.
        let info = format!(
            " [{}] {} | {} ",
            weapon.grip_label(),
            tf("Range: {range}", &[("range", &weapon.range.to_string())]),
            t(weapon.kind_label()),
        );
        let info_y = sy.saturating_add(1);
        terminal.print(hud_x, info_y, &info, Color::DarkCyan, Color::Rgb(20, 20, 40));
    }
}

/// Steps for a projectile animation along a pre-computed line.
///
/// Returns a list of (world_x, world_y) positions the projectile visits,
/// excluding the player's own tile.
pub fn projectile_path(px: i32, py: i32, tx: i32, ty: i32) -> Vec<(i32, i32)> {
    let line = bresenham_line(px, py, tx, ty);
    // Skip the starting tile (player).
    line.into_iter().skip(1).collect()
}

// ── Helper impls for WeaponStats display ──

impl WeaponStats {
    pub fn kind_label(&self) -> &'static str {
        match self.kind {
            super::item::WeaponKind::Melee => "Melee",
            super::item::WeaponKind::Ranged => "Ranged",
            super::item::WeaponKind::Magic => "Magic",
        }
    }
}

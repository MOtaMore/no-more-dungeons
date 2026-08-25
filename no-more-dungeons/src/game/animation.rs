/// ASCII animation system — particle effects, floating text, screen shake.
///
/// Animations are queued and played frame-by-frame between game turns.
/// Each animation type has a duration in frames and per-frame rendering.

use crate::engine::Color;
use super::i18n::t;
use super::rng::Rng;

// ══════════════════════════════════════════════════════
//  Animation types
// ══════════════════════════════════════════════════════

/// A single animated particle.
#[derive(Clone, Debug)]
pub struct Particle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub ch: char,
    pub color: Color,
    pub life: u8,
}

/// Floating text that drifts upward.
#[derive(Clone, Debug)]
pub struct FloatingText {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub color: Color,
    pub life: u8,
}

/// A queued animation effect.
#[derive(Clone, Debug)]
pub enum AnimEffect {
    /// Damage number floating up from a position.
    DamageNumber { x: i32, y: i32, amount: i32, color: Color, frame: u8 },
    /// Heal number floating up (green).
    HealNumber { x: i32, y: i32, amount: i32, frame: u8 },
    /// Particle burst (death explosion, spell impact).
    ParticleBurst { particles: Vec<Particle>, frame: u8 },
    /// Screen shake (big hits, boss attacks).
    ScreenShake { intensity: u8, frame: u8 },
    /// Flash a cell with a color briefly.
    CellFlash { x: i32, y: i32, ch: char, color: Color, frame: u8 },
    /// Slash effect (melee hit) — draws a slash glyph sequence.
    MeleeSlash { x: i32, y: i32, frame: u8 },
    /// Spell impact — expanding ring of glyphs.
    SpellImpact { x: i32, y: i32, color: Color, frame: u8 },
    /// Boss entrance — dramatic text + shake.
    BossEntrance { name: String, frame: u8 },
    /// Level zone transition text.
    ZoneTransition { name: String, frame: u8 },
}

impl AnimEffect {
    /// Total duration in frames.
    pub fn duration(&self) -> u8 {
        match self {
            AnimEffect::DamageNumber { .. } => 8,
            AnimEffect::HealNumber { .. } => 8,
            AnimEffect::ParticleBurst { .. } => 10,
            AnimEffect::ScreenShake { .. } => 6,
            AnimEffect::CellFlash { .. } => 3,
            AnimEffect::MeleeSlash { .. } => 4,
            AnimEffect::SpellImpact { .. } => 6,
            AnimEffect::BossEntrance { .. } => 20,
            AnimEffect::ZoneTransition { .. } => 15,
        }
    }

    /// Advance one frame. Returns true if animation is finished.
    pub fn tick(&mut self) -> bool {
        let frame = self.frame_mut();
        *frame += 1;
        *frame >= self.duration()
    }

    fn frame_mut(&mut self) -> &mut u8 {
        match self {
            AnimEffect::DamageNumber { frame, .. } => frame,
            AnimEffect::HealNumber { frame, .. } => frame,
            AnimEffect::ParticleBurst { frame, particles, .. } => {
                // Update particle positions.
                for p in particles.iter_mut() {
                    p.x += p.vx;
                    p.y += p.vy;
                    p.vy += 0.05; // gravity
                    if p.life > 0 { p.life -= 1; }
                }
                frame
            }
            AnimEffect::ScreenShake { frame, .. } => frame,
            AnimEffect::CellFlash { frame, .. } => frame,
            AnimEffect::MeleeSlash { frame, .. } => frame,
            AnimEffect::SpellImpact { frame, .. } => frame,
            AnimEffect::BossEntrance { frame, .. } => frame,
            AnimEffect::ZoneTransition { frame, .. } => frame,
        }
    }

    pub fn frame(&self) -> u8 {
        match self {
            AnimEffect::DamageNumber { frame, .. } => *frame,
            AnimEffect::HealNumber { frame, .. } => *frame,
            AnimEffect::ParticleBurst { frame, .. } => *frame,
            AnimEffect::ScreenShake { frame, .. } => *frame,
            AnimEffect::CellFlash { frame, .. } => *frame,
            AnimEffect::MeleeSlash { frame, .. } => *frame,
            AnimEffect::SpellImpact { frame, .. } => *frame,
            AnimEffect::BossEntrance { frame, .. } => *frame,
            AnimEffect::ZoneTransition { frame, .. } => *frame,
        }
    }
}

// ══════════════════════════════════════════════════════
//  Animation queue
// ══════════════════════════════════════════════════════

/// Manages the queue of active animations.
pub struct AnimationQueue {
    pub effects: Vec<AnimEffect>,
    /// Screen shake offset applied during rendering.
    pub shake_offset: (i32, i32),
}

impl AnimationQueue {
    pub fn new() -> Self {
        Self {
            effects: Vec::new(),
            shake_offset: (0, 0),
        }
    }

    /// Queue a new animation effect.
    pub fn push(&mut self, effect: AnimEffect) {
        self.effects.push(effect);
    }

    /// Whether any animations are playing.
    pub fn is_playing(&self) -> bool {
        !self.effects.is_empty()
    }

    /// Advance all animations by one frame; remove finished ones.
    pub fn tick(&mut self) {
        self.shake_offset = (0, 0);

        // Compute combined shake.
        for eff in &self.effects {
            if let AnimEffect::ScreenShake { intensity, frame } = eff {
                let remaining = 6u8.saturating_sub(*frame);
                let mag = (*intensity as i32 * remaining as i32) / 6;
                // Alternate offset each frame.
                if frame % 2 == 0 {
                    self.shake_offset.0 += mag;
                } else {
                    self.shake_offset.0 -= mag;
                }
            }
        }

        self.effects.retain_mut(|e| !e.tick());
    }

    /// Get draw commands for the current animation frame.
    /// Returns: Vec<(screen_x, screen_y, char, fg_color)>.
    pub fn render_cells(&self) -> Vec<(i32, i32, char, Color)> {
        let mut cells = Vec::new();

        for eff in &self.effects {
            match eff {
                AnimEffect::DamageNumber { x, y, amount, color, frame } => {
                    let text = format!("{}", amount);
                    let offset_y = -(*frame as i32) / 2;
                    let alpha = 1.0 - (*frame as f32 / 8.0);
                    let c = if alpha > 0.5 { *color } else { color.darken(0.4) };
                    for (i, ch) in text.chars().enumerate() {
                        cells.push((*x + i as i32, *y + offset_y, ch, c));
                    }
                }
                AnimEffect::HealNumber { x, y, amount, frame } => {
                    let text = format!("+{}", amount);
                    let offset_y = -(*frame as i32) / 2;
                    let c = if *frame < 4 { Color::Green } else { Color::DarkGreen };
                    for (i, ch) in text.chars().enumerate() {
                        cells.push((*x + i as i32, *y + offset_y, ch, c));
                    }
                }
                AnimEffect::ParticleBurst { particles, .. } => {
                    for p in particles {
                        if p.life > 0 {
                            cells.push((p.x.round() as i32, p.y.round() as i32, p.ch, p.color));
                        }
                    }
                }
                AnimEffect::CellFlash { x, y, ch, color, frame } => {
                    if *frame < 3 {
                        cells.push((*x, *y, *ch, *color));
                    }
                }
                AnimEffect::MeleeSlash { x, y, frame } => {
                    let slash_chars = ['/', '-', '\\', '|'];
                    let idx = (*frame as usize) % slash_chars.len();
                    cells.push((*x, *y, slash_chars[idx], Color::White));
                }
                AnimEffect::SpellImpact { x, y, color, frame } => {
                    let ring_chars = ['*', '+', 'o', 'O', '.'];
                    let radius = *frame as i32;
                    let ch = ring_chars[(radius as usize).min(ring_chars.len() - 1)];
                    let offsets: &[(i32, i32)] = match radius {
                        0 => &[(0, 0)],
                        1 => &[(-1, 0), (1, 0), (0, -1), (0, 1)],
                        2 => &[(-2, 0), (2, 0), (0, -2), (0, 2), (-1, -1), (1, -1), (-1, 1), (1, 1)],
                        _ => &[(-2, -1), (-2, 1), (2, -1), (2, 1), (-1, -2), (1, -2), (-1, 2), (1, 2)],
                    };
                    for &(dx, dy) in offsets {
                        cells.push((*x + dx, *y + dy, ch, *color));
                    }
                }
                AnimEffect::BossEntrance { name, frame } => {
                    // Center text, fade in/out.
                    if *frame < 15 {
                        let text = format!("  {}  ", name);
                        let c = if *frame < 5 { Color::DarkRed } else if *frame < 10 { Color::Red } else { Color::DarkYellow };
                        // We use negative coords as a signal for centered text (handled externally).
                        cells.push((-999, -999, '!', c)); // marker
                        // Store text chars at special coords.
                        for (i, ch) in text.chars().enumerate() {
                            cells.push((-100 + i as i32, -1, ch, c));
                        }
                    }
                }
                AnimEffect::ZoneTransition { name, frame } => {
                    if *frame < 10 {
                        let c = if *frame < 4 { Color::DarkYellow } else { Color::DarkGray };
                        for (i, ch) in name.chars().enumerate() {
                            cells.push((-100 + i as i32, -2, ch, c));
                        }
                    }
                }
                _ => {}
            }
        }

        cells
    }

    /// Get centered text overlays: Vec<(text, y_offset, color)>.
    pub fn centered_texts(&self) -> Vec<(String, i32, Color)> {
        let mut texts = Vec::new();
        for eff in &self.effects {
            match eff {
                AnimEffect::BossEntrance { name, frame } => {
                    if *frame < 15 {
                        let c = if *frame < 5 { Color::DarkRed } else if *frame < 10 { Color::Red } else { Color::DarkYellow };
                        texts.push((name.clone(), 0, c));
                        if *frame >= 5 && *frame < 12 {
                            texts.push((t("A powerful presence awaits..."), 2, Color::DarkGray));
                        }
                    }
                }
                AnimEffect::ZoneTransition { name, frame } => {
                    if *frame < 10 {
                        let c = if *frame < 4 { Color::DarkYellow } else { Color::DarkGray };
                        texts.push((name.clone(), 0, c));
                    }
                }
                _ => {}
            }
        }
        texts
    }
}

// ══════════════════════════════════════════════════════
//  Convenience constructors
// ══════════════════════════════════════════════════════

pub fn damage_number(x: i32, y: i32, amount: i32) -> AnimEffect {
    AnimEffect::DamageNumber {
        x, y, amount,
        color: Color::Red,
        frame: 0,
    }
}

pub fn crit_damage_number(x: i32, y: i32, amount: i32) -> AnimEffect {
    AnimEffect::DamageNumber {
        x, y, amount,
        color: Color::Yellow,
        frame: 0,
    }
}

pub fn heal_number(x: i32, y: i32, amount: i32) -> AnimEffect {
    AnimEffect::HealNumber { x, y, amount, frame: 0 }
}

pub fn melee_slash(x: i32, y: i32) -> AnimEffect {
    AnimEffect::MeleeSlash { x, y, frame: 0 }
}

pub fn spell_impact(x: i32, y: i32, color: Color) -> AnimEffect {
    AnimEffect::SpellImpact { x, y, color, frame: 0 }
}

pub fn death_burst(x: i32, y: i32, color: Color, rng: &mut Rng) -> AnimEffect {
    let chars = ['*', '.', ',', '`', '\'', '"', '~'];
    let mut particles = Vec::new();
    for _ in 0..12 {
        let angle = (rng.range(0, 628) as f32) / 100.0;
        let speed = (rng.range(5, 20) as f32) / 10.0;
        particles.push(Particle {
            x: x as f32,
            y: y as f32,
            vx: angle.cos() * speed * 0.5,
            vy: angle.sin() * speed * 0.3,
            ch: chars[rng.range(0, chars.len() as i32 - 1) as usize],
            color,
            life: rng.range(4, 9) as u8,
        });
    }
    AnimEffect::ParticleBurst { particles, frame: 0 }
}

pub fn hit_spark(x: i32, y: i32, color: Color, rng: &mut Rng) -> AnimEffect {
    let chars = ['*', '+', 'x'];
    let mut particles = Vec::new();
    for _ in 0..5 {
        let angle = (rng.range(0, 628) as f32) / 100.0;
        let speed = (rng.range(3, 10) as f32) / 10.0;
        particles.push(Particle {
            x: x as f32,
            y: y as f32,
            vx: angle.cos() * speed * 0.4,
            vy: angle.sin() * speed * 0.2,
            ch: chars[rng.range(0, 2) as usize],
            color,
            life: rng.range(2, 5) as u8,
        });
    }
    AnimEffect::ParticleBurst { particles, frame: 0 }
}

pub fn screen_shake(intensity: u8) -> AnimEffect {
    AnimEffect::ScreenShake { intensity, frame: 0 }
}

pub fn boss_entrance(name: &str) -> AnimEffect {
    AnimEffect::BossEntrance { name: name.to_string(), frame: 0 }
}

pub fn zone_transition(name: &str) -> AnimEffect {
    AnimEffect::ZoneTransition { name: name.to_string(), frame: 0 }
}

pub fn cell_flash(x: i32, y: i32, ch: char, color: Color) -> AnimEffect {
    AnimEffect::CellFlash { x, y, ch, color, frame: 0 }
}

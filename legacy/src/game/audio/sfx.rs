//! Motor de efectos de sonido procedurales.
//!
//! Genera SFX cortos mediante síntesis: golpes, muertes, pociones,
//! pergaminos, enemigos (uno por tipo), ambiente dungeon, etc.
//! Todo generado por código, sin archivos de audio.

use rodio::source::Source;
use rodio::{OutputStream, OutputStreamHandle, Sink};
use std::time::Duration;

use crate::game::entity::entity::MonsterKind;

const SR: u32 = 44100;

// ══════════════════════════════════════════════════════
//  Tipos de efectos
// ══════════════════════════════════════════════════════

/// Todos los efectos de sonido disponibles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sfx {
    // Combate
    PlayerHit,         // Jugador golpea a enemigo
    PlayerMiss,        // Enemigo esquiva
    MonsterHit,        // Enemigo golpea al jugador
    PlayerDodge,       // Jugador esquiva
    MonsterDie,        // Monstruo muere
    PlayerDie,         // Jugador muere
    LevelUp,           // Subir de nivel

    // Items
    ItemPickup,        // Recoger / tomar item
    ItemDrop,          // Soltar item
    ItemEquip,         // Equipar
    ItemBreak,         // Objeto se rompe

    // Pociones
    DrinkPotion,       // Beber poción

    // Pergaminos
    ReadScroll,        // Leer pergamino
    Fireball,          // Scroll de fireball

    // Entorno
    DoorOpen,          // Abrir puerta
    Descend,           // Bajar escaleras
    ChestOpen,         // Abrir cofre

    // Comercio / herrero
    Coins,             // Comprar / vender
    AnvilHit,          // Reparar / mejorar en herrero

    // Encuentro con monstruo (sonido único por tipo)
    MonsterEncounter(MonsterKind),
}

// ══════════════════════════════════════════════════════
//  Generador de samples — efecto de un solo disparo
// ══════════════════════════════════════════════════════

struct OneShotSource {
    samples: Vec<f32>,
    pos: usize,
}

impl OneShotSource {
    fn new(samples: Vec<f32>) -> Self {
        Self { samples, pos: 0 }
    }
}

impl Iterator for OneShotSource {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        if self.pos < self.samples.len() {
            let s = self.samples[self.pos];
            self.pos += 1;
            Some(s)
        } else {
            None
        }
    }
}

impl Source for OneShotSource {
    fn current_frame_len(&self) -> Option<usize> {
        Some(self.samples.len() - self.pos)
    }
    fn channels(&self) -> u16 { 1 }
    fn sample_rate(&self) -> u32 { SR }
    fn total_duration(&self) -> Option<Duration> {
        Some(Duration::from_secs_f64(self.samples.len() as f64 / SR as f64))
    }
}

// ══════════════════════════════════════════════════════
//  Fuente de ambiente (loop infinito)
// ══════════════════════════════════════════════════════

struct AmbientSource {
    sample_idx: u64,
    phase1: f64,
    phase2: f64,
    phase3: f64,
}

impl AmbientSource {
    fn new() -> Self {
        Self { sample_idx: 0, phase1: 0.0, phase2: 0.0, phase3: 0.0 }
    }

    fn noise(sample: u64) -> f64 {
        let mut x = sample.wrapping_mul(0x9E3779B97F4A7C15);
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        x = x ^ (x >> 27);
        (x as f64 / u64::MAX as f64) * 2.0 - 1.0
    }
}

impl Iterator for AmbientSource {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        let dt = 1.0 / SR as f64;
        let t = self.sample_idx as f64 / SR as f64;

        // Drone grave oscilando lentamente (sub-bass ~30-40Hz con LFO).
        let lfo = (t * 0.07 * std::f64::consts::TAU).sin() * 0.3 + 0.5;
        let freq1 = 32.0 + lfo * 8.0;
        self.phase1 += freq1 * dt;
        let drone1 = (self.phase1 * std::f64::consts::TAU).sin() * 0.04;

        // Segunda voz: quinta arriba, muy tenue.
        let freq2 = freq1 * 1.5;
        self.phase2 += freq2 * dt;
        let drone2 = (self.phase2 * std::f64::consts::TAU).sin() * 0.015;

        // Wind noise filtrado (ruido con envolvente cíclica).
        let wind_env = ((t * 0.13 * std::f64::consts::TAU).sin() * 0.5 + 0.5) * 0.025;
        let raw_noise = Self::noise(self.sample_idx);
        // Filtro paso bajo simple (acumulador).
        self.phase3 = self.phase3 * 0.995 + raw_noise * 0.005;
        let wind = self.phase3 * wind_env;

        // Goteo de agua esporádico (clic agudo cada ~3-7 segundos).
        let drip_period = SR as u64 * 5; // ~5 segundos
        let drip_offset = (self.sample_idx % drip_period) as f64 / SR as f64;
        let drip = if drip_offset < 0.008 {
            let env = 1.0 - drip_offset / 0.008;
            let freq = 2200.0 + env * 1800.0;
            (drip_offset * freq * std::f64::consts::TAU).sin() * env * env * 0.06
        } else {
            0.0
        };

        // Segundo goteo desfasado.
        let drip2_period = SR as u64 * 7;
        let drip2_off = ((self.sample_idx + SR as u64 * 2) % drip2_period) as f64 / SR as f64;
        let drip2 = if drip2_off < 0.006 {
            let env = 1.0 - drip2_off / 0.006;
            let freq = 3000.0 + env * 1000.0;
            (drip2_off * freq * std::f64::consts::TAU).sin() * env * env * 0.04
        } else {
            0.0
        };

        self.sample_idx += 1;

        let out = (drone1 + drone2 + wind + drip + drip2) as f32;
        Some(out.clamp(-0.5, 0.5))
    }
}

impl Source for AmbientSource {
    fn current_frame_len(&self) -> Option<usize> { None }
    fn channels(&self) -> u16 { 1 }
    fn sample_rate(&self) -> u32 { SR }
    fn total_duration(&self) -> Option<Duration> { None }
}

// ══════════════════════════════════════════════════════
//  Funciones de síntesis para cada efecto
// ══════════════════════════════════════════════════════

fn sine(phase: f64) -> f64 {
    (phase * std::f64::consts::TAU).sin()
}

fn square(phase: f64) -> f64 {
    if phase.fract() < 0.5 { 0.8 } else { -0.8 }
}

fn triangle(phase: f64) -> f64 {
    let t = phase.fract();
    if t < 0.25 { t * 4.0 }
    else if t < 0.75 { 2.0 - t * 4.0 }
    else { t * 4.0 - 4.0 }
}

fn noise(sample: u64) -> f64 {
    let mut x = sample.wrapping_mul(0x9E3779B97F4A7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
    x = x ^ (x >> 27);
    (x as f64 / u64::MAX as f64) * 2.0 - 1.0
}

fn samples_for(secs: f64) -> usize {
    (SR as f64 * secs) as usize
}

/// Genera las muestras para un efecto dado.
fn synthesize(sfx: Sfx) -> Vec<f32> {
    match sfx {
        // ── Golpe del jugador: impacto metálico corto ──
        Sfx::PlayerHit => {
            let len = samples_for(0.15);
            let mut out = Vec::with_capacity(len);
            for i in 0..len {
                let t = i as f64 / SR as f64;
                let env = (1.0 - t / 0.15).max(0.0);
                let env = env * env;
                // Ruido de impacto + tono metálico.
                let hit = noise(i as u64) * 0.3 * env;
                let metal = sine(t * 800.0) * 0.4 * env + sine(t * 1200.0) * 0.2 * env;
                out.push(((hit + metal) * 0.7) as f32);
            }
            out
        }

        // ── Fallo: silbido de aire ──
        Sfx::PlayerMiss => {
            let len = samples_for(0.12);
            let mut out = Vec::with_capacity(len);
            let mut lp = 0.0f64;
            for i in 0..len {
                let t = i as f64 / SR as f64;
                let env = (1.0 - t / 0.12).max(0.0);
                let n = noise(i as u64);
                lp = lp * 0.92 + n * 0.08;
                let sweep = sine(t * (600.0 + t * 3000.0)) * 0.15 * env;
                out.push(((lp * 0.3 * env + sweep) * 0.5) as f32);
            }
            out
        }

        // ── Golpe del monstruo: impacto grave ──
        Sfx::MonsterHit => {
            let len = samples_for(0.18);
            let mut out = Vec::with_capacity(len);
            for i in 0..len {
                let t = i as f64 / SR as f64;
                let env = (1.0 - t / 0.18).max(0.0);
                let env = env * env;
                let thud = sine(t * 120.0) * 0.5 * env;
                let crack = noise(i as u64) * 0.35 * env * (1.0 - t * 8.0).max(0.0);
                out.push(((thud + crack) * 0.7) as f32);
            }
            out
        }

        // ── Esquivar: whoosh rápido agudo ──
        Sfx::PlayerDodge => {
            let len = samples_for(0.10);
            let mut out = Vec::with_capacity(len);
            let mut lp = 0.0f64;
            for i in 0..len {
                let t = i as f64 / SR as f64;
                let env = (1.0 - t / 0.10).max(0.0);
                let n = noise(i as u64);
                lp = lp * 0.88 + n * 0.12;
                out.push((lp * 0.4 * env) as f32);
            }
            out
        }

        // ── Muerte de monstruo: caída con eco ──
        Sfx::MonsterDie => {
            let len = samples_for(0.45);
            let mut out = Vec::with_capacity(len);
            for i in 0..len {
                let t = i as f64 / SR as f64;
                let env = (1.0 - t / 0.45).max(0.0);
                // Tono descendente.
                let freq = 300.0 - t * 500.0;
                let body = square(t * freq.max(40.0)) * 0.25 * env;
                let crumble = noise(i as u64) * 0.2 * env * env;
                let thud = sine(t * 60.0) * 0.3 * (1.0 - t * 4.0).max(0.0);
                out.push(((body + crumble + thud) * 0.6) as f32);
            }
            out
        }

        // ── Muerte del jugador: tono triste descendente largo ──
        Sfx::PlayerDie => {
            let len = samples_for(1.2);
            let mut out = Vec::with_capacity(len);
            for i in 0..len {
                let t = i as f64 / SR as f64;
                let env = (1.0 - t / 1.2).max(0.0);
                let env = env * env;
                // Tritono descendente — sonido ominoso.
                let f1 = 440.0 - t * 200.0;
                let f2 = 311.0 - t * 150.0; // Tritono (b5).
                let s = triangle(t * f1) * 0.2 + triangle(t * f2) * 0.15;
                let rumble = sine(t * 50.0) * 0.15 * env;
                out.push(((s * env + rumble) * 0.6) as f32);
            }
            out
        }

        // ── Level up: fanfarria corta ascendente ──
        Sfx::LevelUp => {
            let len = samples_for(0.6);
            let mut out = Vec::with_capacity(len);
            // Notas: D4, F4, A4, D5 (arpegio Dm).
            let notes = [293.66, 349.23, 440.0, 587.33];
            let note_dur = 0.15;
            for i in 0..len {
                let t = i as f64 / SR as f64;
                let note_idx = (t / note_dur).min(3.0) as usize;
                let note_t = t - note_idx as f64 * note_dur;
                let freq = notes[note_idx.min(3)];
                let env = (1.0 - note_t / note_dur).max(0.0);
                // Global fade.
                let global = if t > 0.45 { (1.0 - (t - 0.45) / 0.15).max(0.0) } else { 1.0 };
                let s = triangle(t * freq) * 0.3 + square(t * freq * 2.0) * 0.08;
                out.push(((s * env * global) * 0.6) as f32);
            }
            out
        }

        // ── Item pickup: "blip" corto ascendente ──
        Sfx::ItemPickup => {
            let len = samples_for(0.08);
            let mut out = Vec::with_capacity(len);
            for i in 0..len {
                let t = i as f64 / SR as f64;
                let env = (1.0 - t / 0.08).max(0.0);
                let freq = 600.0 + t * 4000.0;
                out.push((sine(t * freq) * 0.3 * env) as f32);
            }
            out
        }

        // ── Item drop: "blip" descendente ──
        Sfx::ItemDrop => {
            let len = samples_for(0.10);
            let mut out = Vec::with_capacity(len);
            for i in 0..len {
                let t = i as f64 / SR as f64;
                let env = (1.0 - t / 0.10).max(0.0);
                let freq = 800.0 - t * 5000.0;
                out.push((sine(t * freq.max(100.0)) * 0.25 * env) as f32);
            }
            out
        }

        // ── Equip: clic metálico ──
        Sfx::ItemEquip => {
            let len = samples_for(0.10);
            let mut out = Vec::with_capacity(len);
            for i in 0..len {
                let t = i as f64 / SR as f64;
                let env = (1.0 - t / 0.10).max(0.0);
                let env = env * env;
                let clink = sine(t * 2500.0) * 0.2 + sine(t * 3800.0) * 0.15;
                let tap = noise(i as u64) * 0.15 * (1.0 - t * 20.0).max(0.0);
                out.push(((clink * env + tap) * 0.5) as f32);
            }
            out
        }

        // ── Item break: crujido + crash ──
        Sfx::ItemBreak => {
            let len = samples_for(0.30);
            let mut out = Vec::with_capacity(len);
            for i in 0..len {
                let t = i as f64 / SR as f64;
                let env = (1.0 - t / 0.30).max(0.0);
                let crack = noise(i as u64) * 0.4 * env;
                let shatter = sine(t * 1500.0) * 0.15 * (1.0 - t * 6.0).max(0.0);
                let low = sine(t * 150.0) * 0.2 * env * env;
                out.push(((crack + shatter + low) * 0.6) as f32);
            }
            out
        }

        // ── Beber poción: burbujeo + gulp ──
        Sfx::DrinkPotion => {
            let len = samples_for(0.25);
            let mut out = Vec::with_capacity(len);
            for i in 0..len {
                let t = i as f64 / SR as f64;
                let env = (1.0 - t / 0.25).max(0.0);
                // Burbujas: FM synthesis rápida.
                let bubble_rate = 25.0;
                let bubble = sine(t * 400.0 + sine(t * bubble_rate) * 3.0) * 0.2;
                // Gulp grave.
                let gulp_env = if t < 0.05 { t / 0.05 }
                               else if t < 0.15 { 1.0 }
                               else { (1.0 - (t - 0.15) / 0.10).max(0.0) };
                let gulp = sine(t * 180.0) * 0.25 * gulp_env;
                out.push(((bubble * env + gulp) * 0.5) as f32);
            }
            out
        }

        // ── Leer pergamino: chispa mágica ──
        Sfx::ReadScroll => {
            let len = samples_for(0.30);
            let mut out = Vec::with_capacity(len);
            for i in 0..len {
                let t = i as f64 / SR as f64;
                let env = (1.0 - t / 0.30).max(0.0);
                // Shimmer: múltiples senos cercanos creando batimiento.
                let shimmer = sine(t * 1000.0) * 0.15
                    + sine(t * 1007.0) * 0.15
                    + sine(t * 1500.0) * 0.1;
                let sparkle = noise(i as u64) * 0.08 * env;
                out.push(((shimmer * env + sparkle) * 0.5) as f32);
            }
            out
        }

        // ── Fireball: explosión con crescendo ──
        Sfx::Fireball => {
            let len = samples_for(0.50);
            let mut out = Vec::with_capacity(len);
            for i in 0..len {
                let t = i as f64 / SR as f64;
                // Crescendo 0-0.1, luego explosión decay.
                let env = if t < 0.1 { t / 0.1 }
                          else { (1.0 - (t - 0.1) / 0.4).max(0.0) };
                let env = env * env;
                // Ruido grave para fuego.
                let fire = noise(i as u64) * 0.35 * env;
                let roar = sine(t * 80.0) * 0.25 * env;
                let crackle = noise(i as u64 ^ 0xDEAD) * 0.15 * env
                    * (if (i % 200) < 30 { 1.0 } else { 0.3 });
                out.push(((fire + roar + crackle) * 0.7) as f32);
            }
            out
        }

        // ── Abrir puerta: crujido de madera ──
        Sfx::DoorOpen => {
            let len = samples_for(0.20);
            let mut out = Vec::with_capacity(len);
            let mut lp = 0.0f64;
            for i in 0..len {
                let t = i as f64 / SR as f64;
                let env = if t < 0.03 { t / 0.03 }
                          else { (1.0 - (t - 0.03) / 0.17).max(0.0) };
                let n = noise(i as u64);
                lp = lp * 0.96 + n * 0.04;
                let creak = sine(t * (200.0 + t * 300.0)) * 0.15 * env;
                out.push(((lp * 0.25 * env + creak) * 0.5) as f32);
            }
            out
        }

        // ── Descender escaleras: pasos descendentes + eco grave ──
        Sfx::Descend => {
            let len = samples_for(0.50);
            let mut out = Vec::with_capacity(len);
            for i in 0..len {
                let t = i as f64 / SR as f64;
                // 4 pasos descendentes.
                let step_idx = (t / 0.12) as usize;
                let step_t = t - step_idx as f64 * 0.12;
                let step_env = (1.0 - step_t / 0.08).max(0.0);
                let step = if step_idx < 4 {
                    let freq = 300.0 - step_idx as f64 * 50.0;
                    noise(i as u64) * 0.2 * step_env * step_env
                        + sine(t * freq) * 0.1 * step_env
                } else {
                    0.0
                };
                // Eco grave.
                let echo_env = (1.0 - t / 0.50).max(0.0);
                let echo = sine(t * 55.0) * 0.08 * echo_env;
                out.push(((step + echo) * 0.6) as f32);
            }
            out
        }

        // ── Abrir cofre: bisagra + reveal ──
        Sfx::ChestOpen => {
            let len = samples_for(0.25);
            let mut out = Vec::with_capacity(len);
            for i in 0..len {
                let t = i as f64 / SR as f64;
                // Bisagra (sweep ascendente).
                let hinge_env = if t < 0.12 { 1.0 } else { (1.0 - (t - 0.12) / 0.08).max(0.0) };
                let hinge = sine(t * (300.0 + t * 1000.0)) * 0.15 * hinge_env;
                // Reveal sparkle.
                let reveal_env = if t > 0.10 { (1.0 - (t - 0.10) / 0.15).max(0.0) } else { 0.0 };
                let reveal = (sine(t * 1200.0) * 0.1 + sine(t * 1800.0) * 0.08) * reveal_env;
                out.push(((hinge + reveal) * 0.5) as f32);
            }
            out
        }

        // ── Monedas: tintineo metálico ──
        Sfx::Coins => {
            let len = samples_for(0.20);
            let mut out = Vec::with_capacity(len);
            for i in 0..len {
                let t = i as f64 / SR as f64;
                let env = (1.0 - t / 0.20).max(0.0);
                // Múltiples tonos agudos simulando monedas chocando.
                let c1 = sine(t * 3500.0) * 0.15;
                let c2 = sine(t * 4200.0) * 0.12;
                let c3 = sine(t * 5000.0) * 0.08;
                let jingle = (c1 + c2 + c3) * env;
                // Segundo golpe desfasado.
                let t2 = (t - 0.06).max(0.0);
                let env2 = (1.0 - t2 / 0.14).max(0.0);
                let j2 = (sine(t * 3800.0) * 0.1 + sine(t * 4500.0) * 0.08) * env2;
                out.push(((jingle + j2) * 0.5) as f32);
            }
            out
        }

        // ── Yunque: martillazo metálico ──
        Sfx::AnvilHit => {
            let len = samples_for(0.25);
            let mut out = Vec::with_capacity(len);
            for i in 0..len {
                let t = i as f64 / SR as f64;
                let env = (1.0 - t / 0.25).max(0.0);
                let strike = noise(i as u64) * 0.3 * (1.0 - t * 12.0).max(0.0);
                let ring = sine(t * 900.0) * 0.2 * env + sine(t * 1350.0) * 0.1 * env;
                let body = sine(t * 200.0) * 0.15 * env * env;
                out.push(((strike + ring + body) * 0.6) as f32);
            }
            out
        }

        // ── Encuentro con monstruo: sonido único por tipo ──
        Sfx::MonsterEncounter(kind) => synthesize_monster_encounter(kind),
    }
}

/// Sintetiza un sonido de encuentro único para cada tipo de monstruo.
fn synthesize_monster_encounter(kind: MonsterKind) -> Vec<f32> {
    match kind {
        // Rata: chillido agudo rápido.
        MonsterKind::Rat => {
            let len = samples_for(0.18);
            let mut out = Vec::with_capacity(len);
            for i in 0..len {
                let t = i as f64 / SR as f64;
                let env = (1.0 - t / 0.18).max(0.0);
                // Chillido con vibrato.
                let vib = sine(t * 40.0) * 200.0;
                let squeak = sine(t * (2800.0 + vib)) * 0.3 * env;
                let scratch = noise(i as u64) * 0.08 * env;
                out.push(((squeak + scratch) * 0.5) as f32);
            }
            out
        }

        // Goblin: gruñido malicioso.
        MonsterKind::Goblin => {
            let len = samples_for(0.25);
            let mut out = Vec::with_capacity(len);
            for i in 0..len {
                let t = i as f64 / SR as f64;
                let env = if t < 0.05 { t / 0.05 }
                          else { (1.0 - (t - 0.05) / 0.20).max(0.0) };
                // Gruñido grave con FM.
                let mod_sig = sine(t * 5.0) * 30.0;
                let growl = square(t * (120.0 + mod_sig)) * 0.25 * env;
                let nasal = sine(t * 350.0) * 0.1 * env;
                out.push(((growl + nasal) * 0.5) as f32);
            }
            out
        }

        // Orco: rugido gutural.
        MonsterKind::Orc => {
            let len = samples_for(0.35);
            let mut out = Vec::with_capacity(len);
            for i in 0..len {
                let t = i as f64 / SR as f64;
                let env = if t < 0.08 { t / 0.08 }
                          else { (1.0 - (t - 0.08) / 0.27).max(0.0) };
                let env = env * env;
                // Rugido grave profundo.
                let roar = square(t * 80.0) * 0.3 * env;
                let rumble = sine(t * 55.0) * 0.2 * env;
                let breath = noise(i as u64) * 0.12 * env;
                out.push(((roar + rumble + breath) * 0.6) as f32);
            }
            out
        }

        // Hobgoblin/Trasgo: pisotón + gruñido grave.
        MonsterKind::Hobgoblin => {
            let len = samples_for(0.40);
            let mut out = Vec::with_capacity(len);
            for i in 0..len {
                let t = i as f64 / SR as f64;
                // Pisotón (0-0.15).
                let stomp_env = (1.0 - t / 0.15).max(0.0);
                let stomp = sine(t * 40.0) * 0.35 * stomp_env * stomp_env
                    + noise(i as u64) * 0.2 * stomp_env;
                // Gruñido (0.12-0.40).
                let growl_env = if t > 0.12 { (1.0 - (t - 0.12) / 0.28).max(0.0) } else { 0.0 };
                let growl = square(t * 60.0) * 0.2 * growl_env;
                out.push(((stomp + growl) * 0.6) as f32);
            }
            out
        }

        // Esqueleto: huesos traqueteando.
        MonsterKind::Skeleton => {
            let len = samples_for(0.30);
            let mut out = Vec::with_capacity(len);
            for i in 0..len {
                let t = i as f64 / SR as f64;
                let env = (1.0 - t / 0.30).max(0.0);
                // Clics de huesos: tonos agudos intermitentes.
                let click_rate = 20.0; // 20 Hz = 20 clics/seg
                let click_phase = (t * click_rate).fract();
                let click_env = if click_phase < 0.15 { 1.0 - click_phase / 0.15 } else { 0.0 };
                let click = sine(t * 1800.0) * 0.2 * click_env;
                let rattle = noise(i as u64) * 0.12 * click_env;
                out.push(((click + rattle) * env * 0.5) as f32);
            }
            out
        }

        // Espectro: aullido etéreo con reverb.
        MonsterKind::Wraith => {
            let len = samples_for(0.50);
            let mut out = Vec::with_capacity(len);
            for i in 0..len {
                let t = i as f64 / SR as f64;
                let env = if t < 0.1 { t / 0.1 }
                          else { (1.0 - (t - 0.1) / 0.4).max(0.0) };
                // Aullido: sweep de frecuencia con armónicos.
                let freq = 300.0 + (t * 4.0 * std::f64::consts::PI).sin() * 150.0;
                let wail = sine(t * freq) * 0.2
                    + sine(t * freq * 1.5) * 0.1
                    + sine(t * freq * 2.0) * 0.05;
                let ghost = noise(i as u64) * 0.06 * env;
                out.push(((wail * env + ghost) * 0.5) as f32);
            }
            out
        }

        // Resto de monstruos: gruñido genérico corto.
        _ => {
            let len = samples_for(0.20);
            let mut out = Vec::with_capacity(len);
            for i in 0..len {
                let t = i as f64 / SR as f64;
                let env = (1.0 - t / 0.20).max(0.0);
                let growl = square(t * 100.0) * 0.2 * env;
                let hiss = noise(i as u64) * 0.1 * env;
                out.push(((growl + hiss) * 0.5) as f32);
            }
            out
        }
    }
}

// ══════════════════════════════════════════════════════
//  MOTOR DE EFECTOS DE SONIDO
// ══════════════════════════════════════════════════════

/// Motor de efectos de sonido. Maneja un OutputStreamHandle
/// y reproduce efectos procedurales en Sinks efímeros.
pub struct SfxEngine {
    _stream: OutputStream,
    handle: OutputStreamHandle,
    ambient_sink: Option<Sink>,
    volume: f32,
    /// Set de MonsterKind ya encontrados (para sonido de primer encuentro).
    encountered: [bool; 19],
}

impl SfxEngine {
    /// Inicializa el motor de SFX. Retorna None si falla el audio.
    pub fn start(volume: f32) -> Option<Self> {
        let (stream, handle) = OutputStream::try_default().ok()?;
        Some(Self {
            _stream: stream,
            handle,
            ambient_sink: None,
            volume,
            encountered: [false; 19],
        })
    }

    /// Ajusta el volumen [0.0, 1.0].
    pub fn set_volume(&mut self, vol: f32) {
        self.volume = vol.clamp(0.0, 1.0);
        if let Some(ref sink) = self.ambient_sink {
            sink.set_volume(self.volume * 0.5); // Ambiente más bajo.
        }
    }

    /// Reproduce un efecto de sonido.
    pub fn play(&self, sfx: Sfx) {
        if self.volume < 0.01 { return; }
        let samples = synthesize(sfx);
        if samples.is_empty() { return; }

        if let Ok(sink) = Sink::try_new(&self.handle) {
            sink.set_volume(self.volume);
            sink.append(OneShotSource::new(samples));
            sink.detach();
        }
    }

    /// Reproduce el sonido de encuentro si es la primera vez que se ve este monstruo.
    /// Retorna true si fue primer encuentro.
    pub fn play_encounter(&mut self, kind: MonsterKind) -> bool {
        let idx = kind as usize;
        if idx < self.encountered.len() && !self.encountered[idx] {
            self.encountered[idx] = true;
            self.play(Sfx::MonsterEncounter(kind));
            true
        } else {
            false
        }
    }

    /// Resetea los encuentros (para nueva partida).
    pub fn reset_encounters(&mut self) {
        self.encountered = [false; 19];
    }

    /// Inicia el sonido ambiente de dungeon (loop infinito).
    pub fn start_ambient(&mut self) {
        if self.volume < 0.01 { return; }
        // Detener ambient previo si existe.
        self.stop_ambient();
        if let Ok(sink) = Sink::try_new(&self.handle) {
            sink.set_volume(self.volume * 0.5);
            sink.append(AmbientSource::new());
            self.ambient_sink = Some(sink);
        }
    }

    /// Detiene el sonido ambiente.
    pub fn stop_ambient(&mut self) {
        if let Some(sink) = self.ambient_sink.take() {
            sink.stop();
        }
    }
}

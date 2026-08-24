/// Procedural audio — menu theme, zone dungeon music, and creature SFX.
///
/// Musical design: sparse, original compositions built around a single
/// melodic voice over quiet harmonic support.
/// Solitude and fear through space and restraint — not density.
///
/// All compositions are entirely original.

use super::synth::*;
#[cfg(not(target_arch = "wasm32"))]
use rodio::Source;
#[cfg(not(target_arch = "wasm32"))]
use std::time::Duration;

const SR_U32: u32 = SAMPLE_RATE;

/// A note event: (start_beat, duration_beats, midi_note, velocity 0..1).
type NoteEvent = (f32, f32, f32, f32);

/// Warm melodic oscillator: sine with a gentle 2nd harmonic.  Peak ≈ 1.0.
#[inline]
fn melody_osc(t: f32, freq: f32) -> f32 {
    sine(t * freq) * 0.80 + sine(t * freq * 2.0) * 0.20
}

// ══════════════════════════════════════════════════════════════════
//  Menu Theme — "Empty Halls"
//  Key: A minor | BPM: 40 | 64 beats (96 s)
//
//  A lone voice enters after four beats of silence and traces a
//  slow descent through A minor.  It climbs briefly toward C5,
//  settles, descends again, and fades — never quite resolving.
//  The pad holds open fifths; the bass is a single, sustained A.
// ══════════════════════════════════════════════════════════════════

const MENU_BPM: f32 = 40.0;
const MENU_SPB: f32 = 60.0 / MENU_BPM;
const MENU_BEATS: f32 = 64.0;

/// The single melodic voice.
fn menu_melody() -> Vec<NoteEvent> {
    vec![
        // First phrase — descent A4 → E4
        ( 4.0,  5.0, 69.0, 0.30),  // A4  — opens after silence
        ( 9.0,  3.0, 67.0, 0.27),  // G4
        (12.0,  4.0, 65.0, 0.28),  // F4
        (16.0,  7.0, 64.0, 0.25),  // E4  — long hold, suspended fear
        // Ascent and return
        (23.0,  3.0, 65.0, 0.26),  // F4
        (26.0,  4.0, 69.0, 0.29),  // A4  — back home
        (30.0,  4.0, 72.0, 0.27),  // C5  — soaring moment
        (34.0,  3.0, 71.0, 0.24),  // B4  — natural leading tone
        (37.0,  6.0, 69.0, 0.26),  // A4  — settle
        // Final phrase — descent to rest
        (43.0,  4.0, 67.0, 0.24),  // G4
        (47.0,  5.0, 64.0, 0.23),  // E4  — nadir again
        (52.0,  5.0, 65.0, 0.25),  // F4
        (57.0,  7.0, 69.0, 0.22),  // A4  — held close, fades into loop
    ]
}

/// Quiet pad: open fifths only (Am / F / G / Am) — stark, archaic.
fn menu_pad() -> Vec<NoteEvent> {
    vec![
        // Am — A2 + E3
        ( 0.0, 16.0, 45.0, 0.16),
        ( 0.0, 16.0, 52.0, 0.11),
        // F  — F2 + C3
        (16.0, 16.0, 41.0, 0.14),
        (16.0, 16.0, 48.0, 0.10),
        // G  — G2 + D3
        (32.0, 16.0, 43.0, 0.13),
        (32.0, 16.0, 50.0, 0.09),
        // Am return
        (48.0, 16.0, 45.0, 0.16),
        (48.0, 16.0, 52.0, 0.11),
    ]
}

/// Deep pedal bass.
fn menu_bass() -> Vec<NoteEvent> {
    vec![
        ( 0.0, 32.0, 33.0, 0.36),  // A1 — tonic pedal
        (32.0, 16.0, 31.0, 0.33),  // G1
        (48.0, 16.0, 33.0, 0.36),  // A1
    ]
}

pub struct MenuTheme {
    sample_idx: u64,
    loop_samples: u64,
    melody: Vec<NoteEvent>,
    pad: Vec<NoteEvent>,
    bass: Vec<NoteEvent>,
    reverb_l: SimpleReverb,
    reverb_r: SimpleReverb,
    bass_lp: LowPass,
    right_channel: bool,
    cached_left: f32,
    cached_right: f32,
}

impl MenuTheme {
    pub fn new() -> Self {
        let loop_samples = (MENU_BEATS * MENU_SPB * SR) as u64;
        Self {
            sample_idx: 0,
            loop_samples,
            melody: menu_melody(),
            pad:    menu_pad(),
            bass:   menu_bass(),
            reverb_l: SimpleReverb::new(390.0, 0.44, 0.46),
            reverb_r: SimpleReverb::new(440.0, 0.42, 0.46),
            bass_lp:  LowPass::new(90.0),
            right_channel: false,
            cached_left: 0.0,
            cached_right: 0.0,
        }
    }

    fn synthesize_frame(&mut self) -> (f32, f32) {
        let idx = self.sample_idx % self.loop_samples;
        let t = idx as f32 / SR;
        let mut l = 0.0f32;
        let mut r = 0.0f32;

        // Melody — warm, slightly left of centre
        for &(sb, db, note, vel) in &self.melody {
            let env = Adsr { attack: 0.8, decay: 0.4, sustain: 0.72, release: 2.8 };
            let nt = t - sb * MENU_SPB;
            let nd = db * MENU_SPB;
            if nt < 0.0 || nt > env.total(nd) { continue; }
            let e = env.at(nt, nd) * vel;
            let s = melody_osc(nt, midi_to_freq(note)) * e;
            l += s * 0.54; r += s * 0.46;
        }

        // Pad — very quiet open-fifth organ strings
        for &(sb, db, note, vel) in &self.pad {
            let env = Adsr { attack: 3.5, decay: 1.0, sustain: 0.72, release: 4.5 };
            let nt = t - sb * MENU_SPB;
            let nd = db * MENU_SPB;
            if nt < 0.0 || nt > env.total(nd) { continue; }
            let e = env.at(nt, nd) * vel;
            let freq = midi_to_freq(note);
            let s = organ_string(nt * freq, nt * freq * 1.0032) * e;
            l += s * 0.48; r += s * 0.52;
        }

        // Bass — sum then filter once
        let mut bass_mix = 0.0f32;
        for &(sb, db, note, vel) in &self.bass {
            let env = Adsr { attack: 6.0, decay: 1.5, sustain: 0.80, release: 7.0 };
            let nt = t - sb * MENU_SPB;
            let nd = db * MENU_SPB;
            if nt < 0.0 || nt > env.total(nd) { continue; }
            let e = env.at(nt, nd) * vel;
            bass_mix += sine(nt * midi_to_freq(note)) * e;
        }
        let bf = self.bass_lp.process(bass_mix);
        l += bf; r += bf;

        l *= 0.30; r *= 0.30;
        l = self.reverb_l.process(l); r = self.reverb_r.process(r);
        (soft_clip(l), soft_clip(r))
    }
}

impl Iterator for MenuTheme {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        if !self.right_channel {
            let (lv, rv) = self.synthesize_frame();
            self.cached_left  = lv;
            self.cached_right = rv;
            self.right_channel = true;
            self.sample_idx += 1;
            Some(lv)
        } else {
            self.right_channel = false;
            Some(self.cached_right)
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Source for MenuTheme {
    fn current_frame_len(&self) -> Option<usize> { None }
    fn channels(&self) -> u16 { 2 }
    fn sample_rate(&self) -> u32 { SR_U32 }
    fn total_duration(&self) -> Option<Duration> { None }
}

// ══════════════════════════════════════════════════════════════════
//  Zone Themes
// ══════════════════════════════════════════════════════════════════
//
//  Zone 0 — Sewer: "The Dripping Dark"
//    E Phrygian | 44 BPM | 48 beats (~65 s)
//    A single melodic voice on E moves one semitone to F (Phrygian b2)
//    and back — that half-step feels wrong, like something watching.
//    A sustained E1 drone holds for the entire loop.
//
//  Zone 1 — Mines: "Stone Memory"
//    C minor | 52 BPM | 48 beats (~55 s)
//    More grounded, honest.  The melody ascends to G3, holds, falls
//    back.  A heavier feel — the weight of stone overhead.
//
//  Zone 2 — Necropolis: "Last Light"
//    D minor | 36 BPM | 64 beats (~107 s)
//    The most developed.  A choir voice sings a slow two-phrase song.
//    Phrase one descends to A3 (held seven beats, profound fear).
//    Phrase two soars briefly to F4 then falls back to a final long A3.
//    On the two longest notes a second voice enters a third below,
//    creating one moment of quiet, bittersweet harmony.
// ══════════════════════════════════════════════════════════════════

// ── Zone 0: Sewer ── E Phrygian ───────────────────────────────────

fn sewer_melody() -> Vec<NoteEvent> {
    vec![
        ( 0.0,  6.0, 52.0, 0.28),  // E3 — tonic, opens in silence
        ( 6.0,  4.0, 53.0, 0.25),  // F3 — Phrygian b2: the wrong note
        (10.0,  5.0, 52.0, 0.27),  // E3 — returns
        (15.0,  4.0, 50.0, 0.24),  // D3 — descends
        (19.0,  5.0, 48.0, 0.23),  // C3 — darker still
        (24.0,  6.0, 52.0, 0.27),  // E3 — climbs back
        (30.0,  3.0, 53.0, 0.22),  // F3 — Phrygian echo
        (33.0,  7.0, 52.0, 0.26),  // E3 — long hold, oppressive weight
        (40.0,  4.0, 50.0, 0.23),  // D3
        (44.0,  4.0, 52.0, 0.22),  // E3 — close
    ]
}

/// Pad: Em drone and Fm (Phrygian II) — barely audible open fifths.
fn sewer_pad() -> Vec<NoteEvent> {
    vec![
        // Em: E2 + B2
        ( 0.0, 24.0, 40.0, 0.13),
        ( 0.0, 24.0, 47.0, 0.09),
        // Fm (Phrygian II): F2 + C3
        (24.0, 24.0, 41.0, 0.12),
        (24.0, 24.0, 48.0, 0.08),
    ]
}

fn sewer_bass() -> Vec<NoteEvent> {
    vec![
        ( 0.0, 48.0, 28.0, 0.42),  // E1 — drone for the entire loop
    ]
}

// ── Zone 1: Mines ── C minor ──────────────────────────────────────

fn mines_melody() -> Vec<NoteEvent> {
    vec![
        ( 0.0,  3.0, 48.0, 0.30),  // C3 — solid start
        ( 3.0,  4.0, 51.0, 0.27),  // Eb3
        ( 7.0,  3.0, 53.0, 0.28),  // F3
        (10.0,  5.0, 55.0, 0.26),  // G3 — peak, pause here
        (15.0,  3.0, 53.0, 0.26),  // F3 — falling
        (18.0,  4.0, 51.0, 0.26),  // Eb3
        (22.0,  5.0, 48.0, 0.29),  // C3 — solid landing
        (27.0,  4.0, 46.0, 0.25),  // Bb2 — dips below root (burden)
        (31.0,  4.0, 48.0, 0.27),  // C3 — rises again
        (35.0,  4.0, 51.0, 0.26),  // Eb3
        (39.0,  4.0, 53.0, 0.25),  // F3
        (43.0,  5.0, 48.0, 0.26),  // C3 — final rest
    ]
}

/// Pad: Cm and Bb — simple, honest chords.
fn mines_pad() -> Vec<NoteEvent> {
    vec![
        // Cm: C2 + G2
        ( 0.0, 12.0, 36.0, 0.15),
        ( 0.0, 12.0, 43.0, 0.11),
        // Bb: Bb1 + F2
        (12.0, 12.0, 34.0, 0.14),
        (12.0, 12.0, 41.0, 0.10),
        // Cm
        (24.0, 12.0, 36.0, 0.15),
        (24.0, 12.0, 43.0, 0.11),
        // G: G1 + D2  (leading back to Cm on the loop)
        (36.0, 12.0, 31.0, 0.13),
        (36.0, 12.0, 38.0, 0.09),
    ]
}

fn mines_bass() -> Vec<NoteEvent> {
    vec![
        ( 0.0, 24.0, 36.0, 0.40),  // C1
        (24.0, 12.0, 34.0, 0.37),  // Bb0
        (36.0, 12.0, 31.0, 0.36),  // G1
    ]
}

// ── Zone 2: Necropolis ── D minor ─────────────────────────────────

fn necro_melody() -> Vec<NoteEvent> {
    vec![
        // First phrase — D4 descends to A3
        ( 0.0,  5.0, 62.0, 0.28),  // D4 — tonic, certain and clear
        ( 5.0,  4.0, 60.0, 0.25),  // C4
        ( 9.0,  5.0, 58.0, 0.26),  // Bb3
        (14.0,  7.0, 57.0, 0.24),  // A3 — nadir; held, profound fear
        // Climbs back
        (21.0,  4.0, 58.0, 0.25),  // Bb3
        (25.0,  4.0, 60.0, 0.26),  // C4
        (29.0,  3.0, 62.0, 0.26),  // D4 — brief return; rest before phrase 2
        // Second phrase — rises to F4 then falls to A3
        (34.0,  5.0, 65.0, 0.28),  // F4 — soaring, one moment of height
        (39.0,  3.0, 64.0, 0.25),  // E4 — passing tension
        (42.0,  4.0, 62.0, 0.26),  // D4
        (46.0,  4.0, 60.0, 0.25),  // C4
        (50.0,  5.0, 58.0, 0.24),  // Bb3
        (55.0,  9.0, 57.0, 0.22),  // A3 — final long fade; loops back to D4
    ]
}

/// Sparse two-voice harmony — enters only on the two longest held notes.
/// A third below the melody: creates one quiet bittersweet moment each phrase.
fn necro_harmony() -> Vec<NoteEvent> {
    vec![
        (14.0,  7.0, 53.0, 0.18),  // F3 below A3 — major third, tender
        (50.0,  5.0, 55.0, 0.16),  // G3 below Bb3 — minor third, sad
        (55.0,  9.0, 53.0, 0.16),  // F3 below A3 — echoes the first phrase
    ]
}

/// Pad: bare fifths only — no thirds, ancient and stark.
fn necro_pad() -> Vec<NoteEvent> {
    vec![
        // Dm: D2 + A2
        ( 0.0, 16.0, 38.0, 0.15),
        ( 0.0, 16.0, 45.0, 0.11),
        // Bb: Bb1 + F2
        (16.0, 16.0, 34.0, 0.13),
        (16.0, 16.0, 41.0, 0.09),
        // Dm
        (32.0, 16.0, 38.0, 0.15),
        (32.0, 16.0, 45.0, 0.11),
        // Cm (subdominant area — leading to Am for the final long A)
        (48.0, 16.0, 36.0, 0.13),
        (48.0, 16.0, 43.0, 0.09),
    ]
}

fn necro_bass() -> Vec<NoteEvent> {
    vec![
        ( 0.0, 16.0, 26.0, 0.40),  // D1
        (16.0, 16.0, 22.0, 0.36),  // Bb0
        (32.0, 16.0, 26.0, 0.40),  // D1
        (48.0, 16.0, 24.0, 0.37),  // C1 — unresolved, loops back to D
    ]
}

// ══════════════════════════════════════════════════════════════════
//  ZoneTheme struct
// ══════════════════════════════════════════════════════════════════

pub struct ZoneTheme {
    sample_idx: u64,
    loop_samples: u64,
    zone: u8,
    spb: f32,
    melody: Vec<NoteEvent>,
    harmony: Vec<NoteEvent>,
    pad: Vec<NoteEvent>,
    bass: Vec<NoteEvent>,
    reverb_l: SimpleReverb,
    reverb_r: SimpleReverb,
    bass_lp: LowPass,
    right_channel: bool,
    cached_left: f32,
    cached_right: f32,
}

impl ZoneTheme {
    pub fn new(zone: u8) -> Self {
        let (bpm, beats) = match zone {
            0 => (44.0_f32, 48.0_f32),
            1 => (52.0_f32, 48.0_f32),
            _ => (36.0_f32, 64.0_f32),
        };
        let spb = 60.0 / bpm;
        let loop_samples = (beats * spb * SR) as u64;

        let (melody, harmony, pad, bass) = match zone {
            0 => (sewer_melody(), vec![], sewer_pad(), sewer_bass()),
            1 => (mines_melody(), vec![], mines_pad(), mines_bass()),
            _ => (necro_melody(), necro_harmony(), necro_pad(), necro_bass()),
        };

        // Reverb character per zone
        let (rev_ms, rev_fb, rev_wet) = match zone {
            0 => (520.0_f32, 0.54_f32, 0.58_f32),  // dripping cave
            1 => (240.0_f32, 0.30_f32, 0.35_f32),  // stone room
            _ => (680.0_f32, 0.56_f32, 0.60_f32),  // vast darkness
        };

        Self {
            sample_idx: 0,
            loop_samples,
            zone,
            spb,
            melody,
            harmony,
            pad,
            bass,
            reverb_l: SimpleReverb::new(rev_ms,        rev_fb,        rev_wet),
            reverb_r: SimpleReverb::new(rev_ms + 55.0, rev_fb - 0.02, rev_wet),
            bass_lp:  LowPass::new(100.0),
            right_channel: false,
            cached_left: 0.0,
            cached_right: 0.0,
        }
    }

    fn synthesize_frame(&mut self) -> (f32, f32) {
        let idx = self.sample_idx % self.loop_samples;
        let t = idx as f32 / SR;
        let spb = self.spb;
        let mut l = 0.0f32;
        let mut r = 0.0f32;

        // Melody — choir voice for Necropolis, warm sine for others
        for &(sb, db, note, vel) in &self.melody {
            let env = Adsr { attack: 0.9, decay: 0.5, sustain: 0.72, release: 3.0 };
            let nt = t - sb * spb;
            let nd = db * spb;
            if nt < 0.0 || nt > env.total(nd) { continue; }
            let e = env.at(nt, nd) * vel;
            let s = if self.zone == 2 {
                choir(nt, midi_to_freq(note)) * e
            } else {
                melody_osc(nt, midi_to_freq(note)) * e
            };
            l += s * 0.52; r += s * 0.48;
        }

        // Harmony (zone 2 only — sparse second voice)
        for &(sb, db, note, vel) in &self.harmony {
            let env = Adsr { attack: 1.5, decay: 0.5, sustain: 0.68, release: 3.5 };
            let nt = t - sb * spb;
            let nd = db * spb;
            if nt < 0.0 || nt > env.total(nd) { continue; }
            let e = env.at(nt, nd) * vel;
            let s = melody_osc(nt, midi_to_freq(note)) * e;
            l += s * 0.46; r += s * 0.54;
        }

        // Pad — quiet open-fifth organ strings
        for &(sb, db, note, vel) in &self.pad {
            let env = Adsr { attack: 3.0, decay: 1.0, sustain: 0.70, release: 4.0 };
            let nt = t - sb * spb;
            let nd = db * spb;
            if nt < 0.0 || nt > env.total(nd) { continue; }
            let e = env.at(nt, nd) * vel;
            let freq = midi_to_freq(note);
            let s = organ_string(nt * freq, nt * freq * 1.0032) * e;
            l += s * 0.48; r += s * 0.52;
        }

        // Bass — sum then filter once
        let mut bass_mix = 0.0f32;
        for &(sb, db, note, vel) in &self.bass {
            let env = Adsr { attack: 5.0, decay: 1.5, sustain: 0.78, release: 6.0 };
            let nt = t - sb * spb;
            let nd = db * spb;
            if nt < 0.0 || nt > env.total(nd) { continue; }
            let e = env.at(nt, nd) * vel;
            bass_mix += sine(nt * midi_to_freq(note)) * e;
        }
        let bf = self.bass_lp.process(bass_mix);
        l += bf; r += bf;

        l *= 0.30; r *= 0.30;
        l = self.reverb_l.process(l); r = self.reverb_r.process(r);
        (soft_clip(l), soft_clip(r))
    }
}

impl Iterator for ZoneTheme {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        if !self.right_channel {
            let (lv, rv) = self.synthesize_frame();
            self.cached_left  = lv;
            self.cached_right = rv;
            self.right_channel = true;
            self.sample_idx += 1;
            Some(lv)
        } else {
            self.right_channel = false;
            Some(self.cached_right)
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Source for ZoneTheme {
    fn current_frame_len(&self) -> Option<usize> { None }
    fn channels(&self) -> u16 { 2 }
    fn sample_rate(&self) -> u32 { SR_U32 }
    fn total_duration(&self) -> Option<Duration> { None }
}

// ══════════════════════════════════════════════════════════════════
//  Creature SFX — short procedural sounds per creature type
// ══════════════════════════════════════════════════════════════════

/// Creature SFX IDs (mapped from MonsterKind ordinals):
///   0 = Rat, 1 = Centipede, 2 = Slime, 3 = Toad, 4 = Crocodile,
///   5 = Snake, 6 = Goblin, 7 = Kobold, 8 = Spider, 9 = Bat,
///  10 = Hobgoblin, 11 = Orc, 12 = Troll, 13 = Skeleton, 14 = Zombie,
///  15 = Wraith, 16 = Ghoul, 17 = Specter, 18 = Lich, 19 = DarkKnight,
///  20 = RatKing, 21 = HobgoblinKing, 22 = CursedNecromancer.
pub struct CreatureSfx {
    sample_idx: u64,
    total_samples: u64,
    creature_id: u8,
    right_channel: bool,
    cached_left: f32,
    cached_right: f32,
}

impl CreatureSfx {
    pub fn new(creature_id: u8) -> Self {
        let dur_secs: f64 = match creature_id {
            0..=5 => 0.3,
            6..=12 => 0.4,
            _ => 0.5,
        };
        Self {
            sample_idx: 0,
            total_samples: (dur_secs * SR as f64) as u64,
            creature_id,
            right_channel: false,
            cached_left: 0.0,
            cached_right: 0.0,
        }
    }

    fn synthesize_frame(&self) -> (f32, f32) {
        let t = self.sample_idx as f32 / SR;
        let dur = self.total_samples as f32 / SR;
        let env = if t < 0.01 { t / 0.01 } else { ((dur - t) / dur).max(0.0) };

        let sample = match self.creature_id {
            0 | 20 => {
                let freq = 1800.0 + 400.0 * sine(t * 12.0);
                sine(t * freq) * 0.5 * env
            }
            1 => {
                let click = ((t * 40.0).fract() < 0.1) as i32 as f32;
                triangle(t * 2000.0) * click * 0.4 * env
            }
            2 => {
                let freq = 120.0 + 80.0 * sine(t * 6.0);
                sine(t * freq) * 0.5 * env
            }
            3 => {
                let freq = if t < dur * 0.5 { 200.0 } else { 160.0 };
                sine(t * freq) * 0.45 * env
            }
            4 => {
                let snap = if t < 0.05 { triangle(t * 600.0) * 0.6 } else { 0.0 };
                (snap + sine(t * 60.0) * 0.4) * env
            }
            5 => {
                let p = t * 4000.0;
                (sine(p) * 0.3 + sine(p * 1.47) * 0.2 + sine(p * 2.13) * 0.15) * env
            }
            6 | 10 => {
                let freq = 150.0 - 30.0 * t;
                (sine(t * freq) * 0.5 + triangle(t * freq * 0.5) * 0.3) * env
            }
            7 => {
                let freq = 400.0 + 200.0 * sine(t * 20.0);
                sine(t * freq) * 0.45 * env
            }
            8 => {
                let click = ((t * 30.0).fract() < 0.15) as i32 as f32;
                sine(t * 3000.0) * click * 0.35 * env
            }
            9 => {
                let freq = 2500.0 - 1500.0 * (t / dur);
                sine(t * freq) * 0.4 * env
            }
            11 => {
                let freq = 100.0 + 20.0 * sine(t * 5.0);
                (sine(t * freq) * 0.5 + sine(t * freq * 3.0) * 0.15) * env
            }
            12 => {
                let thud = if t < 0.08 { sine(t * 50.0) * 0.6 } else { 0.0 };
                (thud + sine(t * 80.0) * 0.4) * env
            }
            13 => {
                let rattle = ((t * 25.0).fract() < 0.2) as i32 as f32;
                triangle(t * 1500.0) * rattle * 0.4 * env
            }
            14 => {
                let freq = 90.0 + 15.0 * sine(t * 2.0);
                sine(t * freq) * 0.5 * env
            }
            15 | 17 => {
                let freq = 300.0 + 400.0 * (t / dur);
                sine(t * freq) * 0.35 * env
            }
            16 => {
                let freq = 120.0 - 20.0 * sine(t * 8.0);
                (sine(t * freq) * 0.4 + triangle(t * freq * 2.0) * 0.2) * env
            }
            18 | 22 => {
                (sine(t * 200.0) * 0.3 + sine(t * 300.0) * 0.2 + sine(t * 400.0) * 0.15) * env
            }
            19 => {
                triangle(t * 800.0) * 0.5 * env * (1.0 - t / dur)
            }
            21 => {
                let freq = 80.0 + 40.0 * sine(t * 3.0);
                (sine(t * freq) * 0.55 + sine(t * freq * 3.0) * 0.2) * env
            }
            _ => sine(t * 300.0) * 0.3 * env,
        };

        let pan = (self.creature_id as f32 * 0.1).sin() * 0.2;
        (soft_clip(sample * (0.5 - pan)), soft_clip(sample * (0.5 + pan)))
    }
}

impl Iterator for CreatureSfx {
    type Item = f32;
    fn next(&mut self) -> Option<f32> {
        if self.sample_idx >= self.total_samples && !self.right_channel {
            return None;
        }
        if !self.right_channel {
            let (lv, rv) = self.synthesize_frame();
            self.cached_left  = lv;
            self.cached_right = rv;
            self.right_channel = true;
            self.sample_idx += 1;
            Some(lv)
        } else {
            self.right_channel = false;
            Some(self.cached_right)
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl Source for CreatureSfx {
    fn current_frame_len(&self) -> Option<usize> { None }
    fn channels(&self) -> u16 { 2 }
    fn sample_rate(&self) -> u32 { SR_U32 }
    fn total_duration(&self) -> Option<Duration> {
        Some(Duration::from_secs_f32(self.total_samples as f32 / SR))
    }
}

//! Motor de música procedural 8-bit estilo Dungeon Synth Medieval.
//!
//! Genera audio en tiempo real: osciladores cuadrada, triangular,
//! pulso, sierra suave y ruido. Progresión extendida en re menor
//! con melodías épicas, contra-melodía, cuernos y percusión.

use rodio::source::Source;
use rodio::{OutputStream, OutputStreamHandle, Sink};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;

// ══════════════════════════════════════════════════════
//  CONSTANTES MUSICALES
// ══════════════════════════════════════════════════════

const SAMPLE_RATE: u32 = 44100;
const BPM: f64 = 72.0;
const SAMPLES_PER_BEAT: f64 = SAMPLE_RATE as f64 * 60.0 / BPM;

// Frecuencias en re menor (D minor) — varias octavas.
const G1: f64 = 49.00;
const A1: f64 = 55.00;
const BB1: f64 = 58.27;
const C2: f64 = 65.41;
const D2: f64 = 73.42;
const A2: f64 = 110.00;
const BB2: f64 = 116.54;
const C3: f64 = 130.81;
const D3: f64 = 146.83;
const G3: f64 = 196.00;
const A3: f64 = 220.00;
const BB3: f64 = 233.08;
const C4: f64 = 261.63;
const D4: f64 = 293.66;
const E4: f64 = 329.63;
const F4: f64 = 349.23;
const G4: f64 = 392.00;
const A4: f64 = 440.00;
const BB4: f64 = 466.16;
const C5: f64 = 523.25;
const D5: f64 = 587.33;

// Silencio.
const REST: f64 = 0.0;

// ══════════════════════════════════════════════════════
//  PATRONES (Progresión medieval extendida)
// ══════════════════════════════════════════════════════

// Bajo: 32 beats (8 compases) — Dm | Dm | Gm | Gm | Bb | C | Dm | Am
const BASS_PATTERN: [f64; 32] = [
    D2,  D2,  D2,  D2,     // i   (Dm)
    D2,  D2,  D2,  D2,     // i   (Dm)
    G1,  G1,  G1,  G1,     // iv  (Gm)
    G1,  G1,  G1,  G1,     // iv  (Gm)
    BB1, BB1, BB1, BB1,     // bVI (Bb)
    C2,  C2,  C2,  C2,     // bVII (C)
    D2,  D2,  D2,  D2,     // i   (Dm)
    A1,  A1,  A1,  A1,     // v   (Am)
];

// Melodía principal: 64 beats (2 secciones de 32).
// Sección A: frase épica ascendente. Sección B: respuesta marcial.
const MELODY_PATTERN: [f64; 128] = [
    // ── Sección A: ascenso épico ──
    D4,  REST, F4,  REST,    A4,  REST, REST, G4,     // Dm: D-F | A...G
    F4,  REST, D4,  REST,    REST,REST, REST, REST,    // resolve D
    G4,  REST, BB4, REST,    A4,  REST, G4,  REST,     // Gm: G-Bb-A-G
    F4,  REST, D4,  REST,    REST,REST, REST, REST,    // fall to D
    BB3, REST, D4,  REST,    F4,  REST, G4,  A4,       // Bb: Bb-D-F-G-A
    C4,  REST, E4,  REST,    G4,  REST, REST, REST,    // C: C-E-G
    A4,  REST, G4,  F4,      D4,  REST, F4,  REST,    // Dm: descenso
    E4,  REST, C4,  REST,    A3,  REST, REST, REST,    // Am: resolve

    // ── Sección B: marcha medieval ──
    D4,  D4,  REST, REST,    F4,  REST, A4,  REST,    // Dm: doble golpe
    A4,  REST, BB4, REST,    A4,  G4,  F4,  REST,     // ornamental
    G4,  REST, D4,  REST,    BB3, REST, G3,  REST,     // Gm: caída
    BB3, REST, D4,  REST,    G4,  REST, REST, REST,    // ascenso
    F4,  REST, D4,  F4,      BB4, REST, REST, A4,      // Bb: salto
    G4,  REST, E4,  REST,    C4,  REST, REST, REST,    // C: descenso
    D4,  REST, F4,  REST,    A4,  REST, D5,  REST,     // Dm: triunfal hasta D5
    C5,  REST, A4,  REST,    D4,  REST, REST, REST,    // Am→Dm: resolución
];

// Contra-melodía: acentos agudos dispersos (64 beats).
const COUNTER_PATTERN: [f64; 128] = [
    // Sección A
    REST,REST,REST,REST,    D5,  REST,REST,REST,       // D5 accent
    REST,REST,REST,REST,    A4,  REST,REST,REST,       // A4 answer
    REST,REST,REST,REST,    REST,REST,D5,  REST,       // D5
    REST,REST,REST,REST,    REST,REST,REST,REST,
    REST,REST,REST,REST,    REST,REST,REST,REST,
    REST,REST,REST,REST,    G4,  REST,REST,REST,       // G4
    REST,REST,REST,REST,    REST,REST,REST,REST,
    REST,REST,REST,REST,    REST,REST,REST,REST,
    // Sección B
    REST,REST,REST,REST,    REST,REST,D5,  REST,
    REST,REST,REST,REST,    REST,REST,REST,REST,
    REST,REST,REST,REST,    BB4, REST,REST,REST,
    REST,REST,REST,REST,    REST,REST,REST,REST,
    REST,REST,REST,REST,    REST,REST,REST,REST,
    REST,REST,REST,REST,    C5,  REST,REST,REST,
    REST,REST,REST,REST,    REST,REST,REST,REST,
    REST,REST,REST,REST,    D5,  REST,REST,REST,       // D5 final
];

// Cuernos / fanfarria: 32 beats — notas sostenidas al inicio de frase.
const HORN_PATTERN: [f64; 32] = [
    D3,  D3,  D3,  REST,    REST,REST,REST,REST,       // Dm fanfarria
    G3,  G3,  G3,  REST,    REST,REST,REST,REST,       // Gm fanfarria
    BB2, BB2, BB2, REST,    C3,  C3,  C3,  REST,       // Bb → C
    D3,  D3,  D3,  REST,    A2,  A2,  REST, REST,      // Dm → Am
];

// Arpegios por acorde (6 notas cada uno).
const ARP_DM: [f64; 6] = [D4, F4, A4, D5, A4, F4];    // Dm
const ARP_GM: [f64; 6] = [G3, BB3, D4, G4, D4, BB3];  // Gm
const ARP_BB: [f64; 6] = [BB3, D4, F4, BB4, F4, D4];  // Bb
const ARP_C:  [f64; 6] = [C4, E4, G4, C5, G4, E4];    // C
const ARP_AM: [f64; 6] = [A3, C4, E4, A4, E4, C4];    // Am

// Patrón de percusión (por beat mod 8): golpe en 1, 4, 5.
const PERC_HITS: [bool; 8] = [true, false, false, true, true, false, false, false];

// ══════════════════════════════════════════════════════
//  SINTETIZADOR
// ══════════════════════════════════════════════════════

/// Fuente de audio procedural que genera dungeon synth 8-bit medieval.
pub struct DungeonSynth {
    sample_idx: u64,
    /// Shared mood state: lower 16 bits = depth, upper 16 bits = visible enemy count.
    mood: Arc<AtomicU32>,

    // Fases de osciladores.
    bass_phase: f64,
    pad_phase: f64,
    melody_phase: f64,
    counter_phase: f64,
    horn_phase: f64,
    arp_phase: f64,

    // Envolventes.
    melody_env: f64,
    counter_env: f64,
    horn_env: f64,
    perc_env: f64,

    // Frecuencias previas (detección de nota nueva).
    prev_melody_freq: f64,
    prev_counter_freq: f64,
    prev_horn_freq: f64,
    prev_perc_beat: usize,

    // Delay / reverb doble.
    delay_buf: Vec<f32>,
    delay_pos: usize,
    delay_buf2: Vec<f32>,
    delay_pos2: usize,
}

impl DungeonSynth {
    pub fn new(mood: Arc<AtomicU32>) -> Self {
        let delay_samples = (SAMPLE_RATE as f64 * 0.38) as usize;   // ~380ms
        let delay_samples2 = (SAMPLE_RATE as f64 * 0.57) as usize;  // ~570ms

        Self {
            sample_idx: 0,
            mood,
            bass_phase: 0.0,
            pad_phase: 0.0,
            melody_phase: 0.0,
            counter_phase: 0.0,
            horn_phase: 0.0,
            arp_phase: 0.0,
            melody_env: 0.0,
            counter_env: 0.0,
            horn_env: 0.0,
            perc_env: 0.0,
            prev_melody_freq: 0.0,
            prev_counter_freq: 0.0,
            prev_horn_freq: 0.0,
            prev_perc_beat: usize::MAX,
            delay_buf: vec![0.0; delay_samples],
            delay_pos: 0,
            delay_buf2: vec![0.0; delay_samples2],
            delay_pos2: 0,
        }
    }

    /// Decode mood into (depth, visible_enemies).
    fn decode_mood(&self) -> (u32, u32) {
        let raw = self.mood.load(Ordering::Relaxed);
        let depth = raw & 0xFFFF;
        let enemies = (raw >> 16) & 0xFFFF;
        (depth, enemies)
    }

    /// BPM multiplier: increases from 1.0 (depth 1) to ~1.4 (depth 10+).
    fn bpm_mult(&self) -> f64 {
        let (depth, enemies) = self.decode_mood();
        let depth_factor = 1.0 + (depth.min(10) as f64 - 1.0).max(0.0) * 0.04;
        let combat_factor = if enemies > 0 { 1.10 } else { 1.0 };
        depth_factor * combat_factor
    }

    /// Adaptive samples per beat (BPM varies with mood).
    fn adaptive_samples_per_beat(&self) -> f64 {
        SAMPLES_PER_BEAT / self.bpm_mult()
    }

    /// Beat position accounting for adaptive tempo. Approximated for performance.
    fn adaptive_beat(&self) -> f64 {
        self.sample_idx as f64 / self.adaptive_samples_per_beat()
    }

    fn bass_freq(&self) -> f64 {
        let beat = self.adaptive_beat() as usize;
        BASS_PATTERN[beat % BASS_PATTERN.len()]
    }

    fn melody_freq(&self) -> f64 {
        let beat = self.adaptive_beat() as usize;
        MELODY_PATTERN[beat % MELODY_PATTERN.len()]
    }

    fn counter_freq(&self) -> f64 {
        let beat = self.adaptive_beat() as usize;
        COUNTER_PATTERN[beat % COUNTER_PATTERN.len()]
    }

    fn horn_freq(&self) -> f64 {
        let beat = self.adaptive_beat() as usize;
        HORN_PATTERN[beat % HORN_PATTERN.len()]
    }

    fn arp_freq(&self) -> f64 {
        let beat = self.adaptive_beat();
        let beat_idx = beat as usize;
        let bar = (beat_idx / 4) % 8;   // 8 compases
        let arp_pos = ((beat * 3.0) as usize) % 6;

        match bar {
            0 | 1 => ARP_DM[arp_pos],   // Dm
            2 | 3 => ARP_GM[arp_pos],   // Gm
            4     => ARP_BB[arp_pos],    // Bb
            5     => ARP_C[arp_pos],     // C
            6     => ARP_DM[arp_pos],    // Dm
            _     => ARP_AM[arp_pos],    // Am
        }
    }

    fn should_play_arp(&self) -> bool {
        // Arpegio suena en la segunda mitad de la frase (64 beats).
        let beat = self.adaptive_beat() as usize;
        let phrase_pos = beat % 64;
        phrase_pos >= 32
    }

    fn should_perc_hit(&self) -> bool {
        let beat = self.adaptive_beat() as usize;
        PERC_HITS[beat % PERC_HITS.len()]
    }

    // ── Formas de onda ──

    fn square(phase: f64) -> f64 {
        if phase.fract() < 0.5 { 0.8 } else { -0.8 }
    }

    fn triangle(phase: f64) -> f64 {
        let t = phase.fract();
        if t < 0.25 { t * 4.0 }
        else if t < 0.75 { 2.0 - t * 4.0 }
        else { t * 4.0 - 4.0 }
    }

    fn pulse(phase: f64, duty: f64) -> f64 {
        if phase.fract() < duty { 0.8 } else { -0.8 }
    }

    /// Sierra suave para voz de cuerno.
    fn saw_soft(phase: f64) -> f64 {
        (phase.fract() * 2.0 - 1.0) * 0.7
    }

    /// Generador de ruido (hash).
    fn noise(sample: u64) -> f64 {
        let mut x = sample.wrapping_mul(0x9E3779B97F4A7C15);
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        x = x ^ (x >> 27);
        (x as f64 / u64::MAX as f64) * 2.0 - 1.0
    }
}

impl Iterator for DungeonSynth {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        let dt = 1.0 / SAMPLE_RATE as f64;

        // ── Mood-dependent volume scaling ──
        let (depth, enemies) = self.decode_mood();
        let depth_t = (depth.min(10) as f64 - 1.0).max(0.0) / 9.0;   // 0..1
        let combat = enemies > 0;

        let vol_bass = 0.16 + depth_t * 0.04;
        let vol_pad  = 0.05 - if combat { 0.02 } else { 0.0 };
        let vol_sub  = 0.10 + depth_t * 0.05;
        let vol_mel  = if combat { 0.08 } else { 0.14 };
        let vol_cnt  = 0.06 + depth_t * 0.04;
        let vol_horn = 0.08 + depth_t * 0.04;
        let vol_arp  = 0.04 + if combat { 0.03 } else { 0.0 };
        let vol_perc = 0.04 + depth_t * 0.04 + if combat { 0.06 } else { 0.0 };

        // ── Bajo (onda cuadrada) ──
        let bass_f = self.bass_freq();
        self.bass_phase += bass_f * dt;
        let bass = Self::square(self.bass_phase) * vol_bass;

        // ── Pad: 5ª justa arriba del bajo (cuadrada ligeramente desafinada) ──
        let pad_f = bass_f * 1.498;
        self.pad_phase += pad_f * dt;
        let pad = Self::square(self.pad_phase) * vol_pad;

        // ── Sub-bajo (octava abajo, triangular suave) ──
        let sub = Self::triangle(self.bass_phase * 0.5) * vol_sub;

        // ── Melodía principal (triangular con envolvente) ──
        let mel_f = self.melody_freq();
        if mel_f > 0.0 {
            if (mel_f - self.prev_melody_freq).abs() > 1.0 {
                self.melody_env = 0.0; // Reset en nota nueva
            }
            self.melody_phase += mel_f * dt;
            self.melody_env = (self.melody_env + dt * 8.0).min(1.0);
            self.prev_melody_freq = mel_f;
        } else {
            self.melody_env = (self.melody_env - dt * 3.0).max(0.0);
        }
        let melody = Self::triangle(self.melody_phase) * vol_mel * self.melody_env;

        // ── Contra-melodía (pulso 25% con envolvente) ──
        let cnt_f = self.counter_freq();
        if cnt_f > 0.0 {
            if (cnt_f - self.prev_counter_freq).abs() > 1.0 {
                self.counter_env = 0.0;
            }
            self.counter_phase += cnt_f * dt;
            self.counter_env = (self.counter_env + dt * 6.0).min(1.0);
            self.prev_counter_freq = cnt_f;
        } else {
            self.counter_env = (self.counter_env - dt * 2.0).max(0.0);
        }
        let counter = Self::pulse(self.counter_phase, 0.25) * vol_cnt * self.counter_env;

        // ── Cuernos (sierra suave con envolvente lenta) ──
        let horn_f = self.horn_freq();
        if horn_f > 0.0 {
            if (horn_f - self.prev_horn_freq).abs() > 1.0 {
                self.horn_env = 0.0;
            }
            self.horn_phase += horn_f * dt;
            self.horn_env = (self.horn_env + dt * 2.5).min(0.8);
            self.prev_horn_freq = horn_f;
        } else {
            self.horn_env = (self.horn_env - dt * 2.0).max(0.0);
        }
        let horn = Self::saw_soft(self.horn_phase) * vol_horn * self.horn_env;

        // ── Arpegio (pulso 25%) ──
        let arp = if self.should_play_arp() {
            let arp_f = self.arp_freq();
            self.arp_phase += arp_f * dt;
            Self::pulse(self.arp_phase, 0.25) * vol_arp
        } else {
            0.0
        };

        // ── Percusión (ráfagas de ruido) ──
        let beat_now = self.adaptive_beat() as usize;
        if beat_now != self.prev_perc_beat && self.should_perc_hit() {
            self.perc_env = 1.0;
            self.prev_perc_beat = beat_now;
        }
        self.perc_env = (self.perc_env - dt * 15.0).max(0.0);
        let perc = Self::noise(self.sample_idx) * vol_perc * self.perc_env;

        // ── Mezcla en seco ──
        let dry = (bass + pad + sub + melody + counter + horn + arp + perc) as f32;

        // ── Doble delay para reverb más profunda ──
        let delayed1 = self.delay_buf[self.delay_pos];
        let delayed2 = self.delay_buf2[self.delay_pos2];

        let wet = dry + delayed1 * 0.25 + delayed2 * 0.12;

        self.delay_buf[self.delay_pos] = dry + delayed1 * 0.12;
        self.delay_pos = (self.delay_pos + 1) % self.delay_buf.len();

        self.delay_buf2[self.delay_pos2] = dry + delayed2 * 0.08;
        self.delay_pos2 = (self.delay_pos2 + 1) % self.delay_buf2.len();

        self.sample_idx += 1;

        Some(wet.clamp(-0.95, 0.95))
    }
}

impl Source for DungeonSynth {
    fn current_frame_len(&self) -> Option<usize> {
        None // Infinito.
    }

    fn channels(&self) -> u16 {
        1 // Mono.
    }

    fn sample_rate(&self) -> u32 {
        SAMPLE_RATE
    }

    fn total_duration(&self) -> Option<Duration> {
        None // Nunca termina.
    }
}

// ══════════════════════════════════════════════════════
//  MOTOR DE MÚSICA
// ══════════════════════════════════════════════════════

/// Motor de audio que ejecuta el sintetizador en un hilo de fondo.
pub struct MusicEngine {
    _stream: OutputStream,
    _handle: OutputStreamHandle,
    sink: Sink,
    mood: Arc<AtomicU32>,
}

impl MusicEngine {
    /// Inicializa el motor de audio y comienza a reproducir.
    /// Retorna None si el audio no está disponible.
    pub fn start(volume: f32) -> Option<Self> {
        let (stream, handle) = OutputStream::try_default().ok()?;
        let sink = Sink::try_new(&handle).ok()?;
        sink.set_volume(volume);

        let mood = Arc::new(AtomicU32::new(1)); // depth=1, enemies=0
        let synth = DungeonSynth::new(Arc::clone(&mood));
        sink.append(synth);

        Some(Self {
            _stream: stream,
            _handle: handle,
            sink,
            mood,
        })
    }

    /// Ajusta el volumen [0.0, 1.0].
    pub fn set_volume(&self, vol: f32) {
        self.sink.set_volume(vol.clamp(0.0, 1.0));
    }

    /// Actualiza el ánimo de la música según profundidad y enemigos visibles.
    pub fn set_mood(&self, depth: i32, visible_enemies: usize) {
        let d = (depth.max(0) as u32) & 0xFFFF;
        let e = (visible_enemies as u32) & 0xFFFF;
        self.mood.store(d | (e << 16), Ordering::Relaxed);
    }
}

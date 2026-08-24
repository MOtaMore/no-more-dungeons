/// Low-level synthesis primitives for procedural audio generation.
///
/// All oscillators and effects operate on 32-bit float samples at a
/// fixed sample rate.

pub const SAMPLE_RATE: u32 = 44100;
pub const SR: f32 = SAMPLE_RATE as f32;

use std::f32::consts::PI;

// ── Oscillators ──

/// Sine wave oscillator.
/// Uses phase.fract() to avoid catastrophic floating-point precision loss when
/// the phase argument grows large (e.g. freq * t for long-running notes).
/// Mathematically equivalent to the naive form: sin(phase × 2π) is periodic
/// with period 1, so fract() preserves the result while keeping the argument
/// in [0, 1) where f32 has full mantissa precision.
#[inline]
pub fn sine(phase: f32) -> f32 {
    (phase.fract() * 2.0 * PI).sin()
}

/// Soft triangle wave (band-limited approximation via sine harmonics).
#[inline]
pub fn triangle(phase: f32) -> f32 {
    let p = phase.fract();
    if p < 0.25 {
        p * 4.0
    } else if p < 0.75 {
        2.0 - p * 4.0
    } else {
        p * 4.0 - 4.0
    }
}

// ── Envelope ──

/// Simple ADSR envelope (values in seconds).
pub struct Adsr {
    pub attack: f32,
    pub decay: f32,
    pub sustain: f32, // level 0..1
    pub release: f32,
}

impl Adsr {
    /// Get envelope amplitude at time `t` for a note of duration `dur`.
    pub fn at(&self, t: f32, dur: f32) -> f32 {
        if t < 0.0 {
            return 0.0;
        }
        // Compute the level the envelope would be at time `dur` (note-off moment).
        let level_at_off = if dur < self.attack {
            if self.attack > 0.0 { dur / self.attack } else { 1.0 }
        } else if dur < self.attack + self.decay {
            let d = (dur - self.attack) / self.decay;
            1.0 - d * (1.0 - self.sustain)
        } else {
            self.sustain
        };

        if t < dur {
            // Note is still held — normal ADS.
            if t < self.attack {
                if self.attack > 0.0 { t / self.attack } else { 1.0 }
            } else if t < self.attack + self.decay {
                let d = (t - self.attack) / self.decay;
                1.0 - d * (1.0 - self.sustain)
            } else {
                self.sustain
            }
        } else {
            // Release: ramp from the level at note-off down to 0.
            let r = (t - dur) / self.release;
            level_at_off * (1.0 - r).max(0.0)
        }
    }

    /// Total duration including release.
    pub fn total(&self, note_dur: f32) -> f32 {
        note_dur + self.release
    }
}

// ── Reverb (simple feedback delay) ──

pub struct SimpleReverb {
    buffer: Vec<f32>,
    write_pos: usize,
    delay_samples: usize,
    feedback: f32,
    wet: f32,
}

impl SimpleReverb {
    pub fn new(delay_ms: f32, feedback: f32, wet: f32) -> Self {
        let delay_samples = (delay_ms * 0.001 * SR) as usize;
        Self {
            buffer: vec![0.0; delay_samples],
            write_pos: 0,
            delay_samples,
            feedback,
            wet,
        }
    }

    pub fn process(&mut self, input: f32) -> f32 {
        if self.delay_samples == 0 {
            return input;
        }
        let read_pos = (self.write_pos + 1) % self.delay_samples;
        let delayed = self.buffer[read_pos];
        let output = input + delayed * self.wet;
        self.buffer[self.write_pos] = input + delayed * self.feedback;
        self.write_pos = (self.write_pos + 1) % self.delay_samples;
        output
    }
}

// ── Utility ──

/// Convert a MIDI note number to frequency (A4 = 69 = 440 Hz).
#[inline]
pub fn midi_to_freq(note: f32) -> f32 {
    440.0 * 2.0f32.powf((note - 69.0) / 12.0)
}

/// Soft-clip a sample to prevent harsh digital clipping.
#[inline]
pub fn soft_clip(x: f32) -> f32 {
    x.tanh()
}

/// Choir voice oscillator — approximates an "Ah" vowel sung by a group of voices.
/// Weighted harmonics mimic vocal formants. Vibrato grows in naturally over ~0.7 s.
#[inline]
pub fn choir(t: f32, freq: f32) -> f32 {
    let vib_onset = (t * 1.5).min(1.0);
    let vibrato   = 1.0 + vib_onset * 0.005 * sine(t * 5.5);
    let f = freq * vibrato;
    let s = sine(t * f)       * 1.00
          + sine(t * f * 2.0) * 0.60
          + sine(t * f * 3.0) * 0.45   // first formant region
          + sine(t * f * 4.0) * 0.28
          + sine(t * f * 5.0) * 0.38   // second formant region
          + sine(t * f * 6.0) * 0.18
          + sine(t * f * 8.0) * 0.12;  // upper brightness
    s * 0.175
}

/// Dark organ/string oscillator — two detuned phases for a chorused, hollow sound.
#[inline]
pub fn organ_string(phase1: f32, phase2: f32) -> f32 {
    let s = sine(phase1)       * 1.00
          + sine(phase1 * 2.0) * 0.40
          + sine(phase1 * 3.0) * 0.22
          + sine(phase1 * 4.0) * 0.12
          + sine(phase2)       * 0.35   // detuned unison
          + sine(phase2 * 2.0) * 0.18;
    s * 0.28
}

/// Low-pass filter state (simple one-pole).
pub struct LowPass {
    prev: f32,
    alpha: f32,
}

impl LowPass {
    pub fn new(cutoff_hz: f32) -> Self {
        let rc = 1.0 / (2.0 * PI * cutoff_hz);
        let dt = 1.0 / SR;
        Self {
            prev: 0.0,
            alpha: dt / (rc + dt),
        }
    }

    pub fn process(&mut self, input: f32) -> f32 {
        self.prev += self.alpha * (input - self.prev);
        self.prev
    }
}

//! Animaciones de splash al arrancar el juego.
//!
//! Muestra pantallas de presentación tipo "cascada" con texto revelándose
//! carácter a carácter, un breve hold, y fade-out.

use crate::console::{Color, Console, InputEvent};

// ══════════════════════════════════════════════════════
//  CONFIGURACIÓN
// ══════════════════════════════════════════════════════

/// Milisegundos entre cada carácter revelado.
const CHAR_DELAY_MS: u64 = 35;

/// Milisegundos que permanece visible tras revelarse por completo.
const HOLD_MS: u64 = 2000;

/// Milisegundos de la fase de fade-out.
const FADE_MS: u64 = 600;

/// Frames del fade-out.
const FADE_STEPS: u64 = 8;

// ══════════════════════════════════════════════════════
//  SPLASH PÚBLICO
// ══════════════════════════════════════════════════════

/// Ejecuta la secuencia completa de splash screens al inicio del juego.
/// Se puede saltar cualquier pantalla pulsando una tecla.
pub fn run_splash(con: &mut Console) {
    // Pantalla 1: Motor del juego
    show_splash(con, &[
        SplashLine { text: "'No More' Engine", fg: Color::DarkCyan, bold_fg: Color::Cyan },
    ]);

    if !con.is_running() { return; }

    // Pantalla 2: Estudio
    show_splash(con, &[
        SplashLine { text: "MotaSoft Games",   fg: Color::DarkYellow, bold_fg: Color::Yellow },
    ]);
}

// ══════════════════════════════════════════════════════
//  INTERNOS
// ══════════════════════════════════════════════════════

struct SplashLine {
    text: &'static str,
    /// Color final del texto.
    fg: Color,
    /// Color "brillante" durante la cascada (el carácter activo).
    bold_fg: Color,
}

/// Muestra una pantalla de splash con animación cascada.
/// Retorna inmediatamente si se pulsa cualquier tecla.
fn show_splash(con: &mut Console, lines: &[SplashLine]) {
    // Calcular total de caracteres a revelar.
    let total_chars: usize = lines.iter().map(|l| l.text.chars().count()).sum();
    if total_chars == 0 { return; }

    // ── Fase 1: Cascada (revelar carácter a carácter) ──
    for revealed in 0..=total_chars {
        if !con.is_running() { return; }
        if skip_event(con) { return; }

        draw_splash_frame(con, lines, revealed, 255);
    }

    // ── Fase 2: Hold (texto completo visible) ──
    let mut held = 0u64;
    while held < HOLD_MS {
        if !con.is_running() { return; }
        if skip_event(con) { return; }
        wait_ms(con, 50);
        held += 50;
    }

    // ── Fase 3: Fade-out ──
    for step in 0..FADE_STEPS {
        if !con.is_running() { return; }
        if skip_event(con) { return; }

        let alpha = 255 - ((step + 1) * 255 / FADE_STEPS) as u8;
        draw_splash_frame(con, lines, total_chars, alpha);

        // Esperar un poco entre frames del fade.
        let frame_ms = FADE_MS / FADE_STEPS;
        wait_ms(con, frame_ms);
    }

    // Frame final negro.
    con.clear();
    let _ = con.present();
    wait_ms(con, 100);
}

/// Dibuja un frame de la animación splash.
/// `revealed`: cuántos caracteres ya se han revelado (cascada).
/// `alpha`: 0-255 para fade (255 = completamente visible).
fn draw_splash_frame(con: &mut Console, lines: &[SplashLine], revealed: usize, alpha: u8) {
    con.clear();
    let buf = con.buffer_mut();
    let cy = buf.height() / 2;

    // Centrar verticalmente las líneas.
    let start_y = cy.saturating_sub(lines.len() as u16 / 2);

    let mut chars_counted = 0usize;

    for (li, line) in lines.iter().enumerate() {
        let y = start_y + li as u16;
        let text = line.text;
        let text_len = text.chars().count() as u16;
        let x = if text_len >= buf.width() { 0 } else { (buf.width() - text_len) / 2 };

        for (ci, ch) in text.chars().enumerate() {
            let global_idx = chars_counted + ci;
            if global_idx >= revealed {
                break; // Todavía no revelado.
            }

            let is_leading = global_idx + 1 == revealed && revealed <= chars_counted + text.chars().count();
            let base_fg = if is_leading { line.bold_fg } else { line.fg };
            let fg = fade_color(base_fg, alpha);

            buf.print(x + ci as u16, y, &ch.to_string(), fg, Color::Black);
        }
        chars_counted += text.chars().count();
    }

    let _ = con.present();
    wait_ms(con, CHAR_DELAY_MS);
}

/// Atenúa un color según un factor alpha (0=negro, 255=original).
fn fade_color(color: Color, alpha: u8) -> Color {
    if alpha == 255 { return color; }
    let (r, g, b) = color_to_rgb(color);
    let a = alpha as u32;
    Color::Rgb(
        (r as u32 * a / 255) as u8,
        (g as u32 * a / 255) as u8,
        (b as u32 * a / 255) as u8,
    )
}

/// Extrae componentes RGB de un Color.
fn color_to_rgb(c: Color) -> (u8, u8, u8) {
    match c {
        Color::Black       => (0, 0, 0),
        Color::DarkRed     => (170, 0, 0),
        Color::DarkGreen   => (0, 170, 0),
        Color::DarkYellow  => (170, 85, 0),
        Color::DarkBlue    => (0, 0, 170),
        Color::DarkMagenta => (170, 0, 170),
        Color::DarkCyan    => (0, 170, 170),
        Color::Gray        => (170, 170, 170),
        Color::DarkGray    => (85, 85, 85),
        Color::Red         => (255, 85, 85),
        Color::Green       => (85, 255, 85),
        Color::Yellow      => (255, 255, 85),
        Color::Blue        => (85, 85, 255),
        Color::Magenta     => (255, 85, 255),
        Color::Cyan        => (85, 255, 255),
        Color::White       => (255, 255, 255),
        Color::Rgb(r, g, b) => (r, g, b),
    }
}

/// Poll de evento sin bloqueo; retorna true si se pulsó cualquier tecla.
fn skip_event(con: &mut Console) -> bool {
    matches!(con.poll_event(1), InputEvent::Key(_))
}

/// Espera `ms` milisegundos, consumiendo eventos de resize.
fn wait_ms(con: &mut Console, ms: u64) {
    let mut remaining = ms;
    while remaining > 0 {
        let step = remaining.min(16);
        match con.poll_event(step) {
            InputEvent::Key(_) => {} // No actuar aquí, skip se detecta en el loop principal.
            InputEvent::Resize(_, _) => { con.invalidate(); }
            InputEvent::None => {}
        }
        remaining = remaining.saturating_sub(step);
    }
}

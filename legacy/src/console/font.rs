/// Fuente bitmap 8×8 usando el crate font8x8 (constantes legacy).
/// Cubre ASCII, latín extendido (acentos), box drawing y block elements.
use font8x8::legacy::{BASIC_LEGACY, BLOCK_LEGACY, BOX_LEGACY, GREEK_LEGACY, LATIN_LEGACY};

/// Obtiene el bitmap 8×8 de un carácter.
/// Cada byte es una fila; bit 0 = píxel izquierdo.
pub fn glyph_bitmap(ch: char) -> [u8; 8] {
    let cp = ch as u32;

    // ASCII básico (0x00–0x7F)
    if cp < 128 {
        return BASIC_LEGACY[cp as usize];
    }

    // Suplemento Latín-1 (0xA0–0xFF): acentos, ñ, ü, ß, etc.
    if (0x00A0..=0x00FF).contains(&cp) {
        return LATIN_LEGACY[(cp - 0x00A0) as usize];
    }

    // Box Drawing (0x2500–0x257F): ┌┐└┘─│╔╗╚╝═║├┤┬┴┼
    if (0x2500..=0x257F).contains(&cp) {
        return BOX_LEGACY[(cp - 0x2500) as usize];
    }

    // Block Elements (0x2580–0x259F): █░▓▒
    if (0x2580..=0x259F).contains(&cp) {
        return BLOCK_LEGACY[(cp - 0x2580) as usize];
    }

    // Griego (0x0390–0x03C9)
    if (0x0390..=0x03C9).contains(&cp) {
        return GREEK_LEGACY[(cp - 0x0390) as usize];
    }

    // Fallback: signo de interrogación
    BASIC_LEGACY[b'?' as usize]
}

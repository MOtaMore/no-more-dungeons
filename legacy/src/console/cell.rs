use super::color::Color;

/// Una celda individual de la consola: un glifo con colores.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cell {
    pub glyph: char,
    pub fg: Color,
    pub bg: Color,
}

impl Cell {
    pub fn new(glyph: char, fg: Color, bg: Color) -> Self {
        Self { glyph, fg, bg }
    }

    /// Celda vacía (espacio negro).
    pub fn empty() -> Self {
        Self {
            glyph: ' ',
            fg: Color::White,
            bg: Color::Black,
        }
    }
}

impl Default for Cell {
    fn default() -> Self {
        Self::empty()
    }
}
